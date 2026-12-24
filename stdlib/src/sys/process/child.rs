//! The script functions `run`, `run_raw` and `start`, and the `Child` handle.

use super::options::{capped, parse_options, parse_seconds, Options};
use super::supervisor::{Canceller, Outcome, Supervisor};
use super::State;
use crate::limit::{lock, Slot};
use crate::register::reg;
use crate::{ProcessScope, RhaiResultOf, SysError};
use rhai::plugin::*;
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
        let timeout = capped(timeout, self.0.max_wait).unwrap_or(Duration::MAX);
        let (result, done) = &*self.0.result;
        let guard = lock(result);
        let (guard, _) = done
            .wait_timeout_while(guard, timeout, |outcome| outcome.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        let outcome = guard.clone();
        drop(guard);
        match outcome {
            Some(outcome) => result_map(outcome, false, self.0.text_limit),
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
    let executable = state.programs.find(program)?;
    if cfg!(windows) {
        // `cmd.exe` parses the arguments of batch files itself, and Rust before 1.77.2 does not
        // protect them from that (CVE-2024-24576).
        // Windows ignores trailing dots and spaces in file names.
        let file = executable.file_name().unwrap_or_default();
        let file = file.to_string_lossy().to_ascii_lowercase();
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
    command.args(args).env_clear().envs(env);
    #[cfg(all(unix, feature = "fs"))]
    if let Some(cwd) = cwd {
        super::platform::set_cwd(&mut command, state.folders.open_dir(&cwd)?);
    }
    let managed = state.config.process_scope == ProcessScope::Managed;
    let supervisor = Supervisor::start(command, program, managed, stdin, limit)
        .map_err(|e| SysError::io("start process", program, &e))?;
    Ok((supervisor, timeout))
}

/// The engine's own limit for the captured output.
#[allow(unused_variables)]
fn engine_limit(ctx: &NativeCallContext, raw: bool) -> usize {
    #[cfg(not(feature = "no_index"))]
    if raw {
        return crate::limit::max_array(ctx);
    }
    crate::limit::max_string(ctx)
}

fn run(
    ctx: &NativeCallContext,
    state: &State,
    program: &str,
    args: Vec<String>,
    options: Map,
    raw: bool,
) -> RhaiResultOf<Dynamic> {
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
) -> RhaiResultOf<Dynamic> {
    if options.contains_key("timeout") {
        return Err(SysError::InvalidInput(
            "`start` has no `timeout` option; use `wait(seconds)`".into(),
        )
        .into());
    }
    let slot = state.children.reserve(MAX_CHILDREN).ok_or_else(|| {
        SysError::ResourceLimit(format!(
            "{MAX_CHILDREN} children are already running or not yet dropped"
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
            *lock(&result.0) = Some(outcome);
            result.1.notify_all();
        })
        .map_err(|e| SysError::io("supervise process", program, &e))?;
    Ok(Dynamic::from(child))
}

/// Build the map a script gets. `limit` is the engine's limit for the strings or BLOBs of the map
/// together. Exceeding it would end the script with an error that it cannot catch.
fn result_map(outcome: Outcome, raw: bool, limit: usize) -> RhaiResultOf<Dynamic> {
    let report = outcome?;
    let len = |bytes: &[u8]| match std::str::from_utf8(bytes) {
        Err(_) if !raw => String::from_utf8_lossy(bytes).len(),
        _ => bytes.len(),
    };
    if len(&report.stdout) + len(&report.stderr) > limit {
        let message = format!("the output is longer than the engine's limit of {limit} bytes");
        return Err(report.into_error(SysError::OutputLimit(message)).into());
    }
    Ok(report.into_map(raw).into())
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
fn register_launcher(
    module: &mut Module,
    state: &Shared<State>,
    name: &str,
    result: &str,
    comments: &[&str],
    launch: fn(&NativeCallContext, &State, &str, Vec<String>, Map) -> RhaiResultOf<Dynamic>,
) {
    let program = "program: &str";
    let st = state.clone();
    reg(name, comments, &[program, result]).set_into_module(
        module,
        move |ctx: NativeCallContext, program: &str| {
            launch(&ctx, &st, program, Vec::new(), Map::new())
        },
    );
    let st = state.clone();
    reg(name, comments, &[program, "options: Map", result]).set_into_module(
        module,
        move |ctx: NativeCallContext, program: &str, options: Map| {
            launch(&ctx, &st, program, Vec::new(), options)
        },
    );
    #[cfg(not(feature = "no_index"))]
    {
        let st = state.clone();
        reg(name, comments, &[program, "args: Array", result]).set_into_module(
            module,
            move |ctx: NativeCallContext, program: &str, args: Array| {
                launch(&ctx, &st, program, parse_args(args)?, Map::new())
            },
        );
        let st = state.clone();
        let params = &[program, "args: Array", "options: Map", result];
        reg(name, comments, params).set_into_module(
            module,
            move |ctx: NativeCallContext, program: &str, args: Array, options: Map| {
                launch(&ctx, &st, program, parse_args(args)?, options)
            },
        );
    }
}

pub(super) fn register(module: &mut Module, state: &Shared<State>) {
    module.set_custom_type::<Child>("Child");
    combine_with_exported_module!(module, "sys_child", functions);
    register_launcher(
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
        |ctx, state, program, args, options| run(ctx, state, program, args, options, false),
    );
    #[cfg(not(feature = "no_index"))]
    register_launcher(
        module,
        state,
        "run_raw",
        "RhaiResultOf<Map>",
        &["/// Run a program, wait for it and return its result with the output as BLOBs."],
        |ctx, state, program, args, options| run(ctx, state, program, args, options, true),
    );
    register_launcher(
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
        start,
    );
}

#[export_module]
mod functions {
    /// Child process identifier.
    #[rhai_fn(global, volatile, pure, get = "id")]
    pub fn id(child: &mut Child) -> INT {
        child.0.id as INT
    }
    /// Return the child's result, or `()` while it is still running.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn try_wait(child: &mut Child) -> RhaiResultOf<Dynamic> {
        child.wait(Some(Duration::ZERO))
    }
    /// Wait for the child and return its result. Raises a `Timeout` error, and leaves the
    /// child running, when it takes longer than the host lets a script wait.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn wait(child: &mut Child) -> RhaiResultOf<Map> {
        child.wait(None)?.try_cast().ok_or_else(|| {
            let message = "the child is still running after the longest wait the host allows";
            SysError::Timeout(message.into()).into()
        })
    }
    /// Wait up to `seconds` for the child and return its result, or `()` if it is still
    /// running by then.
    #[rhai_fn(global, volatile, pure, return_raw, name = "wait")]
    pub fn wait_within(child: &mut Child, seconds: Dynamic) -> RhaiResultOf<Dynamic> {
        child.wait(Some(parse_seconds(&seconds, "the wait")?))
    }
    /// Stop the child. Use `wait` to observe its end.
    #[rhai_fn(global, volatile, pure)]
    pub fn kill(child: &mut Child) {
        child.0.canceller.cancel();
    }
}
