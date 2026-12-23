//! The script functions `run`, `run_raw` and `start`, and the `Child` handle.

use super::options::{capped, parse_options, parse_seconds, Options};
use super::supervisor::{Canceller, Outcome, Supervisor};
use super::{platform, State};
use crate::limit::Slot;
use crate::register::{method, reg};
use crate::{ProcessReport, ProcessScope, RhaiResultOf, SysError};
#[cfg(not(feature = "no_index"))]
use rhai::{Array, ImmutableString};
use rhai::{Dynamic, Map, Module, NativeCallContext, Shared, INT};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// How many children started with `start` one package may have. One counts until it has ended and the
/// script has dropped it, because its output takes memory until then.
const MAX_CHILDREN: usize = 64;

/// A handle to a child process started by a script. Clones share the same process.
#[derive(Clone)]
pub struct Child(Arc<Lease>);

struct Lease {
    id: u32,
    canceller: Canceller,
    result: Arc<(Mutex<Option<Outcome>>, Condvar)>,
    kill_on_drop: bool,
    max_wait: Option<Duration>,
    text_limit: usize,
    _slot: Arc<Slot>,
}

impl Drop for Lease {
    fn drop(&mut self) {
        if self.kill_on_drop {
            self.canceller.cancel();
        }
    }
}

impl Child {
    /// Wait for the result, but at most until the host's ceiling. `()` means still running.
    fn wait(&self, timeout: Option<Duration>) -> RhaiResultOf<Dynamic> {
        let started = Instant::now();
        let timeout = capped(timeout, self.0.max_wait);
        let (result, done) = &*self.0.result;
        let mut guard = result.lock().unwrap_or_else(PoisonError::into_inner);
        while guard.is_none() {
            guard = match timeout {
                None => done.wait(guard).unwrap_or_else(PoisonError::into_inner),
                Some(timeout) => {
                    let remaining = timeout.saturating_sub(started.elapsed());
                    if remaining.is_zero() {
                        return Ok(Dynamic::UNIT);
                    }
                    done.wait_timeout(guard, remaining)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0
                }
            };
        }
        let outcome = guard.clone();
        drop(guard);
        match outcome {
            Some(outcome) => Ok(result_map(outcome, false, self.0.text_limit)?.into()),
            None => Ok(Dynamic::UNIT),
        }
    }
}

/// Turn the options of one call into a running child.
fn launch(
    ctx: &NativeCallContext,
    state: &State,
    program: &str,
    args: Vec<String>,
    options: Map,
    raw: bool,
) -> RhaiResultOf<(Supervisor, Option<Duration>)> {
    let executable = state.programs.find(&state.config.programs, program)?;
    if cfg!(windows) {
        // `cmd.exe` parses the arguments of batch files itself, and Rust before 1.77.2 does not
        // protect them from that (CVE-2024-24576).
        // Windows ignores trailing dots and spaces in file names.
        let file = executable.to_string_lossy().to_ascii_lowercase();
        let file = file.trim_end_matches(['.', ' ']);
        let is_batch = file.ends_with(".bat") || file.ends_with(".cmd");
        if is_batch {
            return Err(SysError::Denied("batch files are not allowed".into()).into());
        }
    }
    let Options {
        #[cfg(all(unix, feature = "fs"))]
        cwd,
        env,
        stdin,
        timeout,
        limit,
    } = parse_options(&state.config, options, engine_limit(ctx, raw))?;

    let mut command = Command::new(executable);
    platform::set_name(&mut command, program);
    command.args(args).env_clear().envs(env);
    #[cfg(all(unix, feature = "fs"))]
    if let Some(cwd) = cwd {
        platform::set_cwd(&mut command, state.folders.open_dir(&cwd)?);
    }
    let managed = state.config.process_scope == ProcessScope::Managed;
    let supervisor = Supervisor::start(command, program, managed, stdin, limit)
        .map_err(|e| SysError::io("start process", program, &e))?;
    Ok((supervisor, timeout))
}

