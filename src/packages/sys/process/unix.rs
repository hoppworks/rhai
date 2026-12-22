//! Native Unix child execution for the synchronous run contract.
use super::{ProcessCause, ProcessExit, ProcessReport};
use crate::packages::sys::{config::*, error::SysError, SysState};
#[cfg(not(feature = "no_index"))]
use crate::{Array, Blob};
use crate::{Dynamic, ImmutableString, Map, Module, NativeCallContext, Shared, INT};
use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::num::NonZeroUsize;
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Child as OsChild, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const MAX_RETAINED_EXECUTIONS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OwnerPhase {
    Launching,
    Caller,
    Spawned,
    CleanupPending,
    Service,
    Quarantined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ManagedScopeState {
    Direct,
    Open { pgid: u32 },
    Signaling { pgid: u32 },
    AwaitingClosure { pgid: u32 },
    NeedsObservation { pgid: u32 },
    Closed,
    Unresolved { pgid: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScopeObservation {
    Pending,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GroupCloseOutcome {
    SignalSubmitted,
    AlreadyAbsent,
    OnlyZombieLeader,
}

fn completion_ready(
    managed: bool,
    child_reaped: bool,
    scope_closed: bool,
    local_io_finished: bool,
) -> bool {
    child_reaped && (!managed || scope_closed) && local_io_finished
}

impl ManagedScopeState {
    fn begin_close(&mut self) -> Option<u32> {
        let Self::Open { pgid } = *self else {
            return None;
        };
        *self = Self::Signaling { pgid };
        Some(pgid)
    }

    fn finish_close(&mut self, result: io::Result<GroupCloseOutcome>) -> io::Result<()> {
        let Self::Signaling { pgid } = *self else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "managed scope close was not in progress",
            ));
        };
        match result {
            Ok(GroupCloseOutcome::SignalSubmitted | GroupCloseOutcome::OnlyZombieLeader) => {
                *self = Self::AwaitingClosure { pgid };
                Ok(())
            }
            Ok(GroupCloseOutcome::AlreadyAbsent) => {
                // A signal result is not a completion receipt. The caller must reap the
                // exact leader and passively observe ESRCH for the original PGID.
                *self = Self::AwaitingClosure { pgid };
                Ok(())
            }
            Err(error) => {
                *self = Self::Unresolved { pgid };
                Err(error)
            }
        }
    }

    fn observe(&mut self, result: io::Result<()>) -> io::Result<ScopeObservation> {
        let pgid = match *self {
            Self::AwaitingClosure { pgid }
            | Self::NeedsObservation { pgid }
            | Self::Unresolved { pgid } => pgid,
            _ => {
                return match self {
                    Self::Direct | Self::Closed => Ok(ScopeObservation::Closed),
                    Self::Open { .. } | Self::Signaling { .. } => Ok(ScopeObservation::Pending),
                    Self::AwaitingClosure { .. }
                    | Self::NeedsObservation { .. }
                    | Self::Unresolved { .. } => unreachable!(),
                }
            }
        };
        match result {
            Ok(()) => Ok(ScopeObservation::Pending),
            Err(error) if error.raw_os_error() == Some(libc::ESRCH) => {
                *self = Self::Closed;
                Ok(ScopeObservation::Closed)
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                Ok(ScopeObservation::Pending)
            }
            Err(error) => {
                *self = Self::NeedsObservation { pgid };
                Err(error)
            }
        }
    }
}

struct OwnerRecord {
    child: Option<OsChild>,
    spawned: Option<SpawnRuntime>,
    phase: OwnerPhase,
    managed: bool,
    scope: ManagedScopeState,
    direct_kill_attempted: bool,
    scope_close_started: Option<Instant>,
    pump_finished: bool,
    reaped: bool,
    retirement_complete: bool,
    capture_cancel_at: Option<Instant>,
    capture_closed: bool,
    retired: Option<Arc<AtomicBool>>,
    #[cfg(test)]
    service_gate: Option<Arc<AtomicBool>>,
    #[cfg(test)]
    numeric_operations: Option<Arc<AtomicUsize>>,
    #[cfg(test)]
    quarantine_observations: Option<Arc<AtomicUsize>>,
}

struct ChildControl {
    snapshot: Mutex<ChildSnapshot>,
    changed: Condvar,
    #[cfg(test)]
    wait_entries: AtomicUsize,
}

struct ChildSnapshot {
    pid: u32,
    program: String,
    engine_limit: usize,
    stdin: Vec<u8>,
    stdin_offset: usize,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    stdout_complete: bool,
    stderr_complete: bool,
    exit: Option<ProcessExit>,
    terminal: bool,
    kill_requested: bool,
    kill_sent: bool,
    error: Option<ProcessCause>,
    cleanup_diagnostics: Vec<super::ProcessDiagnostic>,
    published_failure: Option<(ProcessCause, ProcessReport)>,
    limit: usize,
    kill_on_drop: bool,
}

struct SpawnRuntime {
    control: Arc<ChildControl>,
    stdin: Option<ChildStdin>,
    stdout: Option<ChildStdout>,
    stderr: Option<ChildStderr>,
    #[cfg(test)]
    first_cause_plan: Option<tests::FirstCausePlan>,
}

/// A shared handle to a child process launched by the `sys` package.
#[derive(Clone)]
pub struct ProcessChild {
    lease: Arc<ClientLease>,
}

struct ClientLease {
    control: Arc<ChildControl>,
    registry: Arc<OwnerRegistry>,
}

impl Drop for ClientLease {
    fn drop(&mut self) {
        let mut state = self
            .control
            .snapshot
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if !state.terminal && state.kill_on_drop {
            state.kill_requested = true;
            self.registry.changed.notify_all();
        }
    }
}

struct OwnerRegistry {
    records: Mutex<Vec<Arc<Mutex<OwnerRecord>>>>,
    changed: Condvar,
    outstanding: AtomicUsize,
    closing: AtomicBool,
    worker_done: AtomicBool,
    worker: Mutex<Option<JoinHandle<()>>>,
}

/// Package-local retained ownership for executions whose caller cannot finish cleanup.
/// The worker owns only OS child records and synchronization primitives.
pub(in crate::packages::sys) struct CleanupService {
    registry: Arc<OwnerRegistry>,
}

impl CleanupService {
    pub(in crate::packages::sys) fn new() -> Self {
        Self {
            registry: Arc::new(OwnerRegistry {
                records: Mutex::new(Vec::new()),
                changed: Condvar::new(),
                outstanding: AtomicUsize::new(0),
                closing: AtomicBool::new(false),
                worker_done: AtomicBool::new(true),
                worker: Mutex::new(None),
            }),
        }
    }

    fn reserve(
        &self,
        retired: Option<Arc<AtomicBool>>,
        #[cfg(test)] service_gate: Option<Arc<AtomicBool>>,
        #[cfg(test)] numeric_operations: Option<Arc<AtomicUsize>>,
        #[cfg(test)] quarantine_observations: Option<Arc<AtomicUsize>>,
        #[cfg(test)] fail_reservation: bool,
    ) -> io::Result<LaunchReservation> {
        #[cfg(test)]
        if fail_reservation {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "injected cleanup-service start failure",
            ));
        }
        self.ensure_worker()?;
        let mut current = self.registry.outstanding.load(Ordering::Acquire);
        loop {
            if current >= MAX_RETAINED_EXECUTIONS {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "process cleanup capacity is full",
                ));
            }
            match self.registry.outstanding.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => break,
                Err(next) => current = next,
            }
        }
        let record = Arc::new(Mutex::new(OwnerRecord {
            child: None,
            spawned: None,
            phase: OwnerPhase::Launching,
            managed: false,
            scope: ManagedScopeState::Direct,
            direct_kill_attempted: false,
            scope_close_started: None,
            pump_finished: false,
            reaped: false,
            retirement_complete: false,
            capture_cancel_at: None,
            capture_closed: false,
            retired,
            #[cfg(test)]
            service_gate,
            #[cfg(test)]
            numeric_operations,
            #[cfg(test)]
            quarantine_observations,
        }));
        self.registry
            .records
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(record.clone());
        Ok(LaunchReservation {
            registry: self.registry.clone(),
            record,
            active: true,
            managed: false,
        })
    }

    fn ensure_worker(&self) -> io::Result<()> {
        let mut worker = self
            .registry
            .worker
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if worker.is_some() {
            return Ok(());
        }
        self.registry.closing.store(false, Ordering::Release);
        self.registry.worker_done.store(false, Ordering::Release);
        let registry = self.registry.clone();
        let handle = thread::Builder::new()
            .name("rhai-sys-process-cleanup".into())
            .spawn(move || cleanup_worker(registry))?;
        *worker = Some(handle);
        Ok(())
    }
}

impl Drop for CleanupService {
    fn drop(&mut self) {
        self.registry.closing.store(true, Ordering::Release);
        self.registry.changed.notify_all();
        // Dropping the JoinHandle is non-blocking. The worker owns the registry until every
        // retained child is reaped; quarantined records remain retained for safety.
    }
}

fn cleanup_worker(registry: Arc<OwnerRegistry>) {
    loop {
        let records = registry
            .records
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        let mut progressed = false;
        for record in records {
            let spawned = record
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .phase
                == OwnerPhase::Spawned;
            if spawned {
                if pump_spawned_record(&registry, &record) {
                    progressed = true;
                }
                continue;
            }
            let (mut child, already_reaped) = {
                let mut owner = record
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                #[cfg(test)]
                if owner.phase == OwnerPhase::Quarantined {
                    if let Some(observations) = &owner.quarantine_observations {
                        observations.fetch_add(1, Ordering::AcqRel);
                    }
                }
                if owner.phase != OwnerPhase::CleanupPending || !owner.pump_finished {
                    continue;
                }
                #[cfg(test)]
                if owner
                    .service_gate
                    .as_ref()
                    .is_some_and(|gate| !gate.load(Ordering::Acquire))
                {
                    continue;
                }
                owner.phase = OwnerPhase::Service;
                (owner.child.take(), owner.reaped)
            };
            let mut child_value = child.take();
            let (retire, quarantined) = if already_reaped {
                let mut owner = record.lock().unwrap_or_else(|p| p.into_inner());
                let scope_result = if owner.managed {
                    observe_managed_scope(&mut owner.scope)
                } else {
                    Ok(ScopeObservation::Closed)
                };
                (matches!(scope_result, Ok(ScopeObservation::Closed)), false)
            } else if let Some(value) = child_value.as_mut() {
                note_numeric_operation(&record);
                match value.try_wait() {
                    Ok(Some(_)) => {
                        record.lock().unwrap_or_else(|p| p.into_inner()).reaped = true;
                        (false, false)
                    }
                    Ok(None) => (false, false),
                    Err(error) if error.raw_os_error() == Some(libc::ECHILD) => (false, true),
                    Err(_) => (false, false),
                }
            } else {
                (false, true)
            };
            if retire {
                retire_record(&registry, &record);
                progressed = true;
            } else {
                let mut owner = record
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                owner.child = child_value;
                owner.phase = if quarantined {
                    OwnerPhase::Quarantined
                } else {
                    OwnerPhase::CleanupPending
                };
            }
        }
        if registry.closing.load(Ordering::Acquire)
            && registry.outstanding.load(Ordering::Acquire) == 0
        {
            registry.worker_done.store(true, Ordering::Release);
            return;
        }
        if !progressed {
            let guard = registry
                .records
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let _ = registry
                .changed
                .wait_timeout(guard, Duration::from_millis(20))
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
}

fn pump_spawned_record(registry: &OwnerRegistry, record: &Arc<Mutex<OwnerRecord>>) -> bool {
    let mut owner = record.lock().unwrap_or_else(|p| p.into_inner());
    if owner.phase != OwnerPhase::Spawned {
        return false;
    }
    let Some(mut runtime) = owner.spawned.take() else {
        return false;
    };
    let Some(mut child) = owner.child.take() else {
        owner.spawned = Some(runtime);
        return false;
    };
    let mut state = runtime
        .control
        .snapshot
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    let mut progressed = false;

    // Stop waiting indefinitely on escaped descendants that retain capture writers
    // after cancellation. Drain briefly, then close only our readers; this does not
    // assert EOF and does not release direct-child cleanup ownership.
    if state.kill_requested && owner.capture_cancel_at.is_none() {
        owner.capture_cancel_at = Some(Instant::now());
    }

    if state.kill_requested && !state.kill_sent && !owner.reaped {
        runtime.stdin.take();
        note_numeric_operation_owner(&owner);
        let (termination, operation) = if owner.managed {
            match terminate_managed_child(&mut owner, &mut child) {
                Ok(()) => (Ok(()), "terminate process group and child"),
                Err(error) => (Err(error.source), error.operation),
            }
        } else {
            (child.kill(), "terminate child")
        };
        match termination {
            Ok(()) => state.kill_sent = true,
            Err(error) => {
                if state.error.is_none() {
                    state.error = Some(process_io_cause(operation, &state.program, error));
                }
                state.kill_sent = true;
                if owner.managed {
                    // Keep exact PGID custody. The direct child can still be reaped, after
                    // which the service may passively observe natural group disappearance.
                    owner.phase = OwnerPhase::Spawned;
                }
            }
        }
        progressed = true;
    }

    let mut close_stdin = false;
    if let Some(stdin) = runtime.stdin.as_mut() {
        if state.stdin_offset < state.stdin.len() {
            match write_pending_stdin(stdin, &state.stdin[state.stdin_offset..]) {
                Ok(count) => {
                    state.stdin_offset += count.get();
                    progressed = true;
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {
                    if state.error.is_none() {
                        state.error =
                            Some(process_io_cause("write child stdin", &state.program, error));
                    }
                    close_stdin = true;
                    state.kill_requested = true;
                    progressed = true;
                }
                Err(error) => {
                    if state.error.is_none() {
                        state.error =
                            Some(process_io_cause("write child stdin", &state.program, error));
                    }
                    close_stdin = true;
                    state.kill_requested = true;
                    progressed = true;
                }
            }
        } else {
            close_stdin = true;
            progressed = true;
        }
    }
    if close_stdin {
        runtime.stdin.take();
    }

    let output_limit = state.limit;
    if !owner.capture_closed && !state.stdout_complete {
        match read_ready(
            runtime.stdout.as_mut().expect("stdout capture is open"),
            &mut state.stdout,
            output_limit,
        ) {
            Ok(ReadState::Eof) => {
                state.stdout_complete = true;
                progressed = true;
            }
            Ok(ReadState::Overflow) => {
                if state.error.is_none() {
                    state.error = Some(ProcessCause::OutputLimit(format!(
                        "stdout for `{}` exceeded max_output of {} bytes",
                        state.program, state.limit
                    )));
                }
                #[cfg(test)]
                if let Some(plan) = runtime.first_cause_plan.as_mut() {
                    plan.observe_stdout_commitment(&state.error, &state.program, state.limit);
                }
                state.kill_requested = true;
                progressed = true;
            }
            Ok(ReadState::Pending) => {}
            Err(error) => {
                if state.error.is_none() {
                    state.error =
                        Some(process_io_cause("read child stdout", &state.program, error));
                }
                state.kill_requested = true;
                progressed = true;
            }
        }
    }
    if !owner.capture_closed && !state.stderr_complete {
        match read_ready(
            runtime.stderr.as_mut().expect("stderr capture is open"),
            &mut state.stderr,
            output_limit,
        ) {
            Ok(ReadState::Eof) => {
                state.stderr_complete = true;
                progressed = true;
            }
            Ok(ReadState::Overflow) => {
                if state.error.is_none() {
                    state.error = Some(ProcessCause::OutputLimit(format!(
                        "stderr for `{}` exceeded max_output of {} bytes",
                        state.program, state.limit
                    )));
                }
                #[cfg(test)]
                if let Some(plan) = runtime.first_cause_plan.as_mut() {
                    plan.observe_stderr_overflow();
                }
                state.kill_requested = true;
                progressed = true;
            }
            Ok(ReadState::Pending) => {}
            Err(error) => {
                if state.error.is_none() {
                    state.error =
                        Some(process_io_cause("read child stderr", &state.program, error));
                }
                state.kill_requested = true;
                progressed = true;
            }
        }
    }

    if !owner.capture_closed
        && owner
            .capture_cancel_at
            .is_some_and(|at| at.elapsed() >= POST_CANCEL_CAPTURE_GRACE)
    {
        runtime.stdout.take();
        runtime.stderr.take();
        owner.capture_closed = true;
        progressed = true;
    }

    if owner.reaped && owner.managed && !matches!(owner.scope, ManagedScopeState::Closed) {
        owner.scope_close_started.get_or_insert_with(Instant::now);
        note_numeric_operation_owner(&owner);
        match observe_managed_scope(&mut owner.scope) {
            Ok(ScopeObservation::Closed) => progressed = true,
            Ok(ScopeObservation::Pending) => {}
            Err(error) => {
                if state.error.is_none() {
                    state.error = Some(process_io_cause(
                        "observe process group closure",
                        &state.program,
                        error,
                    ));
                }
                // Keep the immutable PGID custody record and retry only passive observation.
            }
        }
    }

    if owner.managed
        && owner.reaped
        && !matches!(owner.scope, ManagedScopeState::Closed)
        && owner
            .scope_close_started
            .is_some_and(|started| started.elapsed() >= Duration::from_secs(1))
        && !state.terminal
    {
        runtime.stdin.take();
        runtime.stdout.take();
        runtime.stderr.take();
        owner.capture_closed = true;
        owner.pump_finished = true;
        let scope_diagnostic = super::ProcessDiagnostic::new(
            "observe process group closure",
            Some(io::ErrorKind::TimedOut),
            "managed process scope remained present after leader reap",
        );
        if !state.cleanup_diagnostics.iter().any(|diagnostic| {
            diagnostic.operation() == scope_diagnostic.operation()
                && diagnostic.message() == scope_diagnostic.message()
        }) {
            state.cleanup_diagnostics.push(scope_diagnostic);
        }
        if state.error.is_none() {
            state.error = Some(ProcessCause::Io {
                op: "observe process group closure",
                target: state.program.clone(),
                kind: io::ErrorKind::TimedOut,
                message: "managed process scope remained present after leader reap".into(),
            });
        }
        state.terminal = true;
        let published_cause = state
            .error
            .clone()
            .expect("scope expiry publishes an incomplete-cleanup error");
        state.published_failure = Some((published_cause, child_process_report(&state)));
        runtime.control.changed.notify_all();
        progressed = true;
    }

    if !owner.reaped {
        note_numeric_operation_owner(&owner);
        let mut wait_operation = "wait for child";
        let observation = if owner.managed && !state.kill_sent {
            match managed_leader_exited(&child) {
                Ok(false) => Ok(None),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(None),
                Ok(true) => {
                    match request_managed_close(
                        &mut owner.scope,
                        child.id(),
                        GroupCloseContext::LeaderExited,
                    ) {
                        Ok(()) => child.try_wait(),
                        Err(error) => {
                            if state.error.is_none() {
                                state.error = Some(process_io_cause(
                                    "terminate process group",
                                    &state.program,
                                    error,
                                ));
                            }
                            // Submission failure is retained as an execution error, but it
                            // does not erase exact leader custody. Reap nonblocking, then
                            // let the service passively observe the original PGID.
                            child.try_wait()
                        }
                    }
                }
                Err(error) => Err(error),
            }
        } else {
            child.try_wait()
        };
        match observation {
            Ok(Some(status)) => {
                state.exit = Some(process_exit(status));
                owner.reaped = true;
                runtime.stdin.take();
                progressed = true;
            }
            Ok(None) => {}
            Err(error) if error.raw_os_error() == Some(libc::ECHILD) => {
                owner.phase = OwnerPhase::Quarantined;
                state
                    .cleanup_diagnostics
                    .push(super::ProcessDiagnostic::new(
                        "reap child",
                        None,
                        "child custody was lost; owner quarantined",
                    ));
                if state.error.is_none() {
                    state.error = Some(process_io_cause(wait_operation, &state.program, error));
                }
                state.terminal = true;
                runtime.control.changed.notify_all();
                registry.changed.notify_all();
                drop(state);
                owner.child = Some(child);
                owner.spawned = Some(runtime);
                return true;
            }
            Err(error) => {
                if state.error.is_none() {
                    state.error = Some(process_io_cause(wait_operation, &state.program, error));
                }
                state.terminal = true;
                runtime.control.changed.notify_all();
                drop(state);
                owner.phase = OwnerPhase::Quarantined;
                owner.child = Some(child);
                owner.spawned = Some(runtime);
                return true;
            }
        }
    }

    if completion_ready(
        owner.managed,
        owner.reaped,
        matches!(
            owner.scope,
            ManagedScopeState::Closed | ManagedScopeState::Direct
        ),
        (state.stdout_complete || owner.capture_closed)
            && (state.stderr_complete || owner.capture_closed),
    ) {
        state.terminal = true;
        runtime.stdin.take();
        owner.pump_finished = true;
        runtime.control.changed.notify_all();
        drop(state);
        drop(child);
        drop(runtime);
        owner.phase = OwnerPhase::Service;
        drop(owner);
        retire_record(registry, record);
        return true;
    }

    if progressed {
        runtime.control.changed.notify_all();
    }
    drop(state);
    owner.child = Some(child);
    owner.spawned = Some(runtime);
    progressed
}

const POST_CANCEL_CAPTURE_GRACE: Duration = Duration::from_millis(200);

fn note_numeric_operation_owner(owner: &OwnerRecord) {
    #[cfg(test)]
    if let Some(count) = &owner.numeric_operations {
        count.fetch_add(1, Ordering::AcqRel);
    }
    #[cfg(not(test))]
    let _ = owner;
}

fn process_io_cause(op: &'static str, target: &str, error: io::Error) -> ProcessCause {
    ProcessCause::Io {
        op,
        target: target.to_owned(),
        kind: error.kind(),
        message: error.to_string(),
    }
}

fn process_exit(status: std::process::ExitStatus) -> ProcessExit {
    if let Some(code) = status.code() {
        ProcessExit::Code(code)
    } else {
        ProcessExit::Signal(status.signal().unwrap_or_default())
    }
}

/// Observe leader exit without consuming the wait status, preserving its PID as a process-group
/// identity fence until the managed group has been closed.
fn managed_leader_exited(child: &OsChild) -> io::Result<bool> {
    // SAFETY: siginfo is initialized by waitid for this owned child PID.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    // SAFETY: WNOWAIT observes but does not reap the exact still-owned child.
    let result = unsafe {
        libc::waitid(
            libc::P_PID,
            child.id() as libc::id_t,
            &mut info,
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    };
    if result < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: waitid returned successfully and initialized siginfo.
    let observed_pid = unsafe { info.si_pid() };
    if observed_pid == 0 {
        Ok(false)
    } else if observed_pid == child.id() as libc::pid_t {
        Ok(true)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "waitid returned an unexpected child identity",
        ))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GroupCloseContext {
    Cancellation,
    LeaderExited,
}

/// Accept only the exact, complete one-member process-group listing needed for the
/// Darwin zombie-leader EPERM case. `proc_listpids` reports bytes, not entries, and
/// truncates a full buffer, so every shape other than exactly one PID is ambiguous.
#[cfg(any(target_os = "macos", test))]
fn group_listing_is_only_leader(
    bytes: usize,
    pids: &[libc::pid_t; 2],
    leader: libc::pid_t,
) -> bool {
    bytes == std::mem::size_of::<libc::pid_t>() && pids[0] == leader && pids[1] == 0
}

#[cfg(any(target_os = "macos", test))]
fn darwin_eperm_fallback_allowed(
    context: GroupCloseContext,
    error: &io::Error,
    group_listing: io::Result<bool>,
) -> bool {
    context == GroupCloseContext::LeaderExited
        && error.raw_os_error() == Some(libc::EPERM)
        && group_listing.is_ok_and(|group_is_only_leader| group_is_only_leader)
}

#[cfg(target_os = "macos")]
fn darwin_group_is_only_leader(pid: u32) -> io::Result<bool> {
    // PROC_PGRP_ONLY is the proc_listpids type selecting the process group in typeinfo.
    const PROC_PGRP_ONLY: u32 = 2;
    let mut pids = [0 as libc::pid_t; 2];
    // SAFETY: `pids` points to two initialized pid_t slots and the synchronous API is
    // given exactly that writable byte capacity.
    let bytes = unsafe {
        libc::proc_listpids(
            PROC_PGRP_ONLY,
            pid,
            pids.as_mut_ptr().cast(),
            std::mem::size_of_val(&pids) as libc::c_int,
        )
    };
    if bytes < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(group_listing_is_only_leader(
        bytes as usize,
        &pids,
        pid as libc::pid_t,
    ))
}

/// Close a managed process group while its leader is still unreaped and pins the PGID.
/// Darwin may report EPERM for a group containing only its already-exited zombie leader.
/// That one case is harmless after exact WNOWAIT observation and an untruncated atomic
/// process-group listing; all live-cancellation and ambiguous cases preserve the error.
fn close_managed_group(pid: u32, context: GroupCloseContext) -> io::Result<GroupCloseOutcome> {
    #[cfg(not(target_os = "macos"))]
    let _ = context;
    // SAFETY: negative pid addresses only the process group created for this owned child.
    if unsafe { libc::kill(-(pid as libc::pid_t), libc::SIGKILL) } == 0 {
        return Ok(GroupCloseOutcome::SignalSubmitted);
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::ESRCH) {
        return Ok(GroupCloseOutcome::AlreadyAbsent);
    }
    #[cfg(target_os = "macos")]
    if error.raw_os_error() == Some(libc::EPERM) && context == GroupCloseContext::LeaderExited {
        if darwin_eperm_fallback_allowed(context, &error, darwin_group_is_only_leader(pid)) {
            return Ok(GroupCloseOutcome::OnlyZombieLeader);
        }
    }
    Err(error)
}

struct ManagedTerminationError {
    operation: &'static str,
    source: io::Error,
}

/// Close the original scope and independently stop its owned leader. A child can move itself
/// to another same-session group after pre_exec establishes the initial scope, so the group
/// signal alone does not guarantee that the direct child has stopped.
fn request_managed_close(
    scope: &mut ManagedScopeState,
    pid: u32,
    context: GroupCloseContext,
) -> io::Result<()> {
    let Some(pgid) = scope.begin_close() else {
        return match scope {
            ManagedScopeState::Unresolved { .. } => Err(io::Error::new(
                io::ErrorKind::Other,
                "managed group close was previously unresolved",
            )),
            _ => Ok(()),
        };
    };
    debug_assert_eq!(pgid, pid);
    let result = close_managed_group(pgid, context);
    scope.finish_close(result)
}

fn observe_managed_scope(scope: &mut ManagedScopeState) -> io::Result<ScopeObservation> {
    let pgid = match *scope {
        ManagedScopeState::AwaitingClosure { pgid }
        | ManagedScopeState::NeedsObservation { pgid }
        | ManagedScopeState::Unresolved { pgid } => pgid,
        ManagedScopeState::Closed | ManagedScopeState::Direct => {
            return Ok(ScopeObservation::Closed)
        }
        ManagedScopeState::Open { .. } | ManagedScopeState::Signaling { .. } => {
            return Ok(ScopeObservation::Pending)
        }
    };
    // SAFETY: signal zero observes only the original, retained process group.
    let result = if unsafe { libc::kill(-(pgid as libc::pid_t), 0) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    };
    scope.observe(result)
}

fn terminate_managed_child(
    owner: &mut OwnerRecord,
    child: &mut OsChild,
) -> Result<(), ManagedTerminationError> {
    let group_error = if owner.reaped {
        Some(io::Error::new(
            io::ErrorKind::InvalidInput,
            "managed process scope cannot be signaled after direct-child reap",
        ))
    } else {
        request_managed_close(
            &mut owner.scope,
            child.id(),
            GroupCloseContext::Cancellation,
        )
        .err()
    };
    let child_error = if owner.reaped || owner.direct_kill_attempted {
        None
    } else {
        owner.direct_kill_attempted = true;
        child.kill().err()
    };
    if let Some(source) = group_error {
        return Err(ManagedTerminationError {
            operation: "terminate process group",
            source,
        });
    }
    if let Some(source) = child_error {
        return Err(ManagedTerminationError {
            operation: "terminate child",
            source,
        });
    }
    Ok(())
}

struct LaunchReservation {
    registry: Arc<OwnerRegistry>,
    record: Arc<Mutex<OwnerRecord>>,
    active: bool,
    managed: bool,
}

impl LaunchReservation {
    fn adopt(&mut self, child: OsChild) {
        let mut owner = self
            .record
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let pid = child.id();
        owner.child = Some(child);
        owner.managed = self.managed;
        owner.scope = if self.managed {
            ManagedScopeState::Open { pgid: pid }
        } else {
            ManagedScopeState::Direct
        };
        owner.phase = OwnerPhase::Caller;
    }

    fn attach_spawned(&mut self, control: Arc<ChildControl>) -> io::Result<()> {
        let mut owner = self.record.lock().unwrap_or_else(|p| p.into_inner());
        let child = owner
            .child
            .as_mut()
            .expect("spawned child adopted before pipe setup");
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().expect("piped child stdout");
        let stderr = child.stderr.take().expect("piped child stderr");
        for fd in [
            stdin.as_ref().map(AsRawFd::as_raw_fd),
            Some(stdout.as_raw_fd()),
            Some(stderr.as_raw_fd()),
        ]
        .into_iter()
        .flatten()
        {
            set_nonblock(fd)?;
        }
        owner.spawned = Some(SpawnRuntime {
            control,
            stdin,
            stdout: Some(stdout),
            stderr: Some(stderr),
            #[cfg(test)]
            first_cause_plan: tests::take_first_cause_plan(),
        });
        owner.phase = OwnerPhase::Spawned;
        // From this point the retained service owns the child even if the caller unwinds.
        self.active = false;
        drop(owner);
        self.registry.changed.notify_all();
        Ok(())
    }

    fn drive(&mut self) -> DriverToken<'_> {
        let managed = self.managed;
        let child = {
            let mut owner = self
                .record
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            debug_assert_eq!(owner.phase, OwnerPhase::Caller);
            owner.child.take().expect("adopted process child")
        };
        DriverToken {
            reservation: self,
            child: Some(child),
            managed,
            completed: false,
            termination_attempted: false,
            reaped: false,
            exit_status: None,
        }
    }

    fn finish(&mut self) {
        if !self.active {
            return;
        }
        retire_record(&self.registry, &self.record);
        self.active = false;
    }

    fn handoff(&mut self, child: OsChild) {
        {
            let mut owner = self
                .record
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            owner.child = Some(child);
            owner.phase = OwnerPhase::CleanupPending;
        }
        self.registry.changed.notify_all();
        self.active = false;
    }
}

impl Drop for LaunchReservation {
    fn drop(&mut self) {
        if self.active {
            let (child, launching) = {
                let mut owner = self
                    .record
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                (owner.child.take(), owner.phase == OwnerPhase::Launching)
            };
            if let Some(mut child) = child {
                child.stdin.take();
                child.stdout.take();
                child.stderr.take();
                note_numeric_operation(&self.record);
                let (termination, _operation) = if self.managed {
                    let result = {
                        let mut owner = self.record.lock().unwrap_or_else(|p| p.into_inner());
                        terminate_managed_child(&mut owner, &mut child)
                    };
                    match result {
                        Ok(()) => (Ok(()), "terminate process group and child"),
                        Err(error) => (Err(error.source), error.operation),
                    }
                } else {
                    (child.kill(), "terminate child")
                };
                let mut owner = self
                    .record
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                owner.child = Some(child);
                owner.phase = OwnerPhase::CleanupPending;
                owner.pump_finished = true;
                self.registry.changed.notify_all();
                self.active = false;
            } else if launching {
                self.finish();
            } else {
                let pump_finished = {
                    let owner = self
                        .record
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    owner.reaped && owner.pump_finished
                };
                if pump_finished {
                    self.finish();
                }
            }
        }
    }
}

struct DriverToken<'a> {
    reservation: &'a mut LaunchReservation,
    child: Option<OsChild>,
    managed: bool,
    completed: bool,
    termination_attempted: bool,
    reaped: bool,
    exit_status: Option<std::process::ExitStatus>,
}

impl DriverToken<'_> {
    fn child_mut(&mut self) -> &mut OsChild {
        self.child.as_mut().expect("active process driver")
    }

    fn observe_reaped(&mut self, status: std::process::ExitStatus) {
        self.reaped = true;
        self.exit_status = Some(status);
        self.reservation
            .record
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .reaped = true;
    }

    fn relinquish(&mut self) {
        if let Some(child) = self.child.take() {
            self.reservation.handoff(child);
        }
        self.completed = true;
    }

    fn quarantine(&mut self) {
        if let Some(child) = self.child.take() {
            let mut owner = self
                .reservation
                .record
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            owner.child = Some(child);
            owner.phase = OwnerPhase::Quarantined;
        }
        self.reservation.active = false;
        self.completed = true;
    }

    fn pump_guard(&self) -> PumpGuard {
        PumpGuard {
            record: self.reservation.record.clone(),
            registry: self.reservation.registry.clone(),
            finished: false,
        }
    }
}

impl Drop for DriverToken<'_> {
    fn drop(&mut self) {
        if !self.completed {
            if self.reaped {
                // A child already observed as reaped must never be waited or signaled again.
                // Preserve a managed PGID-only obligation for passive service observation.
                let child = self.child.take();
                let mut owner = self
                    .reservation
                    .record
                    .lock()
                    .unwrap_or_else(|p| p.into_inner());
                owner.pump_finished = true;
                if self.managed && !matches!(owner.scope, ManagedScopeState::Closed) {
                    owner.child = child;
                    owner.phase = OwnerPhase::CleanupPending;
                    self.reservation.active = false;
                    self.reservation.registry.changed.notify_all();
                }
                self.completed = true;
                return;
            }
            if !self.termination_attempted {
                if let Some(child) = self.child.as_mut() {
                    note_numeric_operation(&self.reservation.record);
                    let result = if self.managed {
                        let mut owner = self
                            .reservation
                            .record
                            .lock()
                            .unwrap_or_else(|p| p.into_inner());
                        terminate_managed_child(&mut owner, child).map_err(|error| error.source)
                    } else {
                        child.kill()
                    };
                    if result.is_err() && self.managed {
                        if let Some(child) = self.child.take() {
                            let mut owner = self
                                .reservation
                                .record
                                .lock()
                                .unwrap_or_else(|p| p.into_inner());
                            owner.child = Some(child);
                            owner.phase = OwnerPhase::CleanupPending;
                        }
                        self.reservation.active = false;
                        self.completed = true;
                        return;
                    }
                }
            }
            if let Some(mut child) = self.child.take() {
                child.stdin.take();
                child.stdout.take();
                child.stderr.take();
                self.reservation
                    .record
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .pump_finished = true;
                self.reservation.handoff(child);
            }
        }
    }
}

