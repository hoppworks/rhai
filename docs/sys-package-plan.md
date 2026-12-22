# Host access for Rhai scripts (`sys`, `net`): plan

Revised 2026-12-22 after a review of the previous plan against fork `main` at `4fcf99bb`.

**Course set by the owner on 2026-12-22:** the library is meant for the original Rhai project.
It is finished in the `hoppworks/rhai` fork first. The maintainers are only contacted once it is
good, and the owner decides when.

This page says what is being built, what is decided and what is still open. The previous
version had grown to 3,643 lines, most of it dated evidence. That text is archived in
[development/history/sys-package-plan-2026-12-01.md](development/history/sys-package-plan-2026-12-01.md).
New evidence belongs in commit messages, pull requests and CI, not here.

**Reading the status column.** *Accepted* means the owner agreed on 2026-09-29, 2026-09-30 or
2026-10-02. *Proposed* means this review recommends it and the owner has not decided yet.
Nothing marked proposed is implemented.

## 1. Goal and non-goals

Goal: scripts can read and write files, read environment variables and run programs, and the
Rust host decides how much of that a script gets. Without configuration everything is denied.
Everything is written in Rust, including tests.

"Host standard library" is the working name in [CONTEXT.md](../CONTEXT.md). It covers host
access only. Section 7 lists what a script author would also expect from a standard library.

Trust model: scripts are reviewed by the host owner. An allow-listed program runs with the full
rights of the host process, and filesystem roots do not restrict it. This is not an OS sandbox.
Even so, the limits a host configures must hold. Section 3 lists where they do not today.

Non-goals: async, shell command strings, changing the host's own environment, sandboxing
child processes, and support for `no_std`, `no_object` or WASM.

## 2. Decisions

### 2.1 Accepted and confirmed by this review

| ID | Decision |
|---|---|
| D2 | The host builds a `SysConfig`; the default denies everything. |
| D3 | Filesystem confinement uses `cap-std`, not string checks. |
| D4 | `run(program, args, options)` takes an options map and returns a result map. |
| D5 | Failures are catchable `SysError` values. A non-zero exit code is data, not an error. |
| D6 | Paths are strings. Non-UTF-8 names raise `NotUtf8`. |
| D8 | `.bat` and `.cmd` are refused by default. MSRV is 1.77.2 for this package only. |
| D9 | A dropped `Child` is killed by default. |
| D10 | `no_std`, `no_object` and WASM fail with a clear `compile_error!`. |
| D11 | `run` returns lossy text, `run_raw` returns bytes. |
| D12 | Names shared with `rhai-fs` keep the same argument order. |

D7 (poll the child every 10 ms) no longer describes the code, which uses a supervisor with
non-blocking pipes. The observable timeout contract is unchanged.

### 2.2 Proposed changes

| ID | Proposal | Why |
|---|---|---|
| D13, refines D1 | Keep the code in-tree behind the `sys` and `net` features, and keep it free of crate-internal names so that it could move to its own repository. | See 2.3. |
| D14 | Rename `spawn` to `start`. | `spawn` is a reserved word in Rhai. The fork changes the core token table to permit it. On unmodified Rhai a script calling `spawn(...)` does not parse. `start` is free. |
| D15 | A child no longer inherits the host environment by default. The host chooses which variables a child inherits and which ones a script may set. | Finding S1 and S2. A block list is not enough: `PATH`, `LD_PRELOAD`, `GIT_SSH_COMMAND` and many others can run code. |
| D16 | Resolve each allow-listed bare program name to an absolute path when the package is created, using the host's `PATH`. | Finding S2. |
| D17 | `read_file` and `read_file_blob` obey `max_file_read` while reading, and raise a limit error instead of truncating. | Finding S3. |
| D18 | Add `max_timeout`, a ceiling that scripts cannot raise. `timeout: ()` then means "the ceiling". Set a finite default. | Finding S4. `net` already works this way. |
| D19 | Report wrong option types and unknown options as `InvalidInput`, not `Denied`. | Scripts cannot tell a typo from a policy refusal today. |
| D20, revises the 2026-10-02 decision | In managed mode on Unix, once every remaining group member is a zombie, return the result and add a cleanup diagnostic. | Finding S5. A zombie runs no code. |
| D21 | Use seconds for every duration, as Rhai's own `sleep` does. | `sys` takes seconds, `net` takes integer milliseconds. |
| D22 | Support registration under a namespace: `sys::read_file(...)`. | `run`, `exists`, `rename` and `connect` are very general global names. Functions already work through `register_static_module`; methods on `FileHandle` do not yet. |
| D23, done on the clean branch | Use normal version ranges for `libc` and `windows-sys`. | Both are pinned with `=`. In a library this blocks other crates in the same build from using a newer patch version. |
| D24 | Leave `net` out of the first part shown to the maintainers. | It accepts only exact numeric IP and port pairs and has no DNS or TLS, so it cannot reach most services. A small HTTP client would serve scripts better and needs its own plan. |