/// The engine's own limit for the captured output, where 0 means none.
#[allow(unused_variables)]
fn engine_limit(ctx: &NativeCallContext, raw: bool) -> usize {
    #[cfg(not(feature = "no_index"))]
    if raw {
        return crate::register::max_array(ctx);
    }
    crate::register::max_string(ctx)
}

fn run(
    ctx: &NativeCallContext,
    state: &State,
    program: &str,
    args: Vec<String>,
    options: Map,
    raw: bool,
) -> RhaiResultOf<Map> {
    let started = Instant::now();
    let (supervisor, timeout) = launch(ctx, state, program, args, options, raw)?;
    // A deadline beyond the clock's range is as good as none.
    let deadline = timeout.and_then(|timeout| started.checked_add(timeout));
    result_map(supervisor.finish(deadline), raw, engine_limit(ctx, raw))
}

fn start(
    ctx: &NativeCallContext,
    state: &State,
    program: &str,
    args: Vec<String>,
    options: Map,
) -> RhaiResultOf<Child> {
    if options.contains_key("timeout") {
        return Err(SysError::InvalidInput(
            "`start` has no `timeout` option; use `wait(seconds)`".into(),
        )
        .into());
    }
    let slot = state.children.reserve(MAX_CHILDREN).ok_or_else(|| {
        SysError::ResourceLimit(format!(
            "the script already has {MAX_CHILDREN} children, running or not yet dropped"
        ))
    })?;
    let slot = Arc::new(slot);
    let (supervisor, _) = launch(ctx, state, program, args, options, false)?;
    let child = Child(Arc::new(Lease {
        id: supervisor.id(),
        canceller: supervisor.canceller(),
        result: Arc::default(),
        kill_on_drop: state.config.kill_on_drop,
        max_wait: state.config.max_timeout,
        text_limit: engine_limit(ctx, false),
        _slot: slot.clone(),
    }));
    let result = child.0.result.clone();
    thread::Builder::new()
        .name("rhai-sys-child".into())
        .spawn(move || {
            let outcome = supervisor.finish(None);
            drop(slot);
            *result.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(outcome);
            result.1.notify_all();
        })
        .map_err(|e| SysError::io("supervise process", program, &e))?;
    Ok(child)
}

/// Build the map a script gets. `text_limit` is the engine's string limit, which text can
/// exceed only here: replacing invalid UTF-8 makes it longer.
fn result_map(outcome: Outcome, raw: bool, text_limit: usize) -> RhaiResultOf<Map> {
    let report = outcome.map_err(|(cause, report)| SysError::Process { cause, report })?;
    if !raw && text_limit > 0 && report.stdout().len().max(report.stderr().len()) > text_limit {
        return Err(too_long(report, text_limit).into());
    }
    Ok(report.to_map(raw))
}

fn too_long(report: ProcessReport, limit: usize) -> SysError {
    SysError::Process {
        cause: SysError::OutputLimit(format!(
            "decoded process output exceeded the engine string limit of {limit} bytes"
        ))
        .into(),
        report: report.into(),
    }
}

#[cfg(not(feature = "no_index"))]
fn parse_args(args: Array) -> RhaiResultOf<Vec<String>> {
    args.into_iter()
        .map(|arg| {
            arg.try_cast::<ImmutableString>()
                .map(|text| text.to_string())
                .ok_or_else(|| {
                    SysError::InvalidInput("process arguments must be strings".into()).into()
                })
        })
        .collect()
}