fn retire_record(registry: &OwnerRegistry, record: &Arc<Mutex<OwnerRecord>>) {
    let retired_probe = {
        let mut owner = record
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let empty_launch = owner.phase == OwnerPhase::Launching
            && owner.child.is_none()
            && owner.spawned.is_none();
        if owner.retirement_complete
            || (!empty_launch
                && !completion_ready(
                    owner.managed,
                    owner.reaped,
                    matches!(
                        owner.scope,
                        ManagedScopeState::Direct | ManagedScopeState::Closed
                    ),
                    owner.pump_finished,
                ))
        {
            return;
        }
        owner.retirement_complete = true;
        owner.retired.clone()
    };
    if let Some(probe) = retired_probe {
        probe.store(true, Ordering::Release);
    }
    registry
        .records
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .retain(|candidate| !Arc::ptr_eq(candidate, record));
    registry.outstanding.fetch_sub(1, Ordering::AcqRel);
}

fn note_numeric_operation(record: &Arc<Mutex<OwnerRecord>>) {
    #[cfg(test)]
    if let Some(count) = record
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .numeric_operations
        .as_ref()
    {
        count.fetch_add(1, Ordering::AcqRel);
    }
    #[cfg(not(test))]
    let _ = record;
}

struct PumpGuard {
    record: Arc<Mutex<OwnerRecord>>,
    registry: Arc<OwnerRegistry>,
    finished: bool,
}

impl PumpGuard {
    fn finish(&mut self) {
        if !self.finished {
            let reaped = {
                let mut record = self.record.lock().unwrap_or_else(|p| p.into_inner());
                record.pump_finished = true;
                record.reaped
                    && completion_ready(
                        record.managed,
                        record.reaped,
                        matches!(
                            record.scope,
                            ManagedScopeState::Direct | ManagedScopeState::Closed
                        ),
                        record.pump_finished,
                    )
            };
            if reaped {
                retire_record(&self.registry, &self.record);
            }
            self.registry.changed.notify_all();
            self.finished = true;
        }
    }
}

impl Drop for PumpGuard {
    fn drop(&mut self) {
        self.finish();
    }
}

/// Private, per-execution fault adapter used only by host unit tests.
///
/// The plan is consumed immediately before scope setup and carried with that execution; there is
/// no script-visible switch and no process-global fault state.
#[derive(Default)]
struct ExecutionFaults {
    #[cfg(test)]
    refuse_kill_once: bool,
    #[cfg(test)]
    fail_cleanup_wait_once: bool,
    #[cfg(test)]
    fail_cleanup_wait_echild_once: bool,
    #[cfg(test)]
    fail_reservation_once: bool,
    #[cfg(test)]
    fail_configure_pipe_once: bool,
    #[cfg(test)]
    managed_scope_setup_failure_pid_fd: Option<RawFd>,
    #[cfg(test)]
    managed_scope_setup_failure_point: Option<ManagedScopeSetupFailurePoint>,
    #[cfg(test)]
    configure_pipe_gate: Option<std::path::PathBuf>,
    #[cfg(test)]
    retired: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    #[cfg(test)]
    service_gate: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    #[cfg(test)]
    interrupt_polls_remaining: usize,
    #[cfg(test)]
    injected_poll_interrupts: Option<std::sync::Arc<std::sync::atomic::AtomicUsize>>,
    #[cfg(test)]
    numeric_operations: Option<Arc<AtomicUsize>>,
    #[cfg(test)]
    quarantine_observations: Option<Arc<AtomicUsize>>,
    #[cfg(test)]
    spawn_operations: Option<Arc<AtomicUsize>>,
    #[cfg(test)]
    scope_eperm_observations_remaining: usize,
    #[cfg(test)]
    overlap_readiness: Option<(std::path::PathBuf, Arc<std::sync::atomic::AtomicBool>)>,
    #[cfg(test)]
    overlap_observations: Option<Arc<AtomicUsize>>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
enum ManagedScopeSetupFailurePoint {
    BeforeSetpgid,
    AfterSetpgid,
    KernelSetpgidDenial,
    Fchdir,
}

impl ExecutionFaults {
    fn take_for_execution() -> Self {
        #[cfg(test)]
        {
            return tests::take_execution_faults();
        }
        #[cfg(not(test))]
        Self::default()
    }

    fn kill(&mut self, child: &mut OsChild) -> io::Result<()> {
        #[cfg(test)]
        if self.refuse_kill_once {
            self.refuse_kill_once = false;
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "injected one-shot termination refusal",
            ));
        }
        child.kill()
    }

    fn observe_scope(&mut self, scope: &mut ManagedScopeState) -> io::Result<ScopeObservation> {
        #[cfg(test)]
        if self.scope_eperm_observations_remaining > 0 {
            self.scope_eperm_observations_remaining -= 1;
            return scope.observe(Err(io::Error::from_raw_os_error(libc::EPERM)));
        }
        observe_managed_scope(scope)
    }

    #[cfg(test)]
    fn interrupt_poll(&mut self) -> bool {
        if self.interrupt_polls_remaining == 0 {
            return false;
        }
        self.interrupt_polls_remaining -= 1;
        if let Some(count) = &self.injected_poll_interrupts {
            count.fetch_add(1, Ordering::AcqRel);
        }
        true
    }

    #[cfg(test)]
    fn synchronize_overflow_deadline(&mut self, started: Instant, timeout: Option<Duration>) {
        let Some((readiness, synchronized)) = self.overlap_readiness.take() else {
            return;
        };
        let Some(timeout) = timeout else {
            return;
        };

        let readiness_deadline = Instant::now() + Duration::from_secs(3);
        while !readiness.exists() && Instant::now() < readiness_deadline {
            thread::sleep(Duration::from_millis(2));
        }
        if !readiness.exists() {
            return;
        }

        let deadline = started + timeout;
        while Instant::now() < deadline {
            thread::sleep(deadline.saturating_duration_since(Instant::now()));
        }
        synchronized.store(true, Ordering::Release);
    }

    #[cfg(test)]
    fn observe_overlap_poll(&self, expired: bool, poll_succeeded: bool, stdout_ready: bool) {
        if expired && poll_succeeded && stdout_ready {
            if let Some(observations) = &self.overlap_observations {
                observations.fetch_or(0b011, Ordering::AcqRel);
            }
        }
    }

    #[cfg(test)]
    fn observe_overlap_overflow(&self) {
        if let Some(observations) = &self.overlap_observations {
            observations.fetch_or(0b100, Ordering::AcqRel);
        }
    }

    #[cfg(test)]
    fn observe_overlap_owner_closed(&self) {
        if let Some(observations) = &self.overlap_observations {
            observations.fetch_or(0b1000, Ordering::AcqRel);
        }
    }

    fn retirement_probe(&self) -> Option<Arc<AtomicBool>> {
        #[cfg(test)]
        {
            self.retired.clone()
        }
        #[cfg(not(test))]
        {
            None
        }
    }

    #[cfg(test)]
    fn service_gate_probe(&self) -> Option<Arc<AtomicBool>> {
        self.service_gate.clone()
    }

    fn cleanup_wait(
        &mut self,
        child: &mut OsChild,
    ) -> io::Result<Option<std::process::ExitStatus>> {
        self.note_fault_operation();
        #[cfg(test)]
        if self.fail_cleanup_wait_once {
            self.fail_cleanup_wait_once = false;
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "injected non-consuming cleanup wait failure",
            ));
        }
        #[cfg(test)]
        if self.fail_cleanup_wait_echild_once {
            self.fail_cleanup_wait_echild_once = false;
            return Err(io::Error::from_raw_os_error(libc::ECHILD));
        }
        child.try_wait()
    }

    fn numeric_operations_probe(&self) -> Option<Arc<AtomicUsize>> {
        #[cfg(test)]
        {
            self.numeric_operations.clone()
        }
        #[cfg(not(test))]
        {
            None
        }
    }

    fn quarantine_observations_probe(&self) -> Option<Arc<AtomicUsize>> {
        #[cfg(test)]
        {
            self.quarantine_observations.clone()
        }
        #[cfg(not(test))]
        {
            None
        }
    }

    fn note_fault_operation(&self) {
        #[cfg(test)]
        if let Some(count) = &self.numeric_operations {
            count.fetch_add(1, Ordering::AcqRel);
        }
    }

    fn note_spawn_operation(&self) {
        #[cfg(test)]
        if let Some(count) = &self.spawn_operations {
            count.fetch_add(1, Ordering::AcqRel);
        }
    }

    fn fail_reservation(&self) -> bool {
        #[cfg(test)]
        {
            self.fail_reservation_once
        }
        #[cfg(not(test))]
        {
            false
        }
    }

    #[cfg(test)]
    fn take_managed_scope_setup_failure(
        &mut self,
    ) -> (Option<(RawFd, bool)>, Option<RawFd>, Option<RawFd>) {
        let Some(fd) = self.managed_scope_setup_failure_pid_fd.take() else {
            return (None, None, None);
        };
        match self
            .managed_scope_setup_failure_point
            .take()
            .expect("managed-scope setup failure requires a failure point")
        {
            ManagedScopeSetupFailurePoint::BeforeSetpgid => (Some((fd, false)), None, None),
            ManagedScopeSetupFailurePoint::AfterSetpgid => (Some((fd, true)), None, None),
            ManagedScopeSetupFailurePoint::KernelSetpgidDenial => (None, None, Some(fd)),
            ManagedScopeSetupFailurePoint::Fchdir => (None, Some(fd), None),
        }
    }

    fn configure_pipe(&mut self, fd: RawFd) -> io::Result<()> {
        #[cfg(test)]
        if self.fail_configure_pipe_once {
            self.fail_configure_pipe_once = false;
            let gate = self
                .configure_pipe_gate
                .take()
                .expect("test setup fault must have a release gate");
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while !gate.exists() {
                if std::time::Instant::now() >= deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "fixture did not release injected pipe-configuration failure",
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "injected post-spawn pipe configuration failure",
            ));
        }
        set_nonblock(fd)
    }
}

#[cfg(test)]
fn record_managed_scope_identity(fd: RawFd) -> io::Result<()> {
    // SAFETY: `getpid` and `getpgrp` are async-signal-safe in this post-fork child hook.
    let pid = unsafe { libc::getpid() };
    let pgrp = unsafe { libc::getpgrp() };
    let pid_bytes = pid.to_ne_bytes();
    let pgrp_bytes = pgrp.to_ne_bytes();
    // SAFETY: this test-only child-side receipt writes to its private identity record file.
    if unsafe { libc::write(fd, pid_bytes.as_ptr().cast(), pid_bytes.len()) }
        != pid_bytes.len() as isize
        || unsafe { libc::write(fd, pgrp_bytes.as_ptr().cast(), pgrp_bytes.len()) }
            != pgrp_bytes.len() as isize
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
fn create_kernel_managed_scope_setpgid_denial(fd: RawFd) -> io::Result<()> {
    // SAFETY: this test-only child hook uses async-signal-safe process and write calls.
    let session = unsafe { libc::setsid() };
    if session < 0 {
        return Err(io::Error::last_os_error());
    }
    let pid = unsafe { libc::getpid() };
    let pgrp = unsafe { libc::getpgrp() };
    let identity = [pid, pgrp, session];
    // SAFETY: this test-only child-side receipt writes its identity to a private record file.
    if unsafe {
        libc::write(
            fd,
            identity.as_ptr().cast(),
            std::mem::size_of_val(&identity),
        )
    } != std::mem::size_of_val(&identity) as isize
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Set up a managed process group inside `Command::pre_exec`.
fn establish_managed_scope(
    failure: Option<(RawFd, bool)>,
    kernel_setpgid_denial: Option<RawFd>,
) -> io::Result<()> {
    #[cfg(test)]
    if let Some((fd, false)) = failure {
        let pid = unsafe { libc::getpid() };
        let bytes = pid.to_ne_bytes();
        // SAFETY: this is the test-only child-side identity receipt, written before forced failure.
        if unsafe { libc::write(fd, bytes.as_ptr().cast(), bytes.len()) } != bytes.len() as isize {
            return Err(io::Error::last_os_error());
        }
        return Err(io::Error::from_raw_os_error(libc::EPERM));
    }
    #[cfg(not(test))]
    let _ = failure;

    #[cfg(test)]
    if let Some(fd) = kernel_setpgid_denial {
        create_kernel_managed_scope_setpgid_denial(fd)?;
    }
    #[cfg(not(test))]
    let _ = kernel_setpgid_denial;

    // SAFETY: setpgid is async-signal-safe and this helper runs only from pre_exec.
    if unsafe { libc::setpgid(0, 0) } < 0 {
        return Err(io::Error::last_os_error());
    }

    #[cfg(test)]
    if let Some((fd, true)) = failure {
        let pid = unsafe { libc::getpid() };
        let pgrp = unsafe { libc::getpgrp() };
        let pid_bytes = pid.to_ne_bytes();
        let pgrp_bytes = pgrp.to_ne_bytes();
        // SAFETY: this is a test-only child-side identity receipt after managed group setup.
        if unsafe { libc::write(fd, pid_bytes.as_ptr().cast(), pid_bytes.len()) }
            != pid_bytes.len() as isize
            || unsafe { libc::write(fd, pgrp_bytes.as_ptr().cast(), pgrp_bytes.len()) }
                != pgrp_bytes.len() as isize
        {
            return Err(io::Error::last_os_error());
        }
        return Err(io::Error::from_raw_os_error(libc::EPERM));
    }

    Ok(())
}

type Res<T> = Result<T, Box<crate::EvalAltResult>>;

pub(super) fn register(module: &mut Module, state: &Shared<SysState>) {
    ProcessChild::register(module);
    #[cfg(not(feature = "no_index"))]
    {
        let st = state.clone();
        crate::packages::sys::reg("run_raw", &["/// Run a child program."]).set_into_module(
            module,
            move |ctx: NativeCallContext, program: &str| -> Res<Map> {
                run_map(&ctx, &st, program, &[], Map::new(), true)
            },
        );
        let st = state.clone();
        crate::packages::sys::reg("run_raw", &["/// Run a child program with options."])
            .set_into_module(
                module,
                move |ctx: NativeCallContext, program: &str, options: Map| -> Res<Map> {
                    run_map(&ctx, &st, program, &[], options, true)
                },
            );
        let st = state.clone();
        crate::packages::sys::reg(
            "run_raw",
            &["/// Run a child program with arguments and options."],
        )
        .set_into_module(
            module,
            move |ctx: NativeCallContext, program: &str, args: Array, options: Map| -> Res<Map> {
                let args = parse_args(args)?;
                run_map(&ctx, &st, program, &args, options, true)
            },
        );
        let st = state.clone();
        crate::packages::sys::reg("run_raw", &["/// Run a child program with arguments."])
            .set_into_module(
                module,
                move |ctx: NativeCallContext, program: &str, args: Array| -> Res<Map> {
                    let args = parse_args(args)?;
                    run_map(&ctx, &st, program, &args, Map::new(), true)
                },
            );
    }
    let st = state.clone();
    crate::packages::sys::reg(
        "run",
        &["/// Run a child program and return lossy UTF-8 stdout and stderr."],
    )
    .set_into_module(
        module,
        move |ctx: NativeCallContext, program: &str| -> Res<Map> {
            run_map(&ctx, &st, program, &[], Map::new(), false)
        },
    );
    let st = state.clone();
    crate::packages::sys::reg("run", &["/// Run a child program with options."]).set_into_module(
        module,
        move |ctx: NativeCallContext, program: &str, options: Map| -> Res<Map> {
            run_map(&ctx, &st, program, &[], options, false)
        },
    );
    #[cfg(not(feature = "no_index"))]
    {
        let st = state.clone();
        crate::packages::sys::reg(
            "run",
            &["/// Run a child program with arguments and options."],
        )
        .set_into_module(
            module,
            move |ctx: NativeCallContext, program: &str, args: Array, options: Map| -> Res<Map> {
                let args = parse_args(args)?;
                run_map(&ctx, &st, program, &args, options, false)
            },
        );
        let st = state.clone();
        crate::packages::sys::reg("run", &["/// Run a child program with arguments."])
            .set_into_module(
                module,
                move |ctx: NativeCallContext, program: &str, args: Array| -> Res<Map> {
                    let args = parse_args(args)?;
                    run_map(&ctx, &st, program, &args, Map::new(), false)
                },
            );
    }
    let st = state.clone();
    crate::packages::sys::reg(
        "spawn",
        &["/// Spawn a child and return a shared Child handle."],
    )
    .set_into_module(
        module,
        move |ctx: NativeCallContext, program: &str| -> Res<ProcessChild> {
            spawn_child(&ctx, &st, program, &[], Map::new())
        },
    );
    let st = state.clone();
    crate::packages::sys::reg("spawn", &["/// Spawn a child with options."]).set_into_module(
        module,
        move |ctx: NativeCallContext, program: &str, options: Map| -> Res<ProcessChild> {
            spawn_child(&ctx, &st, program, &[], options)
        },
    );
    #[cfg(not(feature = "no_index"))]
    {
        let st = state.clone();
        crate::packages::sys::reg("spawn", &["/// Spawn a child with arguments."]).set_into_module(
            module,
            move |ctx: NativeCallContext, program: &str, args: Array| -> Res<ProcessChild> {
                spawn_child(&ctx, &st, program, &parse_args(args)?, Map::new())
            },
        );
        let st = state.clone();
        crate::packages::sys::reg("spawn", &["/// Spawn a child with arguments and options."])
            .set_into_module(
                module,
                move |ctx: NativeCallContext,
                      program: &str,
                      args: Array,
                      options: Map|
                      -> Res<ProcessChild> {
                    spawn_child(&ctx, &st, program, &parse_args(args)?, options)
                },
            );
    }
}

#[allow(unused_variables)]
fn child_registration(name: &str, comments: &[&str], params: &[&str]) -> crate::FuncRegistration {
    let registration = crate::FuncRegistration::new(name);
    #[cfg(feature = "metadata")]
    let registration = registration
        .with_comments(comments)
        .with_params_info(params);
    registration
}

impl ProcessChild {
    fn register(module: &mut Module) {
        module.set_custom_type::<Self>("Child");
        let getter = crate::FuncRegistration::new(crate::engine::make_getter("id"))
            .with_purity(true)
            .with_volatility(false);
        #[cfg(feature = "metadata")]
        let getter = getter
            .with_comments(["/// Child process identifier (PID)."])
            .with_params_info(["child: &mut Child", "crate::INT"]);
        getter.set_into_module(module, |child: &mut Self| -> INT {
            child
                .lease
                .control
                .snapshot
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .pid as INT
        });
        child_registration(
            "try_wait",
            &["/// Polls the child without blocking and returns a current result snapshot."],
            &["child: &mut Child", "Dynamic"],
        )
        .with_purity(false)
        .set_into_module(module, |child: &mut Self| -> Res<Dynamic> {
            child.snapshot(false, None)
        });
        child_registration(
            "wait",
            &["/// Waits for the child to finish and returns its process result map."],
            &["child: &mut Child", "Map"],
        )
        .with_purity(false)
        .set_into_module(module, |child: &mut Self| -> Res<Map> {
            match child.snapshot(true, None)? {
                value if value.is_unit() => unreachable!("blocking wait has no timeout"),
                value => Ok(value.cast()),
            }
        });
        #[cfg(not(feature = "no_float"))]
        child_registration(
            "wait",
            &["/// Waits up to the supplied timeout for the child and returns a result map when it finishes. If it is still running when the timeout expires, returns unit without cancelling the child."],
            &["child: &mut Child", "seconds: crate::FLOAT", "Dynamic"],
        )
        .with_purity(false)
        .set_into_module(
            module,
            |child: &mut Self, seconds: crate::FLOAT| -> Res<Dynamic> {
                let timeout =
                    if seconds.is_finite() && seconds >= 0.0 {
                        Some(Duration::try_from_secs_f64(seconds as f64).map_err(|_| {
                            SysError::Denied("wait timeout is out of range".into())
                        })?)
                    } else {
                        return Err(SysError::Denied(
                            "wait timeout must be a finite non-negative number".into(),
                        )
                        .into());
                    };
                child.snapshot(true, timeout)
            },
        );
        #[cfg(feature = "no_float")]
        child_registration(
            "wait",
            &["/// Waits up to the supplied timeout in whole seconds for the child and returns a result map when it finishes. If it is still running when the timeout expires, returns unit without cancelling the child."],
            &["child: &mut Child", "seconds: crate::INT", "Dynamic"],
        )
        .with_purity(false)
        .set_into_module(module, |child: &mut Self, seconds: INT| -> Res<Dynamic> {
            if seconds < 0 {
                return Err(SysError::Denied("wait timeout must be non-negative".into()).into());
            }
            child.snapshot(true, Some(Duration::from_secs(seconds as u64)))
        });
        child_registration(
            "kill",
            &["/// Requests cancellation of the child process."],
            &["child: &mut Child"],
        )
        .with_purity(false)
        .set_into_module(module, |child: &mut Self| {
            let mut state = child
                .lease
                .control
                .snapshot
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            if !state.terminal {
                state.kill_requested = true;
                child.lease.registry.changed.notify_all();
            }
        });
    }

    fn snapshot(&self, wait: bool, timeout: Option<Duration>) -> Res<Dynamic> {
        let control = &self.lease.control;
        let mut state = control.snapshot.lock().unwrap_or_else(|p| p.into_inner());
        if !state.terminal && wait {
            if let Some(timeout) = timeout {
                let deadline = Instant::now()
                    .checked_add(timeout)
                    .ok_or_else(|| SysError::Denied("wait timeout is out of range".into()))?;
                while !state.terminal {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        return Ok(Dynamic::UNIT);
                    }
                    #[cfg(test)]
                    control.wait_entries.fetch_add(1, Ordering::Release);
                    let (next, timed) = control
                        .changed
                        .wait_timeout(state, remaining)
                        .unwrap_or_else(|p| p.into_inner());
                    state = next;
                    if timed.timed_out() && !state.terminal {
                        return Ok(Dynamic::UNIT);
                    }
                }
            } else {
                while !state.terminal {
                    #[cfg(test)]
                    control.wait_entries.fetch_add(1, Ordering::Release);
                    state = control
                        .changed
                        .wait(state)
                        .unwrap_or_else(|p| p.into_inner());
                }
            }
        }
        if !state.terminal {
            return Ok(Dynamic::UNIT);
        }
        if let Some((cause, report)) = &state.published_failure {
            return Err(SysError::Process {
                cause: cause.clone(),
                report: report.clone(),
            }
            .into());
        }
        if let Some(error) = &state.error {
            let report = child_process_report(&state);
            return Err(SysError::Process {
                cause: error.clone(),
                report,
            }
            .into());
        }
        if state.engine_limit > 0 {
            let stdout = String::from_utf8_lossy(&state.stdout);
            let stderr = String::from_utf8_lossy(&state.stderr);
            if stdout.len() > state.engine_limit || stderr.len() > state.engine_limit {
                let report = child_process_report(&state);
                return Err(SysError::Process {
                    cause: ProcessCause::OutputLimit(format!(
                        "decoded process output exceeded the engine string limit of {} bytes",
                        state.engine_limit
                    )),
                    report,
                }
                .into());
            }
        }
        Ok(Dynamic::from(child_snapshot_map(&state)))
    }
}

fn child_process_report(state: &ChildSnapshot) -> ProcessReport {
    ProcessReport::new(
        state.stdout.clone(),
        state.stderr.clone(),
        state.stdout_complete,
        state.stderr_complete,
        state.exit,
        false,
        state.cleanup_diagnostics.clone(),
    )
}

fn child_snapshot_map(state: &ChildSnapshot) -> Map {
    let mut map = Map::new();
    let code = match state.exit {
        Some(ProcessExit::Code(value)) => Some(value),
        _ => None,
    };
    let signal = match state.exit {
        Some(ProcessExit::Signal(value)) => Some(value),
        _ => None,
    };
    map.insert("success".into(), Dynamic::from(code == Some(0)));
    map.insert(
        "code".into(),
        code.map(|n| Dynamic::from_int(n as INT))
            .unwrap_or(Dynamic::UNIT),
    );
    map.insert(
        "signal".into(),
        signal
            .map(|n| Dynamic::from_int(n as INT))
            .unwrap_or(Dynamic::UNIT),
    );
    map.insert("timed_out".into(), Dynamic::FALSE);
    map.insert(
        "stdout_complete".into(),
        Dynamic::from(state.stdout_complete),
    );
    map.insert(
        "stderr_complete".into(),
        Dynamic::from(state.stderr_complete),
    );
    map.insert(
        "stdout".into(),
        Dynamic::from(String::from_utf8_lossy(&state.stdout).into_owned()),
    );
    map.insert(
        "stderr".into(),
        Dynamic::from(String::from_utf8_lossy(&state.stderr).into_owned()),
    );
    map
}

#[cfg(not(feature = "no_index"))]
fn parse_args(args: Array) -> Res<Vec<String>> {
    args.into_iter()
        .map(|arg| {
            arg.try_cast::<ImmutableString>()
                .map(|s| s.to_string())
                .ok_or_else(|| SysError::Denied("process arguments must be strings".into()).into())
        })
        .collect()
}

struct Options {
    cwd: Option<String>,
    env: Vec<(String, String)>,
    env_remove: Vec<String>,
    env_clear: bool,
    stdin: Option<Vec<u8>>,
    timeout: Option<Duration>,
    limit: usize,
}

fn parse_options(state: &SysState, mut options: Map, engine_limit: usize) -> Res<Options> {
    let mut known = vec!["cwd", "env", "env_clear", "stdin", "timeout", "max_output"];
    #[cfg(not(feature = "no_index"))]
    known.push("env_remove");
    for key in options.keys() {
        if !known.contains(&key.as_str()) {
            return Err(SysError::Denied(format!("unknown process option `{key}`")).into());
        }
    }
    let string = |key: &str, options: &mut Map| -> Res<Option<String>> {
        options
            .remove(key)
            .map(|v| {
                v.try_cast::<ImmutableString>()
                    .map(|s| s.to_string())
                    .ok_or_else(|| {
                        SysError::Denied(format!("process option `{key}` must be a string")).into()
                    })
            })
            .transpose()
    };
    let cwd = string("cwd", &mut options)?;
    let env_clear = match options.remove("env_clear") {
        None => false,
        Some(v) => v
            .try_cast::<bool>()
            .ok_or_else(|| SysError::Denied("process option `env_clear` must be a bool".into()))?,
    };
    #[cfg(not(feature = "no_index"))]
    let env_remove = match options.remove("env_remove") {
        None => vec![],
        Some(v) => v
            .try_cast::<Array>()
            .ok_or_else(|| SysError::Denied("process option `env_remove` must be an array".into()))?
            .into_iter()
            .map(|v| {
                v.try_cast::<ImmutableString>()
                    .map(|s| s.to_string())
                    .ok_or_else(|| {
                        SysError::Denied("env_remove entries must be strings".into()).into()
                    })
            })
            .collect::<Res<Vec<_>>>()?,
    };
    #[cfg(feature = "no_index")]
    let env_remove: Vec<String> = Vec::new();
    let env = match options.remove("env") {
        None => vec![],
        Some(v) => v
            .try_cast::<Map>()
            .ok_or_else(|| SysError::Denied("process option `env` must be a map".into()))?
            .into_iter()
            .map(|(k, v)| {
                v.try_cast::<ImmutableString>()
                    .map(|s| (k.to_string(), s.to_string()))
                    .ok_or_else(|| {
                        SysError::Denied("environment values must be strings".into()).into()
                    })
            })
            .collect::<Res<Vec<_>>>()?,
    };
    let stdin = match options.remove("stdin") {
        None => None,
        Some(v) if v.is_unit() => None,
        Some(v) => Some(parse_stdin(v)?),
    };
    let timeout = match options.remove("timeout") {
        None => state.config.default_timeout,
        Some(v) if v.is_unit() => None,
        Some(v) => Some(
            v.clone()
                .try_cast::<INT>()
                .map(|n| n as f64)
                .or_else(|| {
                    #[cfg(not(feature = "no_float"))]
                    {
                        v.try_cast::<crate::FLOAT>().map(|n| n as f64)
                    }
                    #[cfg(feature = "no_float")]
                    {
                        None
                    }
                })
                .ok_or_else(|| {
                    SysError::Denied("process option `timeout` must be numeric".into())
                })?,
        ),
    }
    .map(|seconds| {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(SysError::Denied(
                "process timeout must be finite and non-negative".into(),
            ));
        }
        Duration::try_from_secs_f64(seconds)
            .map_err(|_| SysError::Denied("process timeout is out of range".into()))
    })
    .transpose()?;
    let requested = options
        .remove("max_output")
        .map(|v| {
            v.try_cast::<INT>()
                .ok_or_else(|| {
                    SysError::Denied(
                        "process option `max_output` must be a non-negative integer".into(),
                    )
                })
                .and_then(|n| {
                    usize::try_from(n)
                        .map_err(|_| SysError::Denied("max_output must be non-negative".into()))
                })
        })
        .transpose()?
        .unwrap_or(state.config.max_output);
    let limit = if engine_limit == 0 {
        requested.min(state.config.max_output)
    } else {
        requested.min(state.config.max_output).min(engine_limit)
    };
    Ok(Options {
        cwd,
        env,
        env_remove,
        env_clear,
        stdin,
        timeout,
        limit,
    })
}