### 2.3 Where the library ends up

The work was invited. In [issue 451](https://github.com/rhaiscript/rhai/issues/451) the maintainer
is "seeking contributors to build up Rhai's standard library" and answered the owner's offer to
help with "Absolutely!!!". An earlier version of this page called adoption unlikely; that was an
assumption, made without having read that exchange.

The issue does not say whether the library should live in the `rhai` crate or in its own
repository of the `rhaiscript` organisation. Both are possible:

- Existing add-ons such as `rhai-fs`, `rhai-rand` and `rhai-sci` have their own repositories.
- The core supports Rust 1.66 and has few dependencies. This package needs 1.77.2, `cap-std`,
  `libc` and `windows-sys`, all optional.
- A trial copy of `src/packages/sys` as a standalone crate compiled after replacing two
  crate-internal names and some visibility modifiers. Its 71 filesystem, policy and environment
  tests passed on Linux against unmodified upstream `main`. Process tests were not ported.

So nothing has to be decided now. The maintainers can choose when they see it.

Size matters either way: the clean branch adds about 35,600 lines, more than half of them tests.
Phase 2 reduces that before anyone is asked to read it.

Two existing crates overlap and should be mentioned when showing this one.
[`rhai-fs`](https://github.com/rhaiscript/rhai-fs) has file access and documents no confinement.
[`rhai-process`](https://docs.rs/rhai-process) is a small third-party crate with program and
environment allow-lists. What `sys` adds is confined filesystem roots and one policy object
for files, environment and processes.

## 3. Findings to repair before any release

Each was reproduced on 2026-12-22 on Linux x86_64 with Rust 1.97 through real scripts.

| ID | Finding | Observed | Repair |
|---|---|---|---|
| S1 | A child sees host variables that the script may not read. | With no environment grant, `env_var("HOST_SECRET")` returned `()`, but `run("printenv", ["HOST_SECRET"]).stdout` returned the value. | D15 |
| S2 | A script can replace an allow-listed program. | With only `git` allowed and one writable root that contained an executable file, the script copied that file to `git`, overwrote its content, set `PATH` through the `env` option and ran its own code. The Windows lookup also searches the script's `PATH`; that path was read, not run. | D15, D16 |
| S3 | `max_file_read` does not cover whole-file reads. | With a cap of 10 bytes, `read_file` returned 5,000 bytes; the streaming handle returned 10. | D17 |
| S4 | A script can remove the host's time limit. | With `default_timeout` 0.3 s, `timeout: ()` let a 1 s program finish. `Engine::on_progress` cannot interrupt a running call either: a stop requested after 0.2 s took effect after 3.1 s. | D18 |
| S5 | Managed mode fails successful programs in some containers. | `sh -c "sleep 5 & echo hi"` raised `TimedOut` after 1 s. Seven managed-scope tests fail in the same container. The evidence fits orphans that PID 1 reaps late; this was not traced further. | D20 |

S1 is recorded in the accepted process contract as intended behavior ("child environment
inheritance remains explicit and separate"). It is listed here because a host that sets
`EnvPolicy::None` will not expect it, and the public guide does not mention it.

## 4. Script-facing contract as implemented

The proposals in section 2.2 change parts of this. Update this section together with the code.

### Reference (v0.1)

Names are final only after owner review. Everything below is registered by `SysPackage`
as global functions.

#### 4.1 Environment

```rhai
env_var("HOME")            // String, or () when unset or not allowed by policy
env_vars()                 // Map of every variable the policy exposes
cwd()                      // String; the process working directory
```

Policy: `EnvPolicy::None` (both functions return empty), `EnvPolicy::AllowList(names)`,
`EnvPolicy::All`.
An environment value that cannot be decoded as UTF-8 returns `()` from
`env_var` and is omitted from `env_vars`; entries with invalid UTF-8 names
are also omitted from the map. The package never mutates the process environment.

#### 4.2 Filesystem

All paths are resolved against a configured root. An absolute path must lie inside a root;
a relative path is resolved against the first root. `..` and symlinks cannot leave a root
(enforced by `cap-std`, not by string inspection). The host-configured root must
identify the directory selected by OS path resolution, preserving symlink/parent
semantics. Unrestricted mode retains ordinary host filesystem path behavior while
still enforcing the configured access level. Exact alias, traversal, symlink and
multiple-root rules and regression expectations live in the accepted
[path contract](https://github.com/hoppworks/rhai/blob/4fcf99bb/.scratch/stdlib-wayfinder/issues/02-filesystem-contract.md#accepted-path-contract).

```rhai
read_file(path)                  // String
read_file_blob(path)             // Blob
write_file(path, data)           // data: String or Blob; creates or truncates
append_file(path, data)
exists(path)                     // bool
is_file(path)                    // bool
is_dir(path)                     // bool
metadata(path)                   // #{ size, is_file, is_dir, is_symlink, modified, readonly }
read_dir(path)                   // Array of entry names (not full paths), sorted
create_dir(path)
create_dir_all(path)
remove_file(path)
remove_dir(path)                 // empty directories only
remove_dir_all(path)             // requires FsAccess::ReadWriteDelete
rename(from, to)                 // both inside the same root
copy_file(from, to)
```

Streaming handles, implemented but missing from the previous contract:

```rhai
let f = open_file(path);         // mode "w+": creates the file, never truncates it
let f = open_file(path, "r");    // r, r+, w, wx, w+, a, ax, a+, ax+
f.read_string()                  // strict UTF-8, up to max_file_read; also read_string(len)
f.read_blob()                    // also read_blob(len)
f.write(data)                    // String or Blob; returns the number of bytes written
f.seek(position)
f.position()
```

Policy: each root carries `FsAccess::Read`, `FsAccess::ReadWrite`, or
`FsAccess::ReadWriteDelete`. A write to a read-only root raises `SysError::Denied`.

#### 4.3 Processes

```rhai
let r = run("git", ["status", "--short"]);
let r = run("git", ["status"], #{
    cwd:        "/repo",          // must be inside a configured fs root
    env:        #{ GIT_PAGER: "cat" },
    env_clear:  true,             // start from an empty environment
    env_remove: ["GIT_DIR"],
    stdin:      "input text",     // String or Blob; () closes stdin
    timeout:    5.0,              // seconds; () means none, even if the host set a default
    max_output: 1_000_000,        // bytes per stream; exceeding it raises SysError::OutputLimit
});
r.success       // bool: code == 0
r.code          // int, or () when killed by a signal (Unix) or timed out
r.signal        // int on Unix when signaled, else ()
r.timed_out     // bool
r.stdout_complete // bool: stdout reached EOF before the run returned
r.stderr_complete // bool: stderr reached EOF before the run returned
r.stdout        // String (lossy UTF-8)
r.stderr        // String
```

`run_raw` takes the same arguments and returns `stdout` and `stderr` as blobs.

```rhai
let c = spawn("long-task", [], #{ stdin: "..." });   // same options minus timeout
c.id            // int
c.try_wait()    // () while running, else the result map above
c.wait()        // blocks; result map
c.wait(10.0)    // blocks up to 10 s; () on timeout
c.kill()        // best effort; idempotent
```

Policy: `ProgramPolicy::None`, `ProgramPolicy::AllowList(names)`, `ProgramPolicy::Any`.
Names in the allow-list are compared against the program string as given; the config may
also pin absolute paths. `cwd` is validated against the fs roots. Arguments are always passed
as a vector, never through a shell.

The implementation also includes host-selected managed process groups/jobs,
alongside direct-child supervision. Managed mode terminates associated workers on
cancellation and closes its task scope at normal completion. Scripts cannot downgrade
host-required supervision; unavailable scope setup fails explicitly. This does not
sandbox file/network access or guarantee termination of escaped descendants.
The precise lifecycle, diagnostics and native acceptance contract is recorded in
[process contract](https://github.com/hoppworks/rhai/blob/4fcf99bb/.scratch/stdlib-wayfinder/issues/03-process-contract.md#answer).
Configuration spelling and Rust error compatibility remain API-review work.

#### 4.4 Host API

```rust
let cfg = SysConfig::default()
    .fs_root("/srv/app/data", FsAccess::ReadWrite)
    .programs(ProgramPolicy::AllowList(vec!["git".into(), "ffmpeg".into()]))
    .env(EnvPolicy::AllowList(vec!["HOME".into(), "PATH".into()]))
    .default_timeout(Some(30.0))
    .max_output(8 * 1024 * 1024)
    .kill_on_drop(true);

let mut engine = Engine::new();
SysPackage::new(cfg)?.register_into_engine(&mut engine);   // fails if a root cannot be opened
```

Errors are values: a caught `SysError` prints as its message, and `type_of(err)` is
`"SysError"`.

```rhai
try {
    read_file("missing.txt");
} catch (err) {
    if err.kind == "Io" && err.io_kind == "NotFound" { /* ... */ }
}
```

## 5. Requirements

Every row needs at least one test through a real `Engine` and the real OS. IDs are stable because
tests and archived evidence refer to them. The phase column is historical.

### 5.1 Policy (P)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| P1 | Default config, any fs call | `SysError::Denied` | Deno permissions | 1 |
| P2 | Default config, `run` | `SysError::Denied` | Deno | 2 |
| P3 | Read on read-only root | succeeds | own | 1 |
| P4 | Write on read-only root | `Denied` | own | 1 |
| P5 | `remove_dir_all` on `ReadWrite` root | `Denied`; needs `ReadWriteDelete` | own | 1 |
| P6 | Path with `..` escaping root | `Denied`, and no fs access happened | cap-std, Lua `files.lua` | 1 |
| P7 | Symlink inside root pointing outside | `Denied` | cap-std | 1 |
| P8 | Absolute path inside root | resolves | own | 1 |
| P9 | Absolute path outside any root | `Denied` | own | 1 |
| P10 | Program not in allow-list | `Denied` before spawn | Deno `--allow-run` | 2 |
| P11 | `cwd` option outside fs roots | `Denied` | own | 2 |
| P12 | `env_var` not in allow-list | `()` | own | 1 |
| P13 | `.bat` / `.cmd` program on Windows, default config | `Denied` | CVE-2024-24576 | 3 |
| P14 | Host root contains symlink followed by `..` | OS-selected root only; lexical substitute untouched | review regression | 1 |

### 5.2 Environment (E)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| E1 | Variable set in parent | returned | Lua `os.getenv` | 1 |
| E2 | Variable unset | `()` | Lua | 1 |
| E3 | `env_vars()` under `All` | contains a known variable | QuickJS `std.getenviron` | 1 |
| E4 | Non-UTF-8 variable value (Unix only) | `NotUtf8` or skipped in `env_vars`, documented | own | 3 |
| E5 | `cwd()` | equals `std::env::current_dir()` | rhai-fs `cwd` | 1 |

### 5.3 Filesystem (F)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| F1 | Read existing text file | content | Lua `files.lua` | 1 |
| F2 | Read missing file | `Io` with `NotFound` kind, message includes path | Lua | 1 |
| F3 | Read empty file | `""` | Lua | 1 |
| F4 | Read binary file as string | lossy replacement chars; `read_file_blob` exact | Lua | 1 |
| F5 | Read large file (8 MiB) | exact round trip | own | 1 |
| F6 | Write then read | round trip; write truncates existing content | Lua | 1 |
| F7 | Append twice | concatenated | Lua | 1 |
| F8 | Write blob | bytes exact | rhai-fs `write_to_file` | 1 |
| F9 | Write into missing parent directory | `Io`, no partial file | Lua | 1 |
| F10 | `exists` / `is_file` / `is_dir` | correct on file, dir, missing | rhai-fs getters | 1 |
| F11 | `metadata` on file | size matches, `is_file` true | QuickJS `os.stat` | 1 |
| F12 | `read_dir` | sorted names, no `.`/`..`, no path prefix | mruby-io `Dir` | 1 |
| F13 | `read_dir` on a file | `Io` | Lua | 1 |
| F14 | `create_dir` when parent missing | `Io`; `create_dir_all` succeeds | QuickJS `os.mkdir` | 1 |
| F15 | `remove_dir` on non-empty dir | `Io`; `remove_dir_all` succeeds under `ReadWriteDelete` | Lua `os.remove` | 1 |
| F16 | `rename` across roots | `Denied` | own | 1 |
| F17 | `copy_file` | content equal, source untouched | own | 1 |
| F18 | Unicode filename | round trip | own | 1 |
| F19 | Non-UTF-8 filename in `read_dir` (Unix) | `NotUtf8` | own | 3 |
| F20 | Windows path with forward slashes | works | own | 3 |
| F21 | Windows reserved name (`CON`) | `Io`, does not hang | own | 3 |
| F22 | Unrestricted absolute/sibling-relative symlinks and symlink/parent paths | Corresponding host operation semantics; grants still enforced | review regression | 1 |
| F23 | Supported configured/canonical/macOS-prefix spellings of a root | Same authority and payload; no permission fallback | review regression | 1 |

### 5.4 Processes (X)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| X1 | Program found, exit 0 | `success`, `code == 0` | all | 2 |
| X2 | Program not found | `Io` with `NotFound`, before any child exists | Lua, QuickJS | 2 |
| X3 | Exit code non-zero | `success == false`, `code == N`, no error raised | Rust `Command::output` | 2 |
| X4 | Arguments with spaces and quotes | fixture echoes argv exactly | Deno, Rust std tests | 2 |
| X5 | Argument containing `$HOME`, a pipe, `;`, `&&` | passed literally, fixture sees the raw string | Lua `os.execute` (counter-example) | 2 |
| X6 | Empty argument `""` | preserved as an empty argv entry | Rust std tests | 2 |
| X7 | `cwd` option valid | fixture reports that directory | QuickJS `os.exec` | 2 |
| X8 | `cwd` option missing directory | `Io`, no child spawned | QuickJS | 2 |
| X9 | `env` override | fixture sees the value | QuickJS | 2 |
| X10 | `env_clear` | fixture sees only overrides | Rust `env_clear` | 2 |
| X11 | `env_remove` | fixture does not see the variable | Rust `env_remove` | 2 |
| X12 | stdout and stderr separate | each captured on its own | QuickJS | 2 |
| X13 | Both streams write 4 MiB interleaved | no deadlock, both complete | Rust `output()` uses concurrent reads | 2 |
| X14 | Empty output | `""` | Lua | 2 |
| X15 | Binary output | `run_raw` exact bytes; `run` lossy | own | 2 |
| X16 | stdin string | fixture echoes it back | QuickJS pipes | 2 |
| X17 | stdin blob 1 MiB | exact round trip, no deadlock while child also writes | own | 2 |
| X18 | stdin `()` | fixture sees EOF immediately | own | 2 |
| X19 | Timeout expires | `timed_out == true`, termination/reaping observed; watchdog bounds the test; OS latency limitations documented | own | 2 |
| X20 | Timeout not reached | normal result | own | 2 |
| X21 | `max_output` exceeded | `OutputLimit`, child killed | survey "output cap" | 2 |
| X22 | Child killed by signal (Unix) | `code == ()`, `signal == 9` | Rust `ExitStatusExt` | 2 |
| X23 | `spawn` then `wait` | same result map as `run` | Rune process | 2 |
| X24 | `spawn` then `try_wait` while running | `()`; after exit, result | Rune | 2 |
| X25 | `spawn` then `kill` then `wait` | terminated, no hang | Rune | 2 |
| X26 | `kill` twice | second is a no-op, no error | own | 2 |
| X27 | Drop `Child` while running, `kill_on_drop` true | child exits (Linux: verify via `/proc`), no zombie | own | 2 |
| X28 | Drop `Child`, `kill_on_drop` false | child keeps running; retained supervisor eventually reaps it | own | 2 |
| X29 | Script `throw` while child running | child cleaned up via drop | own | 2 |
| X30 | 200 sequential `run` calls | no fd or handle leak (Linux: `/proc/self/fd` count stable) | Lua cleanup tests | 2 |
| X31 | Under `sync` feature, `Child` shared across threads | compiles and works | Rhai `sync` | 2 |
| X32 | Windows: argument with embedded quote | argv reconstructed correctly | Rust std quoting rules | 3 |
| X33 | Windows: `.exe` suffix omitted | resolves via `PATH` | own | 3 |
| X34 | Managed scope cancellation | associated child/grandchild workers stop on timeout, overflow, kill and final drop; independent observations | process contract | 2 |
| X35 | Managed main process exits before workers | owned task scope closes before final result; direct mode remains distinct | process contract | 2 |
| X36 | Managed scope setup fails | no unmanaged work or silent fallback; partial setup cleaned up | process contract | 2 |
| X37 | Host group/job and unrelated sentinel | owned scope cleanup leaves host and sentinel intact | process contract | 2 |
| X38 | Descendant retains pipe or escapes membership | capture cancellation completes; membership limitation explicit; fixture owns escapee cleanup | process contract | 2 |

### 5.5 Engine integration (R)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| R1 | `sys` off | no symbols exported, no dependency compiled | Rhai feature conventions | 1 |
| R2 | `sys` + `no_std` | `compile_error!` | D10 | 1 |
| R3 | `sys` + `no_index` | `run` without args still works; array-taking overloads absent | Rhai cfg conventions | 2 |
| R4 | `sys` + `no_object` | incompatible; explicit `compile_error!` | accepted D10 and ticket06 | 2 |
| R5 | `type_of` on `Child` | `"Child"` | Rhai time tests | 2 |
| R6 | `metadata` feature | doc-comments on every function render | Rhai conventions | 4 |
| R7 | `try { ... } catch (e)` around a denied call | `e` is a `SysError`; `e.kind` is the variant name, `e.message` starts with it, `e.io_kind` names the `io::ErrorKind` for I/O errors, and the script continues after the catch | D5 | 1 |

### New rows from this review

| ID | Case | Expected | Decision |
|---|---|---|---|
| P15 | Child started without environment grants | sees none of the host's ungranted variables | D15 |
| P16 | Script sets `PATH` or another ungranted variable | `Denied` before a process starts | D15 |
| P17 | Allow-listed bare name, and a same-named file in a writable root | the host's program runs | D16 |
| P18 | Script passes `timeout: ()` or a value above the ceiling | the ceiling applies | D18 |
| F24 | `read_file` on a file above `max_file_read` | limit error; memory use stays bounded | D17 |
| X39 | Managed run whose background worker outlives the leader, PID 1 not reaping | result with diagnostic | D20 |
| R8 | Package registered as `sys::` | functions, methods and error getters work | D22 |
| R9 | Unknown option or wrong option type | `InvalidInput` | D19 |

### Test status on 2026-12-22

Fork `main` in a Linux container, Rust 1.97, features `testing-environ,sys,net,metadata`:
226 passed, 9 failed, 3 ignored. Two failures need IPv6, which the container lacks. The other seven are
managed-scope tests that report a process group still present, as in S5. The clean branch on
upstream `1efc7139` shows the same nine failures and no others. With default features, all of
the existing Rhai tests pass (325). Rust 1.66 still builds the core, and 1.77.2 builds `sys` and `net`. macOS and
Windows were not run for this review; the archive records earlier partial runs there.

## 6. Phases

| Phase | Work | Done when |
|---|---|---|
| 0 | Clean branch `sys-package` on current upstream `main`, without evidence logs. | Done 2026-12-22 |
| 1 | Repair S1 to S4 with a failing test first. Apply D19. | P15 to P18, F24 and R9 pass |
| 2 | Shrink: rewrite the process tests, move fault hooks out of production code, decide on managed mode and D20. Apply D14, D21 and D22. | One test per X row; section 8 is done |
| 3 | Run everything on macOS and Windows. | All rows pass on three systems |
| 4 | Fill the first gaps from section 7: path helpers, wall-clock time. | Each has its own short plan |
| 5 | Owner shows it to the maintainers, in parts: environment, filesystem and `run` first, then child handles. | Owner decides |

Processes get their own phase because they carry most of the size and risk. `unix.rs` has about
3,400 lines before its test module and the Windows files have 5,200 lines including tests, while
the whole filesystem part has 1,136.

CI replaces the hand-recorded evidence process. A row counts as done when its test passes in CI on
the systems it applies to. Attempt logs, hashes and screenshots are not needed for that.

## 7. What is missing for a standard library

Rhai already has JSON (`parse_json`, `to_json`), maths, strings, `sleep` and a monotonic
`timestamp`. Script authors would still look for these, in suggested order:

1. Path helpers: join, parent, file name, extension. Small, and needed for portable scripts.
2. Wall-clock date and time with formatting. `metadata().modified` returns Unix seconds that a
   script cannot format today.
3. Temporary files and directories, recursive directory listing.
4. Script arguments, standard input and exit code, for command-line hosts.
5. HTTP client with a host allow-list, in its own crate.
6. Regular expressions, hashing, base64, each only if there is demand.

Random numbers exist in `rhai-rand` and URLs in `rhai-url`; do not rebuild them.

## 8. What belongs in a public contribution

The clean branch `sys-package` already leaves out what this table excludes and drops the edits
to `tests/serde.rs` and `src/tests.rs`. Fork `main` is untouched. The process tests still need rewriting.

| Item | Recommendation |
|---|---|
| `tests/sys_policy.rs`, `sys_env.rs`, `sys_fs.rs`, `sys_support/` | Keep. They run in under a second and describe the contract. |
| `tests/sys_process*.rs` and fixtures, about 12,600 lines | Rewrite to roughly one test per X row. Keep real processes; drop scenarios that only prove the test harness. |
| Fault-injection hooks inside `unix.rs` | Move out of production code where possible. Keep the few that cover failures no real OS call can trigger. |
| `*_WRONG_EXPECTATION` switches | Remove. They exist to make a test fail on request. One was added to upstream's own `tests/serde.rs`. |
| `tests/net_*.rs`, `combined_sys_net.rs` | Keep with `net`, outside the first part. |
| `examples/sys.rs` | Keep. `examples/sys_process.rs` at 352 lines should shrink to a short example. |
| `docs/sys-process.md` | Keep as the user guide, shortened. |
| This plan, `docs/net-*`, `docs/development/`, `CONTEXT.md`, `AGENTS.md` changes, `shared-child-cleanup-repair.md` | Keep out of the contribution. |
| `.scratch/`: 18,892 of the repository's 19,410 files, 1.2 GB | Keep out. It is public on fork `main` and contains local paths, private network addresses and VM screenshots. A pattern search found no private keys or access tokens, but that is not proof. |

Deleting `.scratch` in a commit does not shrink the history of fork `main`, which is about 500 MB.
The clean branch starts from upstream and does not contain that history.

## 9. Open questions for the owner

1. D20: may managed mode treat a group of only zombies as finished? This changes an earlier decision.
2. Is managed mode needed at all for the intended scripts?

## Appendix: sources

- Precedents and the original source list: appendices A and B of the archived plan.
- Accepted details: [path contract](https://github.com/hoppworks/rhai/blob/4fcf99bb/.scratch/stdlib-wayfinder/issues/02-filesystem-contract.md),
  [process contract](https://github.com/hoppworks/rhai/blob/4fcf99bb/.scratch/stdlib-wayfinder/issues/03-process-contract.md),
  [TCP proposal](https://github.com/hoppworks/rhai/blob/4fcf99bb/.scratch/all-tickets/tcp-proposal.md),
  [release proposal](https://github.com/hoppworks/rhai/blob/4fcf99bb/.scratch/all-tickets/release-proposal.md).
- `cap-std`: https://github.com/bytecodealliance/cap-std
- Batch-file argument injection: https://blog.rust-lang.org/2024/04/09/cve-2024-24576.html