/// Register a function under all its signatures: with and without arguments and options.
macro_rules! register_launcher {
    ($module:expr, $state:expr, $name:literal, $result:literal, $doc:expr, $call:expr) => {{
        let st = $state.clone();
        reg($name, $doc, &["program: &str", $result]).set_into_module(
            $module,
            move |ctx: NativeCallContext, program: &str| {
                $call(&ctx, &st, program, Vec::new(), Map::new())
            },
        );
        let st = $state.clone();
        reg($name, $doc, &["program: &str", "options: Map", $result]).set_into_module(
            $module,
            move |ctx: NativeCallContext, program: &str, options: Map| {
                $call(&ctx, &st, program, Vec::new(), options)
            },
        );
        #[cfg(not(feature = "no_index"))]
        {
            let st = $state.clone();
            reg($name, $doc, &["program: &str", "args: Array", $result]).set_into_module(
                $module,
                move |ctx: NativeCallContext, program: &str, args: Array| {
                    $call(&ctx, &st, program, parse_args(args)?, Map::new())
                },
            );
            let st = $state.clone();
            reg(
                $name,
                $doc,
                &["program: &str", "args: Array", "options: Map", $result],
            )
            .set_into_module(
                $module,
                move |ctx: NativeCallContext, program: &str, args: Array, options: Map| {
                    $call(&ctx, &st, program, parse_args(args)?, options)
                },
            );
        }
    }};
}

pub(super) fn register(module: &mut Module, state: &Shared<State>) {
    register_launcher!(
        module,
        state,
        "run",
        "RhaiResultOf<Map>",
        &[
            "/// Run a program, wait for it and return its result. Output that is not valid",
            "/// UTF-8 is replaced with U+FFFD.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// let result = run(\"git\", [\"status\", \"--short\"], #{ timeout: 5 });",
            "///",
            "/// if result.success { print(result.stdout); }",
            "/// ```",
        ],
        |ctx: &_, st: &Shared<State>, program: &_, args, options| run(
            ctx, st, program, args, options, false
        )
    );
    #[cfg(not(feature = "no_index"))]
    register_launcher!(
        module,
        state,
        "run_raw",
        "RhaiResultOf<Map>",
        &["/// Run a program, wait for it and return its result with the output as BLOBs."],
        |ctx: &_, st: &Shared<State>, program: &_, args, options| run(
            ctx, st, program, args, options, true
        )
    );
    register_launcher!(
        module,
        state,
        "start",
        "RhaiResultOf<Child>",
        &[
            "/// Start a program and return a `Child` handle without waiting for it.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// let child = start(\"long-task\");",
            "///",
            "/// if child.wait(10.0) == () { child.kill(); }",
            "/// ```",
        ],
        |ctx: &_, st: &Shared<State>, program: &_, args, options| start(
            ctx, st, program, args, options
        )
    );

    module.set_custom_type::<Child>("Child");
    method(
        "get$id",
        &["/// Child process identifier."],
        &["child: &mut Child", "INT"],
    )
    .set_into_module(module, |child: &mut Child| -> INT { child.0.id as INT });
    method(
        "try_wait",
        &["/// Return the child's result, or `()` while it is still running."],
        &["child: &mut Child", "RhaiResultOf<Dynamic>"],
    )
    .set_into_module(module, |child: &mut Child| child.wait(Some(Duration::ZERO)));
    method(
        "wait",
        &[
            "/// Wait for the child and return its result. Raises a `Timeout` error, and leaves the",
            "/// child running, when it takes longer than the host lets a script wait.",
        ],
        &["child: &mut Child", "RhaiResultOf<Map>"],
    )
    .set_into_module(module, |child: &mut Child| -> RhaiResultOf<Dynamic> {
        let result = child.wait(None)?;
        if result.is_unit() {
            return Err(SysError::Timeout(
                "the child is still running after the longest wait the host allows".into(),
            )
            .into());
        }
        Ok(result)
    });
    method(
        "wait",
        &[
            "/// Wait up to `seconds` for the child and return its result, or `()` if it is still",
            "/// running by then.",
        ],
        &[
            "child: &mut Child",
            "seconds: Dynamic",
            "RhaiResultOf<Dynamic>",
        ],
    )
    .set_into_module(module, |child: &mut Child, seconds: Dynamic| {
        child.wait(Some(parse_seconds(seconds, "the wait")?))
    });
    method(
        "kill",
        &["/// Stop the child. Use `wait` to observe its end."],
        &["child: &mut Child"],
    )
    .set_into_module(module, |child: &mut Child| child.0.canceller.cancel());
}