#[cfg(not(feature = "no_index"))]
fn parse_stdin(value: Dynamic) -> Res<Vec<u8>> {
    value
        .clone()
        .try_cast::<Blob>()
        .or_else(|| {
            value
                .try_cast::<ImmutableString>()
                .map(|s| s.as_bytes().to_vec())
        })
        .ok_or_else(|| {
            SysError::Denied("process option `stdin` must be a string or blob".into()).into()
        })
}

#[cfg(feature = "no_index")]
fn parse_stdin(value: Dynamic) -> Res<Vec<u8>> {
    value
        .try_cast::<ImmutableString>()
        .map(|s| s.as_bytes().to_vec())
        .ok_or_else(|| SysError::Denied("process option `stdin` must be a string".into()).into())
}

fn spawn_child(
    ctx: &NativeCallContext,
    state: &Shared<SysState>,
    program: &str,
    args: &[String],
    opts: Map,
) -> Res<ProcessChild> {
    if !state.config.programs.allows(program) {
        return Err(SysError::Denied(format!("program `{program}` is not allowed")).into());
    }
    let managed = state.config.process_scope == ProcessScope::Managed;
    let engine_limit = {
        #[cfg(not(feature = "unchecked"))]
        {
            ctx.engine().max_string_size()
        }
        #[cfg(feature = "unchecked")]
        {
            0
        }
    };
    let has_timeout_option = opts.contains_key("timeout");
    let mut options = parse_options(state, opts, engine_limit)?;
    if has_timeout_option {
        return Err(SysError::Denied("spawn does not accept a timeout option".into()).into());
    }
    // The package default deadline applies to `run`; spawned handles choose their own waits.
    options.timeout = None;
    let cwd = options
        .cwd
        .as_deref()
        .map(|p| state.fs.open_process_cwd(p))
        .transpose()?;
    let mut faults = ExecutionFaults::take_for_execution();
    #[cfg(test)]
    let (
        managed_scope_setup_failure,
        managed_scope_fchdir_failure,
        managed_scope_kernel_setpgid_denial,
    ) = faults.take_managed_scope_setup_failure();
    #[cfg(not(test))]
    let managed_scope_setup_failure = None;
    #[cfg(not(test))]
    let managed_scope_kernel_setpgid_denial = None;
    let mut command = Command::new(OsStr::new(program));
    command
        .args(args)
        .stdin(if options.stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if options.env_clear {
        command.env_clear();
    }
    for key in options.env_remove {
        command.env_remove(key);
    }
    for (key, value) in options.env {
        command.env(key, value);
    }
    if cwd.is_some() || managed {
        let fd = cwd.as_ref().map(AsRawFd::as_raw_fd);
        // SAFETY: pre_exec uses async-signal-safe calls and copied values in the child.
        unsafe {
            command.pre_exec(move || {
                if managed {
                    establish_managed_scope(
                        managed_scope_setup_failure,
                        managed_scope_kernel_setpgid_denial,
                    )?;
                }
                if let Some(fd) = fd {
                    #[cfg(test)]
                    if let Some(identity_fd) = managed_scope_fchdir_failure {
                        record_managed_scope_identity(identity_fd)?;
                        // Close only this child's inherited cwd descriptor to make real fchdir fail.
                        if libc::close(fd) < 0 {
                            return Err(io::Error::last_os_error());
                        }
                    }
                    if libc::fchdir(fd) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
    }

    let mut reservation = {
        #[cfg(test)]
        {
            state.cleanup.reserve(
                faults.retirement_probe(),
                faults.service_gate_probe(),
                faults.numeric_operations_probe(),
                faults.quarantine_observations_probe(),
                faults.fail_reservation(),
            )
        }
        #[cfg(not(test))]
        {
            state.cleanup.reserve(None)
        }
    }
    .map_err(|e| SysError::io("reserve process cleanup", program, &e))?;
    reservation.managed = managed;
    let mut child =
        Command::spawn(&mut command).map_err(|e| SysError::io("spawn process", program, &e))?;
    let pid = child.id();
    reservation.adopt(child);
    let control = Arc::new(ChildControl {
        snapshot: Mutex::new(ChildSnapshot {
            pid,
            program: program.to_owned(),
            engine_limit,
            stdin: options.stdin.unwrap_or_default(),
            stdin_offset: 0,
            stdout: Vec::new(),
            stderr: Vec::new(),
            stdout_complete: false,
            stderr_complete: false,
            exit: None,
            terminal: false,
            kill_requested: false,
            kill_sent: false,
            error: None,
            cleanup_diagnostics: Vec::new(),
            published_failure: None,
            limit: options.limit,
            kill_on_drop: state.config.kill_on_drop,
        }),
        changed: Condvar::new(),
        #[cfg(test)]
        wait_entries: AtomicUsize::new(0),
    });
    reservation
        .attach_spawned(control.clone())
        .map_err(|e| SysError::io("configure process pipe", program, &e))?;
    drop(cwd);
    Ok(ProcessChild {
        lease: Arc::new(ClientLease {
            control,
            registry: state.cleanup.registry.clone(),
        }),
    })
}

fn run_map(
    ctx: &NativeCallContext,
    state: &Shared<SysState>,
    program: &str,
    args: &[String],
    opts: Map,
    raw: bool,
) -> Res<Map> {
    if !state.config.programs.allows(program) {
        return Err(SysError::Denied(format!("program `{program}` is not allowed")).into());
    }
    let managed = state.config.process_scope == ProcessScope::Managed;
    let engine_limit = {
        #[cfg(not(feature = "unchecked"))]
        {
            #[cfg(not(feature = "no_index"))]
            if raw {
                ctx.engine().max_array_size()
            } else {
                ctx.engine().max_string_size()
            }
            #[cfg(feature = "no_index")]
            {
                let _ = raw;
                ctx.engine().max_string_size()
            }
        }
        #[cfg(feature = "unchecked")]
        {
            let _ = raw;
            0
        }
    };
    let options = parse_options(state, opts, engine_limit)?;
    let cwd = options
        .cwd
        .as_deref()
        .map(|p| state.fs.open_process_cwd(p))
        .transpose()?;
    let mut faults = ExecutionFaults::take_for_execution();
    #[cfg(test)]
    let (
        managed_scope_setup_failure,
        managed_scope_fchdir_failure,
        managed_scope_kernel_setpgid_denial,
    ) = faults.take_managed_scope_setup_failure();
    #[cfg(not(test))]
    let managed_scope_setup_failure = None;
    #[cfg(not(test))]
    let managed_scope_kernel_setpgid_denial = None;
    let mut command = Command::new(OsStr::new(program));
    command
        .args(args)
        .stdin(if options.stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if options.env_clear {
        command.env_clear();
    }
    for key in options.env_remove {
        command.env_remove(key);
    }
    for (key, value) in options.env {
        command.env(key, value);
    }
    if cwd.is_some() || managed {
        let fd = cwd.as_ref().map(AsRawFd::as_raw_fd);
        // SAFETY: pre_exec uses async-signal-safe calls and copied values in the child.
        unsafe {
            command.pre_exec(move || {
                if managed {
                    establish_managed_scope(
                        managed_scope_setup_failure,
                        managed_scope_kernel_setpgid_denial,
                    )?;
                }
                if let Some(fd) = fd {
                    #[cfg(test)]
                    if let Some(identity_fd) = managed_scope_fchdir_failure {
                        record_managed_scope_identity(identity_fd)?;
                        // Close only this child's inherited cwd descriptor to make real fchdir fail.
                        if libc::close(fd) < 0 {
                            return Err(io::Error::last_os_error());
                        }
                    }
                    if libc::fchdir(fd) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
    }
    let mut reservation = {
        #[cfg(test)]
        {
            state.cleanup.reserve(
                faults.retirement_probe(),
                faults.service_gate_probe(),
                faults.numeric_operations_probe(),
                faults.quarantine_observations_probe(),
                faults.fail_reservation(),
            )
        }
        #[cfg(not(test))]
        {
            state.cleanup.reserve(faults.retirement_probe())
        }
    }
    .map_err(|e| SysError::io("reserve process cleanup", program, &e))?;
    reservation.managed = managed;
    // The monotonic deadline begins immediately before process creation.
    let started = Instant::now();
    faults.note_spawn_operation();
    let child = command
        .spawn()
        .map_err(|e| SysError::io("spawn process", program, &e))?;
    // Put the OS owner in the retained registry before any post-spawn pipe operation.
    reservation.adopt(child);
    let driver = reservation.drive();
    let result = supervise(
        driver,
        program,
        options.stdin,
        options.limit,
        options.timeout,
        started,
        &mut faults,
    );
    let _keep_cwd_open_until_spawn_returned = cwd;
    let report = match result {
        Ok(report) => report,
        Err((cause, report)) => return Err(SysError::Process { cause, report }.into()),
    };
    if !raw && engine_limit > 0 {
        let stdout = report.stdout();
        let stderr = report.stderr();
        if stdout.len() > engine_limit || stderr.len() > engine_limit {
            return Err(SysError::Process {
                cause: ProcessCause::OutputLimit(format!(
                    "decoded process output exceeded the engine string limit of {engine_limit} bytes"
                )),
                report,
            }
            .into());
        }
    }
    let mut map = Map::new();
    map.insert(
        "success".into(),
        Dynamic::from(report.exit_code() == Some(0)),
    );
    map.insert(
        "code".into(),
        report
            .exit_code()
            .map(|n| Dynamic::from_int(n as INT))
            .unwrap_or(Dynamic::UNIT),
    );
    map.insert(
        "signal".into(),
        report
            .exit_signal()
            .map(|n| Dynamic::from_int(n as INT))
            .unwrap_or(Dynamic::UNIT),
    );
    map.insert("timed_out".into(), Dynamic::from(report.timed_out()));
    map.insert(
        "stdout_complete".into(),
        Dynamic::from(report.stdout_complete()),
    );
    map.insert(
        "stderr_complete".into(),
        Dynamic::from(report.stderr_complete()),
    );
    #[cfg(not(feature = "no_index"))]
    if raw {
        map.insert(
            "stdout".into(),
            Dynamic::from(report.stdout_bytes().to_vec()),
        );
        map.insert(
            "stderr".into(),
            Dynamic::from(report.stderr_bytes().to_vec()),
        );
    } else {
        map.insert("stdout".into(), Dynamic::from(report.stdout()));
        map.insert("stderr".into(), Dynamic::from(report.stderr()));
    }
    #[cfg(feature = "no_index")]
    {
        map.insert("stdout".into(), Dynamic::from(report.stdout()));
        map.insert("stderr".into(), Dynamic::from(report.stderr()));
    }
    Ok(map)
}

fn set_nonblock(fd: RawFd) -> io::Result<()> {
    // SAFETY: fcntl reads/updates flags for an owned pipe descriptor.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 {
        return Err(io::Error::last_os_error());
    }
    if unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
#[derive(Clone, Copy)]
enum ReadState {
    Pending,
    Eof,
    Overflow,
}

const READ_BUDGET: usize = 64 * 1024;

fn read_ready<R: Read>(
    reader: &mut R,
    output: &mut Vec<u8>,
    limit: usize,
) -> io::Result<ReadState> {
    let mut buf = [0u8; 8192];
    let mut consumed = 0;
    let mut interrupted = 0;
    loop {
        let remaining = limit.saturating_sub(output.len());
        let count = if remaining == 0 {
            1
        } else {
            remaining.min(buf.len()).min(READ_BUDGET - consumed)
        };
        match reader.read(&mut buf[..count]) {
            Ok(0) => return Ok(ReadState::Eof),
            Ok(n) => {
                let keep = n.min(remaining);
                output.extend_from_slice(&buf[..keep]);
                if n > keep {
                    return Ok(ReadState::Overflow);
                }
                consumed += n;
                interrupted = 0;
                if consumed >= READ_BUDGET {
                    return Ok(ReadState::Pending);
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(ReadState::Pending),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                interrupted += 1;
                if interrupted >= 8 {
                    return Ok(ReadState::Pending);
                }
            }
            Err(e) => return Err(e),
        }
    }
}

fn supervise(
    mut driver: DriverToken<'_>,
    program: &str,
    input: Option<Vec<u8>>,
    limit: usize,
    timeout: Option<Duration>,
    started: Instant,
    faults: &mut ExecutionFaults,
) -> Result<ProcessReport, (ProcessCause, ProcessReport)> {
    let mut pump_guard = driver.pump_guard();
    let child = driver.child_mut();
    let mut stdout = Some(child.stdout.take().unwrap());
    let mut stderr = Some(child.stderr.take().unwrap());
    let mut stdin = child.stdin.take();
    let outfd = stdout.as_ref().unwrap().as_raw_fd();
    let errfd = stderr.as_ref().unwrap().as_raw_fd();
    let infd = stdin.as_ref().map(AsRawFd::as_raw_fd);
    for fd in [Some(outfd), Some(errfd), infd].into_iter().flatten() {
        if let Err(e) = faults.configure_pipe(fd) {
            return fail(
                &mut driver,
                &mut stdin,
                &mut stdout,
                &mut stderr,
                ProcessCause::Io {
                    op: "configure process pipe",
                    target: program.into(),
                    kind: e.kind(),
                    message: e.to_string(),
                },
                vec![],
                vec![],
                false,
                false,
                faults,
                false,
                None,
            );
        }
    }
    let mut pending = input.unwrap_or_default();
    let mut offset = 0usize;
    let mut out = Vec::new();
    let mut err = Vec::new();
    let (mut out_eof, mut err_eof) = (false, false);
    let mut status = None;
    let mut scope_wait_started = None;
    let mut provisional_scope_error = None;
    loop {
        #[cfg(test)]
        faults.synchronize_overflow_deadline(started, timeout);
        let mut expired = timeout.is_some_and(|t| started.elapsed() >= t);
        if driver.reaped && driver.managed {
            let observation = {
                let mut owner = driver
                    .reservation
                    .record
                    .lock()
                    .unwrap_or_else(|p| p.into_inner());
                if matches!(owner.scope, ManagedScopeState::Closed) {
                    Ok(ScopeObservation::Closed)
                } else {
                    faults.observe_scope(&mut owner.scope)
                }
            };
            match observation {
                Ok(ScopeObservation::Closed) => {}
                Ok(ScopeObservation::Pending) => {
                    let since = *scope_wait_started.get_or_insert_with(Instant::now);
                    if since.elapsed() >= Duration::from_secs(1) {
                        let deadline = since + Duration::from_secs(1);
                        let cause = provisional_scope_error.take().map_or_else(
                            || ProcessCause::Io {
                                op: "observe process group closure",
                                target: program.into(),
                                kind: io::ErrorKind::TimedOut,
                                message: "managed process scope remained present after leader reap"
                                    .into(),
                            },
                            |error| {
                                process_io_cause("observe process group closure", program, error)
                            },
                        );
                        return fail(
                            &mut driver,
                            &mut stdin,
                            &mut stdout,
                            &mut stderr,
                            cause,
                            out,
                            err,
                            out_eof,
                            err_eof,
                            faults,
                            false,
                            Some(deadline),
                        );
                    }
                }
                Err(error) if error.raw_os_error() == Some(libc::EPERM) => {
                    let since = *scope_wait_started.get_or_insert_with(Instant::now);
                    provisional_scope_error.get_or_insert(error);
                    if since.elapsed() >= Duration::from_secs(1) {
                        let deadline = since + Duration::from_secs(1);
                        let cause = process_io_cause(
                            "observe process group closure",
                            program,
                            provisional_scope_error.take().unwrap(),
                        );
                        return fail(
                            &mut driver,
                            &mut stdin,
                            &mut stdout,
                            &mut stderr,
                            cause,
                            out,
                            err,
                            out_eof,
                            err_eof,
                            faults,
                            false,
                            Some(deadline),
                        );
                    }
                }
                Err(error) => {
                    return fail(
                        &mut driver,
                        &mut stdin,
                        &mut stdout,
                        &mut stderr,
                        process_io_cause("observe process group closure", program, error),
                        out,
                        err,
                        out_eof,
                        err_eof,
                        faults,
                        false,
                        None,
                    );
                }
            }
        }
        if !driver.reaped {
            faults.note_fault_operation();
            let mut wait_operation = "wait for process";
            let wait_result = if driver.managed {
                match managed_leader_exited(driver.child_mut()) {
                    Ok(false) => Ok(None),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(None),
                    Ok(true) => {
                        let child_id = driver.child_mut().id();
                        let result = {
                            let mut owner = driver
                                .reservation
                                .record
                                .lock()
                                .unwrap_or_else(|p| p.into_inner());
                            request_managed_close(
                                &mut owner.scope,
                                child_id,
                                GroupCloseContext::LeaderExited,
                            )
                        };
                        if let Err(error) = result {
                            wait_operation = "terminate process group";
                            Err(error)
                        } else {
                            driver.child_mut().try_wait()
                        }
                    }
                    Err(error) => Err(error),
                }
            } else {
                driver.child_mut().try_wait()
            };
            match wait_result {
                Ok(s) => {
                    if let Some(value) = s.as_ref() {
                        driver.observe_reaped(value.clone());
                    }
                    status = s;
                }
                Err(e) => {
                    let identity_lost = e.raw_os_error() == Some(libc::ECHILD);
                    return fail(
                        &mut driver,
                        &mut stdin,
                        &mut stdout,
                        &mut stderr,
                        ProcessCause::Io {
                            op: wait_operation,
                            target: program.into(),
                            kind: e.kind(),
                            message: e.to_string(),
                        },
                        out,
                        err,
                        out_eof,
                        err_eof,
                        faults,
                        identity_lost,
                        None,
                    );
                }
            }
        }
        let scope_closed = if driver.managed {
            let owner = driver
                .reservation
                .record
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            matches!(owner.scope, ManagedScopeState::Closed)
        } else {
            true
        };
        if status.is_some() && out_eof && err_eof && scope_closed {
            break;
        }
        if let Some(fd) = infd {
            if offset >= pending.len() {
                stdin.take();
                let _ = fd;
            }
        }
        let mut fds = [
            libc::pollfd {
                fd: if out_eof { -1 } else { outfd },
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: if err_eof { -1 } else { errfd },
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: if stdin.is_some() && offset < pending.len() {
                    infd.unwrap()
                } else {
                    -1
                },
                events: libc::POLLOUT,
                revents: 0,
            },
        ];
        let millis = if expired {
            0
        } else {
            timeout
                .map(|t| {
                    t.saturating_sub(started.elapsed())
                        .min(Duration::from_millis(100))
                        .as_millis() as i32
                })
                .unwrap_or(100)
        };
        // SAFETY: fds points to three initialized poll descriptors for owned pipe FDs.
        #[cfg(test)]
        let injected_interrupt = faults.interrupt_poll();
        #[cfg(test)]
        let rc = if injected_interrupt {
            -1
        } else {
            unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, millis) }
        };
        #[cfg(not(test))]
        let rc = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, millis) };
        #[cfg(test)]
        faults.observe_overlap_poll(expired, rc >= 0, fds[0].revents != 0);
        if rc < 0 {
            #[cfg(test)]
            let e = if injected_interrupt {
                io::Error::new(io::ErrorKind::Interrupted, "injected poll interruption")
            } else {
                io::Error::last_os_error()
            };
            #[cfg(not(test))]
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                expired = timeout.is_some_and(|t| started.elapsed() >= t);
                if !expired {
                    thread::sleep(Duration::from_millis(1));
                    continue;
                }
                // An interrupted poll has no usable readiness result. Let the ordinary
                // timeout cleanup run without treating indeterminate revents as output.
                for descriptor in &mut fds {
                    descriptor.revents = 0;
                }
            } else {
                return fail(
                    &mut driver,
                    &mut stdin,
                    &mut stdout,
                    &mut stderr,
                    ProcessCause::Io {
                        op: "poll process pipes",
                        target: program.into(),
                        kind: e.kind(),
                        message: e.to_string(),
                    },
                    out,
                    err,
                    out_eof,
                    err_eof,
                    faults,
                    false,
                    None,
                );
            }
        }
        if fds[0].revents != 0 {
            match read_ready(stdout.as_mut().unwrap(), &mut out, limit) {
                Ok(ReadState::Overflow) => {
                    #[cfg(test)]
                    faults.observe_overlap_overflow();
                    return fail(
                        &mut driver,
                        &mut stdin,
                        &mut stdout,
                        &mut stderr,
                        ProcessCause::OutputLimit(format!(
                            "process `{program}` exceeded {limit} output bytes"
                        )),
                        out,
                        err,
                        out_eof,
                        err_eof,
                        faults,
                        false,
                        None,
                    );
                }
                Ok(ReadState::Eof) => out_eof = true,
                Ok(ReadState::Pending) => {}
                Err(e) => {
                    return fail(
                        &mut driver,
                        &mut stdin,
                        &mut stdout,
                        &mut stderr,
                        ProcessCause::Io {
                            op: "read process stdout",
                            target: program.into(),
                            kind: e.kind(),
                            message: e.to_string(),
                        },
                        out,
                        err,
                        out_eof,
                        err_eof,
                        faults,
                        false,
                        None,
                    )
                }
            }
        }
        if fds[1].revents != 0 {
            match read_ready(stderr.as_mut().unwrap(), &mut err, limit) {
                Ok(ReadState::Overflow) => {
                    return fail(
                        &mut driver,
                        &mut stdin,
                        &mut stdout,
                        &mut stderr,
                        ProcessCause::OutputLimit(format!(
                            "process `{program}` exceeded {limit} output bytes"
                        )),
                        out,
                        err,
                        out_eof,
                        err_eof,
                        faults,
                        false,
                        None,
                    )
                }
                Ok(ReadState::Eof) => err_eof = true,
                Ok(ReadState::Pending) => {}
                Err(e) => {
                    return fail(
                        &mut driver,
                        &mut stdin,
                        &mut stdout,
                        &mut stderr,
                        ProcessCause::Io {
                            op: "read process stderr",
                            target: program.into(),
                            kind: e.kind(),
                            message: e.to_string(),
                        },
                        out,
                        err,
                        out_eof,
                        err_eof,
                        faults,
                        false,
                        None,
                    )
                }
            }
        }
        if fds[2].revents != 0 {
            if let Some(pipe) = stdin.as_mut() {
                match pipe.write(&pending[offset..]) {
                    Ok(0) => {}
                    Ok(n) => offset += n,
                    Err(e)
                        if e.kind() == io::ErrorKind::WouldBlock
                            || e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) => {
                        return fail(
                            &mut driver,
                            &mut stdin,
                            &mut stdout,
                            &mut stderr,
                            ProcessCause::Io {
                                op: "write process stdin",
                                target: program.into(),
                                kind: e.kind(),
                                message: e.to_string(),
                            },
                            out,
                            err,
                            out_eof,
                            err_eof,
                            faults,
                            false,
                            None,
                        )
                    }
                }
            }
        }
        // Drain readable bytes first so observed output overflow wins when it coincides with
        // deadline expiry; otherwise the deadline owns the cancellation.
        if expired {
            let (cause, report) = fail(
                &mut driver,
                &mut stdin,
                &mut stdout,
                &mut stderr,
                ProcessCause::Timeout(format!("process `{program}` exceeded deadline")),
                out,
                err,
                out_eof,
                err_eof,
                faults,
                false,
                None,
            )
            .unwrap_err();
            return if report.timed_out() {
                Ok(report)
            } else {
                Err((cause, report))
            };
        }
    }
    let status = status.unwrap();
    driver.observe_reaped(status.clone());
    let exit = status
        .code()
        .map(ProcessExit::Code)
        .or_else(|| status.signal().map(ProcessExit::Signal));
    drop(stdin);
    drop(stdout);
    drop(stderr);
    pump_guard.finish();
    driver.completed = true;
    driver.reservation.active = false;
    Ok(ProcessReport::new(
        out,
        err,
        true,
        true,
        exit,
        false,
        vec![],
    ))
}

fn fail(
    driver: &mut DriverToken<'_>,
    stdin: &mut Option<ChildStdin>,
    stdout: &mut Option<ChildStdout>,
    stderr: &mut Option<ChildStderr>,
    cause: ProcessCause,
    out: Vec<u8>,
    err: Vec<u8>,
    out_eof: bool,
    err_eof: bool,
    faults: &mut ExecutionFaults,
    mut identity_lost: bool,
    cleanup_deadline: Option<Instant>,
) -> Result<ProcessReport, (ProcessCause, ProcessReport)> {
    // Stop every pipe operation before signaling or observing cleanup. No caller-side I/O
    // endpoint remains active once this execution commits to its primary failure.
    stdin.take();
    stdout.take();
    stderr.take();
    let is_timeout = matches!(&cause, ProcessCause::Timeout(_));
    let mut diagnostics = vec![];
    if identity_lost {
        diagnostics.push(super::ProcessDiagnostic::new(
            "reap child",
            None,
            "child custody was lost; owner quarantined",
        ));
    } else if !driver.reaped {
        driver.termination_attempted = true;
        faults.note_fault_operation();
        let termination = if driver.managed {
            let record = driver.reservation.record.clone();
            let child = driver.child.as_mut().expect("active process driver");
            let result = {
                let mut owner = record.lock().unwrap_or_else(|p| p.into_inner());
                terminate_managed_child(&mut owner, child)
            };
            result.map_err(|error| (error.operation, error.source))
        } else {
            faults
                .kill(driver.child_mut())
                .map_err(|error| ("kill child", error))
        };
        if let Err((operation, e)) = termination {
            diagnostics.push(super::ProcessDiagnostic::new(
                operation,
                Some(e.kind()),
                e.to_string(),
            ));
            // A failed group submission is not identity loss: retain the exact PGID and
            // allow direct-child reaping followed only by passive group observations.
        }
    }
    let cleanup_deadline =
        cleanup_deadline.unwrap_or_else(|| Instant::now() + Duration::from_secs(1));
    let mut status = driver.exit_status.clone();
    let mut interrupted = 0u8;
    while !identity_lost && Instant::now() < cleanup_deadline {
        if driver.reaped {
            let observation = {
                let mut owner = driver
                    .reservation
                    .record
                    .lock()
                    .unwrap_or_else(|p| p.into_inner());
                if owner.managed && !matches!(owner.scope, ManagedScopeState::Closed) {
                    faults.observe_scope(&mut owner.scope)
                } else {
                    Ok(ScopeObservation::Closed)
                }
            };
            match observation {
                Ok(ScopeObservation::Closed) => break,
                Ok(ScopeObservation::Pending) => thread::sleep(Duration::from_millis(10)),
                Err(error) => {
                    diagnostics.push(super::ProcessDiagnostic::new(
                        "observe process group closure",
                        Some(error.kind()),
                        error.to_string(),
                    ));
                    break;
                }
            }
            continue;
        }
        match faults.cleanup_wait(driver.child_mut()) {
            Ok(Some(value)) => {
                driver.observe_reaped(value.clone());
                status = Some(value);
                // Managed cleanup still owns its bounded passive group-observation budget
                // after the exact leader has been reaped. The next loop pass observes the
                // retained PGID without another nonzero signal; direct-child cleanup exits
                // through the same loop's already-closed branch.
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(error) if error.raw_os_error() == Some(libc::ECHILD) => {
                identity_lost = true;
                diagnostics.push(super::ProcessDiagnostic::new(
                    "reap child",
                    Some(error.kind()),
                    "child custody was lost; owner quarantined",
                ));
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                interrupted = interrupted.saturating_add(1);
                if interrupted >= 8 {
                    diagnostics.push(super::ProcessDiagnostic::new(
                        "reap child",
                        Some(error.kind()),
                        "cleanup wait remained interrupted; owner retained",
                    ));
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => {
                diagnostics.push(super::ProcessDiagnostic::new(
                    "reap child",
                    Some(error.kind()),
                    error.to_string(),
                ));
                // This is an operational, non-consuming failure. Do not retry in the same
                // foreground pass: freeze the incomplete report and hand the Child to service.
                break;
            }
        }
    }
    if status.is_none() {
        if !diagnostics.iter().any(|d| d.operation() == "reap child") {
            diagnostics.push(super::ProcessDiagnostic::new(
                "reap child",
                None,
                "cleanup remains pending under retained process ownership",
            ));
        }
        if identity_lost {
            driver.quarantine();
        } else {
            driver.relinquish();
        }
    } else if driver.reaped {
        let (scope_closed, observation_error) = {
            let mut owner = driver
                .reservation
                .record
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            owner.pump_finished = true;
            let observed = if owner.managed && !matches!(owner.scope, ManagedScopeState::Closed) {
                faults.observe_scope(&mut owner.scope)
            } else {
                Ok(ScopeObservation::Closed)
            };
            (
                matches!(observed, Ok(ScopeObservation::Closed)),
                observed.err(),
            )
        };
        if let Some(error) = observation_error {
            diagnostics.push(super::ProcessDiagnostic::new(
                "observe process group closure",
                Some(error.kind()),
                error.to_string(),
            ));
        }
        if scope_closed {
            driver.completed = true;
            driver.reservation.active = false;
            #[cfg(test)]
            faults.observe_overlap_owner_closed();
        } else {
            if !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.operation() == "observe process group closure")
            {
                diagnostics.push(super::ProcessDiagnostic::new(
                    "observe process group closure",
                    None,
                    "managed scope remains present under retained process ownership",
                ));
            }
            driver.relinquish();
        }
    }
    let exit = status.and_then(|s| {
        s.code()
            .map(ProcessExit::Code)
            .or_else(|| s.signal().map(ProcessExit::Signal))
    });
    let timed_out = is_timeout && diagnostics.is_empty() && exit.is_some();
    Err((
        cause,
        ProcessReport::new(out, err, out_eof, err_eof, exit, timed_out, diagnostics),
    ))
}

fn write_pending_stdin<W: Write>(stdin: &mut W, pending: &[u8]) -> io::Result<NonZeroUsize> {
    match stdin.write(pending)? {
        0 => Err(io::Error::new(
            io::ErrorKind::WriteZero,
            "child stdin accepted no bytes",
        )),
        count => Ok(NonZeroUsize::new(count).expect("write returned nonzero bytes")),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        completion_ready, read_ready, write_pending_stdin, CleanupService, ExecutionFaults,
        ManagedScopeSetupFailurePoint, ManagedScopeState, ReadState, ScopeObservation,
    };
    use crate::packages::sys::{
        FsAccess, ProcessCause, ProcessExit, ProcessScope, ProgramPolicy, SysConfig, SysError,
        SysPackage,
    };
    use crate::packages::Package;
    use crate::{Engine, EvalAltResult};
    use std::cell::RefCell;
    use std::ffi::CString;
    use std::fs::{self, OpenOptions};
    use std::io::{self, Read, Write};
    use std::os::fd::{AsRawFd, RawFd};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::OpenOptionsExt;
    #[cfg(feature = "no_index")]
    use std::os::unix::fs::PermissionsExt;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Condvar, Mutex};
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const EXPECTED_READ_BUDGET: usize = 64 * 1024;

    struct ZeroWriter;

    impl Write for ZeroWriter {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Ok(0)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn pending_stdin_zero_write_reports_write_zero() {
        let error = write_pending_stdin(&mut ZeroWriter, b"pending bytes")
            .expect_err("a pending write that transfers zero bytes must fail");
        assert_eq!(error.kind(), io::ErrorKind::WriteZero);
        assert_eq!(error.to_string(), "child stdin accepted no bytes");
    }

    #[test]
    fn managed_close_submission_is_not_scope_completion() {
        let mut scope = ManagedScopeState::Open { pgid: 41 };
        assert_eq!(scope.begin_close(), Some(41));
        scope
            .finish_close(Ok(super::GroupCloseOutcome::SignalSubmitted))
            .unwrap();

        assert_eq!(scope, ManagedScopeState::AwaitingClosure { pgid: 41 });
        assert_eq!(scope.observe(Ok(())).unwrap(), ScopeObservation::Pending);
        assert_eq!(
            scope.begin_close(),
            None,
            "a second numeric signal is forbidden"
        );
        assert!(!completion_ready(true, true, false, true));
    }

    #[test]
    fn managed_scope_esrch_closes_only_after_child_reap_and_io_completion() {
        let mut scope = ManagedScopeState::Open { pgid: 42 };
        scope.begin_close().expect("one close attempt");
        scope
            .finish_close(Ok(super::GroupCloseOutcome::SignalSubmitted))
            .unwrap();
        assert_eq!(scope.observe(Ok(())).unwrap(), ScopeObservation::Pending);
        assert!(!completion_ready(true, true, false, true));

        assert_eq!(
            scope
                .observe(Err(io::Error::from_raw_os_error(libc::ESRCH)))
                .unwrap(),
            ScopeObservation::Closed
        );
        assert!(!completion_ready(true, false, true, true));
        assert!(!completion_ready(true, true, true, false));
        assert!(completion_ready(true, true, true, true));
        assert!(completion_ready(false, true, false, true));
    }

    #[test]
    fn managed_scope_observation_errors_remain_passive_and_retryable() {
        let mut scope = ManagedScopeState::Open { pgid: 43 };
        scope.begin_close().expect("one close attempt");
        scope
            .finish_close(Ok(super::GroupCloseOutcome::SignalSubmitted))
            .unwrap();
        assert_eq!(
            scope
                .observe(Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "interrupted",
                )))
                .unwrap(),
            ScopeObservation::Pending
        );
        assert!(scope
            .observe(Err(io::Error::from_raw_os_error(libc::EPERM)))
            .is_err());
        assert_eq!(scope, ManagedScopeState::NeedsObservation { pgid: 43 });
        assert_eq!(
            scope.begin_close(),
            None,
            "observation failure cannot resignal"
        );
        assert_eq!(
            scope
                .observe(Err(io::Error::from_raw_os_error(libc::ESRCH)))
                .unwrap(),
            ScopeObservation::Closed
        );
    }

    #[test]
    fn managed_run_retries_provisional_group_eperm_within_one_observation_window() {
        let program = if cfg!(target_os = "macos") {
            "/usr/bin/true"
        } else {
            "/bin/true"
        };
        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::AllowList(vec![program.into()]))
                .process_scope(crate::packages::sys::ProcessScope::Managed),
        )
        .unwrap();
        package.register_into_engine(&mut engine);

        inject_scope_eperm_for_next_execution(1);
        let recovered = engine
            .eval::<crate::Map>(&format!("run({program:?})"))
            .unwrap_or_else(|error| {
                let detail = match error.as_ref() {
                    EvalAltResult::ErrorRuntime(value, _) => value
                        .clone()
                        .try_cast::<SysError>()
                        .map(|error| format!("{error:?}"))
                        .unwrap_or_else(|| format!("untyped runtime payload {value:?}")),
                    other => format!("{other:?}"),
                };
                panic!("a later exact ESRCH observation closes the scope: {detail}");
            });
        assert!(recovered["success"].as_bool().unwrap());
        assert_eq!(recovered["code"].as_int().unwrap(), 0);
        assert!(recovered["stdout_complete"].as_bool().unwrap());
        assert!(recovered["stderr_complete"].as_bool().unwrap());

        inject_scope_eperm_for_next_execution(usize::MAX);
        let error = engine
            .eval::<crate::Map>(&format!("run({program:?})"))
            .expect_err("persistent EPERM must remain an operational error");
        let sys_error = match error.as_ref() {
            EvalAltResult::ErrorRuntime(value, _) => value
                .clone()
                .try_cast::<SysError>()
                .expect("typed process error"),
            other => panic!("expected typed process error, got {other:?}"),
        };
        match sys_error {
            SysError::Process { cause, report } => {
                assert!(matches!(
                    cause,
                    ProcessCause::Io {
                        op: "observe process group closure",
                        kind: io::ErrorKind::PermissionDenied,
                        ..
                    }
                ));
                assert_eq!(report.exit_code(), Some(0));
                assert!(report.stdout_complete());
                assert!(report.stderr_complete());
                assert!(report.cleanup_diagnostics().iter().any(|diagnostic| {
                    diagnostic.operation() == "observe process group closure"
                        && diagnostic.io_kind() == Some(io::ErrorKind::PermissionDenied)
                }));
            }
            other => panic!("expected SysError::Process, got {other:?}"),
        }
        drop(package);
    }

    #[test]
    fn failed_group_submission_is_fenced_from_numeric_retry() {
        let mut scope = ManagedScopeState::Open { pgid: 44 };
        scope.begin_close().expect("one close attempt");
        assert!(scope
            .finish_close(Err(io::Error::from_raw_os_error(libc::EPERM)))
            .is_err());
        assert_eq!(scope, ManagedScopeState::Unresolved { pgid: 44 });
        assert_eq!(scope.begin_close(), None);
        assert_eq!(scope.observe(Ok(())).unwrap(), ScopeObservation::Pending);
        assert_eq!(
            scope
                .observe(Err(io::Error::from_raw_os_error(libc::ESRCH)))
                .unwrap(),
            ScopeObservation::Closed,
            "failed submission can retire only after exact post-reap passive closure"
        );
    }

    #[test]
    fn absent_signal_result_still_requires_passive_post_reap_closure() {
        let mut scope = ManagedScopeState::Open { pgid: 45 };
        scope.begin_close().expect("one close attempt");
        scope
            .finish_close(Ok(super::GroupCloseOutcome::AlreadyAbsent))
            .unwrap();
        assert_eq!(scope, ManagedScopeState::AwaitingClosure { pgid: 45 });
        assert_eq!(scope.observe(Ok(())).unwrap(), ScopeObservation::Pending);
        assert_eq!(
            scope
                .observe(Err(io::Error::from_raw_os_error(libc::ESRCH)))
                .unwrap(),
            ScopeObservation::Closed
        );
    }

    #[test]
    fn retirement_requires_passive_esrch_observation() {
        let retired = Arc::new(AtomicBool::new(false));
        let owner = Arc::new(Mutex::new(super::OwnerRecord {
            child: None,
            spawned: None,
            phase: super::OwnerPhase::CleanupPending,
            managed: true,
            scope: ManagedScopeState::AwaitingClosure { pgid: 46 },
            direct_kill_attempted: true,
            scope_close_started: Some(Instant::now()),
            pump_finished: true,
            reaped: true,
            retirement_complete: false,
            capture_cancel_at: None,
            capture_closed: true,
            retired: Some(retired.clone()),
            #[cfg(test)]
            service_gate: None,
            #[cfg(test)]
            numeric_operations: None,
            #[cfg(test)]
            quarantine_observations: None,
        }));
        let registry = super::OwnerRegistry {
            records: Mutex::new(vec![owner.clone()]),
            changed: Condvar::new(),
            outstanding: AtomicUsize::new(1),
            closing: AtomicBool::new(false),
            worker_done: AtomicBool::new(true),
            worker: Mutex::new(None),
        };

        super::retire_record(&registry, &owner);
        assert_eq!(registry.outstanding.load(Ordering::Acquire), 1);
        assert!(!retired.load(Ordering::Acquire));

        {
            let mut record = owner.lock().unwrap();
            assert_eq!(
                record
                    .scope
                    .observe(Err(io::Error::from_raw_os_error(libc::ESRCH)))
                    .unwrap(),
                ScopeObservation::Closed
            );
        }
        super::retire_record(&registry, &owner);
        assert_eq!(registry.outstanding.load(Ordering::Acquire), 0);
        assert!(retired.load(Ordering::Acquire));
    }

    #[test]
    fn empty_unadopted_launch_reservation_can_retire() {
        let retired = Arc::new(AtomicBool::new(false));
        let owner = Arc::new(Mutex::new(super::OwnerRecord {
            child: None,
            spawned: None,
            phase: super::OwnerPhase::Launching,
            managed: false,
            scope: ManagedScopeState::Direct,
            direct_kill_attempted: false,
            scope_close_started: None,
            pump_finished: false,
            reaped: false,
            retirement_complete: false,
            capture_cancel_at: None,
            capture_closed: false,
            retired: Some(retired.clone()),
            #[cfg(test)]
            service_gate: None,
            #[cfg(test)]
            numeric_operations: None,
            #[cfg(test)]
            quarantine_observations: None,
        }));
        let registry = super::OwnerRegistry {
            records: Mutex::new(vec![owner.clone()]),
            changed: Condvar::new(),
            outstanding: AtomicUsize::new(1),
            closing: AtomicBool::new(false),
            worker_done: AtomicBool::new(true),
            worker: Mutex::new(None),
        };

        super::retire_record(&registry, &owner);
        assert_eq!(registry.outstanding.load(Ordering::Acquire), 0);
        assert!(retired.load(Ordering::Acquire));
    }

    thread_local! {
        static NEXT_EXECUTION_FAULTS: RefCell<Option<ExecutionFaults>> = const { RefCell::new(None) };
        static NEXT_FIRST_CAUSE_PLAN: RefCell<Option<FirstCausePlan>> = const { RefCell::new(None) };
    }

    pub(super) struct FirstCausePlan {
        commitment: PathBuf,
        gate: PathBuf,
        identity_ack: PathBuf,
        stderr_ack: PathBuf,
        stderr_overflow: PathBuf,
    }

    impl FirstCausePlan {
        pub(super) fn observe_stdout_commitment(
            &self,
            cause: &Option<ProcessCause>,
            program: &str,
            limit: usize,
        ) {
            let expected = ProcessCause::OutputLimit(format!(
                "stdout for `{program}` exceeded max_output of {limit} bytes"
            ));
            assert_eq!(
                cause.as_ref(),
                Some(&expected),
                "stdout commitment must observe the exact assigned OutputLimit cause"
            );
            fs::write(&self.commitment, b"stdout-output-limit-committed\n")
                .expect("record stdout cause commitment");
            fs::write(&self.gate, b"release\n").expect("release owned stderr gate");
            let stderr_deadline = Instant::now() + Duration::from_secs(3);
            while !self.stderr_ack.exists() && Instant::now() < stderr_deadline {
                thread::sleep(Duration::from_millis(2));
            }
            let _ = fs::write(
                self.commitment.with_extension("stderr-wait"),
                if self.stderr_ack.exists() {
                    b"acknowledged\n".as_slice()
                } else {
                    b"deadline\n".as_slice()
                },
            );
            let identity_deadline = Instant::now() + Duration::from_secs(30);
            while !self.identity_ack.exists() && Instant::now() < identity_deadline {
                thread::sleep(Duration::from_millis(2));
            }
            let _ = fs::write(
                self.commitment.with_extension("identity-wait"),
                if self.identity_ack.exists() {
                    b"acknowledged\n".as_slice()
                } else {
                    b"deadline\n".as_slice()
                },
            );
        }

        pub(super) fn observe_stderr_overflow(&self) {
            fs::write(&self.stderr_overflow, b"stderr-output-limit-observed\n")
                .expect("record stderr overflow observation");
        }
    }

    pub(super) fn take_first_cause_plan() -> Option<FirstCausePlan> {
        NEXT_FIRST_CAUSE_PLAN.with(|next| next.borrow_mut().take())
    }

    fn schedule_first_cause_plan(
        commitment: PathBuf,
        gate: PathBuf,
        identity_ack: PathBuf,
        stderr_ack: PathBuf,
        stderr_overflow: PathBuf,
    ) {
        NEXT_FIRST_CAUSE_PLAN.with(|next| {
            let previous = next.borrow_mut().replace(FirstCausePlan {
                commitment,
                gate,
                identity_ack,
                stderr_ack,
                stderr_overflow,
            });
            assert!(previous.is_none(), "a first-cause plan was already armed");
        });
    }

    pub(super) fn take_execution_faults() -> ExecutionFaults {
        NEXT_EXECUTION_FAULTS.with(|next| next.borrow_mut().take().unwrap_or_default())
    }

    fn inject_scope_eperm_for_next_execution(count: usize) {
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                scope_eperm_observations_remaining: count,
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
    }

    fn refuse_kill_for_next_execution() -> Arc<AtomicBool> {
        let retired = Arc::new(AtomicBool::new(false));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                refuse_kill_once: true,
                fail_cleanup_wait_once: false,
                fail_configure_pipe_once: false,
                configure_pipe_gate: None,
                retired: Some(Arc::clone(&retired)),
                service_gate: None,
                interrupt_polls_remaining: 0,
                injected_poll_interrupts: None,
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        retired
    }

    fn fail_cleanup_wait_for_next_execution() -> (Arc<AtomicBool>, Arc<AtomicBool>) {
        let retired = Arc::new(AtomicBool::new(false));
        let service_gate = Arc::new(AtomicBool::new(false));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                refuse_kill_once: false,
                fail_cleanup_wait_once: true,
                fail_configure_pipe_once: false,
                configure_pipe_gate: None,
                retired: Some(Arc::clone(&retired)),
                service_gate: Some(Arc::clone(&service_gate)),
                interrupt_polls_remaining: 0,
                injected_poll_interrupts: None,
                fail_cleanup_wait_echild_once: false,
                fail_reservation_once: false,
                numeric_operations: None,
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        (retired, service_gate)
    }

    fn fail_cleanup_wait_echild_for_next_execution() -> (
        Arc<AtomicBool>,
        Arc<AtomicBool>,
        Arc<AtomicUsize>,
        Arc<AtomicUsize>,
    ) {
        let retired = Arc::new(AtomicBool::new(false));
        let service_gate = Arc::new(AtomicBool::new(false));
        let numeric_operations = Arc::new(AtomicUsize::new(0));
        let quarantine_observations = Arc::new(AtomicUsize::new(0));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                fail_cleanup_wait_echild_once: true,
                retired: Some(Arc::clone(&retired)),
                service_gate: Some(Arc::clone(&service_gate)),
                numeric_operations: Some(Arc::clone(&numeric_operations)),
                quarantine_observations: Some(Arc::clone(&quarantine_observations)),
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        (
            retired,
            service_gate,
            numeric_operations,
            quarantine_observations,
        )
    }

    fn fail_reservation_for_next_execution() -> Arc<AtomicUsize> {
        let spawn_operations = Arc::new(AtomicUsize::new(0));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                fail_reservation_once: true,
                spawn_operations: Some(Arc::clone(&spawn_operations)),
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        spawn_operations
    }

    fn count_spawns_for_next_execution() -> Arc<AtomicUsize> {
        let spawn_operations = Arc::new(AtomicUsize::new(0));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                spawn_operations: Some(Arc::clone(&spawn_operations)),
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        spawn_operations
    }

    #[test]
    fn cleanup_service_reservation_failure_precedes_os_spawn() {
        let fixture = FixtureDir::new();
        let marker = fixture.0.join("spawned");
        let spawn_operations = fail_reservation_for_next_execution();
        let mut engine = Engine::new();
        let package = SysPackage::new(SysConfig::default().programs(ProgramPolicy::Any)).unwrap();
        package.register_into_engine(&mut engine);
        let script = format!(
            "run(\"/bin/sh\", [\"-c\", \"printf 'child-pid=%s content=x\\\\n' \\\"$$\\\" > \\\"$MARKER\\\"\"], #{{ env: #{{ \"MARKER\": {} }} }})",
            quote_rhai(marker.to_str().unwrap())
        );
        let result = engine.eval::<crate::Dynamic>(&script);
        if marker.exists() {
            let child_pid = record_pid(&marker).unwrap();
            wait_for_pid_reaped(child_pid);
            println!(
                "reserve-boundary child_pid={child_pid} reap=ESRCH marker={} spawn_entries={}",
                marker.display(),
                spawn_operations.load(Ordering::Acquire)
            );
            panic!("wrong-control OS child spawned before cleanup service reservation");
        }
        let error = result.expect_err("reservation fault must fail before OS spawn");
        let sys_error = match error.as_ref() {
            EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast::<SysError>().unwrap(),
            other => panic!("expected SysError::Io, got {other:?}"),
        };
        match sys_error {
            SysError::Io { op, message, .. } => {
                assert_eq!(op, "reserve process cleanup");
                assert!(message.contains("injected cleanup-service start failure"));
            }
            other => panic!("expected reservation error, got {other:?}"),
        }
        assert!(
            !marker.exists(),
            "OS child spawned before cleanup service reservation"
        );
        assert_eq!(spawn_operations.load(Ordering::Acquire), 0);
        drop(engine);
        drop(package);
    }

    #[test]
    fn successful_execution_enters_os_spawn_seam() {
        let fixture = FixtureDir::new();
        let marker = fixture.0.join("spawned");
        let spawn_operations = count_spawns_for_next_execution();
        let mut engine = Engine::new();
        let package = SysPackage::new(SysConfig::default().programs(ProgramPolicy::Any)).unwrap();
        package.register_into_engine(&mut engine);
        let script = format!(
            "run(\"/bin/sh\", [\"-c\", \"printf 'child-pid=%s content=x\\\\n' \\\"$$\\\" > \\\"$MARKER\\\"\"], #{{ env: #{{ \"MARKER\": {} }} }})",
            quote_rhai(marker.to_str().unwrap())
        );
        let result = engine.eval::<crate::Map>(&script).unwrap();
        assert_eq!(map_int(&result, "code"), 0);
        assert!(map_bool(&result, "success"));
        let record = fs::read_to_string(&marker).unwrap();
        assert!(record.contains("content=x"));
        let child_pid = record_pid(&marker).unwrap();
        wait_for_pid_reaped(child_pid);
        assert_eq!(spawn_operations.load(Ordering::Acquire), 1);
        println!(
            "spawn-seam control child_pid={child_pid} reap=ESRCH marker={} spawn_entries=1 content=x",
            marker.display(),
        );
        drop(engine);
        drop(package);
    }

    fn fail_pipe_setup_for_next_execution(gate: PathBuf) -> Arc<AtomicBool> {
        let retired = Arc::new(AtomicBool::new(false));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                refuse_kill_once: false,
                fail_cleanup_wait_once: false,
                fail_configure_pipe_once: true,
                configure_pipe_gate: Some(gate),
                retired: Some(Arc::clone(&retired)),
                service_gate: None,
                interrupt_polls_remaining: 0,
                injected_poll_interrupts: None,
                fail_cleanup_wait_echild_once: false,
                fail_reservation_once: false,
                numeric_operations: None,
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        retired
    }

    fn fail_managed_scope_setup_for_next_execution(
        pid_fd: RawFd,
        failure_point: ManagedScopeSetupFailurePoint,
    ) -> Arc<AtomicBool> {
        let retired = Arc::new(AtomicBool::new(false));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                managed_scope_setup_failure_pid_fd: Some(pid_fd),
                managed_scope_setup_failure_point: Some(failure_point),
                retired: Some(Arc::clone(&retired)),
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        retired
    }

    fn synchronize_overflow_deadline_for_next_execution(
        readiness: PathBuf,
    ) -> (Arc<AtomicBool>, Arc<AtomicUsize>) {
        let synchronized = Arc::new(AtomicBool::new(false));
        let observations = Arc::new(AtomicUsize::new(0));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                overlap_readiness: Some((readiness, Arc::clone(&synchronized))),
                overlap_observations: Some(Arc::clone(&observations)),
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        (synchronized, observations)
    }

    #[cfg(not(feature = "no_float"))]
    fn interrupt_polls_for_next_execution(count: usize) -> Arc<std::sync::atomic::AtomicUsize> {
        let observed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        NEXT_EXECUTION_FAULTS.with(|next| {
            let previous = next.borrow_mut().replace(ExecutionFaults {
                refuse_kill_once: false,
                fail_cleanup_wait_once: false,
                fail_configure_pipe_once: false,
                configure_pipe_gate: None,
                retired: None,
                service_gate: None,
                interrupt_polls_remaining: count,
                injected_poll_interrupts: Some(Arc::clone(&observed)),
                fail_cleanup_wait_echild_once: false,
                fail_reservation_once: false,
                numeric_operations: None,
                ..ExecutionFaults::default()
            });
            assert!(previous.is_none(), "an execution fault was already armed");
        });
        observed
    }

    struct AlwaysReadyReader;

    impl Read for AlwaysReadyReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            buffer.fill(b'x');
            Ok(buffer.len())
        }
    }

    #[test]
    fn read_ready_yields_after_budget_for_always_ready_reader() {
        let mut reader = AlwaysReadyReader;
        let mut output = Vec::new();
        let state = read_ready(&mut reader, &mut output, EXPECTED_READ_BUDGET * 8).unwrap();

        assert!(matches!(state, ReadState::Pending));
        assert!(
            output.len() > 0 && output.len() <= EXPECTED_READ_BUDGET,
            "read step exceeded its byte budget: {} > {}",
            output.len(),
            EXPECTED_READ_BUDGET
        );
        assert!(output.iter().all(|byte| *byte == b'x'));
    }

    fn register_completed_service_child(
        service: &CleanupService,
        cleanup_guard: &mut ReleaseServiceOwnersOnDrop,
        retired: Arc<AtomicBool>,
        service_gate: Arc<AtomicBool>,
    ) -> i32 {
        let guard_retired = Arc::clone(&retired);
        let guard_gate = Arc::clone(&service_gate);
        let mut reservation = service
            .reserve(Some(retired), Some(service_gate), None, None, false)
            .expect("reserve service fairness child");
        cleanup_guard.owners.push((guard_gate, guard_retired));
        let child = Command::new("/bin/sh")
            .args(["-c", "exit 0"])
            .spawn()
            .expect("spawn service fairness child");
        let pid = child.id() as i32;
        reservation.adopt(child);
        let mut driver = reservation.drive();
        driver.relinquish();
        drop(driver);
        {
            let mut owner = reservation.record.lock().unwrap();
            owner.pump_finished = true;
            owner.phase = super::OwnerPhase::CleanupPending;
        }
        service.registry.changed.notify_all();
        pid
    }

    fn wait_for_retired(retired: &AtomicBool, deadline: Instant, message: &str) {
        while !retired.load(Ordering::Acquire) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(retired.load(Ordering::Acquire), "{message}");
    }

    #[test]
    fn reaped_driver_unwind_retires_completed_owner_once() {
        let service = CleanupService::new();
        let retired = Arc::new(AtomicBool::new(false));
        let child_pid = Arc::new(AtomicUsize::new(0));
        let registry = service.registry.clone();
        let pid_receipt = Arc::clone(&child_pid);
        let result = catch_unwind(AssertUnwindSafe(|| {
            let mut reservation = service
                .reserve(Some(Arc::clone(&retired)), None, None, None, false)
                .expect("reserve direct child cleanup slot");
            let child = Command::new("/bin/sh")
                .args(["-c", "exit 0"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawn reaped-driver fixture");
            let pid = child.id() as i32;
            pid_receipt.store(pid as usize, Ordering::Release);
            reservation.adopt(child);
            let owner_record = Arc::clone(&reservation.record);
            let mut driver = reservation.drive();
            let status = driver.child_mut().wait().expect("wait for fixture child");
            assert!(status.success(), "fixture child did not exit successfully");
            driver.observe_reaped(status);
            {
                let mut owner = owner_record
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                owner.pump_finished = true;
            }
            eprintln!("reaped-driver-unwind child_pid={pid} has_been_waited=true");
            panic!("injected caller unwind after child reap and pump completion");
        }));
        assert!(result.is_err(), "fixture did not exercise caller unwind");
        let pid = child_pid.load(Ordering::Acquire) as i32;
        assert!(pid > 0, "fixture child PID was not recorded");
        assert_pid_reaped(pid);
        eprintln!("reaped-driver-unwind child_pid={pid} reap=ESRCH");
        assert!(
            retired.load(Ordering::Acquire),
            "reaped owner slot was not retired"
        );
        assert_eq!(registry.outstanding.load(Ordering::Acquire), 0);
        assert!(registry.records.lock().unwrap().is_empty());
        drop(service);
        wait_for_retired(
            &registry.worker_done,
            Instant::now() + Duration::from_secs(1),
            "cleanup worker did not stop after unwind retirement",
        );
    }

    #[test]
    fn public_kill_on_drop_false_final_lease_retires_owner_and_worker() {
        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .kill_on_drop(false),
        )
        .expect("create sys package with kill_on_drop disabled");
        package.register_into_engine(&mut engine);

        let value = engine
            .eval::<crate::Dynamic>(
                "spawn(\"/bin/sh\", [\"-c\", \"printf retained-output; sleep 0.2\"])",
            )
            .expect("public spawn with kill_on_drop disabled");
        let child = value.cast::<super::ProcessChild>();
        let registry = Arc::clone(&child.lease.registry);
        let control = Arc::clone(&child.lease.control);
        let (pid, terminal, kill_on_drop) = {
            let snapshot = child
                .lease
                .control
                .snapshot
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            (
                snapshot.pid as i32,
                snapshot.terminal,
                snapshot.kill_on_drop,
            )
        };
        assert!(pid > 0);
        assert!(!terminal);
        assert!(!kill_on_drop);
        assert_eq!(registry.outstanding.load(Ordering::Acquire), 1);
        // SAFETY: signal zero queries only the exact PID from the public Child snapshot.
        assert_eq!(
            unsafe { libc::kill(pid, 0) },
            0,
            "child must be live before final drop"
        );

        drop(child);
        drop(engine);
        drop(package);
        let deadline = Instant::now() + Duration::from_secs(3);
        while registry.outstanding.load(Ordering::Acquire) != 0 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            registry.outstanding.load(Ordering::Acquire),
            0,
            "false-policy owner slot was not retired"
        );
        assert!(
            registry.records.lock().unwrap().is_empty(),
            "false-policy owner record remains registered"
        );
        assert_pid_reaped(pid);
        let worker_deadline = Instant::now() + Duration::from_secs(1);
        while !registry.worker_done.load(Ordering::Acquire) && Instant::now() < worker_deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            registry.worker_done.load(Ordering::Acquire),
            "cleanup worker did not stop after false-policy retirement"
        );
        let snapshot = control
            .snapshot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        assert!(
            snapshot.terminal,
            "retained child snapshot did not become terminal"
        );
        assert!(
            snapshot.stdout_complete,
            "retained child stdout was incomplete"
        );
        assert!(
            snapshot.stderr_complete,
            "retained child stderr was incomplete"
        );
        assert_eq!(snapshot.stdout, b"retained-output");
        assert_eq!(snapshot.exit, Some(ProcessExit::Code(0)));
        drop(snapshot);
        eprintln!(
            "false-policy-owner-retired pid={pid} slot_retired=true worker_done=true reap=ESRCH stdout=retained-output stdout_complete=true stderr_complete=true exit=Code(0)"
        );
    }

    fn assert_pid_present(pid: i32) {
        let result = unsafe { libc::kill(pid, 0) };
        assert_eq!(
            result, 0,
            "expected retained child pid={pid} to remain unreaped"
        );
    }

    struct ReleaseServiceOwnersOnDrop {
        registry: Arc<super::OwnerRegistry>,
        owners: Vec<(Arc<AtomicBool>, Arc<AtomicBool>)>,
    }

    impl Drop for ReleaseServiceOwnersOnDrop {
        fn drop(&mut self) {
            for (gate, _) in &self.owners {
                gate.store(true, Ordering::Release);
            }
            self.registry.changed.notify_all();
            let deadline = Instant::now() + Duration::from_secs(3);
            while self
                .owners
                .iter()
                .any(|(_, retired)| !retired.load(Ordering::Acquire))
                && Instant::now() < deadline
            {
                thread::sleep(Duration::from_millis(5));
            }
        }
    }

    #[test]
    fn cleanup_service_progresses_past_a_stalled_owner() {
        let service = CleanupService::new();
        let registry = service.registry.clone();
        let mut cleanup_guard = ReleaseServiceOwnersOnDrop {
            registry: registry.clone(),
            owners: Vec::new(),
        };
        let first_retired = Arc::new(AtomicBool::new(false));
        let first_gate = Arc::new(AtomicBool::new(false));
        let first_pid = register_completed_service_child(
            &service,
            &mut cleanup_guard,
            first_retired.clone(),
            first_gate.clone(),
        );
        eprintln!("owner_service_child first pid={first_pid}");

        let second_retired = Arc::new(AtomicBool::new(false));
        let second_gate = Arc::new(AtomicBool::new(true));
        let second_pid = register_completed_service_child(
            &service,
            &mut cleanup_guard,
            second_retired.clone(),
            second_gate.clone(),
        );
        eprintln!("owner_service_child second pid={second_pid}");
        wait_for_retired(
            &second_retired,
            Instant::now() + Duration::from_secs(3),
            "stalled owner prevented another retained child from being reaped",
        );
        assert_pid_present(first_pid);
        assert_pid_reaped(second_pid);
        eprintln!("owner_service_checkpoint first_pid={first_pid} first_retired={} second_pid={second_pid} second=ESRCH", first_retired.load(Ordering::Acquire));
        assert!(!first_retired.load(Ordering::Acquire));

        first_gate.store(true, Ordering::Release);
        registry.changed.notify_all();
        wait_for_retired(
            &first_retired,
            Instant::now() + Duration::from_secs(3),
            "released retained child was not reaped",
        );
        assert_pid_reaped(first_pid);
        eprintln!("owner_service_final first_pid={first_pid} second_pid={second_pid} both=ESRCH");

        drop(cleanup_guard);
        drop(service);
        wait_for_retired(
            &registry.worker_done,
            Instant::now() + Duration::from_secs(1),
            "cleanup worker did not stop after all retained owners retired",
        );
    }

    struct FixtureDir(PathBuf);

    impl FixtureDir {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir()
                .join(format!("rhai-process-owner-{}-{nonce}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for FixtureDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct NestedTestChild {
        child: Child,
        release: PathBuf,
        setup_gate: Option<PathBuf>,
    }

    impl NestedTestChild {
        fn try_wait(&mut self) -> io::Result<Option<std::process::ExitStatus>> {
            self.child.try_wait()
        }
    }

    impl Drop for NestedTestChild {
        fn drop(&mut self) {
            // Always unblock the shell fixture before terminating the exact nested test process.
            if let Some(gate) = &self.setup_gate {
                let _ = fs::write(gate, b"release\n");
            }
            let _ = release_fifo(&self.release);
            let deadline = Instant::now() + Duration::from_secs(1);
            loop {
                match self.child.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) if Instant::now() < deadline => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    Ok(None) => break,
                    Err(_) => return,
                }
            }
            let _ = self.child.kill();
            let reap_deadline = Instant::now() + Duration::from_secs(1);
            while Instant::now() < reap_deadline {
                match self.child.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) => thread::sleep(Duration::from_millis(10)),
                    Err(_) => return,
                }
            }
        }
    }

    struct ReleaseFifoOnDrop {
        fifo: Option<PathBuf>,
        record: PathBuf,
    }

    impl ReleaseFifoOnDrop {
        fn finish(&mut self) {
            self.fifo = None;
        }
    }

    impl Drop for ReleaseFifoOnDrop {
        fn drop(&mut self) {
            if let Some(path) = self.fifo.take() {
                let _ = release_fifo(&path);
                if let Ok(pid) = record_pid(&self.record) {
                    let deadline = Instant::now() + Duration::from_secs(2);
                    loop {
                        // SAFETY: checks only the exact PID atomically written by this fixture.
                        if unsafe { libc::kill(pid, 0) } == -1
                            && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
                        {
                            eprintln!("interrupted-poll unwind_cleanup pid={pid} reap=ESRCH");
                            break;
                        }
                        if Instant::now() >= deadline {
                            eprintln!("interrupted-poll unwind_cleanup pid={pid} reap=unconfirmed");
                            break;
                        }
                        thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        }
    }

    struct CancelChildOnDrop {
        fifo: Option<PathBuf>,
        pid: i32,
        control: Arc<super::ChildControl>,
        registry: Arc<super::OwnerRegistry>,
    }

    impl Drop for CancelChildOnDrop {
        fn drop(&mut self) {
            let Some(fifo) = self.fifo.take() else {
                return;
            };
            let _ = release_fifo(&fifo);
            {
                let mut snapshot = self
                    .control
                    .snapshot
                    .lock()
                    .unwrap_or_else(|poison| poison.into_inner());
                if !snapshot.terminal {
                    snapshot.kill_requested = true;
                    self.registry.changed.notify_all();
                }
            }
            let deadline = Instant::now() + Duration::from_secs(2);
            while Instant::now() < deadline {
                // SAFETY: this is the exact PID read from this test's child record.
                if unsafe { libc::kill(self.pid, 0) } == -1
                    && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
                {
                    eprintln!("wait-entry fixture cleanup pid={} reap=ESRCH", self.pid);
                    return;
                }
                thread::sleep(Duration::from_millis(10));
            }
            eprintln!(
                "wait-entry fixture cleanup pid={} reap=unconfirmed",
                self.pid
            );
        }
    }

    impl CancelChildOnDrop {
        fn finish(&mut self) {
            self.fifo = None;
        }
    }

    fn create_fifo(path: &Path) {
        let path = CString::new(path.as_os_str().as_bytes()).unwrap();
        // SAFETY: path is a live NUL-terminated path and mode is a valid permission mask.
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
    }

    fn release_fifo(path: &Path) -> io::Result<()> {
        send_fifo_message(path, b"release\n")
    }

    fn send_fifo_message(path: &Path, message: &[u8]) -> io::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            match try_write_fifo(path, message) {
                Ok(()) => return Ok(()),
                Err(error)
                    if matches!(error.raw_os_error(), Some(libc::ENXIO) | Some(libc::ENOENT))
                        && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => return Err(error),
            }
        }
    }

    fn try_release_fifo(path: &Path) -> io::Result<()> {
        try_write_fifo(path, b"release\n")
    }

    fn try_write_fifo(path: &Path, message: &[u8]) -> io::Result<()> {
        let mut fifo = OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)?;
        fifo.write_all(message)
    }

    fn record_pid(path: &Path) -> io::Result<i32> {
        let record = fs::read_to_string(path)?;
        let value = record
            .strip_prefix("child-pid=")
            .and_then(|value| value.split_whitespace().next())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid child record"))?;
        value
            .parse::<i32>()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    fn record_field_pid(path: &Path, field: &str) -> io::Result<i32> {
        let record = fs::read_to_string(path)?;
        let prefix = format!("{field}=");
        let value = record
            .split_whitespace()
            .find_map(|part| part.strip_prefix(&prefix))
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid PID record"))?;
        value
            .parse::<i32>()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    #[cfg(target_os = "linux")]
    fn record_field_ticks(path: &Path, field: &str) -> io::Result<u64> {
        let record = fs::read_to_string(path)?;
        let prefix = format!("{field}=");
        let value = record
            .split_whitespace()
            .find_map(|part| part.strip_prefix(&prefix))
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid start record"))?;
        value
            .parse::<u64>()
            .ok()
            .filter(|ticks| *ticks > 0)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid start ticks"))
    }

    fn map_bool(map: &crate::Map, key: &str) -> bool {
        map.get(key)
            .expect("process result map key missing")
            .clone()
            .try_cast::<bool>()
            .expect("process result map key has wrong type")
    }

    fn map_int(map: &crate::Map, key: &str) -> crate::INT {
        map.get(key)
            .expect("process result map key missing")
            .clone()
            .try_cast::<crate::INT>()
            .expect("process result map key has wrong type")
    }

    fn map_string<'a>(map: &'a crate::Map, key: &str) -> String {
        map.get(key)
            .expect("process result map key missing")
            .clone()
            .try_cast::<String>()
            .expect("process result map key has wrong type")
    }

    fn assert_pid_alive(pid: i32) {
        // SAFETY: signal zero queries the exact recorded child PID and sends no signal.
        assert_eq!(
            unsafe { libc::kill(pid, 0) },
            0,
            "recorded child {pid} is not alive"
        );
    }

    fn assert_pid_reaped(pid: i32) {
        // SAFETY: signal zero queries only the exact, independently recorded child PID.
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }

    #[cfg(feature = "sync")]
    #[test]
    fn public_wait_is_cancelled_after_entering_condvar() {
        let fixture = FixtureDir::new();
        let record = fixture.0.join("child-record");
        let release = fixture.0.join("release.fifo");
        create_fifo(&release);

        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .kill_on_drop(true),
        )
        .unwrap();
        package.register_into_engine(&mut engine);
        let shell = "tmp=\"$RHAI_TEST_WAIT_RECORD.tmp\"; printf 'child-pid=%s child-ready=1\\n' \"$$\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_WAIT_RECORD\"; IFS= read -r value < \"$RHAI_TEST_WAIT_RELEASE\"";
        let script = format!(
            "spawn(\"/bin/sh\", [\"-c\", {}], #{{ env: #{{ \"RHAI_TEST_WAIT_RECORD\": {}, \"RHAI_TEST_WAIT_RELEASE\": {} }} }})",
            quote_rhai(shell),
            quote_rhai(record.to_str().unwrap()),
            quote_rhai(release.to_str().unwrap()),
        );
        let value = engine.eval::<crate::Dynamic>(&script).unwrap();
        let child = value.cast::<super::ProcessChild>();
        let control = Arc::clone(&child.lease.control);
        let pid = control
            .snapshot
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .pid as i32;
        let mut cleanup = CancelChildOnDrop {
            fifo: Some(release),
            pid,
            control: Arc::clone(&control),
            registry: Arc::clone(&child.lease.registry),
        };

        let ready_deadline = Instant::now() + Duration::from_secs(3);
        while !record.exists() {
            assert!(
                Instant::now() < ready_deadline,
                "child readiness record missing"
            );
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(record_pid(&record).unwrap(), pid);
        assert_pid_alive(pid);

        let engine = Arc::new(engine);
        let (done_tx, done_rx) = std::sync::mpsc::sync_channel(1);
        let waiter_engine = Arc::clone(&engine);
        let waiter_child = child.clone();
        let waiter = thread::spawn(move || {
            let mut scope = crate::Scope::new();
            scope.push_dynamic("child", crate::Dynamic::from(waiter_child));
            let result = waiter_engine
                .eval_with_scope::<crate::Map>(&mut scope, "child.wait()")
                .map(|_| ())
                .map_err(|error| error.to_string());
            let _ = done_tx.send(result);
        });

        let entry_deadline = Instant::now() + Duration::from_secs(3);
        while control.wait_entries.load(Ordering::Acquire) == 0 {
            assert!(
                Instant::now() < entry_deadline,
                "waiter never reached Condvar::wait"
            );
            thread::sleep(Duration::from_millis(2));
        }
        // The waiter retains this mutex until Condvar::wait atomically releases it. Acquiring
        // it while the independently held child is nonterminal proves the waiter reached wait.
        let snapshot = control
            .snapshot
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        assert!(
            !snapshot.terminal,
            "child completed before the cancellation boundary"
        );
        let entered_waits = control.wait_entries.load(Ordering::Acquire);
        eprintln!("wait-entry checkpoint pid={pid} count={entered_waits} nonterminal=true");
        assert!(
            entered_waits > 0,
            "observer acquired snapshot mutex after Condvar wait entry"
        );
        drop(snapshot);

        let mut cancel_scope = crate::Scope::new();
        cancel_scope.push_dynamic("child", crate::Dynamic::from(child.clone()));
        engine
            .eval_with_scope::<crate::Dynamic>(&mut cancel_scope, "child.kill()")
            .expect("public cancellation should wake the blocked waiter");
        let waited = done_rx
            .recv_timeout(Duration::from_secs(3))
            .expect("entered waiter did not wake after cancellation");
        assert!(waited.is_ok(), "public waiter failed: {waited:?}");
        waiter.join().expect("waiter thread");
        assert_pid_reaped(pid);
        eprintln!(
            "shared-child entered-wait pid={pid} wait_entries={} nonterminal_at_cancel=true waiter_woke=true reap=ESRCH",
            control.wait_entries.load(Ordering::Acquire)
        );
        cleanup.finish();
        drop(child);
        drop(engine);
        drop(package);
    }

    #[cfg(not(feature = "no_float"))]
    #[test]
    fn interrupted_poll_does_not_skip_public_deadline() {
        const INTERRUPTIONS: usize = 3_000;
        let fixture = FixtureDir::new();
        let record = fixture.0.join("child-record");
        let release = fixture.0.join("release.fifo");
        create_fifo(&release);
        let mut release_on_unwind = ReleaseFifoOnDrop {
            fifo: Some(release.clone()),
            record: record.clone(),
        };
        let observed = interrupt_polls_for_next_execution(INTERRUPTIONS);

        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .max_output(1024),
        )
        .unwrap();
        package.register_into_engine(&mut engine);
        let shell = "tmp=\"$RHAI_TEST_POLL_RECORD.tmp\"; printf 'child-pid=%s child-ready=1\\n' \"$$\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_POLL_RECORD\"; IFS= read -r value < \"$RHAI_TEST_POLL_RELEASE\"";
        let script = format!(
            "run(\"/bin/sh\", [\"-c\", {}], #{{ timeout: 0.1, max_output: 1024, env: #{{ \"RHAI_TEST_POLL_RECORD\": {}, \"RHAI_TEST_POLL_RELEASE\": {} }} }})",
            quote_rhai(shell),
            quote_rhai(record.to_str().unwrap()),
            quote_rhai(release.to_str().unwrap()),
        );

        let started = Instant::now();
        let result = engine.eval::<crate::Map>(&script);
        let elapsed = started.elapsed();
        let child_pid = record_pid(&record).expect("child readiness/PID record missing");
        assert!(
            observed.load(Ordering::Acquire) > 0,
            "per-execution interrupted-poll adapter was bypassed"
        );
        assert!(observed.load(Ordering::Acquire) <= INTERRUPTIONS);
        let result = result.expect("timeout should return the public process result map");
        assert!(
            map_bool(&result, "timed_out"),
            "public run missed its deadline"
        );
        assert_pid_reaped(child_pid);
        release_on_unwind.finish();
        println!(
            "interrupted-poll child_pid={child_pid} reap=ESRCH elapsed_ms={} injected={}",
            elapsed.as_millis(),
            observed.load(Ordering::Acquire)
        );
        assert!(
            elapsed < Duration::from_millis(1500),
            "poll EINTR handling delayed a 100ms public deadline: elapsed_ms={} injected={}",
            elapsed.as_millis(),
            observed.load(Ordering::Acquire)
        );
        drop(result);
        drop(engine);
        drop(package);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn readable_output_overflow_wins_when_run_deadline_expires_in_same_step(
        name: &str,
        scope: crate::packages::sys::ProcessScope,
    ) {
        let fixture = FixtureDir::new();
        let readiness = fixture.0.join(format!("{name}-child-record"));
        let (synchronized, observations) =
            synchronize_overflow_deadline_for_next_execution(readiness.clone());
        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .max_output(1)
                .process_scope(scope),
        )
        .unwrap();
        package.register_into_engine(&mut engine);
        #[cfg(target_os = "linux")]
        let child_script = include_str!("../../../../tests/fixtures/sys_process_linux_child.sh");
        #[cfg(target_os = "macos")]
        let child_script = concat!(
            "printf xy; set -f; ",
            "pgid=$(/bin/ps -o pgid= -p \"$$\"); set -- $pgid; ",
            "[ \"$#\" -eq 1 ] || exit 2; ",
            "tmp=\"$RHAI_TEST_OVERLAP_READY.tmp\"; ",
            "printf 'child-pid=%s child-pgid=%s ready=1\\n' \"$$\" \"$1\" > \"$tmp\"; ",
            "/bin/mv \"$tmp\" \"$RHAI_TEST_OVERLAP_READY\"; ",
            "exec /bin/sleep 30",
        );
        let timeout_literal = if cfg!(feature = "no_float") {
            "1"
        } else {
            "0.1"
        };
        let script = format!(
            "run(\"/bin/sh\", [\"-c\", {}], #{{ timeout: {timeout_literal}, max_output: 1, env: #{{ \"RHAI_TEST_CHILD_MODE\": \"overlap\", \"RHAI_TEST_OVERLAP_READY\": {} }} }})",
            quote_rhai(child_script),
            quote_rhai(readiness.to_str().unwrap()),
        );

        let outcome = engine.eval::<crate::Map>(&script);
        let child_pid = record_pid(&readiness).expect("child readiness/PID record missing");
        let child_pgid = record_field_pid(&readiness, "child-pgid")
            .expect("child readiness/process-group record missing");
        #[cfg(target_os = "linux")]
        let child_start = record_field_ticks(&readiness, "child-start")
            .expect("child readiness/start-time record missing");
        assert_pid_reaped(child_pid);
        #[cfg(target_os = "macos")]
        if scope == crate::packages::sys::ProcessScope::Managed {
            assert_eq!(
                child_pid, child_pgid,
                "managed child must own its process group"
            );
            assert_eq!(
                unsafe { libc::kill(-child_pgid, 0) },
                -1,
                "managed child group remained live"
            );
            assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
        }
        assert!(
            synchronized.load(Ordering::Acquire),
            "test scheduling adapter did not establish ready output at an expired deadline"
        );
        assert!(
            fs::read_to_string(&readiness)
                .expect("child readiness record")
                .contains("ready=1"),
            "child output acknowledgment was incomplete"
        );
        let observed = observations.load(Ordering::Acquire);
        assert_eq!(
            observed & 0b1011,
            0b1011,
            "native overlap receipt must show expired deadline, readable stdout poll, and owner closure"
        );
        #[cfg(target_os = "linux")]
        eprintln!(
            "overlap-fixture mode={name} child_pid={child_pid} child_start_ticks={child_start} child_pgid={child_pgid} child_write=acknowledged deadline=expired poll=stdout-readable overflow_observed={} reap=ESRCH owner=closed",
            observed & 0b100 != 0
        );
        #[cfg(target_os = "macos")]
        eprintln!(
            "overlap-fixture mode={name} child_pid={child_pid} child_pgid={child_pgid} child_write=acknowledged deadline=expired poll=stdout-readable overflow_observed={} reap=ESRCH owner=closed",
            observed & 0b100 != 0
        );
        let (cause, report) = match outcome {
            Ok(result) => (
                if map_bool(&result, "timed_out") {
                    "Timeout"
                } else {
                    "UnexpectedSuccess"
                },
                None,
            ),
            Err(error) => {
                let sys_error = match error.as_ref() {
                    EvalAltResult::ErrorRuntime(value, _) => value
                        .clone()
                        .try_cast::<SysError>()
                        .expect("typed process error"),
                    other => panic!("expected typed process error, got {other:?}"),
                };
                let SysError::Process { cause, report } = sys_error else {
                    panic!("expected typed process report error, got {sys_error:?}");
                };
                let label = match &cause {
                    ProcessCause::OutputLimit(_) => "OutputLimit",
                    ProcessCause::Timeout(_) => "Timeout",
                    _ => "OtherProcessCause",
                };
                (label, Some(report))
            }
        };
        assert_eq!(
            cause, "OutputLimit",
            "overflow must win over the simultaneously expired deadline"
        );
        assert_eq!(
            observations.load(Ordering::Acquire),
            0b1111,
            "ordinary supervision must observe overflow during the same expired-deadline poll step"
        );
        let report = report.expect("typed OutputLimit process report");
        assert_eq!(report.stdout_bytes(), b"x");
        assert!(!report.timed_out());
        assert!(!report.stdout_complete());
        drop(engine);
        drop(package);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn readable_output_overflow_wins_when_deadline_expires_direct_child() {
        readable_output_overflow_wins_when_run_deadline_expires_in_same_step(
            "direct",
            crate::packages::sys::ProcessScope::DirectChild,
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn readable_output_overflow_wins_when_deadline_expires_managed() {
        readable_output_overflow_wins_when_run_deadline_expires_in_same_step(
            "managed",
            crate::packages::sys::ProcessScope::Managed,
        );
    }

    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        not(feature = "no_float")
    ))]
    fn committed_child_output_limit_survives_later_stderr_overflow(
        scope: crate::packages::sys::ProcessScope,
        name: &str,
    ) {
        const LIMIT: usize = 512;
        let fixture = FixtureDir::new();
        let identity = fixture.0.join("identity");
        let stdout_ack = fixture.0.join("stdout-ack");
        let stderr_ack = fixture.0.join("stderr-ack");
        let commitment = fixture.0.join("stdout-commitment");
        let gate = fixture.0.join("stderr-gate");
        let identity_ack = fixture.0.join("identity-confirmed");
        let stderr_overflow = fixture.0.join("stderr-overflow");
        #[cfg(target_os = "linux")]
        let child_script = include_str!("../../../../tests/fixtures/sys_process_linux_child.sh");
        #[cfg(target_os = "macos")]
        let child_script =
            include_str!("../../../../tests/fixtures/sys_process_darwin_first_cause_child.sh");
        let child_script_path = fixture.0.join("child.sh");
        fs::write(&child_script_path, child_script).unwrap();
        let mut engine = Engine::new();
        #[cfg(not(feature = "unchecked"))]
        engine.set_max_string_size(LIMIT);
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .max_output(LIMIT)
                .process_scope(scope),
        )
        .unwrap();
        package.register_into_engine(&mut engine);
        schedule_first_cause_plan(
            commitment.clone(),
            gate.clone(),
            identity_ack.clone(),
            stderr_ack.clone(),
            stderr_overflow.clone(),
        );
        let script = format!(
            "spawn(\"/bin/sh\", [{}], #{{ env: #{{ \"RHAI_TEST_CHILD_MODE\": \"first-cause\", \"RHAI_FIRST_ID\": {}, \"RHAI_FIRST_OUT_ACK\": {}, \"RHAI_FIRST_ERR_ACK\": {}, \"RHAI_FIRST_GATE\": {}, \"RHAI_FIRST_IDENTITY_ACK\": {} }} }})",
            quote_rhai(child_script_path.to_str().unwrap()),
            quote_rhai(identity.to_str().unwrap()),
            quote_rhai(stdout_ack.to_str().unwrap()),
            quote_rhai(stderr_ack.to_str().unwrap()),
            quote_rhai(gate.to_str().unwrap()),
            quote_rhai(identity_ack.to_str().unwrap()),
        );
        let child = engine
            .eval::<crate::Dynamic>(&script)
            .expect("spawn real stdout/stderr fixture")
            .cast::<super::ProcessChild>();

        let identity_deadline = Instant::now() + Duration::from_secs(3);
        while !identity.exists() && Instant::now() < identity_deadline {
            thread::sleep(Duration::from_millis(2));
        }
        assert!(identity.exists(), "child identity receipt missing");
        let child_pid = record_field_pid(&identity, "child-pid").unwrap();
        let child_pgid = record_field_pid(&identity, "child-pgid").unwrap();
        #[cfg(target_os = "linux")]
        let child_start = record_field_ticks(&identity, "child-start").unwrap();
        let stderr_deadline = Instant::now() + Duration::from_secs(3);
        while !stderr_ack.exists() && Instant::now() < stderr_deadline {
            thread::sleep(Duration::from_millis(2));
        }
        assert!(
            stderr_ack.exists(),
            "child must reach the post-stderr identity gate"
        );
        #[cfg(target_os = "linux")]
        let proc_stat = fs::read_to_string(format!("/proc/{child_pid}/stat"))
            .expect("fixture must remain live at its post-stderr identity gate");
        #[cfg(target_os = "linux")]
        let close = proc_stat.rfind(')').expect("proc stat comm terminator");
        #[cfg(target_os = "linux")]
        let fields = proc_stat[close + 2..]
            .split_whitespace()
            .collect::<Vec<_>>();
        #[cfg(target_os = "linux")]
        assert!(fields.len() >= 20, "malformed child proc stat fields");
        #[cfg(target_os = "linux")]
        assert_eq!(
            fields[2].parse::<i32>().unwrap(),
            child_pgid,
            "child PGID changed"
        );
        #[cfg(target_os = "linux")]
        assert_eq!(
            fields[19].parse::<u64>().unwrap(),
            child_start,
            "child start ticks changed"
        );
        #[cfg(target_os = "linux")]
        assert_ne!(
            fields[0], "Z",
            "child must remain live at the identity gate"
        );
        #[cfg(target_os = "linux")]
        let observed_cmdline = fs::read(format!("/proc/{child_pid}/cmdline"))
            .expect("read live fixture command line independently");
        #[cfg(target_os = "macos")]
        let child_start = {
            let read_identity = || {
                let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
                let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
                // SAFETY: libproc receives a correctly sized writable buffer; the
                // structure is read only after the complete byte count is returned.
                let received = unsafe {
                    libc::proc_pidinfo(
                        child_pid,
                        libc::PROC_PIDTBSDINFO,
                        0,
                        info.as_mut_ptr().cast(),
                        size,
                    )
                };
                assert_eq!(
                    received,
                    size,
                    "live child proc_pidinfo read failed: {}",
                    io::Error::last_os_error()
                );
                // SAFETY: the successful call initialized the complete structure.
                unsafe { info.assume_init() }
            };
            let first = read_identity();
            let second = read_identity();
            assert_eq!(first.pbi_pid, child_pid as u32, "Darwin child PID changed");
            assert_eq!(
                first.pbi_ppid,
                std::process::id(),
                "Darwin child parent changed"
            );
            assert_eq!(
                first.pbi_pgid, child_pgid as u32,
                "Darwin child group changed"
            );
            assert_ne!(
                first.pbi_status,
                libc::SZOMB,
                "Darwin child is a zombie at its identity gate"
            );
            assert_eq!(
                (first.pbi_start_tvsec, first.pbi_start_tvusec),
                (second.pbi_start_tvsec, second.pbi_start_tvusec),
                "Darwin child start identity changed"
            );
            let pid_arg = child_pid.to_string();
            let output = Command::new("/bin/ps")
                .args(["-ww", "-o", "command=", "-p", &pid_arg])
                .output()
                .expect("read live Darwin child command");
            assert!(
                output.status.success(),
                "Darwin child command read failed: {output:?}"
            );
            let command = String::from_utf8(output.stdout).expect("Darwin child command is UTF-8");
            assert!(
                command.contains(child_script_path.to_str().unwrap()),
                "Darwin child command did not contain the owned fixture path: {command:?}"
            );
            format!("{}:{}", first.pbi_start_tvsec, first.pbi_start_tvusec)
        };
        if scope == crate::packages::sys::ProcessScope::Managed {
            assert_eq!(
                child_pid, child_pgid,
                "Managed child must own its process group"
            );
        }
        fs::write(&identity_ack, b"parent-confirmed-live-child-identity\n").unwrap();

        let first = public_child_error(&engine, child.clone(), "wait");
        let cloned_wait = public_child_error(&engine, child.clone(), "wait");
        let polled = public_child_error(&engine, child.clone(), "try_wait");
        let mut kill_scope = crate::Scope::new();
        kill_scope.push_dynamic("child", crate::Dynamic::from(child.clone()));
        engine
            .eval_with_scope::<crate::Dynamic>(&mut kill_scope, "child.kill()")
            .expect("public kill after completion remains harmless");
        let after_kill = public_child_error(&engine, child, "try_wait");

        // Public wait is terminal only after real reap and Managed group closure.
        assert_pid_reaped(child_pid);
        if scope == crate::packages::sys::ProcessScope::Managed {
            #[cfg(target_os = "linux")]
            assert_managed_group_absent(child_pgid);
            #[cfg(target_os = "macos")]
            {
                // SAFETY: the negative ID names only the group created for this owned child.
                assert_eq!(
                    unsafe { libc::kill(-child_pgid, 0) },
                    -1,
                    "managed Darwin group is still present"
                );
                assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
            }
        }
        assert!(stdout_ack.exists(), "child stdout acknowledgement missing");
        assert!(stderr_ack.exists(), "child stderr acknowledgement missing");
        assert!(
            identity_ack.exists(),
            "parent identity acknowledgement missing"
        );
        assert!(commitment.exists(), "stdout commitment observation missing");
        assert!(
            stderr_overflow.exists(),
            "ordinary stderr overflow not observed"
        );
        assert_eq!(
            fs::read(&stdout_ack).unwrap(),
            b"child-stdout-write-acknowledged\n"
        );
        assert_eq!(
            fs::read(&stderr_ack).unwrap(),
            b"child-stderr-write-acknowledged\n"
        );
        assert_eq!(
            fs::read(&identity_ack).unwrap(),
            b"parent-confirmed-live-child-identity\n"
        );
        assert_eq!(
            fs::read(&commitment).unwrap(),
            b"stdout-output-limit-committed\n"
        );
        assert_eq!(
            fs::read(&stderr_overflow).unwrap(),
            b"stderr-output-limit-observed\n"
        );
        assert_eq!(
            fs::read(commitment.with_extension("stderr-wait")).unwrap(),
            b"acknowledged\n",
            "test adapter released stderr only after its child acknowledgement"
        );
        assert_eq!(
            fs::read(commitment.with_extension("identity-wait")).unwrap(),
            b"acknowledged\n",
            "test adapter must wait for the main test's live-child identity readback"
        );
        #[cfg(target_os = "linux")]
        let mut expected_cmdline = b"/bin/sh\0".to_vec();
        #[cfg(target_os = "linux")]
        expected_cmdline.extend_from_slice(child_script_path.as_os_str().as_bytes());
        #[cfg(target_os = "linux")]
        expected_cmdline.push(0);
        #[cfg(target_os = "linux")]
        assert_eq!(
            observed_cmdline, expected_cmdline,
            "observed child argv differs from checked spawn argv"
        );
        println!(
            "first-cause mode={name} child_pid={child_pid} child_start={child_start} child_pgid={child_pgid} expected_program=/bin/sh child_command_observed=true child_cmdline_exact={} identity_confirmed=true identity_gate_released=true identity_wait=acknowledged stdout_write=acknowledged stdout_committed=true stderr_write=acknowledged stderr_overflow=observed reap=ESRCH group_closed={}",
            cfg!(target_os = "linux"),
            scope == crate::packages::sys::ProcessScope::Managed
        );

        assert_eq!(
            first, cloned_wait,
            "clone wait changed the full cause/report"
        );
        assert_eq!(first, polled, "try_wait changed the full cause/report");
        assert_eq!(
            first, after_kill,
            "public kill changed the terminal cause/report"
        );
        let SysError::Process { cause, report } = &first else {
            panic!("expected public process cause/report, got {first:?}");
        };
        assert_eq!(
            cause,
            &ProcessCause::OutputLimit(format!(
                "stdout for `/bin/sh` exceeded max_output of {LIMIT} bytes"
            )),
            "the first committed stdout overflow must remain the public cause"
        );
        assert_eq!(report.stdout_bytes(), &[0xff; LIMIT]);
        assert_eq!(report.stderr_bytes(), &[0xfe; LIMIT]);
        assert!(
            report.stdout_complete() && report.stderr_complete(),
            "the capped child exited and both captured streams reached EOF before wait returned"
        );
        assert!(report.cleanup_diagnostics().is_empty());
        if std::env::var("RHAI_FIRST_CAUSE_WRONG_EXPECTATION")
            .ok()
            .as_deref()
            == Some(name)
        {
            assert_eq!(
                cause,
                &ProcessCause::OutputLimit("stderr was deliberately expected first".into()),
                "deliberately wrong first committed cause"
            );
        }
        drop(engine);
        drop(package);
    }

    fn public_child_error(
        engine: &Engine,
        child: super::ProcessChild,
        operation: &str,
    ) -> SysError {
        let mut scope = crate::Scope::new();
        scope.push_dynamic("child", crate::Dynamic::from(child));
        let error = engine
            .eval_with_scope::<crate::Dynamic>(&mut scope, &format!("child.{operation}()"))
            .expect_err("terminal process error must be public");
        match error.as_ref() {
            EvalAltResult::ErrorRuntime(value, _) => value
                .clone()
                .try_cast::<SysError>()
                .expect("typed public process error"),
            other => panic!("expected typed process error, got {other:?}"),
        }
    }

    #[cfg(all(target_os = "linux", not(feature = "no_float")))]
    fn assert_managed_group_absent(pgid: i32) {
        let entries = fs::read_dir("/proc").expect("read procfs for exact process-group readback");
        for entry in entries.flatten() {
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|s| s.parse::<i32>().ok())
            else {
                continue;
            };
            let Ok(stat) = fs::read_to_string(entry.path().join("stat")) else {
                continue;
            };
            let Some(fields) = stat
                .rsplit_once(')')
                .map(|(_, tail)| tail.split_whitespace())
            else {
                continue;
            };
            if fields
                .skip(2)
                .next()
                .and_then(|field| field.parse::<i32>().ok())
                == Some(pgid)
            {
                panic!("managed process group {pgid} still contains pid {pid}");
            }
        }
    }

    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        not(feature = "no_float")
    ))]
    #[test]
    fn committed_stdout_cause_survives_stderr_overflow_direct_child() {
        committed_child_output_limit_survives_later_stderr_overflow(
            crate::packages::sys::ProcessScope::DirectChild,
            "direct",
        );
    }

    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        not(feature = "no_float")
    ))]
    #[test]
    fn committed_stdout_cause_survives_stderr_overflow_managed() {
        committed_child_output_limit_survives_later_stderr_overflow(
            crate::packages::sys::ProcessScope::Managed,
            "managed",
        );
    }

    fn wait_for_pid_reaped(pid: i32) {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            // SAFETY: signal zero queries only the exact PID from this fixture's atomic record.
            if unsafe { libc::kill(pid, 0) } == -1
                && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "recorded child {pid} was not reaped"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn quote_rhai(value: &str) -> String {
        format!(
            "\"{}\"",
            value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\r', "\\r")
                .replace('\n', "\\n")
                .replace('\t', "\\t")
        )
    }

    #[cfg(not(feature = "no_float"))]
    fn run_inner_retained_owner_case(cause_mode: &str) {
        let output_first = match cause_mode {
            "timeout" => false,
            "output" => true,
            other => panic!("unknown kill-refusal cause mode: {other}"),
        };
        let record = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RECORD").unwrap());
        let returned = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RETURNED").unwrap());
        let release = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RELEASE").unwrap());
        let retired = refuse_kill_for_next_execution();
        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .max_output(1024),
        )
        .unwrap();
        package.register_into_engine(&mut engine);

        let output = if output_first {
            "i=0; while [ \"$i\" -lt 1025 ]; do printf x; i=$((i + 1)); done; "
        } else {
            ""
        };
        let shell = format!(
            "tmp=\"$RHAI_TEST_OWNER_RECORD.tmp\"; printf 'child-pid=%s child-ready=1\\n' \"$$\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_OWNER_RECORD\"; {output}IFS= read -r value < \"$RHAI_TEST_OWNER_RELEASE\""
        );
        let timeout = if output_first { "2.0" } else { "0.1" };
        let script = format!(
            "run(\"/bin/sh\", #{{ stdin: {}, timeout: {timeout}, max_output: 1024, env: #{{ \"RHAI_TEST_OWNER_RECORD\": {}, \"RHAI_TEST_OWNER_RELEASE\": {} }} }})",
            quote_rhai(&shell),
            quote_rhai(record.to_str().unwrap()),
            quote_rhai(release.to_str().unwrap()),
        );
        let started = Instant::now();
        let result = engine.eval::<crate::Map>(&script);
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "public run blocked after termination refusal instead of returning boundedly"
        );
        let marker_tmp = returned.with_extension("tmp");
        fs::write(&marker_tmp, b"public-returned\n").unwrap();
        fs::rename(&marker_tmp, &returned).unwrap();
        let record_deadline = Instant::now() + Duration::from_secs(1);
        let child_pid = loop {
            if record.exists() {
                break record_pid(&record).unwrap();
            }
            assert!(
                Instant::now() < record_deadline,
                "child readiness record missing"
            );
            thread::sleep(Duration::from_millis(5));
        };
        let error =
            result.expect_err("primary cause with refused termination must return an error");
        let sys_error = match error.as_ref() {
            EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast::<SysError>().unwrap(),
            other => panic!("expected SysError::Process, got {other:?}"),
        };
        let (cause_snapshot, report_snapshot) = match &sys_error {
            SysError::Process { cause, report } => {
                if output_first {
                    assert!(
                        matches!(cause, ProcessCause::OutputLimit(_)),
                        "output limit must remain primary after kill refusal: {cause:?}"
                    );
                } else {
                    assert!(matches!(cause, ProcessCause::Timeout(_)));
                }
                (cause.clone(), report.clone())
            }
            other => panic!("expected process error, got {other:?}"),
        };
        assert!(
            !report_snapshot.timed_out(),
            "cleanup refusal cannot certify timeout completion"
        );
        assert!(!report_snapshot.stdout_complete() && !report_snapshot.stderr_complete());
        if output_first {
            assert_eq!(
                report_snapshot.stdout_bytes(),
                &[b'x'; 1024],
                "primary overflow prefix changed during kill refusal"
            );
            assert!(report_snapshot.stderr_bytes().is_empty());
        }
        assert!(report_snapshot
            .cleanup_diagnostics()
            .iter()
            .any(|diagnostic| diagnostic
                .message()
                .contains("injected one-shot termination refusal")));
        assert!(
            !retired.load(Ordering::Acquire),
            "owner retired while its child was live"
        );

        drop(error);
        drop(engine);
        drop(package);
        assert_pid_alive(child_pid);
        assert!(
            !retired.load(Ordering::Acquire),
            "package drop discarded retained custody"
        );

        release_fifo(&release).unwrap();
        let cleanup_deadline = Instant::now() + Duration::from_secs(3);
        while !retired.load(Ordering::Acquire) && Instant::now() < cleanup_deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            retired.load(Ordering::Acquire),
            "retained owner did not retire after reap"
        );
        assert_pid_reaped(child_pid);
        match &sys_error {
            SysError::Process { cause, report } => {
                assert_eq!(
                    cause, &cause_snapshot,
                    "primary cause changed after cleanup"
                );
                assert_eq!(
                    report, &report_snapshot,
                    "published report changed after cleanup"
                );
            }
            other => panic!("primary error changed after cleanup: {other:?}"),
        }
        println!("retained-owner-kill mode={cause_mode} child_pid={child_pid} cause={} reap=ESRCH report_frozen=true", sys_error.kind());
        if std::env::var("RHAI_PRIMARY_KILL_WRONG_EXPECTATION")
            .ok()
            .as_deref()
            == Some(cause_mode)
        {
            let wrong_kind = if output_first {
                "Timeout"
            } else {
                "OutputLimit"
            };
            assert_eq!(
                sys_error.kind(),
                wrong_kind,
                "deliberately wrong primary cause after secondary kill refusal"
            );
        }
        drop(sys_error);
    }

    fn run_inner_wait_failure_case(cause_mode: &str, managed: bool) {
        let output_first = match cause_mode {
            "timeout" => false,
            "output" => true,
            other => panic!("unknown wait-failure cause mode: {other}"),
        };
        let record = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RECORD").unwrap());
        let returned = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RETURNED").unwrap());
        let release = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RELEASE").unwrap());
        let ack = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_ACK").unwrap());
        let skip_ack =
            managed && std::env::var("RHAI_TEST_OWNER_SKIP_ACK").ok().as_deref() == Some("1");
        let (retired, service_gate) = fail_cleanup_wait_for_next_execution();
        struct ReleaseServiceGate(Arc<AtomicBool>);
        impl Drop for ReleaseServiceGate {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Release);
            }
        }
        let _release_service_gate = ReleaseServiceGate(Arc::clone(&service_gate));
        let mut engine = Engine::new();
        let mut config = SysConfig::default()
            .programs(ProgramPolicy::Any)
            .max_output(1024);
        if managed {
            config = config.process_scope(ProcessScope::Managed);
        }
        let package = SysPackage::new(config).unwrap();
        package.register_into_engine(&mut engine);

        let identity_observer = managed.then(|| {
            let record = record.clone();
            let ack = ack.clone();
            thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(2);
                let pid = loop {
                    if let Ok(pid) = record_pid(&record) {
                        break pid;
                    }
                    assert!(
                        Instant::now() < deadline,
                        "managed child readiness record missing"
                    );
                    thread::sleep(Duration::from_millis(2));
                };
                // SAFETY: this is a read-only query of the exact child PID from its own record.
                let group = unsafe { libc::getpgid(pid) };
                assert_eq!(
                    group, pid,
                    "managed child did not lead its own process group"
                );
                // SAFETY: this is a read-only query of the test host's group.
                assert_ne!(
                    group,
                    unsafe { libc::getpgrp() },
                    "managed group selected the host group"
                );
                if !skip_ack {
                    let temporary = ack.with_extension("tmp");
                    fs::write(&temporary, b"native child identity validated\n").unwrap();
                    fs::rename(&temporary, &ack).unwrap();
                }
                (pid, group)
            })
        });
        let output = if output_first {
            "i=0; while [ \"$i\" -lt 1025 ]; do printf x; i=$((i + 1)); done; "
        } else {
            ""
        };
        let before_output = if managed {
            "ack_wait=0; while [ ! -f \"$RHAI_TEST_OWNER_ACK\" ]; do ack_wait=$((ack_wait + 1)); [ \"$ack_wait\" -lt 50 ] || exit 92; sleep 0.01; done; "
        } else {
            ""
        };
        let shell = format!(
            "tmp=\"$RHAI_TEST_OWNER_RECORD.tmp\"; printf 'child-pid=%s child-ready=1\\n' \"$$\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_OWNER_RECORD\"; {before_output}{output}IFS= read -r value < \"$RHAI_TEST_OWNER_RELEASE\""
        );
        let timeout = if managed {
            if cfg!(feature = "no_float") {
                "3"
            } else {
                "3.0"
            }
        } else if output_first {
            "2.0"
        } else {
            "0.1"
        };
        let script = format!(
            "run(\"/bin/sh\", #{{ stdin: {}, timeout: {timeout}, max_output: 1024, env: #{{ \"RHAI_TEST_OWNER_RECORD\": {}, \"RHAI_TEST_OWNER_RELEASE\": {}, \"RHAI_TEST_OWNER_ACK\": {} }} }})",
            quote_rhai(&shell),
            quote_rhai(record.to_str().unwrap()),
            quote_rhai(release.to_str().unwrap()),
            quote_rhai(ack.to_str().unwrap()),
        );
        let started = Instant::now();
        let result = engine.eval::<crate::Map>(&script);
        let observed_group = identity_observer.map(|observer| {
            observer
                .join()
                .expect("native managed identity observer completed")
        });
        assert!(
            started.elapsed() < Duration::from_secs(if skip_ack { 3 } else { 2 }),
            "public run blocked after a non-consuming wait failure or missing identity ACK"
        );
        let marker_tmp = returned.with_extension("tmp");
        fs::write(&marker_tmp, b"public-returned\n").unwrap();
        fs::rename(&marker_tmp, &returned).unwrap();
        let record_deadline = Instant::now() + Duration::from_secs(1);
        let child_pid = loop {
            if record.exists() {
                break record_pid(&record).unwrap();
            }
            assert!(
                Instant::now() < record_deadline,
                "child readiness record missing"
            );
            thread::sleep(Duration::from_millis(5));
        };
        if let Some((observed_pid, group)) = observed_group {
            assert_eq!(
                child_pid, observed_pid,
                "post-return record changed child identity"
            );
            println!("retained-owner-wait managed=true child_pid={child_pid} pgid={group} native_identity_before_trigger=true");
        }
        if skip_ack {
            let (_, group) = observed_group.expect("managed fallback has a native group");
            assert_pid_reaped(child_pid);
            // SAFETY: signal zero only queries the child-led group observed before its exit.
            assert_eq!(unsafe { libc::kill(-group, 0) }, -1);
            assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
            let map = result.expect("missing identity ACK must exit before the public deadline");
            assert_eq!(map_int(&map, "code"), 92, "bounded missing-ACK exit code");
            assert!(
                !map_bool(&map, "timed_out"),
                "missing ACK must not consume the public deadline"
            );
            println!("managed-ack-fallback child_pid={child_pid} group={group} code=92 timed_out=false reap=ESRCH");
            if std::env::var_os("RHAI_MANAGED_ACK_WRONG_EXPECTATION").is_some() {
                assert_eq!(
                    map_int(&map, "code"),
                    93,
                    "deliberately wrong bounded ACK-fallback expectation"
                );
            }
            drop(engine);
            drop(package);
            return;
        }
        let error = result.expect_err("primary cause must return an incomplete-cleanup error");
        let sys_error = match error.as_ref() {
            EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast::<SysError>().unwrap(),
            other => panic!("expected SysError::Process, got {other:?}"),
        };
        let (cause_snapshot, report_snapshot) = match &sys_error {
            SysError::Process { cause, report } => {
                if output_first {
                    assert!(
                        matches!(cause, ProcessCause::OutputLimit(_)),
                        "output limit must remain primary after cleanup failure: {cause:?}"
                    );
                } else {
                    assert!(matches!(cause, ProcessCause::Timeout(_)));
                }
                (cause.clone(), report.clone())
            }
            other => panic!("expected timeout process error, got {other:?}"),
        };
        assert!(
            report_snapshot.exit_code().is_none() && report_snapshot.exit_signal().is_none(),
            "non-consuming wait failure must publish an unavailable exit snapshot"
        );
        assert!(!report_snapshot.timed_out());
        assert!(!report_snapshot.stdout_complete() && !report_snapshot.stderr_complete());
        if output_first {
            assert_eq!(
                report_snapshot.stdout_bytes(),
                &[b'x'; 1024],
                "primary overflow prefix changed during cleanup failure"
            );
            assert!(report_snapshot.stderr_bytes().is_empty());
        }
        assert!(report_snapshot
            .cleanup_diagnostics()
            .iter()
            .any(|diagnostic| {
                diagnostic.operation() == "reap child"
                    && diagnostic
                        .message()
                        .contains("injected non-consuming cleanup wait failure")
            }));
        assert!(
            !retired.load(Ordering::Acquire),
            "owner retired before service observation"
        );

        println!(
            "retained-owner-wait mode={cause_mode} child_record={} pid={child_pid}",
            record.display()
        );
        assert_pid_alive(child_pid);
        service_gate.store(true, Ordering::Release);
        let cleanup_deadline = Instant::now() + Duration::from_secs(3);
        while !retired.load(Ordering::Acquire) && Instant::now() < cleanup_deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            retired.load(Ordering::Acquire),
            "service did not reap and retire the child"
        );
        assert_pid_reaped(child_pid);
        if let Some((_, group)) = observed_group {
            // SAFETY: signal zero only queries the exact child-led group observed before output.
            assert_eq!(unsafe { libc::kill(-group, 0) }, -1);
            assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
            println!("retained-owner-wait managed=true group={group} reap=ESRCH");
        }
        match &sys_error {
            SysError::Process { cause, report } => {
                assert_eq!(
                    cause, &cause_snapshot,
                    "primary cause changed after cleanup"
                );
                assert_eq!(
                    report, &report_snapshot,
                    "published report changed after cleanup"
                );
            }
            other => panic!("primary error changed after cleanup: {other:?}"),
        }
        println!("retained-owner-wait mode={cause_mode} child_pid={child_pid} cause={} reap=ESRCH report_frozen=true", sys_error.kind());
        if std::env::var("RHAI_PRIMARY_CLEANUP_WRONG_EXPECTATION")
            .ok()
            .as_deref()
            == Some(cause_mode)
        {
            let wrong_kind = if output_first {
                "Timeout"
            } else {
                "OutputLimit"
            };
            assert_eq!(
                sys_error.kind(),
                wrong_kind,
                "deliberately wrong primary cause after secondary cleanup failure"
            );
        }
        drop(error);
        drop(sys_error);
        drop(engine);
        drop(package);
    }

    #[cfg(not(feature = "no_float"))]
    #[test]
    fn echild_quarantine_performs_no_later_numeric_child_operations() {
        const CHILD_ROLE: &str = "RHAI_TEST_OWNER_ECHILD_CHILD_ROLE";
        const TEST_NAME: &str = "packages::sys::process::unix::tests::echild_quarantine_performs_no_later_numeric_child_operations";

        if std::env::var_os(CHILD_ROLE).is_some() {
            run_inner_echild_quarantine_case("timeout");
            return;
        }

        echild_quarantine_contract(TEST_NAME, "timeout");
    }

    #[cfg(not(feature = "no_float"))]
    #[test]
    fn echild_quarantine_preserves_output_limit_primary() {
        const CHILD_ROLE: &str = "RHAI_TEST_OWNER_ECHILD_CHILD_ROLE";
        const TEST_NAME: &str =
            "packages::sys::process::unix::tests::echild_quarantine_preserves_output_limit_primary";

        if std::env::var_os(CHILD_ROLE).is_some() {
            run_inner_echild_quarantine_case("output");
            return;
        }

        echild_quarantine_contract(TEST_NAME, "output");
    }

    #[cfg(not(feature = "no_float"))]
    fn echild_quarantine_contract(test_name: &str, cause_mode: &str) {
        let fixture = FixtureDir::new();
        let record = fixture.0.join("child-record");
        let returned = fixture.0.join("public-returned");
        let cause_record = fixture.0.join("cause-result");
        let release = fixture.0.join("release.fifo");
        create_fifo(&release);
        let nested = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test_name, "--nocapture"])
            .env("RHAI_TEST_OWNER_ECHILD_CHILD_ROLE", "inner")
            .env("RHAI_TEST_OWNER_RECORD", &record)
            .env("RHAI_TEST_OWNER_RETURNED", &returned)
            .env("RHAI_TEST_OWNER_RELEASE", &release)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut nested = NestedTestChild {
            child: nested,
            release: release.clone(),
            setup_gate: None,
        };
        let started = Instant::now();
        let mut watchdog_released_fixture = false;
        let status = loop {
            if let Some(status) = nested.try_wait().unwrap() {
                break status;
            }
            if started.elapsed() >= Duration::from_secs(3)
                && !returned.exists()
                && !watchdog_released_fixture
            {
                assert!(
                    record.exists(),
                    "nested test did not publish child readiness"
                );
                release_fifo(&release).unwrap();
                watchdog_released_fixture = true;
            }
            if started.elapsed() >= Duration::from_secs(8) {
                panic!("nested ECHILD {cause_mode} quarantine test exceeded its external watchdog");
            }
            thread::sleep(Duration::from_millis(10));
        };
        if record.exists() {
            let pid = record_pid(&record).unwrap();
            println!(
                "echild-quarantine child_record={} pid={pid}",
                record.display()
            );
            wait_for_pid_reaped(pid);
            println!("echild-quarantine child_pid={pid} reap=ESRCH");
        }
        assert!(
            !watchdog_released_fixture,
            "external watchdog had to release the child"
        );
        assert!(
            status.success(),
            "nested {cause_mode} quarantine contract failed: {status}"
        );
        let observed = fs::read_to_string(&cause_record)
            .expect("public cause record after exact child cleanup");
        let expected = if cause_mode == "output" {
            "OutputLimit"
        } else {
            "Timeout"
        };
        assert_eq!(
            observed,
            format!("cause={expected}\n"),
            "first committed public cause changed"
        );
        println!("echild-quarantine cause_mode={cause_mode} cause={expected} child=ESRCH");
        if std::env::var("RHAI_ECHILD_PRIMARY_WRONG_EXPECTATION")
            .ok()
            .as_deref()
            == Some(cause_mode)
        {
            assert_eq!(
                observed, "cause=Timeout\n",
                "deliberately wrong first-cause expectation after exact cleanup"
            );
        }
    }

    #[cfg(not(feature = "no_float"))]
    fn run_inner_echild_quarantine_case(cause_mode: &str) {
        let output_first = match cause_mode {
            "timeout" => false,
            "output" => true,
            other => panic!("unknown ECHILD cause mode: {other}"),
        };
        let record = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RECORD").unwrap());
        let returned = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RETURNED").unwrap());
        let release = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RELEASE").unwrap());
        let (retired, service_gate, numeric_operations, quarantine_observations) =
            fail_cleanup_wait_echild_for_next_execution();
        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .max_output(1024),
        )
        .unwrap();
        package.register_into_engine(&mut engine);
        let output = if output_first {
            "i=0; while [ \"$i\" -lt 1025 ]; do printf x; i=$((i + 1)); done; "
        } else {
            ""
        };
        let shell = format!(
            "tmp=\"$RHAI_TEST_OWNER_RECORD.tmp\"; printf 'child-pid=%s child-ready=1\\n' \"$$\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_OWNER_RECORD\"; {output}IFS= read -r value < \"$RHAI_TEST_OWNER_RELEASE\""
        );
        let timeout = if output_first { "2.0" } else { "0.1" };
        let script = format!(
            "run(\"/bin/sh\", #{{ stdin: {}, timeout: {timeout}, max_output: 1024, env: #{{ \"RHAI_TEST_OWNER_RECORD\": {}, \"RHAI_TEST_OWNER_RELEASE\": {} }} }})",
            quote_rhai(&shell),
            quote_rhai(record.to_str().unwrap()),
            quote_rhai(release.to_str().unwrap()),
        );
        let result = engine.eval::<crate::Map>(&script);
        let marker_tmp = returned.with_extension("tmp");
        fs::write(&marker_tmp, b"public-returned\n").unwrap();
        fs::rename(&marker_tmp, &returned).unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        let child_pid = loop {
            if record.exists() {
                break record_pid(&record).unwrap();
            }
            assert!(Instant::now() < deadline, "child readiness record missing");
            thread::sleep(Duration::from_millis(5));
        };
        let error = result.expect_err("injected ECHILD must return incomplete process cleanup");
        let sys_error = match error.as_ref() {
            EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast::<SysError>().unwrap(),
            other => panic!("expected SysError::Process, got {other:?}"),
        };
        let report = match &sys_error {
            SysError::Process { cause, report } => {
                if output_first {
                    assert!(
                        matches!(cause, ProcessCause::OutputLimit(_)),
                        "first output cause changed after cleanup ECHILD: {cause:?}"
                    );
                } else {
                    assert!(matches!(cause, ProcessCause::Timeout(_)));
                }
                report.clone()
            }
            other => panic!("expected {cause_mode} process error, got {other:?}"),
        };
        assert!(
            report.exit_code().is_none(),
            "injected ECHILD cannot certify a child exit code"
        );
        assert!(
            report.exit_signal().is_none(),
            "injected ECHILD cannot certify a child exit signal"
        );
        assert!(!report.stdout_complete() && !report.stderr_complete());
        if output_first {
            assert_eq!(
                report.stdout_bytes(),
                &[b'x'; 1024],
                "first committed output prefix changed after cleanup ECHILD"
            );
            assert!(report.stderr_bytes().is_empty());
        }
        assert!(
            !report.timed_out(),
            "the lost-custody report is not a completed timeout"
        );
        assert!(
            report.cleanup_diagnostics().iter().any(|diagnostic| {
                diagnostic.operation() == "reap child"
                    && diagnostic.message().contains("custody was lost")
            }),
            "the injected ECHILD must be reported as lost child custody"
        );
        assert!(
            !retired.load(Ordering::Acquire),
            "quarantined owner was retired"
        );
        let operations_at_return = numeric_operations.load(Ordering::Acquire);
        assert!(operations_at_return > 0, "no real owner seam was observed");
        let quarantine_pass_at_return = quarantine_observations.load(Ordering::Acquire);
        println!(
            "echild-quarantine cause_mode={cause_mode} fault=deterministic-cleanup-wait-ECHILD"
        );
        service_gate.store(true, Ordering::Release);
        let worker_pass_deadline = Instant::now() + Duration::from_secs(2);
        while quarantine_observations.load(Ordering::Acquire) <= quarantine_pass_at_return {
            assert!(
                Instant::now() < worker_pass_deadline,
                "cleanup worker did not acknowledge a post-quarantine traversal"
            );
            thread::sleep(Duration::from_millis(5));
        }
        println!(
            "echild-quarantine worker_passes_before={quarantine_pass_at_return} after={}",
            quarantine_observations.load(Ordering::Acquire)
        );
        assert_eq!(
            numeric_operations.load(Ordering::Acquire),
            operations_at_return,
            "quarantined child received a later numeric wait or signal operation"
        );
        assert!(
            !retired.load(Ordering::Acquire),
            "quarantined owner was retired later"
        );
        println!(
            "echild-quarantine cause_mode={cause_mode} child_pid={child_pid} operations={operations_at_return} owner=retained"
        );
        let cause_record = record.with_file_name("cause-result");
        fs::write(&cause_record, format!("cause={}\n", sys_error.kind())).unwrap();
        drop(sys_error);
        drop(engine);
        drop(package);
    }

    fn wait_failure_contract(cause_mode: &str, test_name: &str, managed: bool, skip_ack: bool) {
        const CHILD_ROLE: &str = "RHAI_TEST_OWNER_WAIT_CHILD_ROLE";

        if std::env::var_os(CHILD_ROLE).is_some() {
            run_inner_wait_failure_case(cause_mode, managed);
            return;
        }

        let fixture = FixtureDir::new();
        let record = fixture.0.join("child-record");
        let returned = fixture.0.join("public-returned");
        let release = fixture.0.join("release.fifo");
        create_fifo(&release);
        let ack = fixture.0.join("identity-ack");
        let nested = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test_name, "--nocapture"])
            .env(CHILD_ROLE, "inner")
            .env("RHAI_TEST_OWNER_RECORD", &record)
            .env("RHAI_TEST_OWNER_RETURNED", &returned)
            .env("RHAI_TEST_OWNER_RELEASE", &release)
            .env("RHAI_TEST_OWNER_ACK", &ack)
            .env("RHAI_TEST_OWNER_SKIP_ACK", if skip_ack { "1" } else { "0" })
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut nested = NestedTestChild {
            child: nested,
            release: release.clone(),
            setup_gate: None,
        };
        let started = Instant::now();
        let mut watchdog_released_fixture = false;
        let status = loop {
            if let Some(status) = nested.try_wait().unwrap() {
                break status;
            }
            if started.elapsed() >= Duration::from_secs(3)
                && !returned.exists()
                && !watchdog_released_fixture
            {
                assert!(
                    record.exists(),
                    "nested test did not publish child readiness"
                );
                let pid = record_pid(&record).unwrap();
                assert_pid_alive(pid);
                release_fifo(&release).unwrap();
                watchdog_released_fixture = true;
            }
            if started.elapsed() >= Duration::from_secs(8) {
                panic!("nested wait-failure test exceeded its external watchdog");
            }
            thread::sleep(Duration::from_millis(10));
        };
        if record.exists() {
            let pid = record_pid(&record).unwrap();
            println!(
                "retained-owner-wait mode={cause_mode} child_record={} pid={pid}",
                record.display()
            );
            wait_for_pid_reaped(pid);
            if managed {
                // SAFETY: signal zero only queries the exact child-led group recorded by the observer.
                assert_eq!(unsafe { libc::kill(-pid, 0) }, -1);
                assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
            }
            println!("retained-owner-wait mode={cause_mode} child_pid={pid} reap=ESRCH");
        }
        assert!(
            !watchdog_released_fixture,
            "external watchdog had to release the child"
        );
        assert!(
            status.success(),
            "nested incomplete-cleanup contract failed: {status}"
        );
    }

    #[cfg(not(feature = "no_float"))]
    #[test]
    fn non_consuming_cleanup_wait_failure_publishes_frozen_snapshot() {
        wait_failure_contract(
            "timeout",
            "packages::sys::process::unix::tests::non_consuming_cleanup_wait_failure_publishes_frozen_snapshot",
            false,
            false,
        );
    }

    #[cfg(not(feature = "no_float"))]
    #[test]
    fn output_limit_cause_survives_secondary_cleanup_wait_failure() {
        wait_failure_contract(
            "output",
            "packages::sys::process::unix::tests::output_limit_cause_survives_secondary_cleanup_wait_failure",
            false,
            false,
        );
    }

    #[test]
    fn managed_output_limit_survives_cleanup_wait_failure_and_closes_group() {
        wait_failure_contract(
            "output",
            "packages::sys::process::unix::tests::managed_output_limit_survives_cleanup_wait_failure_and_closes_group",
            true,
            false,
        );
    }

    #[test]
    fn managed_missing_identity_ack_exits_before_deadline_and_reaps_group() {
        wait_failure_contract(
            "output",
            "packages::sys::process::unix::tests::managed_missing_identity_ack_exits_before_deadline_and_reaps_group",
            true,
            true,
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    const MANAGED_DESC_LEADER: &str =
        "packages::sys::process::unix::tests::managed_wait_fault_descendant_leader_fixture";
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    const MANAGED_DESC_WORKER: &str =
        "packages::sys::process::unix::tests::managed_wait_fault_descendant_worker_fixture";
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    const MANAGED_DESC_LEAF: &str =
        "packages::sys::process::unix::tests::managed_wait_fault_descendant_leaf_fixture";

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn managed_desc_root() -> PathBuf {
        PathBuf::from(std::env::var_os("RHAI_MANAGED_DESC_ROOT").expect("owned descendant root"))
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn managed_desc_record(path: &Path, contents: &str) {
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temporary, contents).expect("write owned descendant record");
        fs::rename(&temporary, path).expect("publish owned descendant record");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn managed_desc_wait(path: &Path, duration: Duration) -> bool {
        let deadline = Instant::now() + duration;
        while !path.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        path.exists()
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[derive(Clone, Debug)]
    struct ManagedDescIdentity {
        pid: i32,
        parent: i32,
        group: i32,
        start_seconds: u64,
        start_micros: u64,
        state: u32,
    }

    #[cfg(target_os = "macos")]
    fn managed_desc_identity(pid: i32) -> io::Result<Option<ManagedDescIdentity>> {
        let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
        let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
        // SAFETY: libproc receives a correctly sized writable buffer; fields are read only
        // after the kernel reports that the complete structure was written.
        let received = unsafe {
            libc::proc_pidinfo(
                pid,
                libc::PROC_PIDTBSDINFO,
                0,
                info.as_mut_ptr().cast(),
                size,
            )
        };
        if received <= 0 {
            let error = io::Error::last_os_error();
            return if error.raw_os_error() == Some(libc::ESRCH) {
                Ok(None)
            } else {
                Err(error)
            };
        }
        if received != size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "short native identity",
            ));
        }
        // SAFETY: the successful call initialized all bytes of proc_bsdinfo.
        let info = unsafe { info.assume_init() };
        if info.pbi_pid != pid as u32 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "PID changed during identity read",
            ));
        }
        Ok(Some(ManagedDescIdentity {
            pid,
            parent: info.pbi_ppid as i32,
            group: info.pbi_pgid as i32,
            start_seconds: info.pbi_start_tvsec,
            start_micros: info.pbi_start_tvusec,
            state: info.pbi_status,
        }))
    }

    #[cfg(target_os = "linux")]
    fn managed_desc_identity(pid: i32) -> io::Result<Option<ManagedDescIdentity>> {
        let stat = match fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(stat) => stat,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let close = stat.rfind(')').ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "missing proc comm terminator")
        })?;
        let fields = stat[close + 2..].split_whitespace().collect::<Vec<_>>();
        if fields.len() < 20 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "short proc stat",
            ));
        }
        let parse_i32 = |field: &str| {
            field
                .parse::<i32>()
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
        };
        let start = fields[19]
            .parse::<u64>()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if start == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "zero proc start ticks",
            ));
        }
        Ok(Some(ManagedDescIdentity {
            pid,
            parent: parse_i32(fields[1])?,
            group: parse_i32(fields[2])?,
            start_seconds: start,
            start_micros: 0,
            state: u32::from(fields[0].as_bytes()[0]),
        }))
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn managed_desc_is_live(member: &ManagedDescIdentity) -> bool {
        #[cfg(target_os = "macos")]
        {
            member.state != 0 && member.state != libc::SZOMB
        }
        #[cfg(target_os = "linux")]
        {
            member.state != u32::from(b'Z') && member.state != u32::from(b'X')
        }
    }

    #[cfg(target_os = "linux")]
    fn managed_desc_reap_adopted(members: &[ManagedDescIdentity; 3]) {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut reaped = [false; 2];
        while !reaped.iter().all(|value| *value) {
            for (index, member) in members[1..].iter().enumerate() {
                if reaped[index] {
                    continue;
                }
                let mut status = 0;
                // SAFETY: this fixture-local subreaper waits only for the two exact
                // descendants whose live kernel identities were acknowledged.
                let observed = unsafe { libc::waitpid(member.pid, &mut status, libc::WNOHANG) };
                if observed == member.pid {
                    reaped[index] = true;
                    eprintln!(
                        "managed_desc_adopted_reap pid={} start={} group={} status={} exact=true",
                        member.pid, member.start_seconds, member.group, status
                    );
                } else if observed == -1 {
                    assert_eq!(
                        io::Error::last_os_error().raw_os_error(),
                        Some(libc::ECHILD),
                        "unexpected exact descendant wait error"
                    );
                } else {
                    assert_eq!(observed, 0, "unexpected descendant wait identity");
                }
            }
            assert!(
                Instant::now() < deadline,
                "the fixture subreaper did not adopt and reap exact worker/leaf"
            );
            thread::sleep(Duration::from_millis(2));
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn managed_desc_observe(root: &Path, host_pid: i32) -> [ManagedDescIdentity; 3] {
        for name in ["leader-record", "worker-record", "leaf-record"] {
            assert!(
                managed_desc_wait(&root.join(name), Duration::from_secs(4)),
                "{name} missing before managed fault trigger"
            );
        }
        let leader = record_field_pid(&root.join("leader-record"), "child-pid").unwrap();
        let worker = record_field_pid(&root.join("worker-record"), "worker-pid").unwrap();
        let leaf = record_field_pid(&root.join("leaf-record"), "leaf-pid").unwrap();
        assert_eq!(
            record_field_pid(&root.join("leader-record"), "worker").unwrap(),
            worker
        );
        assert_eq!(
            record_field_pid(&root.join("worker-record"), "leaf").unwrap(),
            leaf
        );
        let members = [leader, worker, leaf].map(|pid| {
            managed_desc_identity(pid)
                .expect("native descendant identity read")
                .expect("descendant stays present until identity ACK")
        });
        assert_eq!(members[0].parent, host_pid);
        assert_eq!(members[1].parent, leader);
        assert_eq!(members[2].parent, worker);
        assert!(members
            .iter()
            .all(|member| member.group == leader && managed_desc_is_live(member)));
        // SAFETY: read-only query of this fixture host's own process group.
        assert_ne!(leader, unsafe { libc::getpgrp() });
        for member in &members {
            let again = managed_desc_identity(member.pid)
                .unwrap()
                .expect("member remains live before ACK");
            assert_eq!(
                (
                    again.parent,
                    again.group,
                    again.start_seconds,
                    again.start_micros
                ),
                (
                    member.parent,
                    member.group,
                    member.start_seconds,
                    member.start_micros
                )
            );
            eprintln!(
                "managed_desc_pretrigger pid={} parent={} group={} start={}:{} live=true",
                member.pid, member.parent, member.group, member.start_seconds, member.start_micros
            );
        }
        managed_desc_record(
            &root.join("identity-ack"),
            "three native identities verified\n",
        );
        members
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn managed_wait_fault_descendant_leaf_fixture() {
        if std::env::var("RHAI_MANAGED_DESC_ROLE").ok().as_deref() != Some("leaf") {
            return;
        }
        let root = managed_desc_root();
        managed_desc_record(
            &root.join("leaf-record"),
            &format!("leaf-pid={}\n", std::process::id()),
        );
        assert!(
            managed_desc_wait(&root.join("release"), Duration::from_secs(15)),
            "leaf fallback release missing"
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn managed_wait_fault_descendant_worker_fixture() {
        if std::env::var("RHAI_MANAGED_DESC_ROLE").ok().as_deref() != Some("worker") {
            return;
        }
        let root = managed_desc_root();
        let mut leaf = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", MANAGED_DESC_LEAF, "--nocapture", "--quiet"])
            .env_clear()
            .env("RHAI_MANAGED_DESC_ROLE", "leaf")
            .env("RHAI_MANAGED_DESC_ROOT", &root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start fixture leaf");
        managed_desc_record(
            &root.join("worker-record"),
            &format!("worker-pid={} leaf={}\n", std::process::id(), leaf.id()),
        );
        assert!(
            managed_desc_wait(&root.join("release"), Duration::from_secs(15)),
            "worker fallback release missing"
        );
        leaf.wait()
            .expect("reap exact fixture leaf after fallback release");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn managed_wait_fault_descendant_leader_fixture() {
        if std::env::var("RHAI_MANAGED_DESC_ROLE").ok().as_deref() != Some("leader") {
            return;
        }
        let root = managed_desc_root();
        let mut worker = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", MANAGED_DESC_WORKER, "--nocapture", "--quiet"])
            .env_clear()
            .env("RHAI_MANAGED_DESC_ROLE", "worker")
            .env("RHAI_MANAGED_DESC_ROOT", &root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start fixture worker");
        if !managed_desc_wait(&root.join("worker-record"), Duration::from_secs(4))
            || !managed_desc_wait(&root.join("leaf-record"), Duration::from_secs(4))
        {
            fs::write(root.join("release"), b"fixture readiness fallback\n").unwrap();
            worker.wait().expect("reap worker after readiness fallback");
            panic!("managed descendants were not ready");
        }
        managed_desc_record(
            &root.join("leader-record"),
            &format!("child-pid={} worker={}\n", std::process::id(), worker.id()),
        );
        if !managed_desc_wait(&root.join("identity-ack"), Duration::from_secs(5)) {
            fs::write(root.join("release"), b"identity fallback\n").unwrap();
            worker
                .wait()
                .expect("reap worker after missing identity ACK");
            return;
        }
        let timeout_mode =
            std::env::var("RHAI_MANAGED_DESC_CAUSE").ok().as_deref() == Some("timeout");
        if timeout_mode {
            std::io::stdout()
                .write_all(b"T")
                .expect("write real partial output before deadline");
        } else {
            std::io::stdout()
                .write_all(&vec![b'X'; 8192])
                .expect("write real output overflow");
        }
        std::io::stdout().flush().unwrap();
        assert!(
            managed_desc_wait(&root.join("release"), Duration::from_secs(15)),
            "leader fallback release missing"
        );
        worker.wait().expect("reap worker after fallback release");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn managed_wait_fault_closes_descendants(cause_mode: &str, test_name: &str) {
        let timeout_mode = match cause_mode {
            "timeout" => true,
            "output" => false,
            other => panic!("unknown managed descendant cause mode: {other}"),
        };
        if std::env::var("RHAI_MANAGED_DESC_CONTROLLER")
            .ok()
            .as_deref()
            == Some("inner")
        {
            let root = managed_desc_root();
            #[cfg(target_os = "linux")]
            {
                // SAFETY: this changes only the fresh fixture-host process. It allows
                // exact worker/leaf waits after their parents die, without depending
                // on the machine's PID 1 to reap adopted zombies.
                assert_eq!(
                    unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) },
                    0
                );
            }
            let (retired, service_gate) = fail_cleanup_wait_for_next_execution();
            struct ReleaseGate(Arc<AtomicBool>);
            impl Drop for ReleaseGate {
                fn drop(&mut self) {
                    self.0.store(true, Ordering::Release);
                }
            }
            let _gate = ReleaseGate(Arc::clone(&service_gate));
            let executable = std::env::current_exe()
                .unwrap()
                .to_string_lossy()
                .to_string();
            #[cfg(feature = "no_index")]
            let program = {
                let wrapper = root.join("leader-wrapper.sh");
                let shell_quote = |value: &str| format!("'{}'", value.replace('\'', "'\\''"));
                let contents = format!(
                    "#!/bin/sh\nexec {} --exact {} --nocapture --quiet\n",
                    shell_quote(&executable),
                    shell_quote(MANAGED_DESC_LEADER)
                );
                fs::write(&wrapper, contents).expect("write owned scalar-run wrapper");
                fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700))
                    .expect("make owned scalar-run wrapper executable");
                wrapper.to_str().unwrap().to_string()
            };
            #[cfg(not(feature = "no_index"))]
            let program = executable;
            let mut engine = Engine::new();
            let package = SysPackage::new(
                SysConfig::default()
                    .programs(ProgramPolicy::AllowList(vec![program.clone()]))
                    .process_scope(ProcessScope::Managed)
                    .max_output(4096),
            )
            .unwrap();
            package.register_into_engine(&mut engine);
            let root_literal = quote_rhai(root.to_str().unwrap());
            let timeout = if cfg!(feature = "no_float") {
                if timeout_mode {
                    "2"
                } else {
                    "6"
                }
            } else {
                if timeout_mode {
                    "2.0"
                } else {
                    "6.0"
                }
            };
            let options = format!(
                "#{{ env_clear: true, env: #{{ \"RHAI_MANAGED_DESC_ROLE\": \"leader\", \"RHAI_MANAGED_DESC_ROOT\": {root_literal}, \"RHAI_MANAGED_DESC_CAUSE\": \"{cause_mode}\" }}, timeout: {timeout}, max_output: 4096 }}"
            );
            #[cfg(feature = "no_index")]
            let script = format!("run({}, {options})", quote_rhai(&program));
            #[cfg(not(feature = "no_index"))]
            let script = format!(
                "run({}, [\"--exact\", {}, \"--nocapture\", \"--quiet\"], {options})",
                quote_rhai(&program),
                quote_rhai(MANAGED_DESC_LEADER)
            );
            let host_pid = std::process::id() as i32;
            let observer_root = root.clone();
            let observer = thread::spawn(move || managed_desc_observe(&observer_root, host_pid));
            let started = Instant::now();
            let result = engine.eval::<crate::Map>(&script);
            let members = observer
                .join()
                .expect("native descendant observer completed");
            fs::write(root.join("api-returned"), b"public run returned\n").unwrap();
            let error = result.expect_err("injected wait fault after cancellation must error");
            let sys_error = match error.as_ref() {
                EvalAltResult::ErrorRuntime(value, _) => {
                    value.clone().try_cast::<SysError>().unwrap()
                }
                other => panic!("expected typed process error, got {other:?}"),
            };
            let (cause, report) = match &sys_error {
                SysError::Process { cause, report } => (cause.clone(), report.clone()),
                other => panic!("expected process report, got {other:?}"),
            };
            let owner_retained_at_return = !retired.load(Ordering::Acquire);
            service_gate.store(true, Ordering::Release);
            #[cfg(target_os = "linux")]
            managed_desc_reap_adopted(&members);
            let deadline = Instant::now() + Duration::from_secs(5);
            while !retired.load(Ordering::Acquire) && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(5));
            }
            let owner_retired = retired.load(Ordering::Acquire);
            let absent = members.each_ref().map(|member| {
                let deadline = Instant::now() + Duration::from_secs(3);
                while !matches!(managed_desc_identity(member.pid), Ok(None))
                    && Instant::now() < deadline
                {
                    thread::sleep(Duration::from_millis(5));
                }
                matches!(managed_desc_identity(member.pid), Ok(None))
            });
            // SAFETY: signal zero only queries the child-led group observed before output.
            let group_probe = unsafe { libc::kill(-members[0].group, 0) };
            let group_errno = io::Error::last_os_error().raw_os_error();
            eprintln!("managed_desc_fault_boundary leader={} worker={} leaf={} group={} absent={absent:?} group_probe={group_probe} group_errno={group_errno:?} owner_retained={owner_retained_at_return} owner_retired={owner_retired} elapsed_ms={}",
                members[0].pid, members[1].pid, members[2].pid, members[0].group, started.elapsed().as_millis());
            fs::write(root.join("release"), b"normal cleanup\n").unwrap();
            assert!(
                owner_retained_at_return && owner_retired,
                "managed owner custody was lost"
            );
            assert!(
                absent.iter().all(|value| *value),
                "managed descendant survived cleanup"
            );
            assert_eq!((group_probe, group_errno), (-1, Some(libc::ESRCH)));
            if timeout_mode {
                assert!(
                    matches!(cause, ProcessCause::Timeout(_)),
                    "primary deadline cause changed: {cause:?}"
                );
                assert_eq!(report.stdout_bytes(), b"\nrunning 1 test\nT");
            } else {
                assert!(
                    matches!(cause, ProcessCause::OutputLimit(_)),
                    "primary overflow cause changed: {cause:?}"
                );
                assert_eq!(report.stdout_bytes().len(), 4096);
            }
            let harness_prefix = b"\nrunning 1 test\n";
            assert!(report.stdout_bytes().starts_with(harness_prefix));
            if !timeout_mode {
                assert!(
                    report.stdout_bytes()[harness_prefix.len()..]
                        .iter()
                        .all(|byte| *byte == b'X'),
                    "the captured prefix changed after the libtest header"
                );
            }
            assert!(!report.stdout_complete() && !report.timed_out());
            assert!(report.cleanup_diagnostics().iter().any(|diagnostic| {
                diagnostic.operation() == "reap child"
                    && diagnostic
                        .message()
                        .contains("injected non-consuming cleanup wait failure")
            }));
            if let SysError::Process {
                cause: current,
                report: current_report,
            } = &sys_error
            {
                assert_eq!(
                    (current, current_report),
                    (&cause, &report),
                    "published process error changed after service cleanup"
                );
            }
            eprintln!("managed_desc_fault_result leader={} worker={} leaf={} group={} primary={} report_frozen=true cleanup=ESRCH",
                members[0].pid, members[1].pid, members[2].pid, members[0].group, if timeout_mode { "Timeout" } else { "OutputLimit" });
            if std::env::var_os("RHAI_MANAGED_DESC_WRONG_EXPECTATION").is_some() {
                assert!(
                    !absent[1],
                    "deliberately wrong managed worker closure expectation after exact cleanup"
                );
            }
            drop(engine);
            drop(package);
            return;
        }

        let fixture = FixtureDir::new();
        let release = fixture.0.join("release");
        let nested = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test_name, "--nocapture"])
            .env("RHAI_MANAGED_DESC_CONTROLLER", "inner")
            .env("RHAI_MANAGED_DESC_ROOT", &fixture.0)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("start managed descendant controller");
        let mut nested = NestedTestChild {
            child: nested,
            release: release.clone(),
            setup_gate: Some(release.clone()),
        };
        let started = Instant::now();
        let mut fallback_released = false;
        let status = loop {
            if let Some(status) = nested.try_wait().unwrap() {
                break status;
            }
            if started.elapsed() > Duration::from_secs(8) && !fallback_released {
                fs::write(&release, b"outer watchdog release\n").unwrap();
                fallback_released = true;
            }
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "managed descendant controller exceeded watchdog"
            );
            thread::sleep(Duration::from_millis(10));
        };
        fs::write(&release, b"outer exact cleanup\n").unwrap();
        let pids = [
            record_field_pid(&fixture.0.join("leader-record"), "child-pid").unwrap(),
            record_field_pid(&fixture.0.join("worker-record"), "worker-pid").unwrap(),
            record_field_pid(&fixture.0.join("leaf-record"), "leaf-pid").unwrap(),
        ];
        for pid in pids {
            wait_for_pid_reaped(pid);
        }
        // SAFETY: signal zero only queries the child-led group recorded by the fixture.
        assert_eq!(unsafe { libc::kill(-pids[0], 0) }, -1);
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
        eprintln!("managed_desc_fault_outer leader={} worker={} leaf={} group={} all=ESRCH fallback_released={fallback_released} status={status}",
            pids[0], pids[1], pids[2], pids[0]);
        assert!(
            !fallback_released,
            "outer watchdog participated in managed closure"
        );
        assert!(
            status.success(),
            "managed descendant contract failed: {status}"
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn managed_output_limit_wait_fault_closes_leader_worker_and_leaf() {
        managed_wait_fault_closes_descendants(
            "output",
            "packages::sys::process::unix::tests::managed_output_limit_wait_fault_closes_leader_worker_and_leaf",
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn managed_timeout_wait_fault_closes_leader_worker_and_leaf() {
        managed_wait_fault_closes_descendants(
            "timeout",
            "packages::sys::process::unix::tests::managed_timeout_wait_fault_closes_leader_worker_and_leaf",
        );
    }

    fn run_inner_pipe_setup_failure_case() {
        let record = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RECORD").unwrap());
        let release = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RELEASE").unwrap());
        let setup_gate = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_SETUP_GATE").unwrap());
        let retired = fail_pipe_setup_for_next_execution(setup_gate);
        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .max_output(1024),
        )
        .unwrap();
        package.register_into_engine(&mut engine);

        let shell = format!(
            "tmp=\"$RHAI_TEST_OWNER_RECORD.tmp\"; printf 'child-pid=%s child-ready=1\\n' \"$$\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_OWNER_RECORD\"; IFS= read -r value < \"$RHAI_TEST_OWNER_RELEASE\""
        );
        #[cfg(feature = "no_index")]
        let program = {
            let path = record.with_file_name("child-script.sh");
            fs::write(&path, format!("#!/bin/sh\n{shell}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
            quote_rhai(path.to_str().unwrap())
        };
        #[cfg(not(feature = "no_index"))]
        let program = quote_rhai("/bin/sh");
        #[cfg(feature = "no_index")]
        let args = String::new();
        #[cfg(not(feature = "no_index"))]
        let args = format!(", [\"-c\", {}]", quote_rhai(&shell));
        let script = format!(
            "run({program}{args}, #{{ env: #{{ \"RHAI_TEST_OWNER_RECORD\": {}, \"RHAI_TEST_OWNER_RELEASE\": {} }} }})",
            quote_rhai(record.to_str().unwrap()),
            quote_rhai(release.to_str().unwrap()),
        );
        let result = engine.eval::<crate::Map>(&script);
        let error = result.expect_err("injected post-spawn setup failure must remain catchable");
        let sys_error = match error.as_ref() {
            EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast::<SysError>().unwrap(),
            other => panic!("expected SysError::Process, got {other:?}"),
        };
        let (cause_is_configure_io, report_incomplete) = match &sys_error {
            SysError::Process { cause, report } => (
                matches!(
                    cause,
                    ProcessCause::Io {
                        op: "configure process pipe",
                        kind: io::ErrorKind::Other,
                        message,
                        ..
                    } if message == "injected post-spawn pipe configuration failure"
                ),
                !report.timed_out()
                    && !report.stdout_complete()
                    && !report.stderr_complete()
                    && report.stdout_bytes().is_empty()
                    && report.stderr_bytes().is_empty(),
            ),
            other => panic!("expected process setup error, got {other:?}"),
        };
        assert!(
            retired.load(Ordering::Acquire),
            "setup-failed owner did not retire after the child was reaped"
        );
        let record_deadline = Instant::now() + Duration::from_secs(1);
        let child_pid = loop {
            if record.exists() {
                break record_pid(&record).unwrap();
            }
            assert!(
                Instant::now() < record_deadline,
                "setup-failed child readiness record missing"
            );
            thread::sleep(Duration::from_millis(5));
        };
        assert_pid_reaped(child_pid);
        println!("setup-failure child_pid={child_pid} reap=ESRCH owner_retired=true");
        drop(error);
        drop(sys_error);
        drop(engine);
        drop(package);
        assert!(
            cause_is_configure_io,
            "primary cause must remain configure-pipe Io"
        );
        assert!(
            report_incomplete,
            "setup failure must not fabricate EOF or timeout completion"
        );
    }

    #[test]
    fn post_spawn_pipe_setup_failure_preserves_cause_and_reaps_child() {
        const CHILD_ROLE: &str = "RHAI_TEST_OWNER_SETUP_CHILD_ROLE";
        const TEST_NAME: &str = "packages::sys::process::unix::tests::post_spawn_pipe_setup_failure_preserves_cause_and_reaps_child";

        if std::env::var_os(CHILD_ROLE).is_some() {
            run_inner_pipe_setup_failure_case();
            return;
        }

        let fixture = FixtureDir::new();
        let record = fixture.0.join("child-record");
        let release = fixture.0.join("release.fifo");
        let setup_gate = fixture.0.join("allow-setup-failure");
        create_fifo(&release);
        let nested = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", TEST_NAME, "--nocapture"])
            .env(CHILD_ROLE, "inner")
            .env("RHAI_TEST_OWNER_RECORD", &record)
            .env("RHAI_TEST_OWNER_RELEASE", &release)
            .env("RHAI_TEST_OWNER_SETUP_GATE", &setup_gate)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut nested = NestedTestChild {
            child: nested,
            release: release.clone(),
            setup_gate: Some(setup_gate.clone()),
        };
        let started = Instant::now();
        let record_deadline = started + Duration::from_secs(3);
        while !record.exists() {
            if let Some(status) = nested.try_wait().unwrap() {
                panic!("nested setup-failure test exited before child readiness: {status}");
            }
            assert!(
                Instant::now() < record_deadline,
                "nested setup-failure child readiness watchdog expired"
            );
            thread::sleep(Duration::from_millis(10));
        }
        let child_pid = record_pid(&record).unwrap();
        assert_pid_alive(child_pid);
        fs::write(&setup_gate, b"allow\n").unwrap();
        let setup_release_started = Instant::now();
        let status = loop {
            if let Some(status) = nested.try_wait().unwrap() {
                break status;
            }
            assert!(
                started.elapsed() < Duration::from_secs(8),
                "nested setup-failure test exceeded its external watchdog"
            );
            thread::sleep(Duration::from_millis(10));
        };
        assert!(
            setup_release_started.elapsed() < Duration::from_secs(2),
            "public run did not return boundedly after setup failure was released"
        );
        wait_for_pid_reaped(child_pid);
        println!("setup-failure fixture child_pid={child_pid} reap=ESRCH");
        assert!(
            status.success(),
            "nested setup-failure test failed: {status}"
        );
    }

    fn assert_managed_scope_setup_failure(
        operation: &str,
        marker: &Path,
        pid_record: &Path,
        failure_point: ManagedScopeSetupFailurePoint,
        cwd: Option<&str>,
        fs_root: Option<&Path>,
    ) -> i32 {
        let pid_capture = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(pid_record)
            .unwrap();
        let retired =
            fail_managed_scope_setup_for_next_execution(pid_capture.as_raw_fd(), failure_point);
        let mut engine = Engine::new();
        let mut config = SysConfig::default()
            .programs(ProgramPolicy::Any)
            .process_scope(ProcessScope::Managed);
        if let Some(root) = fs_root {
            config = config.fs_root(root, FsAccess::Read);
        }
        let package = SysPackage::new(config).unwrap();
        package.register_into_engine(&mut engine);

        let shell = "printf managed-child-executed > \"$RHAI_TEST_SCOPE_MARKER\"";
        let cwd_option = cwd
            .map(|cwd| format!("cwd: {}, ", quote_rhai(cwd)))
            .unwrap_or_default();
        let options = format!(
            "#{{ {cwd_option}env: #{{ \"RHAI_TEST_SCOPE_MARKER\": {} }} }}",
            quote_rhai(marker.to_str().unwrap()),
        );
        let script = match operation {
            "run" => format!(
                "run(\"/bin/sh\", [\"-c\", {}], {options})",
                quote_rhai(shell),
            ),
            "spawn" => format!(
                "let child = spawn(\"/bin/sh\", [\"-c\", {}], {options}); child.kill(); child.wait()",
                quote_rhai(shell),
            ),
            other => panic!("unexpected operation {other}"),
        };
        let result = engine.eval::<crate::Dynamic>(&script);
        let error = result.expect_err("managed scope setup failure must not run the program");
        let sys_error = match error.as_ref() {
            EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast::<SysError>().unwrap(),
            other => panic!("expected managed-scope spawn error, got {other:?}"),
        };
        match &sys_error {
            SysError::Io {
                op, kind, message, ..
            } => {
                assert_eq!(*op, "spawn process");
                match failure_point {
                    ManagedScopeSetupFailurePoint::BeforeSetpgid
                    | ManagedScopeSetupFailurePoint::AfterSetpgid
                    | ManagedScopeSetupFailurePoint::KernelSetpgidDenial => {
                        let expected = io::Error::from_raw_os_error(libc::EPERM);
                        assert_eq!(*kind, expected.kind());
                        if matches!(
                            failure_point,
                            ManagedScopeSetupFailurePoint::KernelSetpgidDenial
                        ) {
                            assert_eq!(message, &expected.to_string());
                        }
                    }
                    ManagedScopeSetupFailurePoint::Fchdir => {
                        let expected = io::Error::from_raw_os_error(libc::EBADF);
                        assert_eq!(*kind, expected.kind());
                        assert_eq!(message, &expected.to_string());
                    }
                }
            }
            other => panic!("expected setup Io error without fallback, got {other:?}"),
        }
        assert!(
            !marker.exists(),
            "managed scope setup failure executed the requested program"
        );
        let pid_bytes = fs::read(pid_record).unwrap();
        let pid_size = std::mem::size_of::<libc::pid_t>();
        let identity_fields = match failure_point {
            ManagedScopeSetupFailurePoint::BeforeSetpgid => 1,
            ManagedScopeSetupFailurePoint::KernelSetpgidDenial => 3,
            ManagedScopeSetupFailurePoint::AfterSetpgid | ManagedScopeSetupFailurePoint::Fchdir => {
                2
            }
        };
        assert_eq!(pid_bytes.len(), pid_size * identity_fields);
        let pid = i32::from_ne_bytes(pid_bytes[..pid_size].try_into().unwrap());
        if matches!(
            failure_point,
            ManagedScopeSetupFailurePoint::AfterSetpgid | ManagedScopeSetupFailurePoint::Fchdir
        ) {
            let pgrp = i32::from_ne_bytes(pid_bytes[pid_size..].try_into().unwrap());
            assert_eq!(
                pgrp, pid,
                "injected failure did not follow managed group setup"
            );
        } else if matches!(
            failure_point,
            ManagedScopeSetupFailurePoint::KernelSetpgidDenial
        ) {
            let pgrp = i32::from_ne_bytes(pid_bytes[pid_size..pid_size * 2].try_into().unwrap());
            let session = i32::from_ne_bytes(pid_bytes[pid_size * 2..].try_into().unwrap());
            assert_eq!(pgrp, pid, "setsid did not create the child's process group");
            assert_eq!(
                session, pid,
                "setsid did not make the child a session leader"
            );
        }
        assert_ne!(pid, std::process::id() as i32);
        wait_for_pid_reaped(pid);
        // SAFETY: signal zero observes only the exact process group derived from the captured PID.
        assert_eq!(unsafe { libc::kill(-pid, 0) }, -1);
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
        assert!(
            retired.load(Ordering::Acquire),
            "failed launch reservation was not retired"
        );
        println!(
            "managed-scope-setup operation={operation} child_pid={pid} failure_point={failure_point:?} pid=ESRCH group=ESRCH reservation=retired marker=absent"
        );
        drop(error);
        drop(sys_error);
        drop(engine);
        drop(package);
        drop(pid_capture);
        pid
    }

    #[test]
    fn managed_scope_setup_failure_never_executes_unmanaged_child() {
        let fixture = FixtureDir::new();
        let run_marker = fixture.0.join("run-marker");
        let spawn_marker = fixture.0.join("spawn-marker");
        let run_pid = fixture.0.join("run-child-pid");
        let spawn_pid = fixture.0.join("spawn-child-pid");
        for (operation, marker, pid_record) in [
            ("run", &run_marker, &run_pid),
            ("spawn", &spawn_marker, &spawn_pid),
        ] {
            assert_managed_scope_setup_failure(
                operation,
                marker,
                pid_record,
                ManagedScopeSetupFailurePoint::BeforeSetpgid,
                None,
                None,
            );
            assert!(
                !marker.exists(),
                "{operation} command executed after setup failure"
            );
            let pid_bytes = fs::read(pid_record).unwrap();
            assert_eq!(pid_bytes.len(), std::mem::size_of::<libc::pid_t>());
            let pid = i32::from_ne_bytes(pid_bytes.try_into().unwrap());
            wait_for_pid_reaped(pid);
            // SAFETY: signal zero observes only the exact process group derived from the captured PID.
            assert_eq!(unsafe { libc::kill(-pid, 0) }, -1);
            assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
        }
    }

    #[test]
    fn managed_scope_partial_setup_failure_cleans_created_group() {
        let fixture = FixtureDir::new();
        let run_marker = fixture.0.join("run-marker");
        let spawn_marker = fixture.0.join("spawn-marker");
        let run_pid = fixture.0.join("run-child-identity");
        let spawn_pid = fixture.0.join("spawn-child-identity");
        for (operation, marker, pid_record) in [
            ("run", &run_marker, &run_pid),
            ("spawn", &spawn_marker, &spawn_pid),
        ] {
            assert_managed_scope_setup_failure(
                operation,
                marker,
                pid_record,
                ManagedScopeSetupFailurePoint::AfterSetpgid,
                None,
                None,
            );
            assert!(
                !marker.exists(),
                "{operation} command executed after partial setup failure"
            );
        }
    }

    #[test]
    fn managed_scope_fchdir_failure_cleans_created_group() {
        let fixture = FixtureDir::new();
        let cwd = fixture.0.join("workdir");
        fs::create_dir(&cwd).unwrap();
        let run_marker = fixture.0.join("run-marker");
        let spawn_marker = fixture.0.join("spawn-marker");
        let run_pid = fixture.0.join("run-child-identity");
        let spawn_pid = fixture.0.join("spawn-child-identity");
        for (operation, marker, pid_record) in [
            ("run", &run_marker, &run_pid),
            ("spawn", &spawn_marker, &spawn_pid),
        ] {
            assert_managed_scope_setup_failure(
                operation,
                marker,
                pid_record,
                ManagedScopeSetupFailurePoint::Fchdir,
                Some("workdir"),
                Some(&fixture.0),
            );
            assert!(
                !marker.exists(),
                "{operation} command executed after fchdir failure"
            );
        }
    }

    #[test]
    fn managed_scope_kernel_setpgid_denial_cleans_created_group() {
        let fixture = FixtureDir::new();
        let run_marker = fixture.0.join("run-marker");
        let spawn_marker = fixture.0.join("spawn-marker");
        let run_pid = fixture.0.join("run-child-session");
        let spawn_pid = fixture.0.join("spawn-child-session");
        for (operation, marker, pid_record) in [
            ("run", &run_marker, &run_pid),
            ("spawn", &spawn_marker, &spawn_pid),
        ] {
            assert_managed_scope_setup_failure(
                operation,
                marker,
                pid_record,
                ManagedScopeSetupFailurePoint::KernelSetpgidDenial,
                None,
                None,
            );
            assert!(
                !marker.exists(),
                "{operation} command executed after kernel setpgid denial"
            );
        }
    }

    #[cfg(not(feature = "no_float"))]
    fn run_inner_inherited_pipe_holder_case() {
        let child_record = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RECORD").unwrap());
        let holder_record =
            PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_HOLDER_RECORD").unwrap());
        let before_ack = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_BEFORE_ACK").unwrap());
        let after_ack = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_AFTER_ACK").unwrap());
        let holder_result =
            PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_HOLDER_RESULT").unwrap());
        let stdout_probe = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_STDOUT_PROBE").unwrap());
        let stderr_probe = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_STDERR_PROBE").unwrap());
        let release = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_RELEASE").unwrap());
        let api_started = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_API_STARTED").unwrap());
        let api_returned = PathBuf::from(std::env::var_os("RHAI_TEST_OWNER_API_RETURNED").unwrap());
        let holder_script = concat!(
            "trap '' PIPE; ",
            "printf 'holder-ready-stdout\\n'; printf 'holder-ready-stderr\\n' >&2; ",
            "tmp=\"$RHAI_TEST_OWNER_HOLDER_RECORD.tmp\"; ",
            "printf 'holder-pid=%s holder-ready=1\\n' \"$$\" > \"$tmp\"; ",
            "mv \"$tmp\" \"$RHAI_TEST_OWNER_HOLDER_RECORD\"; ",
            "while IFS= read -r command < \"$RHAI_TEST_OWNER_RELEASE\"; do ",
            "case \"$command\" in ",
            "before:*) nonce=\"${command#*:}\"; tmp=\"$RHAI_TEST_OWNER_BEFORE_ACK.tmp\"; printf 'before:%s\\n' \"$nonce\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_OWNER_BEFORE_ACK\" ;; ",
            "after:*) nonce=\"${command#*:}\"; tmp=\"$RHAI_TEST_OWNER_AFTER_ACK.tmp\"; printf 'after:%s\\n' \"$nonce\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_OWNER_AFTER_ACK\" ;; ",
            "release) break ;; ",
            "esac; done; ",
            "if /bin/dd if=/dev/zero bs=1 count=1 2>/dev/null; then outcome=write-ok; else outcome=write-failed; fi; ",
            "tmp=\"$RHAI_TEST_OWNER_STDOUT_PROBE.tmp\"; printf '%s\\n' \"$outcome\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_OWNER_STDOUT_PROBE\"; ",
            "if /bin/dd if=/dev/zero bs=1 count=1 1>&2 2>/dev/null; then outcome=write-ok; else outcome=write-failed; fi; ",
            "tmp=\"$RHAI_TEST_OWNER_STDERR_PROBE.tmp\"; printf '%s\\n' \"$outcome\" > \"$tmp\"; mv \"$tmp\" \"$RHAI_TEST_OWNER_STDERR_PROBE\"; ",
            "tmp=\"$RHAI_TEST_OWNER_HOLDER_RESULT.tmp\"; ",
            "printf 'probes-complete\\n' > \"$tmp\"; ",
            "mv \"$tmp\" \"$RHAI_TEST_OWNER_HOLDER_RESULT\""
        );
        let shell = concat!(
            "tmp=\"$RHAI_TEST_OWNER_RECORD.tmp\"; ",
            "printf 'child-pid=%s child-ready=1\\n' \"$$\" > \"$tmp\"; ",
            "mv \"$tmp\" \"$RHAI_TEST_OWNER_RECORD\"; ",
            "/bin/sh -c \"$RHAI_TEST_OWNER_HOLDER_SCRIPT\" & ",
            "while [ ! -f \"$RHAI_TEST_OWNER_HOLDER_RECORD\" ]; do :; done; ",
            "exit 0"
        );
        let mut engine = Engine::new();
        let package = SysPackage::new(
            SysConfig::default()
                .programs(ProgramPolicy::Any)
                .max_output(1024),
        )
        .unwrap();
        package.register_into_engine(&mut engine);
        let script = format!(
            "run(\"/bin/sh\", [\"-c\", {}], #{{ timeout: 2.0, max_output: 1024, env: #{{ \"RHAI_TEST_OWNER_RECORD\": {}, \"RHAI_TEST_OWNER_HOLDER_RECORD\": {}, \"RHAI_TEST_OWNER_BEFORE_ACK\": {}, \"RHAI_TEST_OWNER_AFTER_ACK\": {}, \"RHAI_TEST_OWNER_HOLDER_RESULT\": {}, \"RHAI_TEST_OWNER_STDOUT_PROBE\": {}, \"RHAI_TEST_OWNER_STDERR_PROBE\": {}, \"RHAI_TEST_OWNER_RELEASE\": {}, \"RHAI_TEST_OWNER_HOLDER_SCRIPT\": {} }} }})",
            quote_rhai(shell),
            quote_rhai(child_record.to_str().unwrap()),
            quote_rhai(holder_record.to_str().unwrap()),
            quote_rhai(before_ack.to_str().unwrap()),
            quote_rhai(after_ack.to_str().unwrap()),
            quote_rhai(holder_result.to_str().unwrap()),
            quote_rhai(stdout_probe.to_str().unwrap()),
            quote_rhai(stderr_probe.to_str().unwrap()),
            quote_rhai(release.to_str().unwrap()),
            quote_rhai(holder_script),
        );
        assert!(
            !script.contains('\n') && !script.contains('\r') && !script.contains('\t'),
            "Rhai string quoting must escape control characters in fixture values"
        );
        assert!(
            script.contains("if /bin/dd if=/dev/zero bs=1 count=1"),
            "shell probe must survive Rhai string quoting"
        );
        fs::write(&api_started, b"api-started\n").unwrap();
        let started = Instant::now();
        let result = engine.eval::<crate::Map>(&script).unwrap();
        let returned_tmp = api_returned.with_extension("tmp");
        fs::write(&returned_tmp, b"api-returned\n").unwrap();
        fs::rename(&returned_tmp, &api_returned).unwrap();
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "public run did not return after deadline with inherited pipe holders"
        );
        assert!(map_bool(&result, "timed_out"));
        assert_eq!(map_int(&result, "code"), 0);
        assert!(map_bool(&result, "success"));
        assert!(!map_bool(&result, "stdout_complete"));
        assert!(!map_bool(&result, "stderr_complete"));
        assert_eq!(map_string(&result, "stdout"), "holder-ready-stdout\n");
        assert_eq!(map_string(&result, "stderr"), "holder-ready-stderr\n");
        println!("inherited-pipe captured_stdout_ready=true captured_stderr_ready=true");

        let child_pid = record_pid(&child_record).unwrap();
        let holder_pid = record_field_pid(&holder_record, "holder-pid").unwrap();
        assert_pid_reaped(child_pid);
        assert_pid_alive(holder_pid);
        assert!(
            !holder_result.exists(),
            "holder completed before fixture released its owned control FIFO"
        );
        println!(
            "inherited-pipe timeout child_pid={child_pid} child_reap=ESRCH holder_pid={holder_pid} holder_live=true stdout_complete=false stderr_complete=false"
        );

        drop(result);
        drop(engine);
        drop(package);
        assert!(
            before_ack.exists(),
            "pre-timeout challenge was not answered before the API returned"
        );
        assert_eq!(
            fs::read_to_string(&before_ack).unwrap(),
            "before:nonce-before-timeout\n"
        );
        send_fifo_message(&release, b"after:nonce-after-return\n").unwrap();
        let ack_deadline = Instant::now() + Duration::from_secs(1);
        while !after_ack.exists() && Instant::now() < ack_deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            after_ack.exists(),
            "live holder did not answer fixture probe"
        );
        let ack = fs::read_to_string(&after_ack).unwrap();
        assert_eq!(ack, "after:nonce-after-return\n");
        println!("inherited-pipe post-return challenge=after:nonce-after-return answered=true");
        send_fifo_message(&release, b"release\n").unwrap();

        let result_deadline = Instant::now() + Duration::from_secs(2);
        while !holder_result.exists() && Instant::now() < result_deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            holder_result.exists(),
            "holder did not publish pipe probe result"
        );
        assert_eq!(
            fs::read_to_string(&holder_result).unwrap(),
            "probes-complete\n"
        );
        let stdout_outcome = fs::read_to_string(&stdout_probe).unwrap();
        let stderr_outcome = fs::read_to_string(&stderr_probe).unwrap();
        let pipe_probe = format!(
            "stdout={} stderr={}\n",
            stdout_outcome.trim(),
            stderr_outcome.trim()
        );
        wait_for_pid_reaped(holder_pid);
        println!("inherited-pipe holder_pid={holder_pid} probe={pipe_probe:?} reap=ESRCH");
        assert_eq!(
            pipe_probe, "stdout=write-failed stderr=write-failed\n",
            "public run must cancel both local pipe read endpoints before returning"
        );
    }

    #[cfg(not(feature = "no_float"))]
    #[test]
    fn inherited_pipe_holder_is_alive_at_timeout_and_fixture_releases_it() {
        const CHILD_ROLE: &str = "RHAI_TEST_OWNER_INHERITED_PIPE_CHILD_ROLE";
        const TEST_NAME: &str = "packages::sys::process::unix::tests::inherited_pipe_holder_is_alive_at_timeout_and_fixture_releases_it";

        if std::env::var_os(CHILD_ROLE).is_some() {
            run_inner_inherited_pipe_holder_case();
            return;
        }

        let fixture = FixtureDir::new();
        let child_record = fixture.0.join("direct-child");
        let holder_record = fixture.0.join("pipe-holder");
        let before_ack = fixture.0.join("before-ack");
        let after_ack = fixture.0.join("after-ack");
        let holder_result = fixture.0.join("holder-result");
        let stdout_probe = fixture.0.join("stdout-probe");
        let stderr_probe = fixture.0.join("stderr-probe");
        let api_started = fixture.0.join("api-started");
        let api_returned = fixture.0.join("api-returned");
        let release = fixture.0.join("release.fifo");
        create_fifo(&release);
        let nested = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", TEST_NAME, "--nocapture"])
            .env(CHILD_ROLE, "inner")
            .env("RHAI_TEST_OWNER_RECORD", &child_record)
            .env("RHAI_TEST_OWNER_HOLDER_RECORD", &holder_record)
            .env("RHAI_TEST_OWNER_BEFORE_ACK", &before_ack)
            .env("RHAI_TEST_OWNER_AFTER_ACK", &after_ack)
            .env("RHAI_TEST_OWNER_HOLDER_RESULT", &holder_result)
            .env("RHAI_TEST_OWNER_STDOUT_PROBE", &stdout_probe)
            .env("RHAI_TEST_OWNER_STDERR_PROBE", &stderr_probe)
            .env("RHAI_TEST_OWNER_RELEASE", &release)
            .env("RHAI_TEST_OWNER_API_STARTED", &api_started)
            .env("RHAI_TEST_OWNER_API_RETURNED", &api_returned)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut nested = NestedTestChild {
            child: nested,
            release: release.clone(),
            setup_gate: None,
        };
        let started = Instant::now();
        let readiness_deadline = started + Duration::from_secs(4);
        while !holder_record.exists() || !api_started.exists() {
            if let Some(status) = nested.try_wait().unwrap() {
                panic!("nested inherited-pipe test exited before holder readiness: {status}");
            }
            assert!(
                Instant::now() < readiness_deadline,
                "inherited-pipe holder readiness watchdog expired"
            );
            thread::sleep(Duration::from_millis(10));
        }
        let holder_pid = record_field_pid(&holder_record, "holder-pid").unwrap();
        assert_pid_alive(holder_pid);
        send_fifo_message(&release, b"before:nonce-before-timeout\n").unwrap();
        let ack_deadline = Instant::now() + Duration::from_secs(1);
        while !before_ack.exists() && Instant::now() < ack_deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            before_ack.exists(),
            "holder was not operational before timeout"
        );
        assert_eq!(
            fs::read_to_string(&before_ack).unwrap(),
            "before:nonce-before-timeout\n"
        );
        assert!(
            !api_returned.exists(),
            "public API returned before the pre-timeout holder challenge was answered"
        );
        println!("inherited-pipe fixture holder_pid={holder_pid} alive=true challenge=before:nonce-before-timeout answered=true");

        let status = loop {
            if let Some(status) = nested.try_wait().unwrap() {
                break status;
            }
            assert!(
                started.elapsed() < Duration::from_secs(8),
                "nested inherited-pipe test exceeded its external watchdog"
            );
            thread::sleep(Duration::from_millis(10));
        };
        assert!(
            status.success(),
            "nested inherited-pipe test failed: {status}"
        );
        assert_eq!(fs::read_to_string(&api_returned).unwrap(), "api-returned\n");
        println!("inherited-pipe fixture api_returned_after_pre_ack=true");
        wait_for_pid_reaped(holder_pid);
        let child_pid = record_pid(&child_record).unwrap();
        wait_for_pid_reaped(child_pid);
        println!("inherited-pipe outer child_pid={child_pid} holder_pid={holder_pid} both=ESRCH");
    }

    #[cfg(not(feature = "no_float"))]
    fn kill_refusal_contract(cause_mode: &str, test_name: &str) {
        const CHILD_ROLE: &str = "RHAI_TEST_OWNER_CHILD_ROLE";

        if std::env::var_os(CHILD_ROLE).is_some() {
            run_inner_retained_owner_case(cause_mode);
            return;
        }

        let fixture = FixtureDir::new();
        let record = fixture.0.join("child-record");
        let returned = fixture.0.join("public-returned");
        let release = fixture.0.join("release.fifo");
        create_fifo(&release);
        let nested = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test_name, "--nocapture"])
            .env(CHILD_ROLE, "inner")
            .env("RHAI_TEST_OWNER_RECORD", &record)
            .env("RHAI_TEST_OWNER_RETURNED", &returned)
            .env("RHAI_TEST_OWNER_RELEASE", &release)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut nested = NestedTestChild {
            child: nested,
            release: release.clone(),
            setup_gate: None,
        };
        let started = Instant::now();
        let mut watchdog_released_fixture = false;
        let status = loop {
            if let Some(status) = nested.try_wait().unwrap() {
                break status;
            }
            if started.elapsed() >= Duration::from_secs(3)
                && !returned.exists()
                && !watchdog_released_fixture
            {
                assert!(
                    record.exists(),
                    "nested test did not publish child readiness"
                );
                let pid = record_pid(&record).unwrap();
                assert_pid_alive(pid);
                release_fifo(&release).unwrap();
                watchdog_released_fixture = true;
            }
            if started.elapsed() >= Duration::from_secs(8) {
                panic!("nested retained-owner test exceeded its external watchdog");
            }
            thread::sleep(Duration::from_millis(10));
        };
        if record.exists() {
            let pid = record_pid(&record).unwrap();
            println!(
                "retained-owner-kill mode={cause_mode} child_record={} pid={pid}",
                record.display()
            );
            wait_for_pid_reaped(pid);
            println!("retained-owner-kill mode={cause_mode} child_pid={pid} reap=ESRCH");
        }
        assert!(
            !watchdog_released_fixture,
            "external watchdog had to release the child; public run did not return boundedly"
        );
        assert!(
            status.success(),
            "nested retained-owner contract failed: {status}"
        );
    }

    #[cfg(not(feature = "no_float"))]
    #[test]
    fn kill_refusal_returns_boundedly_and_retains_real_child_after_package_drop() {
        kill_refusal_contract(
            "timeout",
            "packages::sys::process::unix::tests::kill_refusal_returns_boundedly_and_retains_real_child_after_package_drop",
        );
    }

    #[cfg(not(feature = "no_float"))]
    #[test]
    fn output_limit_survives_kill_refusal_and_retains_owner() {
        kill_refusal_contract(
            "output",
            "packages::sys::process::unix::tests::output_limit_survives_kill_refusal_and_retains_owner",
        );
    }

    #[test]
    fn darwin_eperm_fallback_requires_natural_exit_and_exact_group_listing() {
        let leader = 4101 as libc::pid_t;
        let eprem = io::Error::from_raw_os_error(libc::EPERM);
        let other = io::Error::from_raw_os_error(libc::ESRCH);

        assert!(super::darwin_eperm_fallback_allowed(
            super::GroupCloseContext::LeaderExited,
            &eprem,
            Ok(true),
        ));
        assert!(!super::darwin_eperm_fallback_allowed(
            super::GroupCloseContext::Cancellation,
            &eprem,
            Ok(true),
        ));
        assert!(!super::darwin_eperm_fallback_allowed(
            super::GroupCloseContext::LeaderExited,
            &other,
            Ok(true),
        ));
        assert!(!super::darwin_eperm_fallback_allowed(
            super::GroupCloseContext::LeaderExited,
            &eprem,
            Ok(false),
        ));
        assert!(!super::darwin_eperm_fallback_allowed(
            super::GroupCloseContext::LeaderExited,
            &eprem,
            Err(io::Error::from_raw_os_error(libc::EIO)),
        ));

        let mut exact = [leader, 0];
        assert!(super::group_listing_is_only_leader(
            std::mem::size_of::<libc::pid_t>(),
            &exact,
            leader,
        ));

        for (bytes, listing) in [
            (0, [0, 0]),
            (std::mem::size_of::<libc::pid_t>() * 2, [leader, 4202]),
            (std::mem::size_of::<libc::pid_t>() * 2, [leader, 0]),
            (std::mem::size_of::<libc::pid_t>() - 1, [leader, 0]),
            (std::mem::size_of::<libc::pid_t>() + 1, [leader, 0]),
            (std::mem::size_of::<libc::pid_t>(), [4202, 0]),
            (std::mem::size_of::<libc::pid_t>(), [leader, 4202]),
        ] {
            exact = listing;
            assert!(
                !super::group_listing_is_only_leader(bytes, &exact, leader),
                "ambiguous process-group listing must preserve EPERM: bytes={bytes}, pids={exact:?}"
            );
        }
    }
}
