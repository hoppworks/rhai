# Programs

Lets scripts run programs on Unix and Windows. The host decides which
programs, for how long and with what environment. Nothing is allowed by default.

```rust
let config = SysConfig::default()
    .programs(ProgramPolicy::AllowList(vec!["git".into()]))
    .child_env(EnvPolicy::AllowList(vec!["PATH".into(), "HOME".into()]))
    .script_child_env(EnvPolicy::AllowList(vec!["LANG".into()]))
    .default_timeout(Some(Duration::from_secs(10)));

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
| `max_timeout` | 300 s | Longest time one `run` or `wait` call can take. Also bounds `default_timeout`. |
| `max_output` | 8 MiB | Bytes captured from each output stream. The engine's limit for strings, or for arrays with `run_raw`, may lower it. |
| `process_scope` | `DirectChild` | What is stopped together with the program. |
| `kill_on_drop` | `true` | Stop a started child when the script drops its handle. |

**An allowed program is not sandboxed.** It has all rights of the host process, and the filesystem
roots of `SysConfig` do not apply to it.

**Programs.** The script must use exactly the string in the list. Each entry is located once, when
the package is created: a bare name through the host's `PATH`, a relative path against the current
directory. Nothing a script does later changes which file runs. Windows batch files (`.bat`, `.cmd`) are
always refused, because `cmd.exe` could take their arguments for commands. Keep allowed programs outside
directories the script can write to.

**Environment.** Variables such as `PATH`, `LD_PRELOAD` or `GIT_SSH_COMMAND` can make an allowed
program run something else, so let scripts set only variables you know to be harmless. On
Windows, `SystemRoot` is always inherited unless the script removes it.

**Time.** `Engine::on_progress` cannot interrupt a `run` or `wait` call. `max_timeout` is what
bounds them.

**Scope.** With `DirectChild`, processes started by the program are left alone. If one of them
keeps the output open, `run` waits for it until the time limit. With `Managed`, they are stopped
when the program ends or is stopped. This uses a process group on Unix and a Job object on
Windows. On Unix, a process that moves to another group escapes. A package
allows 64 children from `start` at once. Each one counts until it has ended and the script has
dropped it, because its output takes memory until then.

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

`args` and `options` can be left out. Arguments are passed as they are, never through a shell.
Copies of a `Child` share one process.

| Option | Meaning |
| --- | --- |
| `env` | Map of variables to set. Raises `Denied` for a name the host does not allow. |
| `env_remove` | Array of inherited variables to leave out. |
| `env_clear` | `true` leaves out all inherited variables. |
| `stdin` | String or BLOB to feed to the program. Without it, the program sees empty input. |
| `timeout` | Seconds, for `run` and `run_raw`. `()` or a longer time than `max_timeout` selects `max_timeout`. |
| `max_output` | A lower limit than the host's. |
| `cwd` | Working directory as a string or path value, checked against the directories of `SysConfig::fs_root`. Only on Unix and with the `fs` feature. |

| Result | Meaning |
| --- | --- |
| `success` | Whether `code` is 0. |
| `code` | The exit code, or `()` if there is none. |
| `signal` | On Unix, the signal that ended the program, otherwise `()`. |
| `stdout`, `stderr` | The output. In text, invalid UTF-8 becomes U+FFFD. |
| `stdout_complete`, `stderr_complete` | `false` if a stopped program may have had more to say. |
| `timed_out` | Whether the time limit was reached, also if the program had ended and only its output was still open. |
| `cleanup_complete` | `false` if stopped processes had not disappeared after a second. They run no more code, but some containers remove them late. |

Without arrays (`no_index`), only the calls without `args` exist, and `run_raw` does not.

## Errors

A program that fails is a normal result. These are errors, raised as `SysError`:

| `kind` | Reason |
| --- | --- |
| `Denied` | The host does not allow it. |
| `ResourceLimit` | The script already has 64 children. |
| `InvalidInput` | Unknown option or invalid value. |
| `Io` | The program could not be started or supervised. See `io_kind`. |
| `OutputLimit` | The program wrote too much and was stopped. |
| `Timeout` | `child.wait()` took longer than `max_timeout`. |

If a program was already running, `err.process` is the result map with what is known so far.
It is `()` for `Timeout`, because the child goes on running.

A program that ends or closes its input without reading all of `stdin` is not an error.
