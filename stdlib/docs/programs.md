# Programs

Lets scripts run programs on Unix and Windows. The host decides which
programs, for how long and with what environment. Nothing is allowed by default.

```rust
use rhai::packages::Package;
use rhai_stdlib::{EnvPolicy, ProcessPackage, ProgramPolicy, SysConfig};
use std::time::Duration;

let config = SysConfig::default()
    .programs(ProgramPolicy::AllowList(vec!["git".into()]))
    .child_env(EnvPolicy::AllowList(vec!["PATH".into(), "HOME".into()]))
    .script_child_env(EnvPolicy::AllowList(vec!["LANG".into()]))
    .default_timeout(Some(Duration::from_secs(10)));

let mut engine = rhai::Engine::new();
ProcessPackage::new(&config)?.register_into_engine(&mut engine);
```

```rhai
let result = run("git", ["status", "--short"]);

if result.success { print(result.stdout); }
```

[`examples/programs.rs`](../examples/programs.rs) is a complete program.

## What the host controls

| `SysConfig` setting | Default | Effect |
| --- | --- | --- |
| `programs` | none | Programs a script may run. |
| `child_env` | none | Host variables a child inherits. |
| `script_child_env` | none | Variables a script may set for a child. |
| `default_timeout` | 30 s | Time limit of `run` if the script gives none. |
| `max_timeout` | 300 s | Longest time a program runs in one `run` call, or one `wait` call waits. Also bounds `default_timeout`. |
| `max_output` | 8 MiB | Bytes captured from each output stream. The engine's limit for strings, or for arrays with `run_raw`, counts for both streams together. |
| `process_scope` | `DirectChild` | What is stopped together with the program. |
| `kill_on_drop` | `true` | Stop a started child when the script drops its handle. |

**An allowed program is not sandboxed.** It has all rights of the host process, and the filesystem
roots of `SysConfig` do not apply to it. On Unix, the host cannot stop what runs as another user,
for example through `sudo`. That goes on after the time limit and after `kill`, and does not count
as a child.

**Programs.** The script must use exactly the string in the list. Each entry is located once, when
the package is created: a bare name through the host's `PATH`, a relative path against the current
directory. Nothing a script does later changes which file runs. Windows batch files (`.bat`, `.cmd`)
are always refused, because `cmd.exe` could take their arguments for commands. Windows also looks
for a bare name next to the host program and in the system directories, before `PATH`. Keep allowed
programs outside directories the script can write to. With `Any`, a program is located in the same
way whenever the script calls `run` or `start`; the `cwd` option does not change where.

**Environment.** Variables such as `PATH`, `LD_PRELOAD` or `GIT_SSH_COMMAND` can make an allowed
program run something else, so let scripts set only variables you know to be harmless. On
Windows, `SystemRoot` is always inherited unless the script removes it.

**Time.** `Engine::on_progress` cannot interrupt a `run` or `wait` call. `max_timeout` is what
bounds them. Stopping a program can take up to two seconds more.

**Scope.** With `DirectChild`, processes started by the program are left alone. If one of them keeps
the output open, `run` waits for it until the time limit. With `Managed`, they are stopped when the
program ends or is stopped. This uses a process group on Unix and a Job object on Windows. On Unix,
a process that moves to another group escapes, and the group is cut off from the terminal of the
host: Ctrl-C ends only the host, and a program that asks something on the terminal waits until the
time limit. Use `Managed` for scripts you do not trust, because a process that is left alone also
keeps memory and threads of the host busy.

**Children.** A package allows 64 children from `start` at once. Each one counts until it has ended
and the script has dropped it. Until then it can take twice `max_output` and a copy of its `stdin`
in memory, four threads and three open files.

**Signals.** On Unix, the host must keep `SIGPIPE` ignored, as Rust programs do by default.
Otherwise a program that does not read its `stdin` ends the host. The host must not ignore `SIGCHLD`
or collect children that it did not start, for example with `waitpid(-1)`. Otherwise results are
lost. If the host is process 1 of a container, start the container with an init process, for example
with `docker run --init`. Otherwise processes that are left alone stay behind as zombies when they
end.

## Script functions

| Call | Result |
| --- | --- |
| `run(program, args, options)` | Waits for the program and returns a result map. |
| `run_raw(program, args, options)` | The same with output as BLOBs. |
| `start(program, args, options)` | Returns a `Child` without waiting. |
| `child.wait()` | Waits and returns the result map. Raises `Timeout` after `max_timeout`; the child keeps running. |
| `child.wait(seconds)` | The result map, or `()` if the child is still running by then. |
| `child.try_wait()` | The same without waiting. |
| `child.kill()` | Stops the child. Use `wait` to observe its end. |
| `child.id` | The process ID. |

`args` and `options` can be left out. `args` is an array of strings, so turn path values and numbers
into one with `to_string()`. Arguments are passed as they are, never through a shell.
Copies of a `Child` share one process.

| Option | Meaning |
| --- | --- |
| `env` | Map of variables to set. Raises `Denied` for a name the host does not allow. |
| `env_remove` | Array of inherited variables to leave out. |
| `env_clear` | `true` leaves out all inherited variables. |
| `stdin` | String or BLOB to feed to the program. Without it, the program sees empty input. |
| `timeout` | Seconds, for `run` and `run_raw`. `()` or a longer time than `max_timeout` selects `max_timeout`. |
| `max_output` | A lower limit than the host's. |
| `cwd` | Working directory as a string or path value, checked against the directories of `SysConfig::fs_root`. Only on Unix and with the `fs` feature. Without it, the program starts in the current directory of the host, not in the first granted one; `cwd: "."` selects that. |

| Result | Meaning |
| --- | --- |
| `success` | Whether `code` is 0. |
| `code` | The exit code, or `()` if there is none. |
| `signal` | On Unix, the signal that ended the program, otherwise `()`. |
| `stdout`, `stderr` | The output. In text, invalid UTF-8 becomes U+FFFD. |
| `stdout_complete`, `stderr_complete` | `false` if the output was still open when the call ended, so there may be more. |
| `timed_out` | Whether the time limit was reached, also if the program had ended and only its output was still open. |
| `cleanup_complete` | `false` if stopped processes had not disappeared after a second. Usually they run no more code, and a container only removes them late. |

Without arrays (`no_index`), only the calls without `args` exist, and `run_raw` does not.

## Errors

A program that fails is a normal result. These are errors, raised as `SysError`:

| `kind` | Reason |
| --- | --- |
| `Denied` | The host does not allow it. |
| `ResourceLimit` | 64 children are already running or not yet dropped. |
| `InvalidInput` | Unknown option or invalid value. |
| `Io` | The program could not be started or supervised. See `io_kind`. |
| `OutputLimit` | The program wrote too much and was stopped, or both streams together are longer than the engine allows. |
| `Timeout` | `child.wait()` took longer than `max_timeout`. |

If a program was already running, `err.process` is the result map with what is known so far. It
holds at most the first 4096 bytes of each output stream, or less if the engine's limit for strings
is small. It is `()` for `Timeout`, because the child goes on running.

A program that ends or closes its input without reading all of `stdin` is not an error.
