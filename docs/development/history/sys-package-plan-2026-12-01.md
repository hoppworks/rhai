> **Archived 2026-12-22.** This is the former `docs/sys-package-plan.md`, kept unchanged
> apart from relative links. It holds the dated acceptance evidence. The current plan is
> [docs/sys-package-plan.md](../../sys-package-plan.md).

# Rhai `sys` package: contract, requirements matrix, and plan

This document preserves project decisions and dated acceptance evidence. Its
agent, workhorse, VM, absolute-path and proof-export instructions describe
historical runs; they are not prerequisites for building or testing Rhai.
Contributors should use the Cargo commands in [tests/README.md](../../../tests/README.md).
The infrastructure handoff is described in
[development/infrastructure-separation.md](../infrastructure-separation.md).

Current status (2026-10-08): implementation resumed by the owner's explicit
instruction. Package A, committed Child cause, is complete at its bounded Linux /
Rust 1.77.2 acceptance scope after five cumulative native allocations. Attempt 5
passed four intended baseline/mutant RED controls and both restored GREEN controls
in one archive. The production fix is present at the exact tested source hash
`d4fc28906b624f6e9368d0bef16e82e3fc29cada5142da67406fd95962153115`; the combined
independent review returned READY with no material code findings. A review of
attempt 4 had found that its process-identity observation could occur after child
exit; attempt 5 added and proved a live-identity acknowledgment before
cancellation. The 71 preserved originals were independently read back. The runner
removed its private runtime and scope after exporting evidence; the collector then
validated/exported the originals and retired the exact Workhorse stage. A fresh
closure afterward verified 113 process identities, five groups and six paths
absent. No compiled build is reusable.
The accepted evidence is under
`../.scratch/all-tickets/process-first-cause-evidence/attempt-05/originals/`;
attempt-4 evidence remains preserved as historical corroboration. Packages B–F,
the remaining ticket criteria, integrated platform acceptance and release closure
remain open; no full ticket or release completion is claimed.

On 2026-10-09, Ticket 03's separate pending-byte `Ok(0)` branch gained a
meaningful injected RED/GREEN and combined independent review. The helper now
maps zero progress to `io::ErrorKind::WriteZero`; the existing spawned-child
error path retains the cause and requests cleanup. Darwin arm64/macOS 27.0.0,
Rust/Cargo 1.77.2, `testing-environ,sys`: the exact library unit test passed
1/1 after its pre-fix assertion failed. This is deliberately injected writer
evidence, not a claim that a native pipe reliably returns `Ok(0)` or that the
full macOS stdin contract passed. Source SHA-256 is
`7abd009fcccf9ad81a5a60de4c5978177243c66c3a73118d44aa99b1bcdcc234`; pinned
lock SHA-256 is `2ba4b3a0807e32b613ff2e972b893c3fd2e0923fd91803611963f09e93265425`.
RED/GREEN logs and classification are in
`../.scratch/all-tickets/writezero-unit-20261009T2025Z/`. The combined
Standards/Spec review passed. The real Linux BrokenPipe row above remains a
separate accepted criterion. After the source change, the unfiltered
`sys_process` target was rerun on Workhorse Linux x86_64 at integrated commit
`0c6c51b98f57cb2e3ca3c8a56a64ea84f93981e3`, Rust/Cargo 1.77.2,
`testing-environ,sys`; 60 passed, 0 failed, 3 ignored, including the real
public-Engine BrokenPipe regression. Its raw log and fresh run metadata were
hash-read after export, and the exact scope was retired. Details are appended
to `../.scratch/all-tickets/writezero-unit-20261009T2025Z/proof.md`. Remaining
Ticket 03 and A–F work is open.

The same unfiltered `sys_process` target also passed on native Darwin arm64,
macOS 27.0.0, Rust/Cargo 1.77.2, `testing-environ,sys` at source commit
`8da9a8750e38709551a6db31736cc869a60fc3f5`: 48 passed, 0 failed, 1 ignored.
This includes the public blocked-stdin/spawn snapshot regression. The actual
early-close/BrokenPipe fixture is Linux-only, so native Darwin stdin-error
acceptance remains open. Its log and run metadata are in the same proof folder.

Ticket 03 X4–X6 now have partial acceptance for Linux x86_64/Rust 1.93.0 with
`testing-environ,sys`: a public Engine `run` integration test independently reads
the child's NUL-delimited argv record, verifies literal spaces/quotes/metacharacters
and a trailing empty argument, confirms the command-substitution marker is absent,
and checks direct-child reaping. The assertion-sensitivity RED and restored GREEN,
source/lock identities and exported Workhorse logs are recorded in
`../.scratch/all-tickets/process-argv-evidence/attempt-01/proof.md`. Other OS,
MSRV and feature rows remain open, as do unrelated Ticket 03 requirements.

Ticket 03 X11 is also partially accepted for Linux x86_64/Rust 1.93.0 with
`testing-environ,sys`. Its public `run` test, sensitivity control, child
readback and reaping proof are recorded in
`../.scratch/all-tickets/process-env-remove-evidence/attempt-01/proof.md`; commit
`e234e3e13f617def5670f16e81c5e7a60f7334ba` was the fork `main` head before the
X14/X16/X17 package commit.
Ticket 03 X14/X16/X17 have partial acceptance for Workhorse Linux x86_64 and
Darwin arm64/macOS 27.0.1 (kernel 27.0.0), both with Rust/Cargo 1.93.0 and
`testing-environ,sys`. The public Engine tests prove ordinary successful `run`
with empty stdout/stderr, exact string stdin through `run`, and an exact 1 MiB
Blob round-trip through `run_raw` while the child concurrently writes 256 KiB to
each captured stream. Child-written readback and direct-child reaping are
asserted independently. The Linux wrong-expectation controls are reused for the
byte-identical Darwin test functions/helper; the combined review confirmed this
transfer is applicable. Linux evidence is in
`../.scratch/all-tickets/process-io-contract-evidence/attempt-01/proof.md`;
Darwin's run, cleanup readback and READY review are in
`../.scratch/all-tickets/darwin-io-contracts-20261008/attempt-01/proof.md`.
Other OS, MSRV, feature and unrelated Ticket 03 rows remain open.

Ticket 03 X24 is partially accepted for Workhorse Linux x86_64, Rust/Cargo
1.93.0 and 1.77.2, and `testing-environ,sys`; the combined review is READY.
Attempt 01 remains partial because `wait()` preceded the terminal `try_wait()`;
attempt 02 stopped before Cargo on a helper identity check. Attempt 03 passed
the direct post-exit observation and an exact assertion sensitivity control,
with independent PID/reaping readback; attempt 04 adds the exact Rust/Cargo
1.77.2 GREEN row. Preserve the attempt records under
`../.scratch/all-tickets/process-try-wait-evidence/x24-try-wait-20261007-1705z-6a92d/`.
Other OS, MSRV, feature and unrelated Ticket 03 rows remain open.

On 2026-10-09 the combined X24 review additionally accepted Linux x86_64
Rust/Cargo1.77.2 profiles `testing-environ,sys,sync`, `sys,no_float`,
`sys,sync,no_float`, and `sys,only_i32,no_float`, with exact assertion RED/restored
GREEN and independent PID readback. The same review accepts native Darwin arm64/macOS
27.0.1, Rust/Cargo1.77.2, `testing-environ,sys` and `testing-environ,sys,sync`,
also with RED/GREEN and exact PID readback. The first Linux standard row remains
reused from attempt04; it was not rerun. Full X24, other Darwin profiles, Windows,
and unrelated Ticket03 rows remain open. Proof and combined review: `../.scratch/rhai-wayfinder-replan-20261008/results/linux-x24-features-20261009T1729Z/`.

Historical status: decisions D1 to D12 accepted on 2026-09-29; phase 1 implemented on branch
`claude/vibrant-sagan-3g1pxn` (this fork only, no upstream submission yet). Supersedes the
2026-09-29 precedents survey; that survey is condensed into Appendix A.

Review update (2026-09-30): phase 1 is implemented but not accepted under the new
strict verification contract. Four filesystem/fixture findings remain open. The
owner-approved [path contract](../../../.scratch/stdlib-wayfinder/issues/02-filesystem-contract.md#answer)
clarifies required behavior; historical implementation notes below are not proof
that those requirements pass.

The package gives Rhai scripts access to the host filesystem, environment, and child
processes. The host decides how much authority a script gets. Nothing in this package is
enabled by default.

## 1. Goal and non-goals

Goal for the first release (v0.1 of the package, gated behind the `sys` cargo feature):

- Environment: read variables and the working directory.
- Filesystem: whole-file read and write, directory listing and mutation, metadata.
- Processes: run a program to completion with captured output, or spawn it and wait, with
  timeout, output cap, stdin data, and kill.
- Authority: every capability above is granted by a host-built `SysConfig`; the default
  config denies everything.

Non-goals for v0.1, deferred to later phases or separate packages:

- Networking (TCP, UDP, HTTP). Separate package, separate feature, separate plan.
- Async or event-loop integration. All calls block the calling thread.
- Shell execution. No `sh -c`, no `cmd /C`, no string command lines.
- Streaming file handles. rhai-fs already provides these; v0.2 adds a compatible subset.
- Mutating the process environment (`set_var`). Process-global, unsound with threads.

## 2. Decisions

Each decision names a recommendation. Items marked "needs owner sign-off" block the next phase.

| ID | Topic | Recommendation | Rationale | Status |
|---|---|---|---|---|
| D1 | Where the code lives | In-tree at `src/packages/sys/`, behind cargo feature `sys`, not part of `StandardPackage` or the `default` feature set. | Fastest path on this fork. Extracting to a `rhai-sys` crate later is mechanical, because the package only uses the public plugin API. | accepted |
| D2 | Authority model | Host constructs `SysConfig` (fs roots, program allow-list, env policy, limits) and builds `SysPackage::new(config)`. `SysConfig::default()` denies everything; `SysConfig::permissive()` allows everything for trusted scripts. | Matches Deno's permission model and the "explicit authority" conclusion of the survey. Deny-by-default means forgetting to configure is safe. | accepted |
| D3 | Filesystem confinement | Use the `cap-std` crate. Each configured root becomes a `cap_std::fs::Dir`; script paths resolve relative to a root and cannot escape it, including via symlinks. | Hand-rolled `canonicalize` + `starts_with` checks are racy against symlink changes. `cap-std` is maintained by the Bytecode Alliance and is the reference implementation of this idea. Optional dependency, pulled only by `sys`. | accepted |
| D4 | Process API shape | Options-map style, not a builder: `run(program, args)` and `run(program, args, options)` return a result map; `spawn(program, args, options)` returns a `Child` handle. | Rhai plugin methods on `&mut T` return unit, so builder chaining does not work without cloning. An options map is idiomatic Rhai, trivially serializable, and easy to test. Rune's process module shows the builder style and its awkwardness. | accepted |
| D5 | Error model | OS and policy failures raise `EvalAltResult::ErrorRuntime` whose payload is a `SysError` value (enum: `Denied`, `Io`, `Timeout`, `OutputLimit`, `NotUtf8`) registered as a script type with getters `kind`, `message`, `io_kind`, `op`, `target`. Scripts catch it with `try`/`catch`. A non-zero exit code is data in the result map, never an error. | Mirrors Rust: `Command::output()` succeeds on non-zero exit. Hosts get the value back with `Dynamic::try_cast::<SysError>()`. Rhai's `ErrorSystem` was the first choice but the interpreter marks it uncatchable (`EvalAltResult::is_catchable`), which would defeat script-side handling; `SysError::Io` therefore stores `io::ErrorKind` plus message instead of the non-`Clone` `io::Error`. | accepted, revised during phase 1 |
| D6 | Paths | Strings in, strings out. Non-UTF-8 names raise `SysError::NotUtf8`. No opaque path type in v0.1. | Rhai strings are UTF-8, `OsString` is not. Keep the surface small; a `Path` type can come with rhai-fs compatibility in v0.2. | accepted |
| D7 | Timeout | Poll `Child::try_wait()` at a coarse interval (10 ms) until the deadline, then kill and mark `timed_out: true`. No extra thread, no extra dependency. | `std` has no `wait` with timeout. Polling is portable and adequate for script use. | accepted |
| D8 | Windows batch files | Refuse programs ending in `.bat` or `.cmd` unless the config sets `allow_batch_files`. Document MSRV 1.77.2 for the `sys` feature. | CVE-2024-24576: Windows batch arguments pass through `cmd.exe` and were injectable. `std` fixed quoting in 1.77.2; refusing by default removes the whole class. | accepted |
| D9 | Child drop semantics | `kill_on_drop: true` by default; option to disable. `Child` is `Shared<Locked<...>>` so it works under `sync`. | Scripts are short-lived and error-prone; an orphaned child outliving the script is the surprising outcome. Rust's `Child` neither kills nor reaps on drop, so the package must. | accepted |
| D10 | Feature gating | `sys` implies `std`. Combining `sys` with `no_std` or a wasm32 target is a `compile_error!`. | Nothing here can work without an OS. Failing loudly beats an empty package. | accepted |
| D11 | Output encoding | `run` returns `stdout` and `stderr` as strings, lossily converted. `run_raw` returns blobs. | Most scripts want text. Lossy conversion never fails; scripts needing bytes opt in. | accepted |
| D12 | rhai-fs compatibility | Where a v0.1 function overlaps rhai-fs (`cwd`, `exists`, `create_dir`, `remove_dir`, `remove_file`), keep the same name and argument order. Divergences are listed in the docs. | Two incompatible fs APIs in one ecosystem help nobody. | accepted |

## 3. Script-facing contract (v0.1)

Names are final only after owner review. Everything below is registered by `SysPackage`
as global functions.

### 3.1 Environment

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

### 3.2 Filesystem

All paths are resolved against a configured root. An absolute path must lie inside a root;
a relative path is resolved against the first root. `..` and symlinks cannot leave a root
(enforced by `cap-std`, not by string inspection). The host-configured root must
identify the directory selected by OS path resolution, preserving symlink/parent
semantics. Unrestricted mode retains ordinary host filesystem path behavior while
still enforcing the configured access level. Exact alias, traversal, symlink and
multiple-root rules and regression expectations live in the accepted
[path contract](../../../.scratch/stdlib-wayfinder/issues/02-filesystem-contract.md#accepted-path-contract).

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

Policy: each root carries `FsAccess::Read`, `FsAccess::ReadWrite`, or
`FsAccess::ReadWriteDelete`. A write to a read-only root raises `SysError::Denied`.

### 3.3 Processes

```rhai
let r = run("git", ["status", "--short"]);
let r = run("git", ["status"], #{
    cwd:        "/repo",          // must be inside a configured fs root
    env:        #{ GIT_PAGER: "cat" },
    env_clear:  true,             // start from an empty environment
    env_remove: ["GIT_DIR"],
    stdin:      "input text",     // String or Blob; () closes stdin
    timeout:    5.0,              // seconds; () means none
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

The initial release also includes host-selected managed process groups/jobs,
alongside direct-child supervision. Managed mode terminates associated workers on
cancellation and closes its task scope at normal completion. Scripts cannot downgrade
host-required supervision; unavailable scope setup fails explicitly. This does not
sandbox file/network access or guarantee termination of escaped descendants.
The precise lifecycle, diagnostics and native acceptance contract is recorded in
[process contract](../../../.scratch/stdlib-wayfinder/issues/03-process-contract.md#answer).
Configuration spelling and Rust error compatibility remain API-review work.

### 3.4 Host API

```rust
let cfg = SysConfig::default()
    .fs_root("/srv/app/data", FsAccess::ReadWrite)
    .programs(ProgramPolicy::AllowList(vec!["git".into(), "ffmpeg".into()]))
    .env(EnvPolicy::AllowList(vec!["HOME".into(), "PATH".into()]))
    .default_timeout(Some(30.0))
    .max_output(8 * 1024 * 1024)
    .kill_on_drop(true);

let mut engine = Engine::new();
engine.register_global_module(SysPackage::new(cfg).as_shared_module());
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

## 4. Requirements and test matrix

Every row becomes at least one test. "Source" names the precedent that motivated the case;
tests are written from scratch against this contract. Phase numbers refer to section 6.

### 4.1 Policy (P)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| P1 | Default config, any fs call | `SysError::Denied` | Deno permissions | 1 |
| P2 | Default config, `run` | `SysError::Denied` | Deno | 2 The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| P3 | Read on read-only root | succeeds | own | 1 |
| P4 | Write on read-only root | `Denied` | own | 1 |
| P5 | `remove_dir_all` on `ReadWrite` root | `Denied`; needs `ReadWriteDelete` | own | 1 |
| P6 | Path with `..` escaping root | `Denied`, and no fs access happened | cap-std, Lua `files.lua` | 1 |
| P7 | Symlink inside root pointing outside | `Denied` | cap-std | 1 |
| P8 | Absolute path inside root | resolves | own | 1 |
| P9 | Absolute path outside any root | `Denied` | own | 1 |
| P10 | Program not in allow-list | `Denied` before spawn | Deno `--allow-run` | 2 The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| P11 | `cwd` option outside fs roots | `Denied` | own | 2 |
| P12 | `env_var` not in allow-list | `()` | own | 1 |
| P13 | `.bat` / `.cmd` program on Windows, default config | `Denied` | CVE-2024-24576 | 3 |
| P14 | Host root contains symlink followed by `..` | OS-selected root only; lexical substitute untouched | review regression | phase 1 repair |

### 4.2 Environment (E)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| E1 | Variable set in parent | returned | Lua `os.getenv` | 1 |
| E2 | Variable unset | `()` | Lua | 1 |
| E3 | `env_vars()` under `All` | contains a known variable | QuickJS `std.getenviron` | 1 |
| E4 | Non-UTF-8 variable value (Unix only) | `NotUtf8` or skipped in `env_vars`, documented | own | 3 |
| E5 | `cwd()` | equals `std::env::current_dir()` | rhai-fs `cwd` | 1 |

### 4.3 Filesystem (F)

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
| F22 | Unrestricted absolute/sibling-relative symlinks and symlink/parent paths | Corresponding host operation semantics; grants still enforced | review regression | phase 1 repair |
| F23 | Supported configured/canonical/macOS-prefix spellings of a root | Same authority and payload; no permission fallback | review regression | phase 1 repair |

### 4.4 Processes (X)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| X1 | Program found, exit 0 | `success`, `code == 0` | all | 2 |
| X2 | Program not found | `Io` with `NotFound`, before any child exists | Lua, QuickJS | 2 The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| X3 | Exit code non-zero | `success == false`, `code == N`, no error raised | Rust `Command::output` | 2 |
| X4 | Arguments with spaces and quotes | fixture echoes argv exactly | Deno, Rust std tests | 2 The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| X5 | Argument containing `$HOME`, `|`, `;`, `&&` | passed literally, fixture sees the raw string | Lua `os.execute` (counter-example) | 2 The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| X6 | Empty argument `""` | preserved as an empty argv entry | Rust std tests | 2 The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| X7 | `cwd` option valid | fixture reports that directory | QuickJS `os.exec` | 2 |
| X8 | `cwd` option missing directory | `Io`, no child spawned | QuickJS | 2 The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| X9 | `env` override | fixture sees the value | QuickJS | 2 |
| X10 | `env_clear` | fixture sees only overrides | Rust `env_clear` | 2 |
| X11 | `env_remove` | fixture does not see the variable | Rust `env_remove` | 2 The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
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

### 4.5 Engine integration (R)

| ID | Case | Expected | Source | Phase |
|---|---|---|---|---|
| R1 | `sys` off | no symbols exported, no dependency compiled | Rhai feature conventions | 1 |
| R2 | `sys` + `no_std` | `compile_error!` | D10 | 1 |
| R3 | `sys` + `no_index` | `run` without args still works; array-taking overloads absent | Linux accepted: default-profile public Engine `run(program)` returns success/code 0 and complete captures; a host-Scope-injected Rhai Array is rejected with `ErrorFunctionNotFound` for `run(program, args)`. Reuse the accepted `testing-environ,sys,no_index,sync,unchecked` scalar `run(program, options)`/cwd/child-readback/absent-`run_raw` evidence. Full source/lock binding and attempt history: `.scratch/all-tickets/linux-r3-noindex-scalar-20261015/attempt-06/proof.md`. Other release target/platform coverage remains open. | 2 |
| R4 | `sys` + `no_object` | incompatible; explicit `compile_error!` | accepted D10 and ticket06 | 2 |
| R5 | `type_of` on `Child` | `"Child"` | Rhai time tests | 2 |
| R6 | `metadata` feature | doc-comments on every function render | Rhai conventions | 4 |
| R7 | `try { ... } catch (e)` around a denied call | `e` is a `SysError`; `e.kind` is the variant name, `e.message` starts with it, `e.io_kind` names the `io::ErrorKind` for I/O errors, and the script continues after the catch | D5 | 1 |

Current native POSIX R6 metadata coverage at Rust/Cargo 1.77.2 is accepted for
the recorded `metadata,serde` baseline and five further exact feature profiles
on each of Darwin and Linux. Package-isolated public Engine JSON contains
nonempty rendered comments on every registered function: 52 Sys/36 Net entries
under `no_index`, 70 Sys/44 Net in the numeric profiles, and 44 Net under
`net,no_object,metadata`. The initial Net test exposed missing
`NetError.to_string` comments; one Rust doc comment fixed it. Intended RED
controls, restored full metadata/policy targets, source binding, exact cleanup
and combined reviews are in
`.scratch/all-tickets/posix-r6-all-metadata-20261130/proof.md`. Native Windows,
other feature combinations and release-wide R6 remain open.

Linux host-target negative-gate status (2026-10-15): R2 (`sys,no_std`) and R4 (`sys,no_object`) have accepted compiler-diagnostic proofs on lllm Linux x86_64/Rust 1.77.2; the related `net,no_std` and combined `sys,net,no_std` checks also emit their intended diagnostics. See `.scratch/all-tickets/unsupported-feature-release-20261015/proof.md`. WASM targets were not installed for that proof; it did not close the release matrix.

WASM diagnostic addendum (2026-11-29): On macOS 27.2.1 arm64 with Rust/Cargo
1.93.0 and already installed `wasm32-unknown-unknown` and `wasm32-wasip1`
targets, `cargo +stable check --target <target> --no-default-features --features std`
passed for each target. `cargo +stable check --target <target> --features net`,
`sys`, and `sys,net` each failed with the explicit feature-unavailable diagnostic
(both diagnostics in the combined case). On `wasm32-unknown-unknown`, removing
only the `net` compile-error gate in a disposable source copy made the otherwise
identical `net` check succeed, demonstrating sensitivity to that gate. The
restored source in both runs used `src/packages/mod.rs` SHA-256
`f5931051809962b5b7a0e527492bd6529b0c901ec4b30e7712cf155463db151d`,
`Cargo.toml` SHA-256 `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`,
and generated lock SHA-256 `1f7014d7558c65c2a507e7a0036222509fbcde9e8126b08b82c8866a54b20866`.
Raw logs, statuses and finite-run controls are retained locally at
`$HOME/projects/rhai-dev-infra/verification-20261129-wasm/`; both exact owned
session scopes were retired. This accepts only these cross-target compiler
diagnostics and core checks at Rust 1.93.0. Rust 1.77.2, other targets and
runtime behavior remain unverified.

## 5. Test infrastructure

The fixture design is retained. Earlier Wine/install and CI proposals below are
historical; the native, no-install and disabled-Actions constraints in the accepted
release contract and current section6 govern future execution.

- Files: `tests/sys_policy.rs`, `tests/sys_env.rs`, `tests/sys_fs.rs`, `tests/sys_process.rs`,
  each starting with `#![cfg(feature = "sys")]`, following the existing `tests/time.rs` style.
- Fixture process: no separate binary. The process test binary re-executes itself via
  `std::env::current_exe()` with `--exact sys_fixture_entry --nocapture` and an environment
  variable `RHAI_SYS_FIXTURE=<mode>`. The `sys_fixture_entry` test function checks that variable
  and, when set, behaves as the fixture (echo argv as JSON lines, echo stdin, print env, write
  N bytes to both streams, sleep, exit with a code, or raise a signal on Unix) and exits. When
  the variable is unset it returns immediately, so normal test runs are unaffected. This is the
  pattern Rust's own `std::process` tests and `assert_cmd` use; it works under plain
  `cargo test` on every platform.
- Temporary directories: `std::env::temp_dir()` joined with the crate name, process id and an
  atomic counter. Cleaned up by a guard struct on drop. No `tempfile` dependency.
- Platform gating: Unix-only rows use `#[cfg(unix)]`, Windows-only rows `#[cfg(windows)]`.
  Every row runs on at least one CI OS.
- Windows without a Windows machine: the suite runs under Wine. Verified on 2026-09-29 with
  Wine 9 on Linux: 43 of 43 tests pass, the same as natively on Linux. Wine needs a UTF-8
  locale, otherwise non-ASCII file names fail with `NotFound`.

  ```bash
  rustup target add x86_64-pc-windows-gnu
  apt-get install -y --no-install-recommends wine64 gcc-mingw-w64-x86-64
  export WINEDEBUG=-all WINEPREFIX=/tmp/rhai-wine LANG=C.UTF-8 LC_ALL=C.UTF-8
  cargo test --features testing-environ,sys --target x86_64-pc-windows-gnu --no-run \
      --test sys_policy --test sys_env --test sys_fs
  for exe in target/x86_64-pc-windows-gnu/debug/deps/sys_*.exe; do wine64 "$exe"; done
  ```

  Wine is a check, not proof: quoting of process arguments and `cmd.exe` behaviour in
  phase 2 and 3 still need one run on real Windows via the CI matrix.
- CI: `.github/workflows/build.yml` gains matrix rows
  `--features testing-environ,sys` and `--features testing-environ,sys,sync,no_index` on
  ubuntu, plus `--features sys` on the existing windows and macos jobs. The wasm32 rows
  must not include `sys`.

## 6. Remaining acceptance plan — revised 2026-10-08

**Current execution plan.** The owner explicitly resumed implementation after this
plan was revised. Package A is complete at its recorded Linux/Rust 1.77.2 scope
after attempt 5 closed the live-child identity gap found in review of attempt 4;
Package B remains open after its documented infrastructure stops, with its
criterion map complete. Package E's Workhorse/native3 route remains stopped after
three pre-assertion infrastructure failures and its exhausted follow-up. A separate
bounded Darwin run passes the current sys/net metadata assertions and real
process-example readbacks. Public API documentation is now updated; after a reviewer
found the timed `Child.wait` comments omitted unit-on-timeout and non-cancellation,
the targeted sys metadata assertion passed in both default-float and `no_float`
profiles. The combined package review returned READY after rechecking the
corrected comments, assertions, evidence and docs. Package E is integrated at
fork main `04d9a797...`. The two Darwin system-prefix alias assertions are
reviewed and integrated at `ad980d80...`; this closes only those F23 subcriteria.
Packages B, C, D, F and release acceptance remain open. The remaining F23
root-spelling behavior is reviewed on native Darwin through the complete
`sys_policy` target: expected-RED sensitivity control, then 26/26 passing tests
with five root-path cases at `ad980d80...`. This closes only the macOS sys-policy
slice of F23, not the other platform/feature rows or Package C. The direct Darwin
combined sys/net target now passes at source `055a068...`: locked metadata and the
expected-RED assertion are preserved in attempt 01, and the green run passed 1/1
in attempt 02. Its initial wrapper stopped on Rust's multiline failure formatting,
not a product assertion. The combined independent review returned READY on 2026-10-08. This closes only one
`testing-environ,sys,net` coexistence slice; Package C remains open for native
process/lifecycle behavior and remaining OS/feature rows. Darwin X25 now has one
reviewed managed-spawn/kill/wait row. X26's repeat-kill row and X27's direct-child
final-drop row are also reviewed at arm64/macOS 27.0.1 with Rust/Cargo 1.93.0;
their managed final-drop reference is explicitly historical at e5b55460… / macOS
27.0. Existing full-suite evidence also contains both X28 `kill_on_drop=false`
cases at that older source and environment. Combined review confirmed the
relevant lease-drop logic and tests/helpers remain applicable through d3281a7;
reuse the historical named rows without claiming a fresh macOS 27.0.1 execution.
The exact X29 Darwin lifecycle test produced the intended RED and passed GREEN
on native arm64/macOS 27.0.1 with Rust/Cargo 1.93.0. Its combined independent
review returned READY and confirmed the fixture overlay preserves the committed
X29 behavior. The named Linux and Darwin X29 rows are accepted; Windows, other
OS, feature and MSRV rows remain open. This section is the single current plan;
the campaign state records evidence and ownership. Historical estimates do not
allocate retries or certify completion.

**Accepted partial criterion: X28, Darwin `unchecked`.** On Darwin arm64/macOS
27.0.1 with Rust/Cargo 1.77.2 and `testing-environ,sys,unchecked`, the public
Engine test `direct_spawn_kill_on_drop_false_preserves_child_and_capture` passed
with an assertion-sensitivity RED and restored GREEN. After dropping the final
client handle and Engine, the child remained alive, acknowledged an independent
challenge, completed 524288-byte stdout and stderr writes, and was independently
observed absent after natural exit. The exceptional cleanup guard also passed an
inverted-assertion RED after verifying exact process identity, issuing SIGKILL,
and reading ESRCH. Current source, mutant and lock hashes plus raw logs are in
`../.scratch/all-tickets/darwin-drop-false-unchecked-20261009/attempt-06.md` and
its attempt directory; combined independent review passed. Other X28 platforms
and feature profiles, and the remaining Ticket 03 criteria, remain open.

**Accepted partial criterion: X29, Darwin `unchecked`.** The exact
`script_throw_drops_and_reaps_a_live_child` public-Engine contract passed on
arm64/macOS 27.0.1 with Rust/Cargo 1.77.2 and `testing-environ,sys,unchecked`.
It exercised a live child through a Rhai throw, rejected a wrong-message
expectation, and independently verified controller/fixture ESRCH plus watchdog
closure. Cargo status was 0 and the scoped runtime/scope were retired. The outer
runner exit code is explicitly unknown because zsh bookkeeping failed after the
test; this is recorded without inferring it from Cargo's result. Raw evidence,
hashes and combined review are in
`../.scratch/all-tickets/darwin-x29-unchecked-20261009/attempt-01.md`. Other X29
platform, feature and toolchain rows remain open.

**Accepted partial criteria: X28/X29, Darwin base features.** One shared scoped
build and lock ran `direct_spawn_kill_on_drop_false_preserves_child_and_capture`
and `script_throw_drops_and_reaps_a_live_child`, each 1/1, on Darwin
arm64/macOS 27.0.1 with Rust/Cargo 1.77.2 and `testing-environ,sys`. X28 confirms
post-drop live-child challenge, complete 524288-byte capture on each stream and
natural exact-PID ESRCH. Its matching RED and exceptional cleanup control are
reused from the reviewed unchecked attempt because the source/assertion/guard
are byte-identical and not feature-gated. X29 confirms the live-child throw,
wrong-message control, independent controller/fixture ESRCH and watchdog
closure. Combined review, hashes, outputs and exact scope retirement are recorded
in `../.scratch/all-tickets/darwin-process-lifecycle-base-20261009/attempt-01.md`.
These are named partial rows only.

**Accepted partial criteria: X26/X27, Darwin base features.** One shared scoped
Rust/Cargo 1.77.2 build ran `spawn_returns_while_large_stdin_is_blocked_and_wait_snapshots_are_stable`
and `nonfinal_child_clone_drop_keeps_the_real_child_available`, each 1/1, on
arm64/macOS 27.0.1 with `testing-environ,sys`. X26 independently records exit
code 17, stable cached snapshots, two post-completion kills and ESRCH. X27
records operational nonfinal clone use followed by final `kill_on_drop=true`
termination and controller/fixture/watchdog ESRCH. Combined review reused the
Darwin 1.93 RED controls because their mutation targets, fixture and applicable
process path remain unchanged. Evidence and exact scope cleanup:
`../.scratch/all-tickets/darwin-child-drop-20261009/attempt-01.md`. These named
rows do not cover managed final-drop, other platforms or the full matrix.

**Accepted partial criterion: X30, Linux descriptor stability.** The real entry is
`tests/sys_process.rs::repeated_public_run_calls_keep_fd_count_stable`: the
ordinary acceptance test launches the ignored census test by exact name in a
fresh child process, isolating its process-wide descriptor census from other
integration tests. The child uses public Rhai `Engine::eval` to run `/bin/true`
200 times after one warm-up and compares its OS `/proc/self/fd` census before
and after. The exact command is
`cargo +1.93.0 test --locked --features testing-environ,sys --test sys_process repeated_public_run_calls_keep_fd_count_stable -- --exact --nocapture --test-threads=1`.
This is independent of the exhausted Package B and E routes and needs no shared
service. The first run initializes the persistent package cleanup worker before
the baseline. The parent test gives the isolated child a 60-second deadline,
captures stdout/stderr in temporary files, and on timeout kills its process
group, kills and reaps the direct child, and includes captured output in the
failure. On 2026-10-07 attempt 06, a wrong expected descriptor count failed at
the X30 assertion inside the isolated child, then the restored source passed
all 200 calls. The independent `/proc/self/fd` census read back four
descriptors both before and after; task and cleanup-worker counts also returned
to baseline. A combined review on 2026-10-08 confirms this proof remains
applicable at source revision `c644085ccf65160bd3d39f5353e8b933310ffe03`:
the X30 acceptance and census helpers are unchanged. `run_map` now adds
Managed-scope fault setup and takes fault state earlier; this test uses default
DirectChild scope, no injected fault and no custom cwd, so those changes do not
alter its descriptor path. This closes only the Linux x86_64, Rust/Cargo 1.93.0,
`testing-environ,sys` row. Other X30 matrix rows and Ticket 03 remain open. No
product correction or duplicate run was needed. The bounded run took
31.534 seconds of aggregate Cargo time; periodic samples observed up to four
owned processes, 910,152 KiB RSS, and 1,284,764 KiB private storage (not
continuous peaks), with no sampler retry. The canonical scoped runner followed
fresh Workhorse source/toolchain, active-slot and actual filesystem capacity
checks. All nine test-output hashes and 21 staged/exported file hashes matched
the Workhorse readback. The private runtime and exact owned scope were removed;
no private Cargo build is reusable.

The current-source X30 test now has native Darwin arm64/Rust-Cargo 1.77.2
`testing-environ,sys` and `testing-environ,sys,unchecked` rows. Its isolated
child runs `/usr/bin/true` through the public Engine 200 times and compares
fresh `/dev/fd` counts; both restored profiles observed 4→4. Deliberately
wrong `baseline + 1` controls failed after the 200 calls. The affected
Linux test path was rechecked at the identical candidate source and optional
lock: base and unchecked restored to 3→3 tasks, 4→4 FDs and 1→1 cleanup
workers after matching wrong-count controls. All eight Cargo runs, both
scoped runners, 28-file Darwin and 30-file Linux exports, exact owned
cleanup and one combined independent Standards/Spec review passed. See
`.scratch/all-tickets/posix-x30-fd-stability-20261130/proof.md`. This
accepts endpoint FD stability for those named OS/profiles; no per-child PID
reaping, intermediate peak, Windows handle count, other features or whole
Ticket 03 is inferred.

At the same current-source X30 seam, native Darwin arm64 and LLLM Linux
x86_64/Rust-Cargo 1.77.2 now also accept the `sync`, `sync,unchecked`,
`no_float`, `sync,no_float`, `unchecked,no_float`, and
`sync,unchecked,no_float` endpoint-FD rows. The test-only Unix `CommandExt`
import is available under `no_float`; no production source changed. Each
host/profile completed 200 public Engine `run` calls before an intentionally
wrong final FD expectation failed (Cargo 101), then passed the restored
assertion (Cargo 0). All Darwin runs observed FDs 4→4; all Linux runs observed
tasks 3→3, FDs 4→4 and cleanup workers 1→1. Original source/lock and
toolchain hashes, 51/55 verified export files, runner 0 and exact own-scope
cleanup passed one combined independent Standards/Spec review. See
`.scratch/all-tickets/posix-x30-feature-matrix-20261130/proof.md`. This
accepts the twelve named endpoint rows only; Windows handles, intermediate
peaks, independent reaping of each child, other features and whole X30,
Ticket 03 or release acceptance remain open.


**Native f32 process addendum (combined review READY, 2026-10-08).**
Darwin arm64 and Linux x86_64, Rust1.77.2,
`testing-environ,sys,net,f32_float`, accept the exact public Engine process test
`f32_process_timeouts_validate_before_launch_and_preserve_host_output_bounds`.
Five invalid duration values are denied before child effects; a finite fractional
timeout completes a real child normally; script4096 cannot raise the host4-byte
output cap. Fresh child records, exact bounded output and ESRCH reaping support
the result. Each OS has one intended equality-assertion RED101 and restored
GREEN0 with exact source/lock/profile bindings. Original export and owned scope
retirement are recorded in
[the f32 proof](../../../.scratch/rhai-wayfinder-replan-20261008/results/f32-process-20261008T162316Z-515571ed/proof.md).
Existing actual Condvar-entry X31 proofs remain applicable at unchanged Unix
backend bytes; a newer before-call fixture pass does not establish wait entry
or invalidate those original rows. These are narrow accepted rows; Windows,
unselected lifecycle/fault/profile work and integrated A–F closure remain open.

**Additional native result: X31, Linux blocking wait (combined review READY 2026-10-08).**
The accepted shared-Child proof above covers three named Rust/Cargo 1.77.2
feature rows, but its synchronization signal precedes the public wait call. A
separately retained Workhorse proof adds Linux x86_64 blocking-entry rows at
Rust/Cargo 1.77.2 for `testing-environ,sys,sync` and
`testing-environ,sys,sync,no_float`. Both profiles have the expected assertion
RED for a deliberately wrong wait-entry condition and a restored GREEN with one
passing test. They observe wait entry, a nonterminal child at cancellation,
waiter wakeup and exact-PID `ESRCH`; the compatible lock, restored test bytes,
toolchain and process identities are retained in
`../.scratch/all-tickets/linux-wait-entry-evidence-88/`; its inner
`package-result.json` left `acceptance_claim:false` pending an independent
cleanup readback. The outer evidence at
`../.scratch/all-tickets/linux-wait-entry-outer-evidence-88/` records exact PID,
scope and runtime cleanup, closing that dependency. The combined
current-source review returned READY, as recorded in
`../.scratch/all-tickets/linux-wait-entry-proof.md` and
`../.scratch/all-tickets/linux-wait-entry-review.md`: the blocking-entry test
function is byte-identical at its captured source
`08507d6831f73f28aa0b95a4255c5df8ebe2ec13`
and `c644085ccf65160bd3d39f5353e8b933310ffe03`, and the intervening production
deltas do not change the exercised wait/kill behavior.

On 2026-10-08, the current
`src/packages/sys/process/unix.rs::tests::public_wait_is_cancelled_after_entering_condvar`
test also passed on Workhorse Linux x86_64 with Rust/Cargo 1.97.1 and
`testing-environ,sys,sync`. It evaluates Rhai `spawn`, `wait`, and `kill` with a
real shell child held on a FIFO. The test observes the wait-entry counter and
reacquires the child snapshot mutex while the independently recorded child is
still nonterminal, confirming the waiter reached `Condvar::wait` before public
cancellation; the waiter wakes and the exact PID is independently confirmed
reaped with `ESRCH`. The retained compatible lock passed full
`cargo metadata --locked` against the current manifest before the test. Full
output, hashes, toolchain, resource measurements and cleanup readback are in
`../.scratch/all-tickets/linux-shared-child-evidence-87/blocking-entry-current/`.
These results add only the two Rust/Cargo 1.77.2 profiles above and the Linux
x86_64 Rust/Cargo 1.97.1 `testing-environ,sys,sync` blocking-entry row. Other
OS, MSRV and feature rows remain open; no product change or repeat of the
existing shared-child matrix was needed.

**X24 attempt 01 — partial historical evidence.** The test
`tests/sys_process.rs::direct_spawn_try_wait_returns_unit_until_child_exits`
started a real child through the public Rhai `spawn` API, matched the child PID
to its readiness record, verified it remained alive while `try_wait()` returned
unit, and later read a successful exit and reaping. Its test order called
`wait()` before terminal `try_wait()`, however, so `wait()` could have consumed
the exit and populated the cached snapshot. This run therefore did not establish
that `try_wait()` itself observes natural exit. The original RED/GREEN logs,
source identities, Workhorse export readback, nine case-output hashes and exact
scope-cleanup receipt remain valid for the pending-state observation only at
`../.scratch/all-tickets/process-try-wait-evidence/x24-try-wait-20261007-1705z-6a92d/attempt-01/`.

The focused test polls public `Child.try_wait()` after opening the release gate,
requires its non-unit exit map before any `wait()` call, validates code 0 and
success, and then confirms `wait()` returns the cached result and the exact PID
is reaped. Attempt 02 stopped before Cargo because its helper compared the
modified test overlay (`7ddc87f6…d14017`) with the immutable archive's baseline
test member (`166efccd…1013`); the frozen manifest confirms those are distinct
identities. The corrected helper checks the archive member against its frozen
per-file hash, then checks the replacement overlay separately. Attempt 03 reused
only the unchanged byte-verified source archive and accepted Cargo lock, not the
deleted private build. Its expected assertion RED reached the intended direct
post-exit assertion (exit 101), then restored GREEN passed (exit 0). The result
records PID 1760685 alive while pending, unit from pending `try_wait`, exit code
0 directly observed by terminal `try_wait()` before `wait()`, `wait()` returning
the cached result, and exact-PID ESRCH reaping. All nine proof-output hashes
matched local readback; the eight attempt-03 stage files other than its unpinned
staging note matched the stage. The remote 250-byte note is preserved at
`../.scratch/all-tickets/process-try-wait-evidence/x24-try-wait-20261007-1705z-6a92d/attempt-02/remote-stage/staging-note.txt`
and matches the cleanup receipt (SHA-256
`a4f02291fb1216e92c654af77905f0d541fe5f2e57618b2c0c3564cd3050768c`). The
later 459-byte attempt-03 local note was neither a pinned input nor uploaded.
Periodic samples observed at
most 3 owned processes, 884,124 KiB RSS, and 1,265,292 KiB private storage; these
are sampled values, not continuous peaks. The private runtime was removed by the
runner and the exact owned scope was retired after export; the cleanup receipt
records 34 files and 140,317,766 bytes removed. Evidence is under
`../.scratch/all-tickets/process-try-wait-evidence/x24-try-wait-20261007-1705z-6a92d/attempt-03/`.
**X24 attempt 04 — Workhorse Linux x86_64, Rust/Cargo 1.77.2; combined review READY.** The exact
filtered test passed with `testing-environ,sys`. It observed the real child alive
while public `try_wait()` returned unit, then obtained exit code 0 from terminal
`try_wait()` before `wait()`, confirmed the cached `wait()` result, and verified
the child was reaped (`ESRCH`). The assertion sensitivity control was reused from
attempt 03 because the test source hash and product source hash are unchanged;
the prior expected RED was not rerun. All six output hashes matched local
readback. Periodic samples observed at most 6 owned processes, 962,432 KiB RSS,
and 749,440 KiB private storage (not continuous peaks). The scoped runner removed
its private runtime; after export, the exact Workhorse stage/output scope was
removed and read back absent with no referencing processes. Evidence is under
`../.scratch/all-tickets/process-try-wait-evidence/x24-try-wait-20261007-1705z-6a92d/attempt-04/`.
The combined review found no material issue. X24 is partially accepted for
Workhorse Linux x86_64, Rust/Cargo 1.93.0 and 1.77.2, with
`testing-environ,sys`; other OS, feature and unrelated Ticket 03 rows remain
open.

**X24 Darwin `testing-environ,sys`, Rust/Cargo 1.77.2 — accepted partial row.**
The public-Engine test passed as part of the unfiltered Darwin `sys_process`
target at source `8da9a875…`, with a matching assertion-sensitive RED run on the
same lock and Unix product source. It observed live-child/unit while pending,
terminal exit code 0 from `try_wait()` before `wait()`, the cached `wait()`
result, and exact-PID ESRCH after reaping. Combined review confirmed that the
X24 function and execution path are unchanged even though unrelated additions
changed the containing test-file hash. The GREEN log records Darwin arm64 and
kernel 27.0.0 but omitted macOS `ProductVersion`; this partial claim does not
assert a GREEN product-version value. Evidence and hashes:
`../.scratch/all-tickets/x24-darwin-rust177-20261009/proof.md`. Other X24
platform, feature and MSRV rows and the rest of Ticket 03 remain open.

**X24 Darwin `testing-environ,sys,unchecked`, Rust/Cargo 1.77.2 — accepted
partial row.** The focused public-Engine contract ran expected RED and restored
GREEN in one owned scoped invocation. RED changed only the cached `wait()`
exit-code expectation and failed at that assertion; GREEN independently
observed pending unit while the child was live, terminal `try_wait()` before
`wait()`, cached result and exact PID reaping. Lock and Unix product-source
hashes match the accepted Darwin base row. Evidence and cleanup are recorded in
`../.scratch/all-tickets/x24-darwin-unchecked-rust177-20261009/proof.md` and
its attempt directory. Combined Standards/Spec and evidence review passed;
the reviewer confirmed the scoped profile and cleanup. Other X24 rows and
Ticket 03 remain open.

### 6.1 Applicable rules and historical investigation

Current central repository: `/Users/hoppworks/projects/agent-skills`, local `main`
HEAD `0e846bfc577a51bd1a98a5606966aecda40320c2`. The requested revision
`35ba734135a64100b891f422d4ced9d76795ab57` was inspected; the later local Main
delta changes the campaign and E2E rules to remove fixed machine-wide heavy-run
counts. The current supplied global rules agree with that delta. Loaded the current
global instructions, this worktree's `AGENTS.md`, `skills/campaign/SKILL.md` and
`skills/e2e-proof/SKILL.md`. Global AGENTS SHA-256 is
`7a0f59e741c84d87cdd7554c97d749ec641dbcb2132c3fe8b6c90423e12d16c4`; project
AGENTS SHA-256 is `06b73a9db5691ff5a0c5b34f98ce61e2c5df08e77161f3f93c7ce119d7c5de`.
The central checkout has no tracked changes; its unrelated untracked `.scratch`
material is preserved. `docs/agents/resource-lifecycle.md` is absent; the project
AGENTS resource procedure is applicable.
The central repository has no tracked modifications. Its untracked paths are
`.scratch/acceptance-overhead-plan-20261006/`, `build-age-automation-update.json`,
`campaign-calibration-budgets/`, `campaign-repair-packages/`, `central-build-paths/`,
`container-cleanup-automation-update.json`, `disk-pressure-cleanup-20261007/`,
`harness-efficiency-20261003/`, `machine-heavy-runs-20261004/`,
`owned-resource-cleanup/`, `periodic-sync/` and `streamline-acceptance/`, all below
`.scratch/`. These are not installed instructions. No installation, sync or Agent
configuration change was made. Other Sessions' loaded revisions are unverified;
no other Session was resumed or messaged for this planning request.

Compared with the previous campaign revision `6830c49ed962a3dc1937d72d0d182150bb4c935c`:

| Area | Applicable consequence for the open plan |
|---|---|
| Authorization and repairs | The owner's current instruction resumes the authorized implementation. Preserve consumed corrections and explicit finite actions; agent estimates and obsolete PENDING labels are not new approval gates. Reconcile existing human instructions before any later missing-authorization claim. |
| Review and delegation | One combined independent review per coherent change package, with affected-delta checks and evidence readback; specialist review only for a named risk. Keep related repairs with one responsible context. |
| Build/proof reuse | Reuse unchanged, applicable proof. Prefer related commands in one bounded build. Exceptional finite retention must be selected and recorded before use, with exact ownership, inputs, expiry and reuse boundary; a historical path or image ID is insufficient provenance. |
| Resource lifetime | Check free bytes on actual output/cache filesystems against additional occupancy and binding reserves. Recover storage only from proven own obsolete resources. Separate immutable builds from mutable fixtures; export before exact cleanup. |
| Acceptance/state | Validate the complete real entry/input/transport/export/consumer path before expensive execution. Record product RED, product failure and infrastructure abort separately. No new wrapper framework or repeated status hierarchy. |

The expired project concurrency exceptions do not reopen their named invocations.
There is no fixed machine-wide heavy-run count. Check active work and actual
CPU/RAM/disk pressure before a run, apply the limits and reserves attached to that
specific recipe, and do not wait for or claim a numerical slot. The first-cause
recipe's zero-foreign-heavy guard and its 600/585/540-second, two-job, descendant,
storage/RSS and 16 GiB admission limits remain specific to that recipe; they are
not a machine-wide convention. The general 16 GiB disk reserve in §6.5 remains
binding. Stopped repair routes below remain stopped; the new rules do not reset
their history. No unresolved rule conflict changes acceptance scope.

Read in full:
`/Users/hoppworks/Documents/Codex/2026-10-06/codex-threads-01a0fe32-5425-71d2-887b/outputs/session-review-2026-10-06.md`.
It describes four Tauron Sessions, not this Rhai Session. Its SQLx, UI, transport and
AUTHZ diagnoses are not Rhai findings. The useful hypotheses were checked here:
complete producer/consumer preflight, fewer handoffs, unchanged-proof reuse and
real acceptance. No Tauron test counts or failure causes are imported.

### 6.2 Reconstructed state and immediate bottleneck

The detailed first-cause attempt narrative in this subsection is historical through
native allocation 3. The attempt-4 record was also superseded as sole acceptance
evidence when combined review found its identity observation could race child exit.
Attempt 5 closes that specific gap; the accepted status and proof are recorded in
6.3–6.5 below. Do not treat old staged wrappers or source pins as current inputs.

At the earlier planning checkpoint, coordinator HEAD was
`8e5fe089fbcc86979ed3d5b73c393bf8fec72150` in
`/Users/hoppworks/projects/rhai/.worktrees/all-tickets-environment-recovery`;
that hash is historical, not the current implementation branch head.
All six local decision tickets are resolved as specifications. Feature completion
and release acceptance remain open. Existing filesystem/environment/file-handle/TCP
proof, core Darwin Rust 1.66 Engine proof, optional compiler/nonprocess feature
proof and named Linux lifecycle/example proofs remain accepted only within their
recorded source, assertion, toolchain and platform applicability. Compilation,
older native Windows 45-test proof and Wine do not close current process/TCP release
acceptance. No fresh remote-head claim is made by this implementation continuation.

At the historical checkpoint below, the first-cause writer was
`/Users/hoppworks/projects/rhai/.worktrees/process-first-cause`, HEAD
`77149f19e017007281396dcbf2eb8e69b7b90a37`, with preserved dirty source/recipe
corrections and untracked staging/collector files. At that checkpoint the
production fix remained unapplied. Native allocation 1 was admitted at
2026-10-07T06:47:41Z and reached
`baseline-red-direct`, but rustc stopped before any product assertion with E0308
at `src/packages/sys/process/unix.rs:4703`: the test adapter parsed PGID as `u32`
while the observed value is `i32`. The helper's missing raw-child receipt follows
from that compile abort; the later `/proc` diagnostic is secondary. This is a
fixture compilation failure, not a meaningful RED or completed failed product
correction. Its original output, allocation and cleanup receipts are preserved in
the writer's `attempts/attempt-01/`; the exact stage was retired after checking 72
PID/start identities and both owned groups, and the private scope is absent.

The one-line test-adapter correction parses PGID as `i32`; the production patch
remains unapplied. Attempt 2 used the reviewed stage and fresh admission at
2026-10-07T07:09:25Z (no heavy process; 81,014,168 KiB MemAvailable and
610,395,287,552 free bytes). Its exact `baseline-red-direct` command compiled
under Rust 1.77.2 and exited 101 at the intended public assertion: actual cause
was `OutputLimit("decoded process output exceeded the engine string limit of 512 bytes")`,
expected cause was `OutputLimit("stdout for `/usr/bin/python3` exceeded max_output of 512 bytes")`.
The stdout receipt independently confirms the child committed stdout overflow,
then observed stderr overflow and reaped the child. This is a meaningful product
RED and partial lifecycle proof. The producer then rejected the receipt because
libtest prefixes the selected test name on that same line; the helper exited 1
before the other five controls. No GREEN, mutant control, package acceptance or
production fix is claimed. The later `/proc/<pid>/stat` notice was a secondary
child-exit polling race; runtime and scope cleanup/readback both succeeded.

All 34 files from attempt-2 `proof-evidence` and `outer-evidence` were copied to
the writer and matched against fresh Workhorse SHA-256 readback. Exact originals
are under the writer's `attempts/attempt-02/`; no compiled artifact remains.
Local test-first probes now exercise exact selected-test receipt binding,
duplicate rejection, the split libtest `receipt\nok` / `receipt\nFAILED` status,
and missing/wrong statuses. The actual attempt-2 RED is accepted by producer,
collector and closure parsers. The same combined reviewer initially found the
GREEN status parser still expected contiguous `... ok`; that was fixed in the
same batch. The affected re-review returned READY. See
[the review history](../../../.scratch/all-tickets/process-first-cause-review.md) and
the current session state for exact evidence and consumed-work history.

Attempt 3 used the first parser-fixed stage and a fresh admission at
2026-10-07T07:36:39Z. Its 16 staged pins and wrapper/guard inputs were verified;
fresh admission found no heavy run, 81,120,748 KiB MemAvailable and
610,376,998,912 free bytes. Four controls—baseline RED and overwrite-mutant RED
for DirectChild and Managed—exited at the intended public cause assertion. The
DirectChild restored GREEN then reached the committed-cause, cached-result,
stdout/stderr byte, child-lifecycle and empty-cleanup-diagnostic assertions. It
stopped at the final completion-flag assertion because this exiting child had
reached EOF on both captured streams. The test's expectation of incomplete
streams was invalid; the corrected assertion now requires both streams complete.
The Managed restored GREEN was not reached. The combined reviewer rechecked this
test correction and returned READY. The exact test-only adapter changed after
attempt 3, so its stage is stale for the next run.

All 49 attempt-3 evidence files were copied and SHA-256 matched locally. A fresh
read-only closure confirmed all 120 recorded PID/start identities were absent or
reused, both owned process groups were empty, and the runtime scope and private
runtime were absent. No compiled artifact remains. Cumulative native allocations
are three; attempt 1 was a pre-assertion fixture compile failure, attempt 2 a
valid RED followed by a parser infrastructure stop, and attempt 3 four valid
REDs plus a restored-GREEN test assertion failure after the product assertions
passed. This last failure is a test correction, not evidence that the production
fix failed. Preserve all unaffected RED proof and partial OS evidence; no
full acceptance is claimed.

### 6.3 Open packages and observable exits

Packages are acceptance groups inside the existing tickets, not new tickets or
Sessions. Each may record partial criterion closures. They share the evidence and
resource rules in 6.4–6.6; no row is done merely because this plan names it.

| Package | Observable exit and dependencies | Cheap preflight and existing route | Real evidence, review and reuse |
|---|---|---|---|
| A. Committed Child cause | DirectChild and Managed retain the first actually committed stdout cause after gated stderr overflow/lossy expansion; cached results, captured bytes/EOF and cleanup agree. | Complete in native allocation 5 using the existing bounded six-control invocation: baseline RED and overwrite-mutant RED in both modes, followed by restored GREEN in both modes. All six expected statuses and assertions passed at one archive. The exact tested source hash is `d4fc28906b624f6e9368d0bef16e82e3fc29cada5142da67406fd95962153115`. Combined independent review returned READY. | Original proof, source-phase hashes, child acknowledgments/argv/PID/start/group, captured bytes/EOF, lifecycle and cleanup receipts, independent identity/group/path closure, and custody/readback receipts are preserved under `../.scratch/all-tickets/process-first-cause-evidence/attempt-05/originals/`. The live PID/PGID/start-ticks/argv handshake was acknowledged before cancellation; independent closure checked 113 process identities, five groups and six paths. Stage, scope and runtime are absent. This closes Package A only for Linux/Rust 1.77.2; it does not close ticket 03 or other platform/features. Preserve accepted overlap/setup/performance proof. |
| B. Remaining process terminal/cancellation semantics | First committed cause survives secondary cleanup; no-primary guard still reports the correct cause; stdin early close, cached wait/try_wait/kill, capture flags, owner/sentinel survival and bounded reaping meet ticket 03. Depends on A for the same Child capture path; stdin can be diagnosed independently. | The focused public-Engine Child.wait no-primary decoded-expansion regression and committed-primary cached-report branch are accepted on native Darwin arm64 and Linux x86_64, Rust 1.77.2, under `sys`, `sys,sync`, `sys,no_float`, and `sys,sync,no_float`. Eight platform/profile rows have intended assertion RED and restored GREEN with independent child-file/ESRCH observations. The public `spawn` pending-stdin BrokenPipe criterion is accepted for native Workhorse Linux x86_64, Rust/Cargo 1.77.2, `testing-environ,sys`, at integrated commit `0c6c51b9`: the prior attempt03 reached the intended missing-error RED; the full unfiltered `sys_process` rerun on this final source passed 60 tests, failed 0, ignored 3, including the exact real-OS regression. The regression's independently recorded typed BrokenPipe, child/group cleanup, host/sentinel survival and capture markers are in `../.scratch/all-tickets/writezero-unit-20261009T2025Z/linux-followup/`; the run log hash was read back. The original typed error/prefill receipts and classifier replay remain in `../.scratch/all-tickets/linux-stdin-closure110-evidence/original-export/`. The distinct pending-byte `Ok(0)` branch is accepted as a focused injected `WriteZero` RED/GREEN unit criterion on Darwin arm64/macOS 27.0.0, Rust/Cargo 1.77.2, `testing-environ,sys`; it supplements but does not replace native-OS acceptance. Evidence and lock/source hashes are recorded in `../.scratch/all-tickets/writezero-unit-20261009T2025Z/` and the status note above. The full Darwin `sys_process` target also passed 48/0/1 on the earlier fixture source; its log and exact profile are recorded in that proof folder. Native Darwin arm64/macOS 27.0.1, Rust/Cargo 1.77.2, `testing-environ,sys` now also accepts the exact public-Engine early-close/BrokenPipe criterion: the active SDK pipe held 65,536 unread bytes of 4 MiB input, independent readback observed fd 0 closed, expected RED returned `Ok(())` only on the private BrokenPipe-only revert while the same child remained live, and current-source GREEN retained typed `BrokenPipe` (`write child stdin`), complete captures and bounded child/group cleanup with host/sentinel identity preserved. The exact source, lock, SDK, commands, RED/GREEN logs, statuses and cleanup are recorded in `../.scratch/all-tickets/writezero-unit-20261009T2025Z/darwin-stdin-closure-20261009T204536Z/`; combined independent review passed. This closes only the named Darwin default-feature stdin row. The Linux Rust/Cargo1.77.2 `testing-environ,sys,unchecked` pending-stdin BrokenPipe row is accepted as named behavioral evidence after a 2026-11-30 combined Standards/Spec review; see `../.scratch/all-tickets/linux-spawn-stdin-unchecked-20261113/proof.md`. Attempt01 produced the intended status-101 assertion after cleanup, then its adjacent-line test-name parser failed; the saved RED was reused for the passing scoped GREEN-only replay. The prior Daybreak 403 attempts did not review it. The new review verified byte-identical selected test and production Unix process code, unchanged Linux child fixture and matching current pinned optional lock, so no current-source rerun was needed. The omitted CARGO_HOME leaves private cache isolation unproven, and live fd 0 absence was not independently observed; neither is claimed. The selector is excluded under `no_index`; no_index, Windows, other cancellation/capture/cache/owner/sentinel and bounded-reap rows remain open. These remain named partial criteria only. | [No-primary and cached-report proof](../../../.scratch/rhai-wayfinder-replan-20261008/results/unix-wait-20261008T131127Z-3fcea4ec/proof.md), [stdin-closure export](../../../.scratch/all-tickets/linux-stdin-closure110-evidence/original-export/), and the WriteZero logs preserve evidence and review context. No blanket repeat occurred. Unchecked/no_index, Windows, macOS native stdin, other cancellation/capture/cache/owner/sentinel and bounded-reap rows remain open unless covered by applicable proof. |
| C. Darwin native completion | Missing macOS lifecycle, process behavior and sys/net real examples/feature interactions pass on native Darwin at the selected Rust version. Depends on a proven custody/readback path; no dependence on re-running Linux foundations. | The actual process-monitor files are `.scratch/all-tickets/run-macos-process-overhead-scoped.py`, `.scratch/all-tickets/run-macos-process-overhead.sh`, `.scratch/all-tickets/darwin-process-reader.py`, and `.scratch/all-tickets/test-darwin-process-reader.py`. The prepared sys/net contract under `.scratch/all-tickets/current-darwin-sys-net-behavior-contract.md` pins commit `2f795ece...` on side branch `task/current-darwin-sys-net-behavior`, not an ancestor of current integrated `main`; its old lock/source pins are not validated for this checkout, so it is not the current execution route. F23's configured, dot-component, symlink-ancestor and macOS-prefix root spellings passed together in the current `sys_policy` target through the public Engine on native Darwin and received a combined READY review; this is only the macOS sys-policy slice, not C completion. The direct `tests/combined_sys_net.rs::sys_and_net_packages_coexist_in_one_engine_with_os_readback_and_typed_errors` target now passes one Darwin default-feature coexistence slice at source `055a068...`, using `testing-environ,sys,net` and lock SHA-256 `4ff0a7de...`. This does not close the full TCP/OS/feature matrix. A Darwin X24 process row is accepted in `.scratch/all-tickets/x24-darwin-trywait-20261008/attempt-02/proof.md` at arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys`: the public Engine starts a real child, the test observes pending and terminal `try_wait`, checks cached `wait`, and independently observes ESRCH. Its raw RED/GREEN results passed combined review; the prior derived status classification is superseded because libtest output tokens were interleaved. A Darwin X23 example row is also accepted at source `443f15cc...`; `.scratch/all-tickets/darwin-process-example-20261008/attempt-01/proof.md` records the public Engine/`sys_process` example, real child-file readbacks, pending wait and identical cloned results, expected RED and restored GREEN, and scoped cleanup. Combined independent review returned READY. Both X23 and X24 close only their named rows/profile. A Darwin X25 row is now also accepted: `.scratch/all-tickets/darwin-x25-kill-20261008/proof.md` records expected RED/GREEN for the public managed `spawn` → `kill` → bounded `wait` test, independent absence of the leader, worker and leaf, unrelated sentinel survival and exact reaping; combined review returned READY. Its profile is arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys`. These three named rows do not close the remaining Darwin lifecycle/features or Package C. | Attempt 01 under `.scratch/all-tickets/darwin-f23-sys-policy-20261008/attempt-01/` records exact source/lock/toolchain, expected-RED sensitivity control, all 26 target tests and the five named root tests. The F23 review returned READY. Combined sys/net evidence is in `.scratch/all-tickets/combined-sys-net-darwin-20261008/attempt-01/` and `attempt-02/`: source `055a068...`, identical Cargo.toml/test hashes, Rust 1.93.0 and lock SHA-256 `4ff0a7de...`. Attempt 01 confirms locked metadata and the wrong-expectation control failing at the host byte assertion; Rust printed its test status on a separate `FAILED` line, which the first wrapper did not recognize. Attempt 02 reused that valid RED and metadata, then passed the exact green target 1/1. The test reads the host file back, checks exact bytes received/sent by an independent OS-selected TCP peer, and checks typed SysError/NetError. The scoped green run exited 0 and removed its exact private runtime. The combined independent review returned READY on 2026-10-08. This closes only this default-feature sys/net coexistence slice, not all TCP/C/MSRV rows. Reuse compiler/nonprocess/EPERM proof where unchanged. Earlier overhead method measures API-entry-to-report, not spawn-to-first-byte; do not repeat a fulfilled measurement merely for a new plan. |
| D. Windows custody then native behavior | Exact owned job survives connection loss under an independent lease/monitor, bounds work, reports truthful nonzero failure and exports/cleans; then native sys/process/net and quoting/policy/feature criteria pass. Custody is a prerequisite with its own partial exit. | Generic payload-failure remains accepted at its narrow original binding. Private-child-environment integration is published asb0b365639. Real production Job large-work abort retirement now has native workhorse acceptance plus affected environment GREEN, one build/two public Drivers and combined review PASS: `.scratch/all-tickets/windows-workhorse-retirement-20261025/`. The original observer false is preserved; saved-data recovery closes its CRLF parser gap without another abort/build. Current disconnect-alive/client-death/replay rows now pass on the same binaries with combined review: `.scratch/all-tickets/windows-lease-interruptions-20261025/`. Three Drivers/zero compilers; payload125,24CRCs, exact PID/start/snapshot/runtime checks. These cover empty work11entries/0bytes. Current native pair-membership and deliberate Driver180s stop/closure criteria now pass in `.scratch/all-tickets/windows-membership-deadline-20261025/`: both complete four-PID Job lists contain the exact actor pair before work, normal Driver0/root0, deadline Driver2 with its exact timeout after180.2336s, monitor payload125, both live-to-stopped identities and final runtime absence. Deadline orderly client/controller disposition failed; retained kill-on-close completed closure through Driver teardown, as the original diagnostics show. Each accepted export69frames/17files/8CRCs; one final fixture build serves both controls. Three fixture-only compilers and four Drivers across original failures/diagnosis/correction are retained honestly. All8 own guest scopes and6 media now retired after host-bound export; physical cached binaries are gone. Actual payload resource limits now have native old-source RED/current source21e59d11 root+ordinary-child GREEN and same-build environment GREEN: `.scratch/all-tickets/windows-job-resources-20261025/`. Both real actors report kill-close/no-breakaway flags2308,16active,1GiBprocess2GiBjob, work and exact closure. Four completed scopes/media/staging retired; the final useful GREEN build was subsequently exported read-only and retired before its original finite expiry (53 files/1,640 frames; exact guest/host cleanup in `.scratch/all-tickets/windows-process-quota-20261025/default-retirement/proof.md`). Configured/inherited caps remain proven. Actual ordinary-payload process quota now passes in `.scratch/all-tickets/windows-process-quota-20261025/attempt04/`:16 known payloads plus 16 verified conhost members; native error 1816 with no useful effect; all original 32 identities unchanged; the identical command succeeds after two owned slots are released; all actors stop and the runtime is absent. Accounting 32/full and 30/recovered is diagnostic; no ceiling of 16 physical OS actors is claimed. Same-binary resource/environment regressions pass. The named native per-process and per-Job memory-denial prerequisite now passes with actual error 1455, protected-state sensitivity and same-allocation recovery: `.scratch/all-tickets/windows-memory-denial-20261025/proof.md`. Two named native backend failure controls are accepted in `.scratch/all-tickets/windows-backend-failure-20261025/proof.md`. One real Cargo metadata command in the pinned Rhai workspace now passes bounded public Job custody, independent JSON/assertion readback and exact cleanup in `.scratch/all-tickets/windows-project-command-20261025/proof.md`; this is a prerequisite, not Rhai product acceptance. Other backend faults and the remaining Windows Rhai product paths remain open; the three native sys integration targets below have passed. Older lifecycle/protocol evidence remains source-revision-bound. Actual failed atomic association now passes at source5ed36c45 (real CreateProcessW error5/no handles, marker sensitivity), and returned-real-handle setup unwind passes at source559fda32 after fixing the observed already-stopped termination race: `.scratch/all-tickets/windows-creation-failure-20261025/`. Initial POST RED and diagnostic RED remain preserved; the actual inner failure was TerminateProcess(exact setup handle). Fixed GREEN independently proves its real native error5 plus same-handle signal, Job-empty/handles closed and stopped PID/start. Each accepted four-record failure journal has4verified CRCs; no successful runtime-removal receipt is fabricated. Four profile compilers/four Drivers across three bootstraps reuse unchanged Driver/Payload components. Separate real watchdog124 and monitor1800000ms outcomes now pass in `.scratch/all-tickets/windows-deadlines-20261025/`: each573frames/45files/8CRCs, real exact actors stopped and runtime absent. First absolute attempt remains a planned OS update interruption, with its42-file readback preserved under accepted=false. Same four-component build served all3Driver launches; no rebuild for the reboot. Pre-/post-update scopes remain distinct. All4own guest scopes/3media/28host staging files are retired after verified export. Full Windows/Rhai acceptance remains open. Next: remaining native Rhai Engine/host/OS behavior under complete applicable custody; retain older monitor-death/nested-admission proofs where source-bound. The metadata result alone did not authorize product acceptance; the three named native sys target rows below now have direct product proof, while release acceptance still requires the remaining contracts. | Abort Driver0/payload42, exact Job proof,2107entries/613419011bytes/265relative-path witness, snapshot hashes, runtime absence,8CRCs and wrong-entry/restored expectations pass. Fresh same-build environment GREEN verifies five private paths, parent preservation and8CRCs. All13manifest source pins match;11 were actual compiler inputs, two declared fixtures inventory-only here. Separate filesystem fixture is reused at matching source hashes, not substituted for Job proof. Original scopes/media/POSIX sources were retired; the formerly retained C# build and all subsequent membership build/control scopes are now retired by the host-bound native eight-scope receipt. Reuse accepted source-bound proof; historical physical paths are unavailable. Other custody faults/current-binary gaps, remaining native Engine/filesystem/TCP/process and release feature/MSRV rows remain open. Preserve foreign work and original guest baseline. |
| E. API metadata and usable documentation | Registered receiver/arity/type/doc-comments match actual Engine metadata; sys/net/process examples run with independent effects; public config/error compatibility and file API divergences are documented. | The Workhorse/native3 route remains closed after three pre-assertion infrastructure failures and its exhausted follow-up. Darwin attempt 11 passed the prior metadata checks and process example/readbacks. After the combined review found the timed-wait comment gap, attempt 12 passed the targeted sys metadata assertion with both default-float and `no_float` profiles; its first preparation stopped before Cargo because the checkout omitted ignored `Cargo.lock`, then used the exact hash-pinned accepted lock. It reuses attempt 10's inspected TCP RED; no repeated RED or example build is needed. | Current Darwin metadata/process evidence is under `.scratch/all-tickets/api-metadata-evidence/macos-direct-20261008-9bcf4822/attempt-11.*` and `attempt-12/`; reusable native TCP and file readbacks are in `.scratch/tcp-docs-example/proof.md` and `.scratch/file-handle-docs/proof.md`. README documents SysConfig names/defaults, SysError/Rust matching, and intentional rhai-fs overlap/streaming differences; timed `Child.wait` metadata comments and assertions now describe unit-on-timeout without cancellation. The combined independent review returned READY for the corrected package at this revision; this closes only Package E, and relevant metadata/doc rows should be shared with F. Reuse while cited source/test/environment hashes remain applicable. |
| F. Integrated compatibility/release closure | Every ticket criterion has applicable proof at the integrated revision: core1.66, optional1.77.2, native Linux/macOS/Windows, required semantic feature rows and explicit unsupported combinations. Depends only on relevant A–E criteria, not all preparation steps indiscriminately. | Diff source/assertions/manifests/lock/toolchain/config against existing accepted rows. Use project Cargo integration targets and the exact approved feature matrix in ticket06/release-proposal.md. Resolve actual archive inventory/tool availability/paths and expected error categories before compiling. | Share one build and real acceptance for related rows per machine/toolchain/feature identity. Reuse unaffected rows; rerun only changed dependency closures. Default sys/net and sync/no_index, metadata+serde/i32, unchecked/no_index/sync/metadata/f32 interactions remain covered. Core without OS deps; sys rejects no_std/no_object/WASM as decided. Combined integrated review/readback closes each criterion, not a count-only gate. Release readiness does not authorize publishing, deploying or enabling Actions. |

The first-committed stdout cause after a gated later stderr overflow now also
has native Darwin/Rust 1.77.2 `DirectChild` and `Managed` real-child results,
alongside current-source Linux results in base `testing-environ,sys` and
combined `testing-environ,sys,net,sync,unchecked`. Each host returned two
intended post-readback first-cause assertion REDs and four restored GREENs,
with independent child identity, output/EOF, cached-result, PID/reaping and
Managed-group observations. Darwin uses `proc_pidinfo` for stable live PID,
parent, group and start identity plus a fixture-path command observation;
Linux retains exact raw `/proc` cmdline readback. The [source-bound proof](../../../.scratch/all-tickets/posix-first-cause-20261130/proof.md)
retains original logs, manifests, scoped cleanup and the combined Standards/
Spec PASS. These are named POSIX Package A/B/C/F rows, not ungated race
coverage, Windows or whole
Ticket 03/release closure. The earlier Linux proof remains accepted at its
original narrower source/feature binding.

Package B's public `Child.wait` no-primary decoded-expansion and
committed-primary cached-report selector adds six current-source native
Darwin/Linux Rust 1.77.2 feature rows: `sys,net,metadata,serde`, the same
with `f32_float`, and the same with `only_i32,no_float` (all with
`testing-environ`). The current selected test is byte-identical to the old
accepted assertion-control source; the historical RED calibrates only its
normal-exit assertion. Saved complete targets supply both real-child GREEN
branches and exact reaping; the combined applicability review passed without
another build. See the [Unix wait proof](../../../.scratch/rhai-wayfinder-replan-20261008/results/unix-wait-20261008T131127Z-3fcea4ec/proof.md).
Three injected POSIX process fault paths now have assertion-sensitive
RED101/GREEN0 pairs on current-source native Darwin and Workhorse Linux,
Rust/Cargo 1.77.2, `testing-environ,sys,net`: non-consuming cleanup wait
failure, post-spawn pipe setup failure, and one-shot kill refusal after
package drop. Each public Rhai `run` case checks bounded return, its typed
cause/report and real-child custody/reaping with exact-PID `ESRCH` readback.
The first six GREENs remain valid despite an outer checker failure on filtered
test counts; a saved-result replay classified them. A follow-up used three
wrong post-cleanup assertions in private extracted test source, restored the
original source, and passed both outer runners. The [fault-path proof](../../../.scratch/all-tickets/posix-process-faults-20261130/proof.md)
and combined Standards/Spec PASS bind the six narrow host/selector rows.
The faults are injected, not observed as independently occurring kernel
failures. The same three selectors add 12 native Darwin/Linux rows under
`unchecked` and `sync,unchecked` with `testing-environ,sys,net`, Rust/Cargo
1.77.2: 12 intended RED101 controls, 12 restored GREEN0 results, child/ESRCH
readback and exact scoped cleanup. Both outer runners exited 0; one combined
Standards/Spec review passed without findings. The same
[fault-path proof](../../../.scratch/all-tickets/posix-process-faults-20261130/proof.md)
binds these rows. The injected ECHILD-quarantine selector adds four
Darwin/Linux Rust 1.77.2 rows in base and
`no_index,sync,metadata,unchecked` profiles (also `testing-environ,sys,net`).
Its scalar public `run` reaches a real child, reports lost custody, retains
the owner and records no further numeric child operations through an observed
later worker traversal. Four deliberate RED101s and restored GREEN0s include
PID `ESRCH` readback, exact scoped cleanup and combined Standards/Spec PASS;
the same proof records the bounded inference. The numeric expansion adds the
pipe-setup selector in `only_i32,no_float` and all three initial selectors in
`f32_float,metadata,serde` on each native host: eight intended RED101s,
eight restored GREEN0s, child/ESRCH readback, exact cleanup and combined
Standards/Spec PASS. The two other selectors are cfg-excluded under
`no_float`. Other cleanup faults, feature profiles, Windows and whole Package
B remain open.

A current-source native Darwin/Workhorse Linux Rust 1.77.2 test now covers a
primary stdout `OutputLimit` followed by an injected, non-consuming cleanup
wait failure. Public `run` returns the OutputLimit cause, capped bytes and
diagnostic without substituting the secondary error. The report remains
unchanged after the retained owner is released and its child is independently
reaped. The existing Timeout-primary counterpart was rerun on the changed
helper. Each host has two post-reaping wrong-cause RED 101 controls in base
`testing-environ,sys` and four restored GREEN 0 cases across base and
combined `testing-environ,sys,net,no_index,sync,metadata,unchecked`.
The [source-bound proof](../../../.scratch/all-tickets/posix-primary-cleanup-fault-20261130/proof.md)
retains original logs, statuses, watchdog and scoped cleanup. Its retained
pre-run scripts and runner hash support the exact command and feature
reconstruction after an initial provenance BLOCK; focused combined
Standards/Spec reassessment PASS accepted this narrow injected-fault row
without another build. This is one injected secondary-failure route, not a claim
about every cleanup error, whole Package B or release.

A separate current-source native Darwin/Workhorse Linux Rust 1.77.2 test
now exercises primary stdout `OutputLimit` followed by an injected one-shot
termination refusal. Public `run` returns the typed primary cause, capped
bytes and refusal diagnostic while retaining the real child after package
drop; the owner retires and the exact PID reaches `ESRCH` after the owned
release. The returned cause/report stay frozen. The changed helper also
reruns the existing Timeout-primary refusal control. Each host has two
post-reaping wrong-cause RED 101 controls in base `testing-environ,sys`
and four restored GREEN 0 cases across base and combined
`testing-environ,sys,net,no_index,sync,metadata,unchecked`.
The [source-bound proof](../../../.scratch/all-tickets/posix-primary-kill-fault-20261130/proof.md)
retains original command logs, scripts, manifests, scoped cleanup and
combined Standards/Spec PASS. This is one injected secondary-refusal route,
not an actual kernel refusal or whole Package B/Ticket 03 acceptance.

The current `no_index` post-spawn pipe-setup fixture uses a private `0700`
shell script and scalar `run`, avoiding the array literal that previously
failed during Rhai parsing before child startup. The non-`no_index` call is
byte-equivalent to the old fixture. Native Darwin/Workhorse Linux Rust/Cargo
1.77.2 each passed wrong-cause RED and restored GREEN under the combined
`no_index,sync,metadata,unchecked` profile and base, then GREEN in the four
other affected profiles. Each result includes child/ESRCH readback. The first
Workhorse attempt stopped before Cargo because `patch` was absent; its
byte-exact overlay follow-up passed without installation. The
[same fault-path proof](../../../.scratch/all-tickets/posix-process-faults-20261130/proof.md)
and combined Standards/Spec PASS add two no-index host rows and revalidate
the ten earlier post-spawn rows at the changed test source. Other Ticket 03,
Windows and release requirements remain open.

The native Darwin arm64/macOS 27.2.1, Rust/Cargo 1.77.2
`testing-environ,sys,unchecked` pending-stdin BrokenPipe selector now has a
source/lock-bound wrong-expectation RED101 and restored GREEN0. The existing
public-Engine regression reached a real child with 65,536 unread stdin bytes,
observed its fd 0 close, retained the typed `write child stdin` error, and
checked capture, cached errors, exact child/group cleanup and unrelated
host/sentinel identity. The [named proof](../../../.scratch/all-tickets/darwin-stdin-unchecked-20261130/proof.md)
records the source, commands, SDK bounds, cleanup and two earlier compile-only
attempts. The changed fixture also passes the base profile; independent
Standards/Spec follow-up review found no remaining issue. This is one Darwin
Package B/C/F row; other profiles, Windows,
Ticket 03 and release acceptance remain open.

Native Darwin arm64/kernel 27.2.0, Rust/Cargo 1.77.2 additionally accepts
the same public `spawn` pending-stdin BrokenPipe selector under
`testing-environ,sys,sync,unchecked`; see
`.scratch/all-tickets/darwin-stdin-sync-unchecked-20261130/proof.md`.
The current test body is byte-identical to the accepted unchecked body. In
one private scope, the wrong final sentinel assertion failed 101 after live
fd-0 absence, typed error, cached result and cleanup observations; restored
GREEN passed 1/1 and the combined review passed. Cached errors are compared
as rendered text. This closes only the named Darwin feature row.

The adjacent native Darwin `testing-environ,sys,sync` process pair is accepted
at `.scratch/all-tickets/darwin-sync-process-pair-20261130/proof.md`: public
`spawn` retained pending-stdin BrokenPipe after live child/fd readback, and
public `run` respected zero output cap for silent/stdout/stderr branches. Both
wrong-expectation REDs reached post-readback assertions and both restored
GREENs passed in one private build scope. The initial independent review
corrected an overclaim: the RED checks an SDK-derived minimum unread byte
count; only GREEN logs the exact 65,536 bytes. Focused follow-up review passed.
The outer 900-second limit was requested but its wrapper invocation was not
independently archived. These are only the named Darwin feature rows.

Native LLLM Linux x86_64/kernel 7.3.5, Rust/Cargo 1.77.2 now accepts the
public `spawn` pending-stdin BrokenPipe behavior under
`testing-environ,sys,sync,unchecked`; see
`.scratch/all-tickets/linux-spawn-stdin-sync-unchecked-20261130/proof.md`.
The current fork-main source archive and optional lock were hash-bound, an
intentionally wrong Unit expectation failed 101 after child/group, host and
sentinel cleanup, and the restored typed-error test passed 1/1 in one private
scope. The independent combined review passed. Both phases still recorded
`fd0_absent_while_live=false`; this accepts the named pending-input error
behavior and close intent, not live fd-0 absence. The exact scope was later
read back absent. Package B, Ticket 03 and release remain open.

The Linux pending-stdin fixture subsequently gained deterministic **live
fd-0 custody** at `.scratch/all-tickets/linux-stdin-live-fd0-20261130/proof.md`.
On native LLLM Linux x86_64/Rust 1.77.2, a new public-Engine assertion first
failed 101 on the old fixture with `fd0_absent_while_live=false`. The child
fixture now holds a duplicate of the actual pipe reader after closing fd 0;
the parent checks `/proc/<pid>/fd/0` absent between matching live PID/start/
parent/group observations, then atomically publishes release of the duplicate.
The final source passed four `spawn` feature rows (base, `sync`, `unchecked`,
`sync,unchecked`), each 1/1 with typed BrokenPipe and exact cleanup. Two
ungated `run` regressions passed on the preceding candidate and remain
applicable because the later delta only made the `spawn` release publication
atomic. The first combined review found that race; focused follow-up passed
after the targeted rerun. Production Unix source did not change. This closes
the named Linux custody/readback slice only; historical Workhorse proofs keep
their original narrower scope, and Ticket 03/release remain open.

The native Windows Rust/Cargo 1.77.2 MSVC toolchain prerequisite is accepted
under `../.scratch/all-tickets/windows-rhai-native-20261028/msrv-bootstrap-20261028/proof.md`.
The bounded native Job verified both exact versions, original COM1 files and
CRC-valid removal journal; independent guest reads matched the retained binary
hashes. Its 423,724,103-byte owned toolchain home is retained until the Windows
release cases finish or 2026-11-01 00:00 UTC, whichever comes first. All
disposable media, host stage and successful verification guest scope were
retired. This proves the toolchain prerequisite only. No current-source Windows
1.77.2 Cargo test, feature row or Rhai product criterion is accepted by it.

The current-source native Windows `sys_policy`, `sys_env` and `sys_fs` targets
now pass under Package D at source `25e78217`, Windows 11 Pro build 26300,
Cargo/Rustc 1.93.0 and `testing-environ,sys,metadata`. The explicit `--no-run`
start compiled all three targets. The targeted wrong-expectation RED failed at
its intended file assertion after independent host readback; restored GREEN
passed 6 + 29 + 21 tests with no failures or ignores. The public Driver
reported exit 0, an eight-transition CRC-valid journal, exact runtime removal
and no pending custody. The 214-frame/13-file hash-verified original export,
host verification and combined independent review are in
`../.scratch/all-tickets/windows-rhai-native-20261025/attempt06/`. Attempt05's
single file-handle lifecycle proof and attempts01–04's causes remain in the
package proof. The fresh public build retains only its original finite
lifetime. This closes the three named Windows target slices, not Windows
Package D, all feature profiles or the release matrix.

The six named native Windows `combined_sys_net`, `net_connect`, `net_listen`,
`net_metadata`, `net_reads` and `net_writes` targets now pass at source
`a1ebdc5d`, Windows 11 Pro build 26300, Cargo/Rustc 1.93.0 and
`testing-environ,sys,net,metadata`. Attempt07 stopped during compilation on an
LLVM allocation failure; attempt08 compiled under unchanged Job limits with
reduced private Cargo debug/incremental settings, but its final IPv6 listener
assertion prescribed `ConnectionRefused` without requiring that error kind in
the accepted contract. Attempt09 retained the no-new-peer assertion and printed
the native result: `Err(TimedOut)` after independent peer identity, exact bytes
and EOF. An intended `net_connect` wrong-EOF RED failed; restored GREEN passed
all six targets (1 + 5 + 8 + 2 + 7 + 10 = 33, zero failed/ignored). The public
Driver exited 0, its eight journal transitions passed CRC checks, and the
exact runtime was absent. Its 222-frame/13-file original export, independent
readback and combined review PASS are in
`../.scratch/all-tickets/windows-rhai-native-20261025/attempt09/`. The outer
guest scope awaits exact retirement. This accepts these native target slices
only; Windows process/policy, other feature/MSRV rows, Package D and release
closure remain open.

The first two-target native Windows process attempt (`sys_process_windows` and
`sys_process_report`) compiled at test-only source `4f3e4cc`,
`testing-environ,sys,metadata`, but stopped before its intended wrong-exit RED.
The real Engine call produced no child readiness record. Current production
`process::register` exposes execution only under `#[cfg(unix)]`; Windows has no
`run_raw` entry. The independent review classifies this as a Windows product
gap. Attempt10's 89-frame/nine-file original export and four-record failure
journal are in `../.scratch/all-tickets/windows-rhai-native-20261025/attempt10/`.
Neither a process contract nor runtime retirement was accepted. Implement a
Windows process entry with owned cancellation/capture before repeating the
targeted RED/GREEN; the unchanged test-only recipe cannot pass. This paragraph
records the historical attempt10 gap, which the following narrow slice now
partially resolves.

The Windows direct-child `run_raw` entry now has native acceptance for normal
success/nonzero exit, raw output, normal reaping and two timeout-boundary
guards at the attempt14 source/lock under `testing-environ,sys,metadata` and
native Rust/Cargo 1.93.0. The public Engine test checks child-written records,
independent exact Windows process handles (exits 0 and 7) and absence of a
child record for an out-of-`Duration` timeout. A focused native unit test covers
the otherwise difficult-to-reach `Instant::checked_add` overflow branch. The
wrong-exit and deadline wrong-expectation controls fail as intended; restored
unit GREEN and integrated 7+4 GREEN pass. The Driver exits 0 with full custody,
eight valid journal records and exact runtime removal. The 439-file source
closure, original 214-frame/15-file export and combined independent review PASS
are in `../.scratch/all-tickets/windows-rhai-native-20261026/attempt14/`.
Attempt11's smaller normal-path result remains accepted. Attempt12's apparent
RED and attempt13's failed GREEN used an incorrect `1.0e19` test assumption;
neither proves an overflow bug at that input. Both are retained as cause history.
The public BuildOnly was refreshed once with unchanged 21
source inputs (`public-build-refresh2/`), finite reuse only through 2026-10-30
12:00 UTC. At that attempt14 binding, Windows `run`, `spawn`, stdin, real
timeout cancellation, output overflow, exceptional cleanup, managed Job scope,
other feature profiles and release/MSRV acceptance remained open. Do not use
this slice to close Ticket03 or the entire Windows process package.

The following bounded native Windows text slice now passes at the attempt17
source/lock and `testing-environ,sys,metadata` on Cargo/Rust 1.93.0. The public
four-argument `run(program, args, options)` returns lossy strings for invalid
UTF-8, retains normal/nonzero exits and independent exact child-handle
readbacks, selects the engine string limit rather than its array limit, and
returns typed `OutputLimit` with the original raw report when decoded text
expands beyond that limit. Wrong text-exit and wrong decoded-expansion controls
each failed at their intended assertions; restored full-target GREEN passed
7 + 6 tests. The same run also preserved the raw-path and deadline regressions.
The native Driver exited 0 with exact custody, runtime removal and eight
length/CRC-valid journal states. The 220-frame/16-file original export,
combined independent review PASS and exact host media retirement are in
`../.scratch/all-tickets/windows-rhai-native-20261028/attempt17/`. Attempt15's
array-literal pre-assertion failure and attempt16's stale copied-helper cleanup
failure are retained there as cause history; attempt16's product assertions
passed, but its incomplete runner receipt is not the acceptance. Other
overloads, native `no_index`, Windows 1.77.2, managed Jobs, `spawn`, stdin,
real timeout cancellation, output overflow, exceptional/descendant cleanup,
Ticket03 and release acceptance remain open.

The native Windows direct-child `run_raw` timeout slice now passes at the
attempt19 source/lock on Cargo/Rust 1.93.0 with
`testing-environ,sys,metadata`. The public Engine test observes a real
child-written PID and an independently opened exact Windows handle, verifies
termination and exit, and asserts the typed timeout, matching status, retained
output prefix and empty cleanup diagnostics. Its deliberately wrong timeout
expectation failed, and restored 7 + 8 integration GREEN passed. Six real-pipe
and Windows helper units passed; a gated helper-level same-step overflow
precedence test also has its expected RED/GREEN. The Driver exited 0 with
complete custody, runtime removal and eight CRC-valid journal states. The
215-frame/15-file original export, independent review PASS and host cleanup
readback are in `../.scratch/all-tickets/windows-rhai-native-20261028/attempt19/`.
Attempt18 observed the false timeout flag and child exit but did not expose the
specific original cleanup diagnostic, so its exact cause remains unknown.
Public same-step overflow/deadline behavior, cancellation fault and retained
custody cases, Windows feature/MSRV native rows, managed Jobs, the remaining
process contract, Ticket03 and release remain open.

Native Windows direct-child `run_raw` now accepts the attempt21 Blob input
slice under Rust/Cargo 1.93.0 and `testing-environ,sys,metadata`: a real child
writes 64 KiB to each output stream before reading a varied 128 KiB input;
the test independently reads and checks the child-written input file, exact
captured output and an exact process handle with exit 0. A separate public
unread-input timeout test verifies the timeout report and exact child exit;
it does not establish that an input write was pending. Wrong round-trip and
unread-timeout expectations each produced intended RED before restored
7 + 11 integration GREEN. Nine native Windows units include a separately
observed pending-write cancellation at pipe-helper level. The Driver exited 0,
removed its runtime and produced eight CRC-valid journal records. The
222-frame/16-file original export was reconstructed across a recorded serial
rotation; combined independent review PASS and host cleanup are in
`../.scratch/all-tickets/windows-rhai-native-20261028/attempt21/`. At that
binding, string and unit input remained unverified. Public pending-write
cancellation and early close, partial/fault paths, aggregate unchecked
input-memory limits, managed Jobs, native feature and MSRV rows, Ticket03 and
release remain open.

Attempt22 extends the same native direct-child profile to a varied 1 MiB Blob
with 256 KiB on each output stream, a 41-byte non-ASCII string, an empty string
and `()` stdin. A real child wrote input records that the tests read and
asserted, and independent exact Windows handles observed exit 0. The two empty
cases completed their EOF reads within the configured deadline; no
scheduler-independent latency is claimed. Four separately wrong expectations
failed at their intended assertions, and restored 7 + 12 integration GREEN
passed. The Driver exited 0 and removed its exact runtime; eight journal CRCs
and 223-frame/16-file original export were independently checked. Combined
review PASS and host cleanup are in
`../.scratch/all-tickets/windows-rhai-native-20261028/attempt22/`. The
child-written input files were asserted but not exported. Other Windows
features/toolchains and the broader process/lifecycle contracts remain open.

The Managed Windows candidate has a bounded native
normal-path result at base `c62a0a99`, Rust/Cargo 1.93.0,
`testing-environ,sys,metadata`, lock SHA-256 `12084a90...`. Attempt50 first
reproduced script-supplied `.cmd` argument injection through public `run_raw`;
attempt51 passed the unchanged regression, default batch denial and a wrong
expectation after the narrow encoding fix. Attempts36–39 showed that Job
accounting could report zero active processes while an independently held exact
worker handle remained unsignaled. The candidate now seeds the root handle
before resume, captures exact Job members and refuses closure without a
matching lifetime count and signaled handles. Native attempt52 passed nine
public Managed cases with a wrong kill-closure control. Attempt53 changed only
the background retry code and passed the full 29-test Windows process target
plus five member unit tests, with exact parent/worker and sentinel readbacks.
Attempt54 reused byte-identical source, rejected both deliberate final-drop
kill/retain expectations and passed the restored test. Attempt55 changed only
`windows/mod.rs` and added a native focused unit control: one injected Job
termination refusal led to a second attempt, exact child termination and
retained owner custody under uncertain membership; its wrong count expectation
failed and the restored test passed. Attempt56 changed only `windows/mod.rs`
and added a native unit control for one injected termination refusal followed
by one injected accounting-observation error; it proved two termination
attempts, exact child closure, owner retirement, deliberate wrong RED and
restored GREEN. Attempt57 exercised a public Managed `run_raw` regression
for a simple executable found only in the calling process's current directory.
It failed at the intended missing-program assertion on the old resolver, but
its Driver did not finish strict acceptance because the result parser looked
for the controller panic in the outer test log. Treat it as diagnostic RED.
The narrow resolver correction adds the parent current directory after the
application directory and before Windows system directories. Attempt58 binds
the corrected source and test to manifest `d65351e9...`, the same lock and
feature profile; its deliberately wrong executable-path assertion failed 101,
the restored public test passed, and the full Windows process target passed
31/0. The child wrote its exact executable path to a fresh record, read back
independently, and the controller verified its parent current directory had
not changed. The native observer accepted Driver 0, its scoped journal ended
at `REMOVED`, and the exact host ISO/stage were removed after original sdc
restoration and foreign sdb readback. One combined independent review and focused
correction/evidence rechecks accepted the exercised cases. Their
source manifests, commands, original logs, hash-checked serial exports, journal
CRCs and exact host cleanup are under
`../.scratch/all-tickets/windows-rhai-native-20261028/attempt50/` through
`attempt58/`. Attempt59 then exposed a real deadline bug: permanently refused
Job termination consumed the entire 30-second background cleanup deadline,
skipping the exact-child fallback. The correction gives the child and pending
I/O finite time after the Job retry phase while retaining the owner on
unverified closure. A native unit control with a live exact child rejected a
wrong expectation (101), passed restored GREEN after 299 injected refusals,
and passed two neighboring retry tests. Attempt60 reused its byte-identical
source and passed the affected public Rhai/Engine/host final-drop test after
both kill and retain wrong-expectation controls failed 101. Exact parent and
worker handles and an independent sentinel were read back in both modes.
The combined independent review accepted this bounded package; original
manifest, logs, serial export, journal CRCs and host cleanup are under
`../.scratch/all-tickets/windows-rhai-native-20261028/attempt59/` and
`attempt60/`. This adds named native Windows X34/X35/X37 lifecycle and batch
rows plus the parent-CWD simple-program case of X33 only. Actual OS termination refusals and accounting-query errors, live descendants under persistent failure and incomplete-member paths,
short-lived capture races, the full Windows executable search order and
remaining process/argument matrix,
other feature/MSRV profiles, Ticket03 and release remain open. Attempts55–56
and 59 are unit supplements, not public script acceptance for the fault paths.

No UI is part of Rhai's acceptance stack. The full path is script → real Engine →
host package → OS. Storage proof is required for filesystem effects; independent
peers and process observations replace storage writes for networking/process
behavior. Read-only APIs compare independent truth. A mock or compiler success
cannot replace these checks.

Package A acceptance record: the entry point was a public `Engine::eval` call
running a Rhai `spawn` script through the registered `sys` package to a real
Unix child on Linux with Rust 1.77.2 and `testing-environ,sys`. The child emitted
stdout and stderr under deterministic gates; an independent `/proc` readback
matched its live PID, PGID, start ticks and argv before the parent released the
child. The six controls comprised four intentional REDs (baseline and
stderr-overwrite mutant, DirectChild and Managed) that exited 101 at the
first-cause assertion, followed by two restored GREENs that exited 0 and passed
the selected test. The green cases also verified cached results, exact captured
bytes, stream EOF, child reaping, Managed group closure and empty cleanup
diagnostics. The independent closure and preserved raw outputs are in
`../.scratch/all-tickets/process-first-cause-evidence/attempt-05/originals/`.
This proves Package A's stated Linux/Rust 1.77.2 criterion only; no cross-platform,
other-feature, Package B, ticket-wide or release acceptance is inferred.

### 6.4 Concrete command contract and current execution

All paths below were read. Attempt 3 provided four expected RED controls and a
DirectChild restored-GREEN partial result. Attempt 4 passed all six controls, but
the subsequent combined review found its parent identity observation did not
prove that the child was still live at observation time. Attempt 5 added a
parent-acknowledged live identity handshake before cancellation and passed all
six controls again; its exact phase hashes, original outputs and independent
closure are preserved. The combined review and custody/readback checks are
complete for this scoped criterion. Other proposed commands remain unexecuted
until their inputs are frozen.
POSIX commands run from an owned source copy within the existing bounded runner,
not the coordinator's mutable source. Project ID is `rhai`. The invocation creates
one unique owned absolute session scope and uses its path as `TMPDIR` for
`/Users/hoppworks/projects/agent-skills/tools/run_scoped.py --timeout <bound> -- <command>`.
Inside it set target/private Cargo and Python caches to `AGENT_RUNTIME_DIR`, using
`CARGO_TARGET_DIR`, `CARGO_HOME`, `PYTHONPYCACHEPREFIX` (or disable bytecode) and the
recipe's private `RUSTUP_HOME`. Direct Rust/Cargo paths must match the intended
1.66 or 1.77.2 version; `stable` is not a substitute.

For A, the existing native argument shape is:

```text
<private Rust1.77.2 cargo> test --locked --lib --features testing-environ,sys   packages::sys::process::unix::tests::committed_stdout_cause_survives_stderr_overflow_direct_child   -- --exact --nocapture --test-threads=1
```

The second exact test ends in `_managed`. The recipe executes four intended REDs
and two restored GREENs in one bounded runtime, preserving phase hashes and raw
receipts. Attempts 1–3 and their fixture/parser corrections remain historical
and are detailed above. Attempt 4 passed all six controls, but the later review
found its parent identity observation could occur after child exit. Attempt 5
repeated the bounded six-control recipe with an explicit live-identity
acknowledgment before cancellation; all six expected statuses and assertions
passed at one exact archive. The phase hashes show the production fix in both
restored-GREEN cases and the baseline restored after the mutant. Attempt-5 evidence
was exported first; the runner removed its private runtime and scope, the collector
validated/exported originals and retired the stage, then fresh closure verified
that the identities, groups and paths were absent. No compiled build remains
reusable.

The accepted project baseline route remains:
`cargo test --locked --features testing-environ,sys,metadata --test sys_policy --test sys_env --test sys_fs`.
Add existing `sys_process`/net integration targets according to covered criteria,
not a fabricated universal command. E's existing recipe selects
`cargo test --locked --features testing-environ,sys,net,metadata --test <target> metadata -- --nocapture --test-threads=1`.
Its old mutable stable/pin/receiver assumptions must be corrected before use.
Windows has native Job/console custody and several accepted prerequisite cases,
including the ordinary-payload quota at the current source. The full native
Rhai/release runner and remaining fault cases are still unaccepted; a POSIX SSH
wrapper alone cannot establish guest cleanup. See Package D and
`.scratch/all-tickets/windows-runner-gate.md` for current results.

### 6.5 Evidence, actual artifact availability and lifecycle

Read-only existence checks on 2026-10-07:

| Resource | Actual availability and permitted reuse |
|---|---|
| Committed originals in this coordinator worktree | Overlap raw result/restoration/control ledgers and independent closure are present: source9dc, controls101/101 then0/0. Post-spawn setup originals are present: source523, wrong-cause101/wrong-completion101/restored0. These narrow accepted results remain proof, not new acceptance claims from producer acceptance_claim=false. |
| Overlap workhorse stage/scope | Exact `/root/rhai-linux-process-overlap-d79-20261004-1259` and its central scope are absent, including symlink checks. No reusable compiled build remains there. |
| First-cause attempt 1 | Original compile failure, raw diagnostics and allocation receipt remain under the writer's `attempts/attempt-01/`. The exact remote stage was independently retired; 72 PID/start identities and both owned groups were checked, scope is absent, and there is no reusable compiled output. One native allocation is consumed. |
| First-cause attempt 2 | Its stale stage was retired after attempt-3 stage readback; original partial proof is under the writer's `attempts/attempt-02/`, with 34 files hash-matched locally. It contains one valid baseline RED and process receipt, not full acceptance. |
| First-cause attempt 3 | Partial evidence is under the writer's `attempts/attempt-03/`; 49 files match Workhorse SHA-256 readback. Four expected REDs are valid. DirectChild restored GREEN reached the cause, cached-result, output-byte and child-lifecycle assertions, then failed at the old EOF assertion; the following cleanup-diagnostics assertion was not reached, and Managed GREEN did not run. Fresh closure verified 120 identities absent or reused, two owned groups empty and the private scope/runtime absent. Exact stale stage `parserfix-01` was retired at 2026-10-07T07:55:26Z after checking 120 PID/start identities and empty groups; the receipt also confirms scope absence. |
| First-cause attempt 4 | Complete originals are preserved under `../.scratch/all-tickets/process-first-cause-evidence/originals/stage-originals/proof-evidence/`, with outer custody and independent-closure receipts under `../.scratch/all-tickets/process-first-cause-evidence/originals/`. Four intended RED controls exited 101 at the first-cause assertion; both restored GREEN controls exited 0 and independently read back one passed test. The phase source hash is `fced800d5b05a1582a4d1c27cadabda32dc1517522e5ed733865d7faab48e5d4`; final baseline restoration matched. Resource samples (54 periodic samples) recorded maxima 950,608 KiB RSS, 697,712 KiB storage and four descendants, below the recorded limits; these are sampled, not continuous peaks. Independent closure verified 127 identities, five owned groups and six paths. The exact stage, scope and private runtime are absent. No compiled artifact is reusable. |
| First-cause attempt 5 (accepted) | All 71 original files are preserved under `../.scratch/all-tickets/process-first-cause-evidence/attempt-05/originals/`; source phases, raw outputs, parent child-identity acknowledgments, custody, independent closure and retirement receipts were read back. Four intentional RED controls exited 101 at the intended first-cause assertion and two restored GREEN controls exited 0; the final source hash is `d4fc28906b624f6e9368d0bef16e82e3fc29cada5142da67406fd95962153115`. A parent-acknowledged `/proc` observation proved PID/PGID/start ticks/argv while the child was live before cancellation. Independent closure verified 113 identities, five groups and six absent paths. Forty-seven periodic samples recorded maxima of 931,608 KiB RSS, 687,208 KiB storage and four descendants; sampled values are not continuous peaks and remained below recorded bounds. Exact stage, scope and private runtime are absent. No compiled artifact is reusable. |
| First-cause attempt-4 interpretation | Attempt 4's six controls and evidence remain preserved as historical corroboration, but the later independent review found its process-identity sampling could occur after child exit. Do not use attempt 4 alone to claim the live-identity criterion; attempt 5 supplies that missing proof. |
| First-cause stages | Attempt-4 `parserfix-02` was independently read back and retired. Attempt-5 stage `/root/rhai-linux-process-first-cause-fc-20261007-ack05-7d11e2c4` was retired after proof export; the fresh closure afterward confirmed stage, scope and runner runtime absence. Do not reuse historical stage paths or claim a reusable build. |
| Core private builds | All four paths in `core-current-msrv-root-readback.json` are still absent locally. Logs/control/restoration proof remains; no compiled-target reuse claim. |
| macOS locked source audit | Historical source-integrity receipt remains, but its exact `macos-overhead-safeguards/.../macos-overhead-custody-source-audit` path is absent. Restore only required source inputs from verified surviving archives or acquire needed inputs later; do not claim the old 131-archive tree is available. |
| Windows baseline/images | Read-only host listing confirms `/var/lib/libvirt/images/rhai-win11-quality` with system.qcow2, baseline and ready-baseline. Existence does not establish source/toolchain provenance or guest cache availability. Guest paths were not queried and remain unconfirmed; preserve this other owner's resources and snapshots. |

The dated table above found no reusable compiled build on 2026-10-07. On
2026-10-25 a separate native Windows default Runner/Driver/fixture build was
verified for compatible unchanged methods under the original finite expiry at
`.scratch/all-tickets/windows-process-quota-20261025/retained-default-build.json`.
It was later exported read-only and retired before expiry; no physical reuse remains.
See `.scratch/all-tickets/windows-process-quota-20261025/default-retirement/proof.md`.
Recheck physical existence, input identity and expiry before any future reuse. Prefer build/test/readback/export in the
same invocation. Do not rebuild an unchanged artifact for
an assertion-only control: reset uniquely owned fixture data separately. If a later
package genuinely needs finite retained compilation, record exact central path,
owner, input identity (sources, lock, toolchain, flags, SDK), byte ceiling, finite
reuse boundary and expiry before configuring output outside the runner's private
runtime. No exceptional retained build is allocated for package A.

Before a heavy launch, measure free bytes on source/output/cache filesystems,
active machine-wide runs and available RAM against the preserved limits/reserves.
For each actual filesystem, require free bytes minus predicted additional occupancy
to retain the binding16 GiB reserve; budget private output up to its2 GiB hard ceiling
plus measured stage/export occupancy rather than treating16 GiB free as unlimited
build space. No new retention size is allocated.
Historical samples do not establish peaks or current slots. On insufficient disk,
export proof and perform one bounded cleanup of exact obsolete own resources,
recheck free bytes, then continue only if feasible. No broad cache purge, foreign
stop, VM reset, worktree removal or install follows from this plan.

Save source/lock/tool versions, raw stdout/stderr/status, phase identities, resource
samples, partial results and diagnostics outside private runtimes as they complete.
Independently read back actual effects and exact cleanup. Separate diagnostic
collection on failed/partial runs from the success-only acceptance validator.
Only then retire exact inactive own stage/runtime/containers and empty scope;
Windows cleanup requires job/monitor ownership. Durable proof and foreign assets
are preserved. Attempt 1's exact owned stage was retired after proof preservation.
Attempt 2's partial proof has been copied and hash-checked locally; its exact stale
stage was retired after the initial byte-level `parserfix-02` readback. A semantic
audit then found the generated preflight's mismatched physical-stage assertion.
The test caught this first as an expected local RED; after fixing the physical path
mapping, the full recipe probes passed and the combined review returned READY. The
old preflight and first receipt are retained; the corrected guard was read back
with the other 18 stage files. No run or compiled artifact was created. No foreign
or shared resource was cleaned. At this historical checkpoint Tauron Integration
reported its selftest green and was checking cleanup; the latest Workhorse process
listing showed no heavy process. The earlier authorized build-window request was
subsequently resolved: Tauron was informed that Rhai's run had ended and its slot
was available for Tauron's own fresh admission (see the later Package E record).
Do not wait for the old signal; any future launch still needs fresh admission.

### 6.6 Retry triggers, risk and critical path

Critical path: Package A is accepted only at Linux/Rust 1.77.2 → Package B remains
open with its bounded route stopped; Package E's reviewed metadata, process and
reusable TCP/file evidence are integrated at fork main `04d9a797...`, with no new
metadata/example build needed absent invalidating evidence. The two named Darwin
F23 alias assertions are integrated at fork main `ad980d80...`; their accepted
RED/GREEN and readback proof remains valid. The remaining configured, dot-component
and symlink-ancestor root spellings also pass as part of attempt 01's full 26-test
`sys_policy` target on Darwin arm64/macOS 27.0.1, Rust 1.93.0, with
`testing-environ,sys` and lock SHA-256 `4ff0a7de...`; its expected-RED control
failed at the permission assertion before the restored run passed. This closes
only the macOS F23 sys-policy slice. Independent review accepted the test evidence and verified the corrected
source-pin description. Commit/push this plan/state update without repeating the
build. The direct `combined_sys_net.rs` coexistence target and its locked metadata,
expected-RED, and green evidence are recorded under
`.scratch/all-tickets/combined-sys-net-darwin-20261008/`; its only proven scope is
default sys/net coexistence. The combined independent review returned READY.
X22 also has Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0 execution evidence for
the real public-Engine SIGKILL child: the sensitivity control reports 9 versus
10, and the restored Cargo test passes with host-file and ESRCH readbacks. Raw
outputs and both validator-format errors are documented in
`.scratch/all-tickets/darwin-signal-x22-20261008/proof.md`; combined independent
review returned READY for this row only. Darwin X38's named
`managed_spawn_kill_finishes_capture_when_escaped_descendant_holds_pipes` test
also passed its reviewed assertion-sensitivity RED/GREEN at arm64/macOS 27.0.1,
Rust/Cargo 1.93.0 with `testing-environ,sys`; its independent pipe, process and
cleanup readbacks are in `.scratch/all-tickets/darwin-x38-20261008/attempt-03/`.
This closes only that named Darwin assertion row; other X38 platforms, features,
and MSRVs remain open. C and D retain unproven custody prerequisites → map remaining §6 criteria to existing proof and choose the
cheapest unspent route; close only
uncovered integrated rows in F → verified fork-main integration under existing
Git authorization. Do not rerun accepted X22 Linux toolchains or their sensitivity
control absent a relevant invalidating change. No upstream writes, production
release or new Goal are authorized.
Do not repeat Package A's build or six controls. Its accepted proof is tied to the
tested source/lock/toolchain and Linux environment recorded in the preserved
receipts. A later A rerun needs a relevant source, assertion, dependency, toolchain
or environment change that invalidates this proof, or a specific uncovered A
criterion. A new Session, rule revision or renamed cause is insufficient.
For Package B, first map the still-open ticket 03 criteria to existing code and
original evidence; run the cheapest source/test-target checks before selecting one
real-OS case for any genuinely uncovered behavior. A further expensive run needs
a new product diagnosis/fix, changed relevant inputs or an uncovered acceptance
criterion; do not respond to a new failure with a routine full-suite rerun or a
new transport/wrapper layer.
After repeated preparation failure inspect the entire actual composed path before
allocation; do not append another transport/wrapper layer or rerun all packages.
Expected assertion RED consumes its allocated command but is not a failed product
correction. Compiler/parser/export aborts before assertions are infrastructure
outcomes. Completed rejected repairs retain their cause counts. Two failed
corrections/recoveries require the prescribed independent diagnosis; exhausted
post-escalation follow-ups stop that route. No routine approval gates are added.

Preserved stopped paths: stdin Expert18 (two failed corrections plus rejected sole
follow-up2518238; native110 unallocated), Darwin custody Expert09/12, metadata
Expert21 (two corrections plus rejected09eb follow-up) and Windows Expert02/13
(two harness invocations consumed; real-client finite30-minute boundary unchanged).
The task's standing acceptance of recommendations must be reconciled with the
specific human limits before any later authorization conclusion. It cannot erase
consumption or authorize a third run by renaming a cause. These are open execution
risks, not reopened allowances or dropped acceptance criteria. A simpler route must
retain the same observation/custody contract and explain why it avoids the proven
failure mechanism; this plan does not assert such a route is already proven.

Risks/counterarguments: A's accepted proof is narrow to its exact Linux/Rust
1.77.2 source, lock and assertions; it does not prove B's other process semantics
or Darwin/Windows behavior. Shared builds save setup only when inputs match;
platform-specific cleanup cannot transfer from Linux to Windows. Package A's
combined reviewer returned READY; Windows guest ownership remains with its
recorded owner.
The current task has no unresolved result/design choice requiring a user answer.
Implementation feasibility of stopped routes remains explicit, not certified.

**Completed bounded Linux package:** Ticket 03 X14/X16/X17 as one public-Engine
process-I/O package. The exact source entry is the three tests in
`tests/sys_process.rs`; the canonical command is
`cargo test --locked --features testing-environ,sys --test sys_process run_io_contract_ -- --nocapture --test-threads=1`.
X14 launches `/bin/sh` with a normal positive output cap and independently checks
empty captured strings plus child exit/reaping; X16 launches `/bin/sh` and
`/bin/cat`, sends a Rhai string through `run`, and compares exact captured bytes
plus the child record/reaping; X17 uses the existing self-exec stress fixture
through `run_raw`, sends a varied 1 MiB Blob, drains concurrent 256 KiB stdout
and stderr payloads, and compares both the exact echoed bytes and a child-written
copy of the received input. Prerequisites are Workhorse Linux x86_64, `/bin/sh`,
`/bin/cat`, Rust/Cargo 1.93.0 and the accepted locked dependency graph; no shared
service is needed. The bounded Workhorse invocation established the fixture RED,
restored a three-test GREEN, rejected a wrong expected value for each criterion,
and exported checksummed results before runtime cleanup. The setup-only first
launch and its precise correction remain recorded; it ran no Cargo command. No
compiled artifact is reusable. The combined independent review returned READY
with no material findings. Commit `8532b375c0a6f8121fcbc587fd53eef3990c1b2a`
contains this package and was atomically pushed to the authorized fork `main`.
This proof accepts only the named Linux/Rust/feature rows.

The same acceptance package has a Darwin partial result at
`.scratch/all-tickets/darwin-io-contracts-20261008/attempt-01/proof.md`. One
bounded scoped Cargo command on arm64/macOS 27.0.1 (kernel 27.0.0), Rust/Cargo
1.93.0, `testing-environ,sys` passed all three public-Engine tests: empty output,
the exact 51-byte string round-trip, and the varied 1 MiB Blob round-trip with
exact 1,310,736-byte stdout and 262,144-byte stderr captured concurrently.
Child-written records/input readback and direct-child reaping were checked.
The combined independent review returned READY after a focused cleanup
readback follow-up; all five exported run/cleanup hashes verify. The existing
Linux wrong-expectation controls remain valid because the test bodies/helper
are byte-identical and the controls exercise ordinary Rust assertions. This
accepts only the named Darwin OS/toolchain/feature rows; other matrix and Ticket
03 requirements remain open. No compiled artifact is retained for reuse.

The earlier next-work snapshot for this X14/X16/X17 package is superseded by
`.scratch/all-tickets/coordinator-state.md`. Current accepted scope and remaining
criteria stay in §6.7; Package B/E stop causes and consumed counts remain in the
ticket records and archived coordinator state. Do not use the old snapshot as a
current next action.
The exact metadata command and its source/test mapping remain as recorded below.
The full archive and pinned lock provenance remain available locally; the attempt-03
preflight passed, then the launcher stopped at line 23 before extraction/Cargo due
to the `tar | grep -q` pipefail interaction. See the attempt-03 classification and
readback files. No metadata criterion, runnable example, OS effect, compatibility
row or release gate is closed by this attempt.

The exact command is
`cargo test --locked --features testing-environ,sys,net,metadata --test net_metadata --test sys_policy metadata -- --nocapture --test-threads=1`.
It selects `metadata_exposes_the_documented_tcp_surface` and
`metadata_documents_tcp_handle_operations_and_overloads` in
`tests/net_metadata.rs`, which register `NetPackage` in a real `Engine`, serialize
`gen_fn_metadata_to_json(false)`, and check exported TCP comments and signatures;
it also selects `test_function_metadata` in `tests/sys_policy.rs`, which builds
the sys `Engine` metadata and checks `SysError`/Unix `Child` comments and the exact
Child signatures. Thus this start path reaches the registered public metadata
criterion. It does not exercise socket, process or file effects and cannot close
Package E's example/readback requirements.

The following allocation1/allocation2 detail is historical and is superseded by
the terminal allocation3 result; remaining criteria stay in §6.7.

Native3 allocation1 reached Cargo compilation but stopped before assertions because
its staged source archive (SHA-256
`c34c9b889a1e9b4052f9c52b8256d6d7236b92baffdfc26784d1442fdc6381af`) omitted
tracked `build.template`; allocation2 stopped before Cargo because the
launcher expected `source.tar.gz` while the complete archive was staged as
`source-full.tar.gz`. Both are infrastructure outcomes in the unverified source
handoff path, not RED or product corrections. Cumulative native3 counts are two
allocations, two pre-Cargo/pre-assertion stops, zero assertions and zero product
corrections. Allocation2's raw outputs, input hashes and postrun scope/runtime
readback are under `.scratch/all-tickets/api-metadata-evidence/native3-20261007/attempt-02/`.
The exact owned staging files and empty scope were removed after preserving proof;
no compiled artifact is reusable. The full replacement source archive is
`.scratch/all-tickets/api-metadata-evidence/native3-20261007/source-full.tar.gz`
(422 current tracked inputs, SHA-256
`a243fc96c513c70d86e0281e0f178d91c95e6338ab3dda24d1656f7dd8863de5`); the archive
and each entry were checked against this worktree. Its pinned lock is
`.scratch/all-tickets/api-metadata-evidence/native3-20261007/Cargo.lock`
(SHA-256 `4ff0a7de6f504510af64092d446d411b86d95228b23a188b396bd188da367627`). The
corrected bounded launcher is
`.scratch/all-tickets/api-metadata-evidence/native3-20261007/run-recovery-red.sh`;
it validates both hashes and `build.template`, uses Rust 1.93.0 and `--locked`,
and preserves logs outside the runner's private runtime. Dependencies are the
exact complete archive/lock, the installed pinned Workhorse toolchain and runner,
at least the project admission reserves on the actual filesystem, and an available
heavy-run slot. The prior Tauron Cargo/rustc group ended; Workhorse's read-only
process/capacity snapshot at 2026-10-07T09:56:49Z found no active scoped
runner/compiler, 80,850,876 KiB MemAvailable and 610,347,319,296 bytes free on
the output filesystem. The owner-authorized message informed Tauron that Rhai is
terminal and its run slot is free; Tauron may proceed only under its own fresh
admission. That snapshot is not a slot reservation. The corrected launcher
samples the exact helper process tree and private runtime once per second,
records maxima and stops at the existing 16-descendant, 1,572,864 KiB
storage-preemption and 2,097,152 KiB RSS/storage thresholds. Its 510-second work
deadline leaves the existing 30-second reserve inside the 540-second helper cap;
the scoped-runner and outer bounds are 585 and 600 seconds. Sampling reports
bounded maxima, not continuous peaks. Guard/setup failures remain infrastructure
outcomes, separate from metadata assertion RED.

Historical escalation 24 asked for a read-only review of the complete archive-to-stage-to-
launcher path and a single minimal repair/preflight. It does not authorize another
wrapper, Cargo run during diagnosis, or product edit. After that bounded repair,
recheck exact names and hashes, the launcher/runner/toolchain, process absence,
Workhorse capacity and slot, then coordinate Tauron's own admission before one
bounded metadata run. Only a named missing/inadequate metadata assertion is RED;
another setup stop ends this route for diagnosis. After valid RED, make the
smallest accurate documentation correction and rerun only affected metadata
tests. Capture Engine JSON and exact test output, then perform one combined review.
That plan predates the local Darwin route and remains valid only for its stopped
Workhorse/native3 path. It does not authorize another Workhorse attempt or change
its consumed history. Current Package E evidence is the one bounded Darwin attempt
11 at Rust 1.93.0: the combined metadata command passed TCP and Child assertions;
the process example's expected-exit control failed at its final exit assertion
after both host records and cloned wait results were read back, and the restored
example passed with the same readbacks. After the combined review found that the
timed `Child.wait` overloads omitted unit-on-timeout and non-cancellation semantics,
attempt 12 passed the targeted sys metadata check in default-float and `no_float`
profiles. Its initial preparation stopped before Cargo because `Cargo.lock` was
absent from the checkout; the rerun copied the exact hash-pinned accepted lock.
Attempts 09–12, exact hashes, logs and
statuses remain under `.scratch/all-tickets/api-metadata-evidence/macos-direct-20261008-9bcf4822/`.
The existing `.scratch/tcp-docs-example/proof.md` and
`.scratch/file-handle-docs/proof.md` cover the unchanged real peer and file effects.
README and timed-wait metadata comments now cover the remaining public API details.
The combined independent reviewer returned READY for these artifacts and docs at
the corrected revision. Package E is integrated at fork main `04d9a797...`; no new
metadata or example build is planned absent a finding that invalidates current proof.

### 6.7 Ticket 03 criterion-to-evidence map — checked 2026-10-15

This map compares original requirements P2/P10/P11/P13 and X1–X38 with current
test source and accepted proof artifacts. “Accepted” means only the named OS,
toolchain, feature cases and rows below; “partial” preserves the stated gap. No
row is closed by a source test alone or by an unreviewed/provisional result.

| ID | Current test/evidence | Applicability and remaining gap |
|---|---|---|
| P2 | `tests/sys_process.rs::default_and_nonmatching_process_policies_deny_public_run_without_starting_child`; Linux proof in `.scratch/all-tickets/process-policy-proof/attempt-02/proof.md` | Partial: Workhorse Linux x86_64/Rust 1.96.0 proves public Engine denial under default policy and no child marker. Strict native OS/MSRV and feature-matrix rows remain open. The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| P10 | Same public Engine test and proof; exact allow-list success control | Partial: Workhorse Linux x86_64/Rust 1.96.0 proves a nonmatching allow-list returns `Denied`, leaves its child marker absent, and has an exact-match success control. Strict native OS/MSRV and feature-matrix rows remain open. The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| P11 | `process_cwd_uses_the_opened_filesystem_capability_after_root_replacement`; `scalar_run_denies_outside_parent_and_symlink_escape_cwd_before_child_start`; `spawn_denies_outside_parent_and_symlink_escape_cwd_before_child_start`; `linux-process-options-proof.md`; named POSIX P11 proofs below | Partial: named native POSIX rows cover opened-root replacement through `run_raw` and `spawn`, denied symlink escape through `run_raw`, `run` and `spawn`, and absolute sibling cwd and relative parent escape under `run` and `spawn`. They preserve the sentinel, check absent denied-child records and use real permitted-child PID/reaping controls. Marker absence is not a census of every transient process. Windows and remaining feature combinations stay open. |
| P13 | `tests/sys_process_windows.rs`; `.scratch/all-tickets/windows-rhai-native-20261028/attempt49/proof.md`; `attempt50/proof.md`; `attempt51/proof.md`; `attempt53/proof.md` | Partial: native Windows Rust/Cargo 1.93.0 with `testing-environ,sys,metadata` proves default `.bat`/`.cmd` denial with no child record and explicit no-argument opt-in. Attempt50's public script argument created an extra file; attempt51's unchanged assertion passed after the narrow encoding fix and rejected an inverted expectation. Attempt53 reran the named cases on the final normal-path candidate. Other metacharacters, batch argument reconstruction, `spawn`, feature/MSRV rows and general security acceptance remain open. |
| X1 | `scalar_run_with_cwd_works_without_collections`; `linux-scalar-process-proof.md` | Accepted for named Linux feature rows: public Engine success, exit 0 and independent child record; no wider matrix follows. |
| X2 | tests/sys_process.rs::missing_program_and_cwd_report_not_found_without_starting_child; .scratch/all-tickets/process-not-found-proof/proof.md | Partial: Workhorse Linux x86_64/Rust 1.93.0 proves public Engine run returns Io/NotFound for a missing program and the fixture record stays absent, with a valid-child control and independent reaping readback. Other OS, MSRV and feature rows remain open. The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| X3 | `run_raw_captures_exact_stream_bytes_and_nonzero_exit_as_data`; `linux-process-options-proof.md`; native Windows `attempt14/proof.md` | Accepted for named Linux rows: exit 0/7 and exact raw bytes as result data. The native Windows direct-child `run_raw` slice additionally proves exit 0/7, raw capture and independent exact-handle reaping at `testing-environ,sys,metadata`, Rust/Cargo 1.93.0 with combined review. Managed scope, Windows MSRV, other profiles and broader process contracts remain open. |
| X4 | `tests/sys_process.rs::run_preserves_argv_boundaries_without_shell_interpolation`; `.scratch/all-tickets/process-argv-evidence/attempt-01/proof.md` | Partial: Workhorse Linux x86_64/Rust 1.93.0 `testing-environ,sys` proves spaces and both quote kinds round-trip byte-for-byte through public `Engine::run` to a real child. Other OS, MSRV and feature rows remain open. The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. The named native Windows1.77.2 `testing-environ,sys,net` DirectChild/Managed run, run_raw and spawn argument row is additionally accepted; see the Windows argument addendum below. |
| X5 | Same test and proof | Partial: the named Linux row proves `$HOME`, `|`, `;`, `&&`, and a command-substitution payload remain literal; its marker is absent. Other OS, MSRV and feature rows remain open. The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. The named native Windows1.77.2 `testing-environ,sys,net` DirectChild/Managed run, run_raw and spawn argument row is additionally accepted; see the Windows argument addendum below. |
| X6 | Same test and proof | Partial: the named Linux row proves a trailing empty argument is preserved as a distinct NUL-delimited argv entry. Other OS, MSRV and feature rows remain open. The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. The named native Windows1.77.2 `testing-environ,sys,net` DirectChild/Managed run, run_raw and spawn argument row is additionally accepted; see the Windows argument addendum below. |
| X7 | `scalar_run_with_cwd_works_without_collections`; options proof | Accepted for named Linux rows: valid cwd is observed through child output and independent host readback. |
| X8 | tests/sys_process.rs::missing_program_and_cwd_report_not_found_without_starting_child; .scratch/all-tickets/process-not-found-proof/proof.md | Partial: Workhorse Linux x86_64/Rust 1.93.0 proves public Engine run returns Io/NotFound for a missing cwd and the fixture record stays absent, with a valid-child control and independent reaping readback. Other OS, MSRV and feature rows remain open. The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| X9 | Scalar process proof records explicit `RECORD` override | Accepted for named Linux rows; other platform/feature combinations remain open. |
| X10 | Scalar process proof uses `env_clear` and explicit override | Accepted for named Linux rows; does not imply every environment edge case. |
| X11 | `tests/sys_process.rs::run_removes_inherited_environment_variable_from_public_child`; `.scratch/all-tickets/process-env-remove-evidence/attempt-01/proof.md` | Partial: Workhorse Linux x86_64/Rust 1.93.0 with `testing-environ,sys` proves the public Engine `run` path removes inherited `PATH` from a real child, with an inherited-value control, independent child-written readback, direct-child reaping, and a run-only sensitivity mutation. The reviewed Linux package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md` additionally accepts this exact public-Engine assertion at Rust/Cargo1.77.2, `testing-environ,sys`, with unchanged oracles, reused original RED controls and fresh native GREEN/readback/reap. Other uncovered native/feature rows remain open. |
| X12 | Raw capture and options proof | Accepted for named Linux rows: stdout and stderr are separately observed. |
| X13 | `process_supervisor_handles_large_simultaneous_io_and_exact_per_stream_caps`; `linux-process-io-proof.md`; [Windows proof](../../../.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/streams-4m-attempt02/proof.md) | Accepted for the two sensitivity-backed Linux claims and recorded feature rows. Native Windows x86_64/MSVC, Rust 1.77.2 and `testing-environ,sys,net` additionally passes the named four-MiB-per-stream `run`, `run_raw` and `spawn` cases under DirectChild and Managed, with separate stdout/stderr controls, child readback and combined review. Other IO and platform rows remain open. |
| X14 | `tests/sys_process.rs::run_io_contract_empty_output`; `.scratch/all-tickets/process-io-contract-evidence/attempt-01/proof.md`; `.scratch/all-tickets/darwin-io-contracts-20261008/attempt-01/proof.md` | Partial accepted: Workhorse Linux x86_64 and Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys`. Both real public `run` cases return empty stdout/stderr and assert child exit/reaping; the combined review accepts reuse of the Linux wrong-output sensitivity control because the assertion source/helper are byte-identical. The zero-cap silent-output branch is distinct. Other OS, MSRV and feature rows remain open. |
| X15 | Raw capture/options proof; native Windows `.scratch/all-tickets/windows-rhai-native-20261028/attempt17/proof.md` | Accepted for named Linux rows: exact raw bytes and lossy text behavior, including nonzero exit. The reviewed native Windows four-argument direct-child text slice additionally proves lossy stdout/stderr, exits 0/7, the array/string limit distinction and typed decoded-expansion `OutputLimit` with original raw report under `testing-environ,sys,metadata`/Rust 1.93.0. Other overloads, platforms/profiles and the broader process contract remain open. |
| X16 | `tests/sys_process.rs::run_io_contract_string_stdin_round_trip`; `.scratch/all-tickets/process-io-contract-evidence/attempt-01/proof.md`; `.scratch/all-tickets/darwin-io-contracts-20261008/attempt-01/proof.md` | Partial accepted: Workhorse Linux x86_64 and Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys`, prove the exact 51-byte string stdin round-trip through public `run`, child-written PID/exit record and direct-child reaping. Linux assertion-control reuse is covered by the combined review. Spawned stdin evidence is not applicable. Other OS, MSRV and feature rows remain open. Native Windows attempt22 additionally proves a 41-byte non-ASCII direct-child run string round-trip with exact-handle exit at Rust/Cargo1.93.0, testing-environ,sys,metadata. |
| X17 | `tests/sys_process.rs::run_io_contract_blob_stdin_round_trip_with_concurrent_output`; `.scratch/all-tickets/process-io-contract-evidence/attempt-01/proof.md`; `.scratch/all-tickets/darwin-io-contracts-20261008/attempt-01/proof.md` | Partial accepted: Workhorse Linux x86_64 and Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys`, prove a varied 1 MiB `run_raw` Blob round-trip, exact concurrent 256 KiB child streams, child-written input readback and direct-child reaping. Linux assertion-control reuse is covered by the combined review. Other OS, MSRV and feature rows remain open. The native Windows attempt21 adds a direct-child run_raw 128 KiB Blob round-trip with independent child-file readback, 64 KiB on each output stream and exact-handle exit at Rust/Cargo1.93.0, testing-environ,sys,metadata. Native Windows attempt22 additionally proves the 1 MiB/256 KiB-per-stream direct-child run_raw case at Rust/Cargo1.93.0, testing-environ,sys,metadata; other Windows feature/MSRV requirements remain open. |
| X18 | `unit_stdin_means_immediate_eof`; `scalar_unit_stdin_reaches_child_eof_without_collections`; options proof; `.scratch/all-tickets/darwin-x18-unit-stdin-20261008/proof.md` | Partial accepted (combined review READY 2026-10-08): named Linux rows and Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys` prove unit stdin produces immediate EOF through the public Engine and a real child, with expected RED/GREEN, child-record readback, and direct-child reaping. Six native POSIX `no_index` scalar rows are accepted in the source-bound proof below. Other OS, feature, and MSRV rows remain open. Native Windows attempt22 additionally proves empty-string and unit EOF reads complete within the test deadline with exact-handle exit at Rust/Cargo1.93.0, testing-environ,sys,metadata; no scheduler-independent latency is claimed. |
| X19 | Deadline tests; `linux-managed-deadline-proof.md`, options proof, and Darwin `.scratch/all-tickets/darwin-x19-deadline-20261008/proof.md` | Partial (combined reviews READY for the direct public-Engine timeout matrix on Linux x86_64 and Darwin arm64/macOS 27.0.1: standard `testing-environ,sys`, `no_float`, default-float `sync`, and `sync,no_float`, each at Rust/Cargo 1.77.2 and 1.93.0. The Linux attempt-10 and named Darwin rows bind the same test/lock and prove timeout classification, bounded/partial output, real-child record readback and termination/reaping. Existing named Linux managed-path cases remain separately applicable. The 100 ms API deadline is not a scheduler-independent latency guarantee. Other X19 test paths and any unproven OS/feature/MSRV rows remain open; this does not close all of X19, Ticket 03, or A–F. The native Windows direct-child run_raw timeout slice additionally passes at attempt19 with a real child, exact-handle termination, retained prefix, matching status and no cleanup diagnostics under Rust/Cargo1.93.0 and testing-environ,sys,metadata; public overlap and other Windows rows remain open. |
| X20 | Scalar success and `linux-managed-success-proof.md`; Darwin `.scratch/all-tickets/darwin-x20-20261008/attempt-01/proof.md`; Linux `.scratch/all-tickets/linux-x20-direct-20261008/attempt-02/proof.md` | Partial (combined independent review READY 2026-10-08): normal completion before deadline is accepted for the named Linux x86_64 rows on Rust/Cargo 1.77.2 and 1.93.0 across `testing-environ,sys`, `no_float`, `sync`, and `sync,no_float`, plus Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys`. The same public-Engine test/lock is bound; expected `timed_out` assertion RED/restored GREEN, child-record readback and direct-child ESRCH are verified. Existing Linux managed-path proof remains separately applicable. The reviewed Darwin package-minimum addendum `.scratch/rhai-wayfinder-replan-20261008/results/darwin-process-minimum-20261008T153851Z-a0169b56/proof.md` additionally accepts the exact 1.77.2 baseline/representative process selectors and three promised Darwin1.93 sync/no_float endpoint rows. Corrected only_i32/no_float normal-output, host-cap and real signal/reap selectors pass on Darwin/Linux1.77.2. Other X20 paths, platforms, features, and MSRVs remain open; this does not close Ticket 03 or A–F. |
| X21 | `process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one`; `zero_output_cap_reports_output_limit_with_an_empty_retained_prefix`; `linux-process-options-proof.md`; `linux-process-overlap-proof.md`; Darwin `.scratch/all-tickets/darwin-x21-cap-20261008/attempt-01/proof.md` | Partial (combined independent review READY 2026-10-08): accepted Linux cap cases and assertion controls on the five named feature rows at Rust/Cargo 1.77.2; Linux same-step overflow-vs-deadline precedence remains limited to DirectChild/Managed. Also accepted native Darwin arm64/macOS 27.0.1: zero-cap test on `testing-environ,sys`, `sync`, `no_float`, and `sync,no_float` at Rust/Cargo 1.77.2 and 1.93.0, plus cap+1 stdout/stderr prefix test on standard and `sync` at both toolchains. The Darwin run binds source/test/lock and proves real-child record readback and reaping. Also accepted: native Darwin arm64/macOS 27.0.1, Rust/Cargo 1.77.2, `testing-environ,sys,unchecked` host-cap case `process_script_output_option_cannot_raise_the_host_cap`; expected wrong-prefix RED101 and restored GREEN0 cover stdout and stderr, with independent child-record/reap checks before the exact 4096-byte prefix assertion. Source SHA-256 `a47197f8a2dd7cbdd59a4f1627715721129b62553c0adabc7a847b933f0c012a`, lock SHA-256 `2ba4b3a0807e32b613ff2e972b893c3fd2e0923fd91803611963f09e93265425`; combined review PASS. Evidence: `../.scratch/all-tickets/darwin-unchecked-host-cap-20261009/attempt-02.md`. Other features, platforms, toolchains, process causes and paths remain open; this does not close all of X21, Ticket 03, or A–F. Independently reviewed as named behavioral evidence on 2026-11-29: Workhorse Linux x86_64, Rust/Cargo 1.77.2, the zero-cap silent-output test has bound RED/GREEN evidence on nine rows: `testing-environ,sys`; plus `sync`, `metadata,serde`, `net,sync,metadata,serde`, and `f32_float`; plus `no_float`, `sync,no_float`, `unchecked`, and `sync,unchecked`. The test is cfg-excluded under `no_index`. All nine rows share source SHA-256 `9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736` and resolved-lock SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`; attempts 06–07 verify identical feature locks. Evidence: `../.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/proof.md`. The independent review and integration limits are recorded in `../.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/integration-20261129.md`; X21 remains open. Additional independently reviewed native Darwin arm64/macOS 27.2.0, Rust/Cargo 1.77.2 named behavioral evidence covers the zero-cap testing-environ,sys,unchecked row: attempt 10 RED status 101 matched the deliberate assertion after child ESRCH readback; attempt 12 restored GREEN passed 1/1 and reaped children for none/stdout/stderr. RED and GREEN used separate clean scoped builds with different executable hashes but the same source archive plus overlay, test SHA, lock, feature flags, selector, host and toolchain. See ../.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/attempts/12-darwin-rust177-green/proof.md. The older Darwin proof path cited above was not present in either available checkout on 2026-11-13; this addition does not reconstruct or extend its earlier rows. Native Darwin arm64/macOS 27.2.0, Rust/Cargo 1.77.2, `testing-environ,sys,unchecked` now also accepts the exact cap+1 stdout/stderr prefix row at current fork source and the pinned optional-package lock. A private wrong-prefix RED failed after child-record/ESRCH readback; restored GREEN passed both streams and combined independent review PASS. See `../.scratch/all-tickets/darwin-x21-cap1-unchecked-20261130/proof.md`. X21 and Ticket 03 remain open. Native Darwin arm64/macOS 27.2.0, Rust/Cargo 1.77.2, `testing-environ,sys` additionally accepts the named DirectChild and Managed same-step overflow/deadline precedence selectors. A controlled real-Engine/OS library test supplies exact expired/readable-poll observations with wrong-cause RED101/restored GREEN2/2; current-source Cargo integration cap+1 and active-stream timeout selectors each have their own post-readback RED101/GREEN1/1. The combined follow-up review returned PASS; see `../.scratch/all-tickets/darwin-x21-overlap-20261130/proof.md`. Other X21 rows remain open. The same native Darwin 1.77.2 DirectChild/Managed same-step precedence and public cap/timeout companion selectors now also pass under `testing-environ,sys,sync`: two deliberate library REDs, two integration REDs, three restored GREEN commands, current pinned lock and combined review PASS. See `../.scratch/all-tickets/darwin-x21-overlap-sync-20261130/proof.md`. The integration tests do not independently force the simultaneous poll step; other X21 rows remain open. |
| X22 | `run_reports_a_real_unix_child_signal_without_an_exit_code`; Linux `.scratch/all-tickets/process-signal-evidence/proof.md`; Darwin `.scratch/all-tickets/darwin-signal-x22-20261008/proof.md` and `.scratch/all-tickets/darwin-x22-signal-20261008/attempt-01/proof.md` | Partial (combined review READY for Linux standard rows on Rust/Cargo 1.93.0 and 1.77.2, Darwin standard row on Rust/Cargo 1.93.0, and seven additional Darwin rows): native Darwin arm64/macOS 27.0.1 proves the real public-Engine SIGKILL child reports `success=false`, `code=()`, `signal=9`, is not timed out, has complete output, and is independently reaped (`ESRCH`) on Rust/Cargo 1.77.2 (`testing-environ,sys`, plus `sync`, `no_float`, and `sync,no_float`) and 1.93.0 (`sync`, `no_float`, and `sync,no_float`). Source, test, lock, environment, raw logs, status files and cleanup are bound in the new proof; combined review confirms the earlier same-assertion RED applies. The `--nocapture` helper exit-1 was an output-shape check after Cargo completed, not a test failure. Other Unix platform, toolchain and feature rows remain open; X22 and Ticket03 are not complete. |
| X23 | Shared-child and `linux-process-example3-proof.md`; Darwin `.scratch/all-tickets/darwin-process-example-20261008/attempt-01/proof.md` | Accepted for named Linux rows: real spawn/wait, result map, clone snapshots and cached results. Also accepted for the named Darwin example row (arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `sys`): public Engine with real child-file readbacks, pending wait and identical cloned-handle results; expected RED/GREEN passed and scoped cleanup was verified. Combined independent review READY. The two affected Darwin Rust 1.77.2 integer-only example rows (`sys,no_float`, `sys,sync,no_float`) are also accepted: `.scratch/rhai-wayfinder-replan-20261008/results/example-20261008T090938Z-zmj63_0i/proof.md` binds saved expected-exit RED101/GREEN0, independent child-file/clone/ESRCH observations, combined review and exact scoped cleanup. These existing results were finalized without another build. Other Darwin lifecycle, features, MSRV and OS rows remain open. Also accepted native Linux x86_64 / Rust1.77.2 integer examples with `sys,no_float` and `sys,sync,only_i32,no_float`: `.scratch/rhai-wayfinder-replan-20261008/results/linux-integer-example-20261008T214557Z-0fde4a20/proof.md` binds two intended exit8 RED101 / restored7 GREEN0 pairs, same binary per profile, fresh run/spawn records, pending/clone snapshots, immediate ESRCH and independent exact cleanup. The same combined review accepts only these slices. The outer launcher bookkeeping failure is preserved with its unobserved runner exit; no replay or clean-launcher claim. This does not close full X23, R5 no_index, Windows or the release matrix. |
| X24 | `tests/sys_process.rs::direct_spawn_try_wait_returns_unit_until_child_exits`; Linux `.scratch/all-tickets/process-try-wait-evidence/x24-try-wait-20261007-1705z-6a92d/attempt-03/` and `attempt-04/proof.md`; Darwin `.scratch/all-tickets/x24-darwin-trywait-20261008/attempt-02/proof.md` | Partial (combined reviews READY 2026-10-07/08): Workhorse Linux x86_64, Rust/Cargo 1.93.0 and 1.77.2, `testing-environ,sys`, plus Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys`, prove pending `try_wait` returns unit and terminal result is observed directly before `wait`, with cached exit and independent ESRCH readback. Darwin raw expected RED/GREEN targets are valid; the wrapper status 1 was a separate-output-token validator error, superseded by the proof record. The Darwin RED mutates the cached `wait()` expectation; it does not claim a separate mutation of every `try_wait` assertion. Added checked and unchecked Linux sync-feature rows at .scratch/all-tickets/linux-x24-trywait-sync-20261015/proof.md; combined review confirms applicability and reuses the prior Linux base row. Other profiles, OS, MSRV and Ticket03 rows remain open. |
| X25 | Shared-child and managed-kill proofs; Darwin `.scratch/all-tickets/darwin-x25-kill-20261008/proof.md`, `.scratch/all-tickets/darwin-x25-rust177-20261009/proof.md`; unchecked `.scratch/all-tickets/darwin-x25-unchecked-20261010/attempt-01/proof.md` | Partial (combined review READY): Workhorse Linux named cases and native Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0, `testing-environ,sys` prove public managed `spawn` → `kill` → bounded `wait`, non-unit unsuccessful report, independent leader/worker/leaf ESRCH readbacks, and unrelated sentinel survival followed by exact reaping. The additional Darwin Rust/Cargo 1.77.2 `testing-environ,sys` row at source `76fdebd77cfcd5cc6e27df9cc95198a9cf030746` also has expected assertion RED/restored GREEN, matching source/lock hashes, independent PID and sentinel readback, and exact scoped cleanup; combined Standards/Spec review passed. A fresh Darwin Rust/Cargo 1.77.2 `testing-environ,sys,unchecked` run additionally passed assertion RED/GREEN for the named managed kill test, with exact leader/worker/leaf ESRCH, bounded wait, sentinel survival/reap and scope cleanup; combined review passed. Attempt 02's Cargo RED is valid status 101; its runner status 1 came only from a parser that rejected the test's custom assertion message. Attempt 01 stopped before Cargo. The previously listed 1.93 proof path is absent from this checkout and was not used for the added row. A fresh lllm Linux x86_64/Bazzite 44 Rust/Cargo 1.77.2 run at integrated revision `12adebd79b7454384e1d8c1d8a06e30fd6a7393a` adds the exact selector `managed_spawn_kill_stops_leader_worker_leaf_and_preserves_sentinel` under checked `testing-environ,sys,sync` and unchecked `testing-environ,sys,sync,unchecked`: each profile has expected assertion RED/restored GREEN, leader/worker/leaf absence, bounded public wait, sentinel survival/reaping, scoped runner 0 and combined review PASS. Proof: `.scratch/all-tickets/linux-x25-managed-kill-sync-20261015/`. Other X25 selectors, OS, MSRV, feature, and remaining ticket 03 rows remain open. Native Darwin Rust/Cargo1.77.2 checked and unchecked sync rows now also pass with combined review (`.scratch/all-tickets/darwin-lifecycle-profiles-20261025/`); applicable native base/unchecked rows and assertion controls were reused without repeating them. |
| X26 | Shared-child proof repeats kill after completion; Darwin `.scratch/all-tickets/darwin-x26-x27-20261008/proof.md`; current Darwin `.scratch/all-tickets/darwin-child-drop-20261009/attempt-01.md` | Partial (combined review READY 2026-10-08): named Linux row proves repeated kill is harmless and cached snapshots persist. Darwin arm64/macOS27.0.1 Rust/Cargo1.93.0 `testing-environ,sys` has expected RED/GREEN for repeated post-completion kill, stable cached snapshots, exit record and ESRCH. Fresh Darwin Rust/Cargo1.77.2 base-feature run also passes 1/1 with exit17, stable snapshots, two kills and exact ESRCH; accepted byte-identical 1.93 RED applies. Other platforms/features/MSRV remain open. |
| X27 | Shared-child and managed final-drop proofs; Darwin direct-child `.scratch/all-tickets/darwin-x26-x27-20261008/proof.md`; current Darwin `.scratch/all-tickets/darwin-child-drop-20261009/attempt-01.md`; managed final-drop `.scratch/all-tickets/darwin-x27-managed-final-drop-20261009/attempt-01/proof.md` | Partial (combined review READY for direct-child Darwin row, 2026-10-08): named Linux direct/managed evidence remains applicable. Darwin27.0.1 Rust/Cargo1.93.0 `testing-environ,sys` expected RED/GREEN proves nonfinal clone usability and direct kill-on-drop termination with ESRCH. Fresh Darwin Rust/Cargo1.77.2 base-feature run adds the named direct-child row with operational nonfinal probe, final-drop termination and controller/fixture/watchdog ESRCH, reusing the byte-identical fixture RED. A fresh Darwin Rust/Cargo1.77.2 managed final-clone-drop RED/GREEN now proves nonfinal-drop liveness, final leader/worker/leaf ESRCH and unrelated sentinel survival/reaping; combined review passed. Other platform/feature/MSRV rows remain open. The identical managed final-drop selector additionally passes native Darwin1.77.2 checked sync, base unchecked and sync+unchecked with combined review (`.scratch/all-tickets/darwin-lifecycle-profiles-20261025/`); direct-child and other rows retain their existing scope. |
| X28 | `linux-drop-false-native2-proof.md`; historical Darwin direct/managed tests in `.scratch/all-tickets/macos-process-refresh-evidence/macos-process-refresh.pvRbIs.cargo.sys_process.log`; Darwin current rows `.scratch/all-tickets/darwin-drop-false-unchecked-20261009/attempt-06.md`, `.scratch/all-tickets/darwin-process-lifecycle-base-20261009/attempt-01.md` | Partial (combined review READY 2026-10-08): exact Linux direct/managed retention tests and independent group readback are accepted at the named default Linux row. Historical full Darwin `sys_process` at `e5b55460…`, arm64/macOS27.0, Rust/Cargo1.93.0 includes direct and managed retention, live challenge/readback, natural completion, ESRCH and sentinel preservation; review found inputs applicable through `d3281a7…`. Fresh Darwin27.0.1/Rust1.77.2 rows are accepted for `testing-environ,sys` and `testing-environ,sys,unchecked`, with RED sensitivity, exact cleanup, live challenge, 524288-byte capture per stream and natural ESRCH. Windows, other features/toolchains remain open. |
| X29 | `tests/fixtures/sys_process_shared_child_contract.rs::script_throw_drops_and_reaps_a_live_child`; `.scratch/all-tickets/x29-script-throw-20261007-9aec531ea61d42359544757b363f2422/proof.md`; Darwin `.scratch/all-tickets/darwin-process-lifecycle-base-20261009/attempt-01.md`, `.scratch/all-tickets/darwin-x29-unchecked-20261009/attempt-01.md` | Partial (combined review READY 2026-10-08). Accepted Workhorse Linux x86_64 rows at Rust/Cargo1.93.0 and1.77.2, and Darwin arm64/macOS27.0.1 at Rust/Cargo1.93.0, `testing-environ,sys`: challenge, live `try_wait`, wrong-message rejection and independent ESRCH. Fresh Darwin/Rust1.77.2 rows pass for `testing-environ,sys` and `testing-environ,sys,unchecked`, with exact child/controller readback and watchdog closure. The unchecked run's outer runner exit status is unknown due post-test bookkeeping; scope cleanup and Cargo result are verified and the limitation is recorded. Other OS/features/MSRV remain open. |
| X30 | `tests/sys_process.rs::repeated_public_run_calls_keep_fd_count_stable`; `.scratch/all-tickets/process-fd-stability-evidence/x30-fd-stability-20261007-1530z/attempt-06/` | Partial (combined review READY 2026-10-08 for current-source applicability): attempt 06 proves that the exact-filtered acceptance test isolates its `/proc/self/fd` census in a fresh process, where 200 sequential public `run` calls leave the count unchanged; a wrong-count control fails and restored GREEN passes. The parent enforces a 60-second child deadline and terminates/reaps on timeout. Review confirms the X30 test and census helpers remain unchanged at `c644085c`. `run_map` adds Managed-scope fault setup and takes fault state earlier; the test uses default DirectChild scope, no injected fault and no custom cwd, so the changed setup does not alter its descriptor path. This remains applicable to Linux x86_64, Rust/Cargo 1.93.0, `testing-environ,sys`; other OS, MSRV and feature rows, including Windows handle stability, remain open. The same combined independent review additionally accepts native LLLM Linux x86_64 / Rust/Cargo1.77.2, testing-environ,sys: .scratch/rhai-wayfinder-replan-20261008/results/linux-x30-minimum-20261008T223319Z-c8818e49/proof.md. The exact committed-source GREEN executes the real isolated200-call census with tasks3→3/fds4→4/workers1→1, reuses the byte-identical original wrong-count RED101, and exports runner0 plus exact runtime/scope/27-identity cleanup. Additionally accepted for native lllm Linux x86_64 / Bazzite 44, Rust/Cargo 1.77.2, `testing-environ,sys,unchecked`: the same exact isolated census test has intended +1-FD assertion RED101 and restored GREEN0 with 200 public Engine calls and independent tasks 3→3 / FDs 4→4 / cleanup workers 1→1 readback; source/lock binding and combined review PASS are recorded in `.scratch/all-tickets/linux-x30-unchecked-20261029/`. The outer runner status 1 is the documented post-GREEN output-line parser mismatch; Cargo results and cleanup are independently verified. No other OS/features or full X30/matrix closure follows. |
| X31 | `process_representation_is_send_sync_and_shareable`; `.scratch/all-tickets/linux-shared-child-proof.md`; `.scratch/all-tickets/linux-wait-entry-proof.md`; `.scratch/all-tickets/linux-wait-entry-review.md`; `.scratch/all-tickets/linux-wait-entry-evidence-88/`; `.scratch/all-tickets/linux-wait-entry-outer-evidence-88/`; `.scratch/all-tickets/linux-shared-child-evidence-87/blocking-entry-current/proof.md`; Darwin `.scratch/all-tickets/darwin-x31-wait-entry-20261008/attempt-02/proof.md` and `review.md`; Darwin `.scratch/all-tickets/darwin-x31-wait-entry-20261008/attempt-05/proof.md` and `review.md` | Partial (combined reviews READY 2026-10-08): existing proof accepts shared representation and concurrent cancellation/wait for named Linux Rust/Cargo 1.77.2 rows (`testing-environ,sys`; `testing-environ,sys,sync`; and `testing-environ,sys,sync,no_float`). Reviewed blocking-entry evidence adds the 1.77.2 `sync` and `sync,no_float` rows: expected assertion RED/restored GREEN, exact test-function byte identity at source `08507d6…` and `c644085c`, and applicable wait/kill behavior with cleanup readback. The current-source native Linux x86_64 Rust/Cargo 1.97.1 `testing-environ,sys,sync` test also directly observes entry into the public blocking wait before cancellation, waiter wakeup and independent PID reaping. Combined review accepts the native Darwin arm64/macOS 27.0.1, Rust/Cargo 1.93.0 blocking-entry rows at source `05320c2c9` for `testing-environ,sys,sync` and `testing-environ,sys,sync,no_float`: both expected assertion REDs and restored GREENs observe public wait entry before cancellation, waiter wakeup and exact-child `ESRCH` cleanup; the shared lock and environment are recorded in `attempt-02/proof.md`. The combined review also accepts the two native Darwin arm64/macOS 27.0.1 feature rows at Rust/Cargo 1.77.2 in attempt 05: pinned source and lock, expected assertion RED/restored GREEN, positive nonterminal wait-entry observation, cancellation/wakeup, exact-child `ESRCH` cleanup and scoped resource readback are recorded. Attempts 03/04 stopped in unfiltered metadata before the test and are infrastructure failures, not product results; attempt 05 used direct locked targeted tests. Attempt 01's compile error is a setup failure and is excluded as product evidence. Other OS, non-sync blocking-entry, MSRV and feature rows remain open. |
**Additional Linux shared-Child acceptance (2026-10-09):**
`../.scratch/rhai-wayfinder-replan-20261008/results/linux-shared-child-contracts-20261009T2025Z/combined-review.md`
accepts four standard and five sync exact selectors on Workhorse Linux x86_64,
Rust/Cargo 1.77.2, bound source `34e0fa61…` and lock `2ba4b3a0…`. It adds
meaningful blocked-stdin/wait-snapshot, shared clone lease, both final-drop policies,
script-throw cleanup and sync shared-handle result/reap evidence. The false-policy
final-drop control is in attempt03; the true-policy final-reap control is attempt06;
unchanged matching GREENs are reused from attempt02. The packet's before-call sync
notification is not actual wait-entry proof. Reuse the separately reviewed X31 Linux
`sync`/`sync,no_float` Condvar-entry rows only under their existing exact source-binding
review. These additions do not close X23-X31 or A-F beyond the named Linux rows.

| X32 | `tests/sys_process_windows.rs`; `.scratch/all-tickets/windows-rhai-native-20261028/attempt42/proof.md` | Partial: native Windows Rust/Cargo 1.93.0 `testing-environ,sys,metadata` public Direct `run_raw` passes wrong-expectation RED and restored GREEN for one ASCII embedded-quote argument independently written by Windows PowerShell `-File`; combined review PASS. Current-source Rust/Cargo 1.77.2 `testing-environ,sys,net` also passes this named case in the full process suite. Independent combined review accepts attempt42's byte-identical assertion RED as calibration, while recognizing changed product code and feature/toolchain profile; see `.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/managed-controls-attempt01/proof.md`. Managed, other argument forms, parsers, profiles and the release matrix remain open. |
| X33 | `tests/sys_process_windows.rs`; `.scratch/all-tickets/windows-rhai-native-20261028/attempt47/proof.md`, `attempt58/proof.md`, `attempt61/proof.md` | Partial: native Windows Rust/Cargo 1.93.0 `testing-environ,sys,metadata` public Direct `run_raw` resolves an allowlisted bare name through explicit child PATH with implicit `.exe` (attempt47). Managed resolves a bare name from the isolated parent CWD (attempt58); on the current candidate, explicit child PATH selects its executable over a same-named parent-CWD competitor (attempt61). Each new assertion has wrong-expectation RED, restored GREEN and independent child-written executable-path readback. Other search forms/order, features and release matrix remain open. |
| X34 | Managed deadline, output-limit, kill, final-drop and escaped-pipe proofs | Partial: current-source Linux deadline/OutputLimit rows are accepted under `testing-environ,sys`, `testing-environ,sys,sync`, `testing-environ,sys,sync,unchecked`, and `testing-environ,sys,unchecked`. The named managed Child.kill selector is accepted under all four profiles: checked/unchecked base (`.scratch/all-tickets/linux-x34-kill-base-20261015/`, `linux-x34-kill-unchecked-20261015/`) and checked/unchecked sync (`.scratch/all-tickets/linux-x34-kill-sync-20261015/attempt-01/combined-review.md`). Reuse X37 final-clone-drop evidence under base, unchecked, sync and sync+unchecked where its exact selector/contract applies. X38 base/unchecked escaped-pipe rows remain accepted as recorded; the two named escaped-pipe selectors now also pass checked and unchecked sync profiles with combined review (.scratch/all-tickets/linux-x38-escaped-sync-20261015/attempt-01/combined-review.md). Remaining fault breadth, other platforms and Windows Job behavior remain open. The named native Darwin1.77.2 kill/final-drop/capture rows in `.scratch/all-tickets/darwin-lifecycle-profiles-20261025/` contribute only their exact cancellation/lifecycle oracles; no additional fault/deadline/output-limit breadth is inferred. |
| X35 | Managed success/held-zombie tests; `linux-managed-success-proof.md`; `.scratch/all-tickets/linux-x35-direct-managed-20261015/proof.md`; `.scratch/all-tickets/linux-x35-direct-managed-unchecked-20261015/proof.md` | Partial. Accepted on lllm Linux x86_64/Bazzite 44, Rust/Cargo 1.77.2: `testing-environ,sys` and `testing-environ,sys,unchecked` each have assertion-sensitivity RED plus restored DirectChild live-worker control and paired Managed worker/leaf/leader closure, with PIDFD and exact cleanup readbacks. Base-profile runner had a post-test checker failure; unchecked runner exited 0. Combined reviews accept separate Cargo results for the named cases. Added checked and unchecked sync-profile acceptance for the same DirectChild/Managed pair at .scratch/all-tickets/linux-x35-pipeclosed-sync-20261015/proof.md; combined review confirms exact selector and product-source applicability and reuses the base/unchecked rows. Other selectors, platform/feature/MSRV rows remain open. Native Darwin arm64/macOS27.0.1, Rust/Cargo1.77.2 now accepts paired DirectChild/Managed pipe-closed descendants in base/sync/unchecked/sync+unchecked: known-broken DirectChild control against managed expectation fails101 after exact fixture cleanup, restored full base target52/0/1ignored and six additional profile GREENs pass, 36 PID/four managed-group readbacks and combined review PASS (`.scratch/all-tickets/darwin-pipeclosed-20261025/`). Native kernel start identities are acknowledged before leader exit; API-return snapshots precede fixture cleanup. Native Windows Rust/Cargo1.93.0, `testing-environ,sys,metadata` additionally accepts the named normal-parent-exit Managed `run_raw` and `spawn`/`wait` closure cases with independent exact-handle worker/parent readback and sentinel survival for `run_raw` only: `.scratch/all-tickets/windows-rhai-native-20261028/attempt62/proof.md` records three intended assertion RED101s, two restored GREEN0s, bounded Windows custody and exact host cleanup. The paired pipe-closed DirectChild contrast now passes native wrong101/restored GREEN0 at `.scratch/all-tickets/windows-rhai-native-20261028/attempt64/proof.md`: parent exit 0 leaves the exact-handle worker live at API return, then its own stop record yields exit 0. Attempt63 is retained as a pre-assertion timeout diagnostic; captured-handle inheritance is a plausible, unproven cause. These results do not certify actual OS faults, incomplete membership or the Windows release matrix. Other X35 cases/platforms/MSRVs remain open. |
| X36 | `.scratch/all-tickets/x36-managed-scope-setup-20261008/proof.md` | Partial: Workhorse Linux x86_64, `testing-environ,sys`, proves public `run`/`spawn` cleanup for injected failure before and after successful `setpgid` (Rust/Cargo 1.96.0 and 1.97.1), real `fchdir` `EBADF`, and kernel-generated `setpgid` `EPERM` after the child becomes a session leader (Rust/Cargo 1.97.1). Restored runs prove no marker execution, exact PID/group absence and reservation retirement; attempts 07/08 pass all six affected setup tests on Rust/Cargo 1.97.1/1.77.2. Attempt 09 adds a targeted expected mutation RED and restored GREEN for the kernel-denial assertion on Rust/Cargo 1.77.2; combined review accepts this named Linux row. Attempt 10 adds the named Darwin arm64/macOS 27.0.1 kernel-denial case at Rust/Cargo 1.93.0 with expected RED/restored GREEN and independent process readback; combined review accepts this named row only. Attempt 12 accepts the named Linux x86_64 Rust/Cargo 1.77.2 testing-environ,sys,unchecked kernel-denial row; attempt 11 records the earlier compile failure before assertions and the corrected test-only cfg. The exact kernel-denial selector additionally passes on lllm Linux x86_64/Bazzite 44, Rust/Cargo 1.77.2, under checked `testing-environ,sys,sync` and unchecked `testing-environ,sys,sync,unchecked`: checked RED is bound to restored GREEN; unchecked has its own expected RED/restored GREEN. Both GREENs verify public `run`/`spawn`, no marker execution, retired reservation and independent PID/group absence. Combined review PASS; proof `.scratch/all-tickets/linux-x36-sync-20261015/`. All four named setup selectors additionally pass both Linux sync profiles in `.scratch/all-tickets/linux-x36-setup-sync-20261015/`: eight GREENs, 16 independent PID/group absence records and combined review PASS; prior byte-identical RED controls are reused at their accepted scopes. The three non-kernel selectors now also pass Linux base `testing-environ,sys,unchecked` at Rust/Cargo1.77.2: three GREENs, six independent PID/group absence records, unchanged-source RED reuse and combined review PASS (`.scratch/all-tickets/linux-x36-setup-unchecked-20261025/`); the existing kernel-denial row was not rerun. Darwin arm64/macOS27.0.1 now accepts all four named selectors at Rust/Cargo1.77.2 under base/sync/unchecked/sync+unchecked: four native base assertion REDs, sixteen restored GREENs, 36 independent PID/group absences and combined review PASS (`.scratch/all-tickets/darwin-x36-setup-20261025/`). The existing Rust1.93 kernel-denial proof is retained. Other X36 setup paths, platforms, features and MSRVs remain open. |
| X37 | Managed group/sentinel tests; accepted Linux managed proofs; linux-x37-managed-drop-unchecked-20261015/proof.md; linux-x37-managed-drop-base-20261015/proof.md | Partial. Accepted named Linux x86_64/Bazzite 44, Rust/Cargo 1.77.2 final-clone-drop rows under testing-environ,sys; testing-environ,sys,unchecked; testing-environ,sys,sync,unchecked; and checked testing-environ,sys,sync (linux-x37-sync-20261015/proof.md). Rows prove nonfinal drop preserves leader/worker/leaf, final drop yields exact absence while the separate sentinel remains live, and explicit sentinel cleanup. Earlier base/sync+unchecked runner parser statuses and their evidence caveats remain documented in their proof folders. Windows Job membership and broader native/feature rows remain open. Native Darwin1.77.2 base is reused from X27's identical managed final-clone-drop proof; checked sync/base unchecked/sync+unchecked now pass fresh GREEN/readbacks with combined review (`.scratch/all-tickets/darwin-lifecycle-profiles-20261025/`). This closes only that named host/sentinel selector at these profiles. |
| X38 | Linux and Darwin escaped-pipe proof packets | Partial. Accepted Linux x86_64/Bazzite 44, Rust/Cargo 1.77.2: named deadline/escaped-reader, kill-capture and post-reap-cancel rows under `testing-environ,sys` and `testing-environ,sys,unchecked`; the unchecked outer runner status 127 remains unexplained and is not claimed successful. The two named kill-capture/post-reap selectors also pass checked and unchecked sync profiles with combined review (`.scratch/all-tickets/linux-x38-escaped-sync-20261015/`). Darwin arm64/macOS 27.0.1: the earlier Rust/Cargo 1.93.0 assertion-sensitivity slice remains accepted; the two named selectors now pass at base `testing-environ,sys` on Rust/Cargo 1.77.2, reusing function-hash-bound REDs and current-candidate GREENs with exact-identity fixture cleanup and independent PID readback (`.scratch/all-tickets/darwin-escaped-capture-cleanup-20261025/proof.md`; combined review PASS). All other selectors, OS, feature and MSRV rows remain open. Both named native Darwin1.77.2 capture selectors additionally pass checked sync/base unchecked/sync+unchecked with combined review (`.scratch/all-tickets/darwin-lifecycle-profiles-20261025/`), reusing the accepted base source/control packet; six new GREENs, no repeated base controls. |

The current native POSIX `run_raw` zero-output-cap path has separate
DirectChild/Managed public-Engine proof on Darwin and Workhorse Linux at Rust
1.77.2 under base `testing-environ,sys,net`, `sync,unchecked`, and four
additional metadata/numeric/combined profiles. The base pair has 24 intended
assertion REDs and four full affected targets GREEN; the extension adds eight
intended REDs and eight full targets GREEN. Every restored profile checks
PID/PGID absence, and combined Standards/Spec reviews passed. The exact
profiles, scope cleanup and original Darwin outer-wrapper exit limitation are
in `.scratch/all-tickets/posix-x21-raw-zero-20261130/proof.md`. Other X21,
native Windows and release criteria remain open.

A further native Darwin 27.2.1/Rust 1.93.0 `testing-environ,sys` row for
X19/X34 is recorded in
`.scratch/all-tickets/darwin-x34-group-escape-20261129/proof.md`:
`managed_timeout_kills_leader_after_it_changes_process_group` has a deliberate
assertion RED and restored GREEN, public Engine timeout, independent leader and
sentinel observations, exact cleanup and post-run PID ESRCH readback. It covers
only the named group-changing-leader timeout path; X34 and Ticket 03 remain open.

The same exact selector now also has independently reviewed native Darwin
27.2.1/Rust 1.77.2 RED/GREEN evidence under checked `testing-environ,sys,sync`
and unchecked `testing-environ,sys,sync,unchecked`. Both rows record a live
unrelated sentinel, leader ESRCH at API return, six post-run PID absences per
row and exact scope cleanup. The source/lock-bound proof is
`.scratch/all-tickets/darwin-x34-group-escape-msrv-sync-20261130/proof.md`.
This adds only those two named X19/X34 feature rows.

**X21 Linux zero-cap update (2026-11-13):** Attempt 08 extends the provisional
Workhorse Linux x86_64 zero-cap silent-output evidence to Rust/Cargo 1.93.0 on
the same nine feature rows already bound at 1.77.2. Attempt 09 adds those nine
rows on native LLLM Bazzite 44 with Rust/Cargo 1.96.0 and both Cargo home and
target output isolated in the scoped runtime. Their RED/GREEN, child readbacks,
source/lock identities, checksum inventories, capacity and cleanup evidence,
and exact profile results are recorded in
`.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/proof.md` and
`attempts/08/` and `attempts/09-lllm-rust196/`. The 2026-11-29 independent Standards/Spec review accepts the named behavioral
rows with the caveats in `integration-20261129.md`; the full X21, Ticket 03 and
A–F criteria remain open.

The X21 and Ticket 03 Linux source archive is the curated base commit plus the
exact test-only overlay recorded with the evidence; the archived test file
matches the committed candidate, and no other curated source file differs from
the base. A resource audit found those retained runners set `CARGO_TARGET_DIR`
inside the scoped runtime but omit `CARGO_HOME`. Their behavioral, source and
lock evidence remains useful, but private Cargo-cache isolation is unproven and
no shared cache is being removed. New runs must set `CARGO_HOME` explicitly
inside `AGENT_RUNTIME_DIR`.

The additional native Darwin 27.2.1/Rust 1.77.2
`testing-environ,sys,sync,unchecked` X21 zero-cap row is documented in
`.scratch/all-tickets/darwin-x21-sync-unchecked-20261129/proof.md`. A
current-source targeted private wrong-expectation control failed after exact
child readback and ESRCH; restored GREEN passed all three silent/stdout/stderr
branches, and a later host readback found every recorded child absent. The
source, archived lock, command and scoped cleanup are bound there. Independent
review passed for this named behavioral row; X21 and Ticket 03 remain open.

Native Darwin arm64/kernel 27.2.0, Rust/Cargo 1.77.2 now also accepts the
`testing-environ,sys,sync,unchecked` X21 same-step overflow/deadline and cap+1
row at `.scratch/all-tickets/darwin-x21-overlap-sync-unchecked-20261130/proof.md`.
Two synchronized DirectChild/Managed library REDs reached the deliberately
wrong cause after child and group readback; the public Engine cap and active
stream timeout integration companions each reached a post-readback wrong
assertion. All three restored GREEN commands passed under the tracked optional
MSRV lock, and the independent combined review passed. This closes only the
named feature/platform behavior row; X21, Ticket 03 and release stay open.

Native LLLM Linux x86_64/Rust-Cargo 1.77.2 now accepts the corresponding
`testing-environ,sys,net,sync,unchecked` controlled X21 same-step
overflow/deadline and public cap/timeout companion row at
[`linux-x21-sync-unchecked-20261130/proof.md`](../../../.scratch/all-tickets/linux-x21-sync-unchecked-20261130/proof.md).
The private wrong-cause DirectChild/Managed control failed 0/2 only after
real child readiness, expired/readable poll, overflow, owner-closure and
reaping observations. Private wrong cap/timeout controls each failed 0/1
after their child readbacks. Restored library/cap/timeout selectors passed
2/2, 1/1 and 1/1. The previous current-source native Linux ten-target
`sync,unchecked` GREEN 171/0/3 is reused at matching executable inputs,
features and lock. The combined independent review passed after a focused
capacity-wording correction, without another build. Linux Managed group
absence, other profiles, all of X21/Ticket 03 and release remain open.

Native Darwin arm64 and LLLM Linux x86_64/Rust-Cargo 1.77.2 now also accept
the controlled X21 same-step overflow/deadline precedence under
`testing-environ,sys,no_float` and `testing-environ,sys,sync,no_float`.
The existing Unix test module selects an integer one-second script timeout
for `no_float`; the Linux-only child start-ticks parser is now compiled for
that profile. Each host/profile has wrong-cause DirectChild/Managed REDs
after real child/reaping observations, plus public cap and active-stream
deadline companion REDs, followed by restored 2/2, 1/1 and 1/1 GREENs.
The combined independent Standards/Spec review passed after two proof
wording corrections. Linux attempt 01's library compile failure is excluded
as a RED; attempt 02 passed and cleaned its exact scope. The Darwin outer
launcher lost the direct scoped-runner exit code on a zsh reserved-variable
assignment after the twelve Cargo statuses and terminal marker were saved;
the private runtime and owned outer session were independently cleaned.
See `.scratch/all-tickets/posix-x21-nofloat-overlap-20261130/proof.md` for
source/lock/host bindings and original exports. This closes only these
named OS/profile behaviors, not all X21, Ticket 03 or release.

The same clean fork-main source `2154a57bb` also passed the controlled X21
overlap and public cap/active-deadline companions on native Darwin and LLLM
Linux under `testing-environ,sys,unchecked,no_float` and
`testing-environ,sys,sync,unchecked,no_float`. For each OS/profile, three
private wrong-assertion controls returned the intended Cargo 101 after real
child observations, and restored library/cap/deadline selectors passed
2/2, 1/1 and 1/1 with Cargo and scoped-runner exit 0. The same current
optional lock and restored source hashes were checked on both machines;
54 Darwin and 55 Linux original export files passed hash verification, and
both exact owned sessions were removed. One combined independent Standards/
Spec review passed for the named rows. See
`.scratch/all-tickets/posix-x21-unchecked-nofloat-overlap-20261130/proof.md`.
Other profiles, native Windows, whole X21/Ticket 03 and release stay open.

At clean fork-main `4d148b956`, native Darwin arm64 and LLLM Linux x86_64,
Rust/Cargo 1.77.2, also accept controlled X21 same-step overflow/deadline
precedence plus public cap/active-timeout companions under
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,only_i32,no_float`. Each host/profile passed three
intended private assertion REDs (library 0/2, cap 0/1, deadline 0/1) after
real Engine/OS child observations, then restored 2/2, 1/1 and 1/1 GREENs.
The float selector used 0.1 seconds; integer-only used one second. Source,
optional lock, all 56 Darwin/55 Linux original hashes, runner 0, exact own
cleanup and one combined independent Standards/Spec review passed. See
`.scratch/all-tickets/posix-x21-numeric-overlap-20261130/proof.md`. The
`net` feature was enabled, but these selectors did not exercise TCP. This
closes four named process behavior rows only, not X21, Ticket 03 or release.

The current runtime source also accepts X21 controlled DirectChild/Managed
same-step overflow/deadline precedence and public cap+1 on native Darwin and
LLLM Linux/Rust-Cargo 1.77.2 under `testing-environ,sys,net,metadata,serde`
and `testing-environ,sys,net,sync`. The first combined review accepted the
four active-stream deadline companions by unchanged-source reuse, but BLOCKed
the cap+1 transfer because the used child-fixture output branch had changed.
One bounded current-source build scope per host then ran library and cap
wrong-assertion REDs and restored GREENs in both profiles: 16 named Cargo
commands with statuses 101/0, DirectChild/Managed same-poll observations,
real child/reaping readbacks and exact 4096-byte prefixes. Both runners and
cleanup passed. The focused combined follow-up review returned Standards and
Spec PASS; see
`.scratch/all-tickets/posix-x21-metadata-sync-reuse-20261130/proof.md` for
source/lock/host binding, the initial BLOCK, manifests and original logs.
The deadline selector was not rerun; its prior accepted RED sensitivity and
GREEN real-OS evidence remain applicable. These are named process rows, not
TCP from the enabled `net` flag, whole X21, Ticket 03 or release acceptance.

Earlier `no_index,sync,metadata` results remain accepted at their original
source/lock bindings; changed test/fixture inputs and the current optional
lock warrant targeted current-source checks, not a blanket repeat of history.

The crosswalk above preserves rather than reduces the original contracts. It is
an applicability map, not new execution evidence. Package B remains open, and
all partial/open rows still require their listed real observations at an
applicable revision.

### 6.8 Coverage check — no open requirement removed

| Original requirement inventory | Preserved closure route |
|---|---|
| Ticket01 public API, independent observations, meaningful RED, isolation and cleanup | Applies to A–F; no mock/compile-only closure. |
| Ticket02; P1–P9/P12/P14, E1–E5, F1–F23 | Existing foundation proof retained; native/platform/feature gaps and any invalidated path assertions close through C/D/F. Includes non-UTF8, OS-selected roots, unrestricted symlinks and macOS aliases. Two system-prefix alias assertions are reviewed/integrated at `ad980d80...`; attempt 01 records the reviewed passing full Darwin `sys_policy` target (26 tests, including five root-path cases). This closes only the macOS F23 sys-policy slice; all remaining OS/feature rows stay open. |
| Ticket03; P2/P10/P11/P13, X1–X38 | A/B plus native C/D and affected F rows: stdin, caching, run/raw/spawn/kill/drop, fault/setup/no-primary/first-cause, managed cancellation/completion, honest incomplete cleanup, unrelated host/sentinel and escaped pipe. Linux X35 DirectChild/Managed distinction in `testing-environ,sys` and `testing-environ,sys,unchecked`, Linux X37 final-drop/sentinel survival in `testing-environ,sys,unchecked`, and X38 base/unchecked rows, plus the named Darwin rows, are accepted only at their listed scopes; remaining platform, feature and MSRV rows stay open. No stopped criterion is declared done. |
| Compatible shared file handles and rhai-fs divergences | Existing implementation/proof retained; API docs E and native/feature/readback gaps C/D/F. Includes bounds, negative reads and unchecked behavior. |
| Tickets04/05 TCP authority/API | Accepted separate connect/listen grants, numeric IPv4/IPv6, port0 listen, bytes/text/partial progress/EOF/half-close, clone close, resource limits and sync/cancellation remain; existing Linux proof plus missing C/D/F native/feature rows. The new Darwin test proves only one default-feature connect/read/write coexistence path with independent peer readback and typed denial. No DNS/UDP/HTTP/TLS added. |
| Ticket06; R1–R7 and release proposal | E/F preserve compatibility, metadata/docs/examples, core1.66/optional1.77.2, explicit no_std/no_object/WASM rejection, semantic feature matrix, native three-OS scope and source/dependency provenance. R4's historical alternative is resolved by rejection, not a new tuple API. |
| Process performance/diagnostics and resource safeguards | Accepted narrow Linux performance and lifecycle diagnostics remain with measurement scope; uncovered native requirements C/D/F. No duplicate benchmark solely for this revision. |
| Owner boundaries and repository outcome | No arbitrary-untrusted sandbox claim, parent env mutation, unrelated features, Actions enablement or publishing. Verified integration only to hoppworks/rhai main, lowercase hoppworks attribution, foreign work preserved. The owner explicitly authorized atomic commit and push of this verified package to the fork; no public-upstream write is authorized. |

The current environment fixture helper now checks its requested parent
variables, selector variables and cwd after each successful isolated child
run. Native Darwin arm64/macOS 27.2.1, Rust/Cargo 1.77.2 passed the full
`testing-environ,sys,metadata` `sys_env` target and the affected `sys_policy`
selector after a deliberately wrong parent-variable expectation failed at its
intended assertion. The [bound proof](../../../.scratch/all-tickets/env-parent-isolation-20261130/proof.md)
closes the inherited parent-mutation concern for these callers on Darwin.
The same helper and caller bodies at clean source `49cb2536` passed
`sys_env` (10/0) and `sys_policy` (25/0) under native Workhorse Linux/Rust
1.77.2 `testing-environ,sys`. Their accepted original manifest was
revalidated; an independent combined applicability review transferred only
the Mac wrong-parent assertion control and accepted the named Linux GREEN
without another build. The [same proof](../../../.scratch/all-tickets/env-parent-isolation-20261130/proof.md)
records the source/lock binding and limits. Other profiles, Windows and
unrelated `sys` regressions remain open.

The optional `sys`/`net` Rust 1.77.2 Cargo entry now has a tracked
`Cargo.sys-msrv.lock`, separate from the core Rust 1.66.0 lock. The
[current-source proof](../../../.scratch/all-tickets/optional-msrv-lock-20261130/proof.md)
records the core-lock `--locked` failure, successful native Darwin and
Windows-target library checks, and the six-target native Darwin contributor
test command (86/0). The lock did not change during the successful commands.
This resolves only reproducible optional-MSRV dependency selection and the
named Darwin entry; native Windows/Linux execution, the remaining feature
matrix and release acceptance remain open.

The build workflow now defines a separate optional Rust 1.77.2 `sys`/`net`
library check on the three hosted OS labels, using `Cargo.sys-msrv.lock` and
direct `rustup`/Cargo commands. The [CI-entry review](../../../.scratch/all-tickets/optional-msrv-ci-20261130/proof.md)
is static; no GitHub Actions run was started. The pre-existing jobs still use
old `actions-rs` actions flagged by `actionlint`, and CI configuration alone
does not establish native release acceptance.

Native Windows `testing-environ,sys,metadata` now has a narrow panic-before-cleanup custody RED/GREEN and affected pending-stdin cancellation regression, independently reviewed at `.scratch/all-tickets/windows-rhai-native-20261028/attempt46/proof.md`. Other panic points, abort semantics, managed-job closure and the release matrix remain open.

The native macOS 27.2 arm64/Rust-Cargo 1.77.2 combined profile
`testing-environ,sys,net,no_index,sync,metadata` has a reviewed narrow
acceptance slice at `.scratch/all-tickets/release-matrix-20261028/proof.md`.
Attempt 01 compiled all eight named targets, passed six suites and the deliberate
combined filesystem-readback RED, then stopped at a test-only `/bin/true` path
assumption. A macOS `/usr/bin/true` correction and an exact process-exit
wrong-expectation control passed in attempt 03 with the affected process/report
targets (2/2 and 8/8). All other source files, lock and profile were bound to
the original proof; one combined independent review and focused follow-up
returned PASS. The first eight-target invocation did not pass as a whole.
Other profile combinations, Linux/Windows native rows and the full release
matrix remain open.

At fork-main `ac902e52`, native macOS 27.2 arm64/Rust-Cargo 1.77.2 also passed
the combined `testing-environ,sys,net,only_i32,no_float` slice:
`.scratch/all-tickets/release-matrix-20261028/macos-onlyi32-nofloat-proof.md`.
Eleven targets compiled, the independent combined filesystem expectation failed
as intended, and the restored suite passed 135 tests with one ignored. Its
`net_metadata` target ran zero tests because `metadata` was disabled. One
independent combined review returned PASS for the named behavior; exhaustive
integer/float semantics, other feature/OS/MSRV rows and release remain open.

The same combined integer-only profile now has a separate native Workhorse
Linux kernel 7.2.11 x86_64/Rust-Cargo 1.77.2 slice at
`.scratch/all-tickets/release-matrix-20261028/linux-onlyi32-nofloat-proof.md`.
The pinned source/lock transfer and owned scope passed compile, an intentional
host-readback wrong101 and restored 135/0/2ignored across 11 targets. One
independent combined review returned PASS for named behavior. Metadata still
ran zero tests; exhaustive integer/no-float semantics, Windows and remaining
release rows are open.

At fork-main `3e19f671`, native macOS 27.2 arm64/Rust-Cargo 1.77.2 passed
the combined `testing-environ,sys,net,metadata,serde` slice:
`.scratch/all-tickets/release-matrix-20261028/macos-metadata-serde-proof.md`.
Eleven targets compiled, the combined host-readback wrong expectation failed
as intended, and the restored suite passed 160 tests with one ignored,
including two public TCP metadata tests. A targeted `serde` follow-up used an
exact wrong-expectation control and passed all 25 Dynamic JSON tests. The
combined independent review and focused recheck returned PASS for these
named paths. Full script-level serialization, other platforms/features and
release remain open.

The matching native Workhorse Linux kernel 7.2.11 x86_64/Rust-Cargo 1.77.2
combined `metadata,serde` profile also passed:
`.scratch/all-tickets/release-matrix-20261028/linux-metadata-serde-proof.md`.
Twelve targets compiled in one owned scope. The independent filesystem
readback and Dynamic JSON round-trip wrong expectations both failed at their
intended assertions; the restored suite passed 193 top-level tests with three
ignored. The combined independent review returned PASS for named paths.
Exhaustive Serde behavior, other features/platforms and release remain open.

At clean fork-main `e6437fe3bd7935f7ef318dbfb8f7f36ac797d597`, native
Darwin arm64 and LLLM Linux x86_64/Rust-Cargo 1.77.2 now also accept the
current-source combined `testing-environ,sys,net,metadata,serde` and
`testing-environ,sys,net,sync` integration slices under the pinned optional
lock. On each host the metadata profile rejected deliberate host-file and
Rust `Dynamic` JSON expectations; the sync profile rejected the host-file
expectation (Cargo 101 with intended assertions). Restored twelve/ten-target
suites passed 192/0/2 and 169/0/2 on Darwin, 199/0/3 and 176/0/3 on Linux.
The two TCP metadata tests, 25 Serde tests and real Engine/OS file, peer and
child readbacks have their stated scopes. Both 1,800-second scoped runners
exited 0, removed their exact private builds, and saved 33 verified original
files per host. One combined independent Standards/Spec review passed; see
`.scratch/all-tickets/posix-current-metadata-sync-20261130/proof.md`.
The JSON control does not establish script-level JSON serialization or
exhaustive Serde behavior. Historical proof retains its original source/lock
binding; ignored/cfg-excluded paths, Windows, Ticket 03, A–F and release
remain open.

The native macOS 27.2 arm64 and Workhorse Linux 7.2.11 x86_64/Rust-Cargo
1.77.2 combined `testing-environ,sys,net,unchecked` slice is accepted for
named paths at `.scratch/all-tickets/release-matrix-20261028/posix-unchecked-proof.md`.
The first runs compiled 11 targets and restored suites passed 151/0/1ignored
on macOS and 160/0/3ignored on Linux, with deliberate host-file, capped-file,
TCP peer-write and receive-cap expectation failures. Independent review found
that the original one-shot receive-cap oracle could pass from TCP packet
splitting alone. Focused follow-ups replaced it with an EOF-driven read;
wrong-expectation and widened-cap known-broken controls both failed as intended,
and the affected `net_reads` target passed 7/7 on each OS. The combined review
then returned PASS. The original one-shot cap result is superseded. Other
unchecked bounds, Windows and full release acceptance remain open.

At clean fork-main `6c2ee565535b1d864f274aeacf2e785ba5dc26a7`, native
Darwin arm64 and LLLM Linux x86_64/Rust-Cargo 1.77.2 also accept a
current-source `testing-environ,sys,net,unchecked` slice with the pinned
optional lock. Each host's five public Engine controls failed as intended
at host-file bytes, capped file read, EOF-driven TCP cap, widened TCP cap
counterexample and peer-observed Blob write (Cargo 101 each). The restored
ten-target suites passed 159/0/2 on Darwin and 166/0/3 on Linux, including
real file/TCP/process readbacks and enforced host limits under `unchecked`.
The 31/27 original export hashes, runner 0 and exact own cleanup passed one
combined independent review and a focused proof-wording follow-up. See
`.scratch/all-tickets/posix-current-unchecked-20261130/proof.md`. The Linux
30-minute runner bound is recorded; Darwin's original launch command did
not preserve that timeout parameter. Other bounds, Windows and full release
acceptance remain open; the historical profile proof retains its own binding.

Native macOS 27.2 arm64 and Workhorse Linux 7.2.11 x86_64/Rust-Cargo 1.77.2
also accept the named combined `testing-environ,sys,net,f32_float` duration
and host-bound cases at `.scratch/all-tickets/release-matrix-20261028/posix-f32-float-proof.md`.
Three deliberate assertion failures per OS exercised fresh host file readback,
TCP timeout validation with a real peer, and process duration/output bounds
with child-written records and reaping. The first Mac runner stopped after
valid REDs because it expected text for Rust's byte-array assertion format;
an identical-source follow-up passed its 11-target suite (159/0/1 ignored).
Linux passed the same controls and 11-target suite (167/0/3 ignored) in one
scope. Independent combined review returned PASS for the named paths.
Other f32 values, Windows, other combinations and full release remain open.

At clean fork-main `5fbc738f1110a68216c6634aab67fea719f6dcd1`, native
Darwin arm64 and LLLM Linux x86_64/Rust-Cargo 1.77.2 now also accept the
current-source `testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,only_i32,no_float` combined profile slices with the
pinned optional lock. Each host's `f32_float` run had intended host-file,
TCP-timeout and process-output assertion REDs; `only_i32,no_float` had an
intended host-file RED. Restored ten-target suites passed 166/0/2 and
142/0/2 on Darwin, and 173/0/3 and 141/0/2 on Linux. The saved
1,800-second launches, 35 original hashes per host, exact scope cleanup and
applicable public Engine/OS readbacks passed one combined independent
Standards/Spec review. See
`.scratch/all-tickets/posix-current-numeric-20261130/proof.md`. Prior X21
numeric overlap proof supplies matching-source process cap/deadline sensitivity
for `only_i32,no_float`; it does not establish every integer boundary.
Historical profile evidence retains its own source/lock binding. Windows,
omitted paths, Ticket 03, A–F and release acceptance remain open.

A native Windows guest inventory on 2026-10-28 ran `rustup toolchain list` in
the existing `RhaiTest` session and showed only the default MSVC1.93.0
toolchain; the screenshot and exact host-stage cleanup are recorded in
`.scratch/all-tickets/windows-rhai-native-20261028/toolchain-inventory-20261028.md`.
This was a prerequisite finding, not a product or release acceptance result.
The bounded guest-owned Rust/Cargo1.77.2 bootstrap subsequently passed, with
its toolchain retained under an explicit expiry; see
`.scratch/all-tickets/windows-rhai-native-20261028/msrv-bootstrap-20261028/proof.md`.
At fork-main `15eb3c71`, the first native Windows1.77.2
`testing-environ,sys,net` combined Engine/host/OS case also passed a
wrong-expectation RED101 and restored GREEN0 with independent file and TCP
readback, original export, native Job custody and combined review. Its exact
scope and cleanup are recorded in
`.scratch/all-tickets/windows-rhai-native-20261028/release-msrv-20261028/proof.md`.
The native guest then passed `testing-environ,sys,net,only_i32,no_float` on
the same Rust/Cargo1.77.2 toolchain with one source-bound Windows test overlay,
combined host-file RED101, restored twelve-target suite 124/0/0 ignored,
31 native Windows process tests, original export, bounded custody and combined
review. `net_metadata` and Unix `sys_process` each ran zero tests; their
behavior is not inferred from those targets. See
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/onlyi32-nofloat-attempt01/proof.md`.
The byte-identical integrated source at fork-main `b98ec4aa...` then passed
native Windows 11 Pro `10.0.26300` / Rust-Cargo 1.77.2 with
`testing-environ,sys,net,metadata,serde`: thirteen target binaries,
separate host-file and Dynamic JSON assertion RED101 controls, and restored
suite 153/0/0 ignored. The source/lock, original sixteen-file export, eight
CRC-valid custody states, exact guest/host cleanup and one combined independent
review are bound in
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/metadata-serde-attempt01/proof.md`.
`net_metadata` ran two native TCP metadata tests and `serde` ran 25 tests;
Unix-only `sys_process` ran zero. This accepts only the executed profile cases.
At fork-main `26bf9ef3...`, the same selected source/lock also passed native
Windows1.77.2 `testing-environ,sys,net,unchecked`: twelve targets, combined
host-file and real TCP receive-cap RED101 controls, a widened-cap positive
GREEN0 control, and restored suite 121/0/0 ignored. `net_reads` ran seven
tests and `sys_process_windows` ran 31; `net_metadata` and Unix-only
`sys_process` each ran zero. The 17-file original export, eight CRC-valid
custody states, exact guest/host cleanup and one combined independent review
are recorded in
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/unchecked-attempt01/proof.md`.
Only the executed unchecked cases are accepted; other bounds remain open.
At fork-main `eea5ef8b8...`, the unchanged selected source/lock also passed
native Windows1.77.2 `testing-environ,sys,net,f32_float`: twelve targets,
combined host-file and real TCP f32-timeout assertion RED101 controls, and
restored suite 126/0/0 ignored. `net_reads` ran eight tests and
`sys_process_windows` ran 32; `net_metadata` and Unix-only `sys_process`
each ran zero. The 16-file original export, eight CRC-valid custody states,
exact guest/host cleanup and one combined independent review are recorded in
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/f32-float-attempt01/proof.md`.
Only the executed f32 cases are accepted; other bounds remain open.
The guest inventory found Windows Kit Lib `10.0.26100.0`. A bounded native
Rust/Cargo1.77.2 diagnostic at fork-main `9ff5dea42` subsequently recorded
the exact MSVC linker invocation for one `combined_sys_net` test build:
`C:\BuildTools\VC\Tools\MSVC\14.44.35207\bin\HostX64\x64\link.exe`.
A post-run guest readback hashed the file at that path. Its `/VERBOSE:LIB`
argument yielded no captured library-resolution output, so the exact SDK
libraries are **still unbound**. The traced binary differs from the test
binary used for the intended host-file RED101/restored GREEN0 control; the
two invocations are not conflated. Original export, custody, guest/host
cleanup and a combined independent review passed for this narrow diagnostic.
See `.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/sdk-link-trace-attempt01/proof.md`.
For the remaining SDK binding, first validate installed-linker support for a
bounded absolute-input-path record such as `/LINKREPROFULLPATHRSP`, then
capture and hash only the selected SDK files in a new owned native scope.
Preserve the accepted matrix rows; remaining semantic profiles, fault breadth
and the full release matrix still require separate evidence.

The installed MSVC linker help did list `/LINKREPROFULLPATHRSP:filename`, but
the first bounded Cargo diagnostic using it did not retain the requested
response file. Its trace printed the absolute option and Cargo exited 0;
the exported runtime snapshot lacked the file, and a later search after
runtime removal found no retained copy. This does not establish whether the
file existed during linking. The observer marked the diagnostic unaccepted;
the 218-frame/15-file original export and eight valid custody states passed,
and guest/host owned resources were retired. See
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/sdk-link-trace-attempt02/proof.md`.
The first small supervised linker control exposed a preparation error before
compilation: its CMD changed into the staged source directory and then required
the current directory to equal `runtime\work`. The original eight-record
custody journal records payload exit 85, Driver exit 2 and clean removal;
181 ordered COM1 frames recovered 10 hash-checked original files across a
verified host-log rotation. The owned guest/host scopes and ISO were retired,
and original VM media restored. The combined independent review also found
that the native runner retires `work` before its evidence snapshot. Thus a
response file left only there cannot appear in the snapshot, although attempt
02 does not establish whether the linker ever created it. This is an
infrastructure RED, with no product or SDK-link acceptance. See
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/sdk-link-trace-attempt03/proof.md`.
Correct the current-directory guard and explicitly export bounded linker
evidence from private `work` to the runtime root before retirement. A fresh
probe executable must emit an observed run marker. Only after a reviewed
control succeeds should one bounded real-target diagnostic use the same
method and hash the SDK files it actually selected. The earlier feature and
product results stay accepted; exact selected SDK files remain open.

The corrected small control in attempt 04 again stopped before linking. CL's
original `compile.log` shows C1083 for `runtime\work\probe.c`, and the payload
stdout shows the cleanup helper also sought under `work`. The relative batch
launch caused `%~dp0` to follow the current directory after `cd`; its two
source references were therefore wrong. The original payload exited 61,
Driver 2, in 5.69 seconds. The same-inode COM1 suffix recovered 185 ordered
frames and 11 hash-checked files; eight valid custody states end in `REMOVED`.
Exact guest/host cleanup and independent source/result review are recorded in
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/sdk-link-trace-attempt04/proof.md`.
This remains a pre-link infrastructure failure, not SDK or product acceptance.
Attempt 05 passed that small native control at fork-main `3b71a3823`:
the validated runtime root was frozen before `cd`, its absolute source and
helper paths worked, and original helper/CL/LINK/executable/export exits were
all zero. The fresh executable wrote its marker. The exported UTF-16 response
file independently names the owned object and the explicitly supplied SDK
`kernel32.lib` at Lib `10.0.26100.0`; it does not identify Cargo-selected
inputs. Driver 0 in 7.107 seconds, 202 ordered COM1 frames/16 hash-checked
files, eight valid journal states through `REMOVED`, exact guest/host cleanup
and combined independent review PASS are bound in
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/sdk-link-trace-attempt05/proof.md`.
This is an infrastructure prerequisite, not product acceptance. Next use the
proven pre-retirement export method in one bounded real Cargo target diagnostic,
then independently hash only SDK files actually selected by that invocation.
Retain accepted feature/product results; do not rebuild them for this binding.

Attempt 06 performed that one real-target diagnostic on native Windows 11 with
Rust/Cargo 1.77.2, `testing-environ,sys,net`, and `combined_sys_net`. The original
payload reports Cargo and response-file export exit 0; the recovered Cargo log
prints the exact `link.exe` invocation and a finished link. The independently
hash-verified UTF-16 response file identifies six unique Windows Kits
10.0.26100.0 UM libraries (`advapi32`, `bcrypt`, `kernel32`, `ntdll`, `userenv`,
`ws2_32`) and MSVC `msvcrt.lib`. A separate guest readback hashes those seven
files and the selected linker **after** the link. This closes the narrow
actual-Cargo-selected SDK input inventory, with that time-of-hash limit; see
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/sdk-link-trace-attempt06/proof.md`.
The Driver exited 2 after 106.736 seconds, and its original valid journal stops
at `LIFECYCLE` (four states), before `EVIDENCE`, `OUTCOME` or `REMOVED`. The
private work tree remained, with 378 files and 74 directories observed later.
Its exact finalization failure is not yet established. The owned guest scope
was manually retired after original export and SDK hash readback; original
live/inactive VM media were restored and foreign media preserved. One combined
review accepts only the SDK-selection diagnostic. Full native Runner custody,
release acceptance and product tests remain open. The precise attempt06 cause
remains unproven. Its failure does not invalidate separately completed native
Runner/product proofs; investigate it if a remaining active criterion encounters
the same finalization mechanism. Do not repeat accepted profile tests or the SDK
link merely because this diagnostic Runner completion failed.

The subsequent native Windows Rust/Cargo 1.77.2
`testing-environ,sys,net,no_index,sync,metadata` run accepted the named
`combined_sys_net` real Engine/host/OS test. A wrong host-file expectation
produced the intended RED101; the corrected expectation passed 1/1. The same
test checks a fresh host readback, independent OS-selected TCP peer and typed
errors. The 448-file source matched fork-main `fd931852`, exact lock and toolchain
were bound, Cargo cleaned the owned target before retirement, Driver exited 0,
and the original 208-frame export recovered 16 hash-checked files and an
eight-state journal through `REMOVED`. The independent combined review passed
after exact guest and host cleanup. See
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/noindex-sync-metadata-attempt01/proof.md`.
This closes only that combined feature-interaction slice. Other release rows,
native behaviors and the whole A–F/Ticket03 campaign remain open.

The same combined profile now also has a current-source native Workhorse Linux
Rust/Cargo 1.77.2 result at fork-main `b93645f`: all 448 archive files and the
exact lock were verified, 11 targets compiled, the combined host-file assertion
failed on the deliberate wrong expectation (exit 101), and the restored suite
passed 102 tests with zero failed/ignored. The combined test observes its real
host file, OS-selected independent TCP peer and typed errors; `sys_process`
executes only two enabled cases in this profile. The POSIX runner exited 0,
retired its private runtime, and exact own scope/stage cleanup was read back.
One combined independent review passed. See
`.scratch/all-tickets/release-matrix-20261028/linux-noindex-sync-metadata-attempt01/proof.md`.
This closes the executed Linux feature-interaction slice only; omitted cfg
cases, other criteria and full release acceptance remain open.

At clean fork-main `4a745f8687e8badcd13423b771a916308799afad`, native
Darwin arm64 and LLLM Linux x86_64/Rust-Cargo 1.77.2 now accept a
current-source `testing-environ,sys,net,no_index,sync,metadata` slice with
the pinned optional lock. Three exact public Engine controls per host failed
as intended at independent host-file bytes, scalar process exit code and
TCP peer EOF assertions (Cargo 101 each). The restored eleven targets passed
110/0/0 on Darwin and 108/0/0 on Linux, including real file/TCP readback,
the scalar child's PID/reap and captured CWD, metadata, sync and changed
environment/TCP fixtures. The 26/22 original export hashes, runner 0 and
later exact own-session absence checks are recorded in
`.scratch/all-tickets/posix-current-noindex-sync-metadata-20261130/proof.md`.
One combined independent review and a focused proof-wording follow-up passed
without rerunning tests. Earlier profile rows retain their original bindings;
the Windows current-source and cfg-excluded collection paths remain open.

Native Windows Rust/Cargo 1.77.2 now also has separate
`testing-environ,sys` and `testing-environ,net` package runs against all 448
source files matching fork-main `1fae293e` and the same locked dependencies.
The Sys file-handle wrong expectation failed at the intended assertion (101),
its fresh host readback showed `original XYyload`, and the restored policy,
environment and filesystem suites passed 6 + 29 + 20 tests. The Net peer-EOF
wrong expectation failed at the intended assertion (101); the restored
connect, listen, read and write suites passed 5 + 8 + 7 + 10 tests. Both
profiles compiled independently; Cargo clean, Driver custody and the
eight-state `REMOVED` journal completed. The original guest observer set
`accepted:false` because it sought a literal `wrong expectation` in the Sys
RED log, whereas the assertion printed those words as byte values. Corrected
readback against the preserved original export and one combined independent
review accept these executed profile results without rerunning them. Own guest
and host scopes were retired, original `sdc` restored, and foreign `sdb`
preserved. See
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/package-alone-attempt01/proof.md`.
This closes only the seven named package-alone target suites on native
Windows; process cases, other feature/OS combinations, and full release
acceptance remain open.

Native Workhorse Linux Rust/Cargo 1.77.2 now also accepts the separate
`testing-environ,net` package run at the same 448-file source and exact lock.
One owned scoped invocation compiled `net_connect`, `net_listen`, `net_reads`
and `net_writes`; the deliberate real-peer EOF expectation failed at the
intended assertion (101), and the restored suites passed 5 + 8 + 7 + 10
tests with zero failed/ignored. The same `net_connect` executable ran RED and
GREEN. Cargo clean and outer runner exited 0; exported logs and exact own
session/stage cleanup passed independent readback and one combined review.
See `.scratch/all-tickets/release-matrix-20261028/linux-net-alone-attempt01/proof.md`.
The macOS net-only Rust1.77.2 row was subsequently accepted below; other
release criteria remain open.

The macOS Rust/Cargo 1.77.2 `testing-environ,net` package-alone row exposed
a test-fixture failure: after nonblocking listener acceptance, the IPv6 peer's
bounded `read_exact` returned `WouldBlock`. The original RED control, failed
suite and cleanup are retained at
`.scratch/all-tickets/release-matrix-20261028/macos-net-alone-attempt01/proof.md`.
The accepted narrow correction sets the accepted peer socket to blocking mode
before its two-second bounded read, preserving all script, peer, byte, EOF and
denial assertions. With only that test overlay, the follow-up native macOS
run passed the deliberate peer-EOF RED101 and all four restored Net suites
(5 + 8 + 7 + 10). The previously failing IPv6 case reported exact peer bytes
and EOF. Source/lock, export, scoped cleanup and combined review passed; see
`.scratch/all-tickets/release-matrix-20261028/macos-net-alone-attempt02/proof.md`.

The affected `net_connect` test source was also rechecked natively on Linux
Rust1.77.2: RED101 and all five cases, including IPv6, passed with exact
source/lock binding and owned cleanup
(`.scratch/all-tickets/release-matrix-20261028/linux-netconnect-overlay-attempt01/proof.md`).
The unchanged Linux Net target results remain applicable. Native Windows
Rust1.77.2 rechecked the same overlay through separate Sys/Net package
profiles: both wrong expectations failed (101), restored suites passed 55
and 30 tests including IPv6, and the corrected observer reported accepted
Driver0. The original export crossed a verified COM1 log rotation; 19 file
hashes and the eight-state journal checked. Exact guest/host cleanup and one
combined independent review passed; see
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/netconnect-overlay-attempt01/proof.md`.
These results close only the named package-alone and affected-test slices;
other release features, process behaviors and full campaign acceptance remain
open.

Native macOS 27.2 arm64 also accepts the dedicated `testing-environ,net,no_object`
script gate at Rust/Cargo 1.77.2. All 448 archived source files match current
fork-main `d8a3e77b` byte-for-byte with the same exact lock. In one bounded
owned scope, compilation succeeded, a deliberately wrong independent TCP peer
expectation failed at its intended assertion (101), and the restored three
public Engine/NetPackage tests passed (0). Independent readback bound the same
test executable across compile, RED and GREEN, verified outer status 0 and
retired the exact own scope. One combined independent review passed this named
slice. See
`.scratch/all-tickets/release-matrix-20261028/macos-net-noobject-attempt01/proof.md`.
Native workhorse Linux x86_64/Rust1.77.2 now accepts the same
`testing-environ,net,no_object` dedicated gate with an exact 448-file current
source/lock match, wrong independent peer-byte RED101, and 3/3 restored
Engine/real-TCP tests using the same executable. The bounded runner exited 0;
export hashes, stage/scope absence and one combined independent review passed.
See `.scratch/all-tickets/release-matrix-20261028/linux-net-noobject-attempt01/proof.md`.
Native Windows 11/Rust1.77.2 now also accepts `testing-environ,net,no_object`
for the dedicated three Engine/real-TCP cases on the same 448-file current
source and lock. A deliberately wrong independent peer expectation failed at
the intended assertion (101); the same executable passed 3/3 restored tests.
The bounded native Driver exited 0 with `accepted:true`; 16 exported originals,
the eight-state `REMOVED` journal and exact guest/host retirement were checked.
One independent combined review passed this named slice. See
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/noobject-attempt01/proof.md`.
Other release gates and full A–F/Ticket03 acceptance remain open.

At current fork-main `ec157d40e`, native macOS arm64/Rust-Cargo 1.66.0 also
accepts the default-core `--lib` check and a real Engine example. The 448-file
source archive and exact lock matched current source. Engine returned 42;
the deliberate 43 expectation failed at its assertion (101), and the same
executable then passed with restored 42. The example verified `spawn()` is
reserved without sys. Every locked command, outer runner exit, exact owned
scope cleanup and one combined independent review passed. The initial private
Cargo index download dominated the bounded run. See
`.scratch/all-tickets/release-matrix-20261028/macos-core-166-current-attempt01/proof.md`.
This named result does not establish the full core test suite or the remaining
optional/release gates.

At fork-main `41070b3c6`, native macOS 27.2 arm64 and Workhorse Linux 7.2.11
x86_64 also accept the current-source Rust/Cargo 1.77.2 default combined
`testing-environ,sys,net` slice. Both machines verified the same 448 source
files and exact lock, compiled ten public Engine/real-OS targets in one owned
scope, failed the deliberate independent host-file readback expectation at
the intended assertion (101), then passed the restored suites: 157 macOS and
165 Linux tests. The combined RED/GREEN used the same executable per host.
Original logs, Linux export hashes, exact own-resource cleanup and one
independent Standards/Spec review passed. The macOS process target ignored one
case and Linux ignored three; those cases retain their separate status.
See `.scratch/all-tickets/release-matrix-20261028/posix-combined-default-proof.md`.
This closes only these two executed default-profile slices. Windows broad
combined suites, other profiles and full release acceptance remain open.

At fork-main `84c1c8511a774ee1fbc1ca563e8dd994f3bdae62`, native LLLM
Linux x86_64/Rust-Cargo 1.77.2 now also accepts the current optional-lock
`testing-environ,sys,net` ten-target integration slice. A deliberate wrong
host-file expectation failed at the exact combined public-Engine assertion
(Cargo 101); the restored suite passed 171/0/3 ignored. Real host-file,
TCP-peer, typed-error and child readbacks are in the named tests. The nested
`FAILED` text in the GREEN log belongs to intentional shared-child panic
controllers, not the top-level suite. The source archive, exact optional
lock, toolchain, 17 original export hashes, private-build cleanup and
independent Standards/Spec PASS are in
`.scratch/all-tickets/linux-current-sys-net-20261130/proof.md`. Two ignored
measurement targets still need their dedicated drivers; the isolated X30
case ran and passed in a child. This current-source Linux slice does not
close other feature profiles, native platforms, Ticket 03, A–F or release.

At current fork-main `b9b0bdd6b73207ca95a6cd5b1faa9ab1f7b6435c`,
native Darwin arm64/Rust-Cargo 1.77.2 also accepts the optional-lock
`testing-environ,sys,net` ten-target integration slice. A deliberately wrong
host-file expectation failed at the fresh public-Engine readback assertion
(Cargo 101); the restored suite passed 164 tests with 0 failed and 2 ignored.
The combined test independently verifies host-file bytes, TCP-peer bytes in
both directions and typed errors; process targets exercise real child
effects and cleanup. Nested `FAILED` lines are intentional child panic
controls, while the top-level process target passed 54/0/2. Source archive,
lock, toolchain, 21 hashed original files, runner 0 and exact own cleanup
passed one combined independent Standards/Spec review. See
`.scratch/all-tickets/darwin-current-sys-net-20261130/proof.md`. The older
Linux current-source slice retains its own revision and counts. Other
features, native Windows, Ticket 03, A–F and release remain open.

Native Windows 11 `10.0.26300.0` now also accepts the current-source
Rust/Cargo 1.77.2 default `testing-environ,sys,net` combined package slice.
All 448 source files and the exact lock matched fork-main `ea56b03f9`; ten
native targets compiled, the deliberate fresh host-file wrong expectation
failed at its intended assertion (101), and restored suites passed 125 tests
with zero failed or ignored, including 32 `sys_process_windows` cases. The
combined RED and GREEN used the same executable. The bounded Driver exited
zero in 121.49 seconds; 221 ordered COM1 frames reconstructed 16 hash-checked
original files, and the eight-state journal ended at `REMOVED`. A separate
guest readback found the own runtime and outer scope absent. Host readback
confirmed the own ISO/stage retired, original `sdc` restored and foreign
`sdb` preserved. One combined independent review passed this named slice:
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/combined-default-attempt01/proof.md`.
The observer's `product_acceptance:false` remains correct for unrun release
criteria; other profiles and full A–F/Ticket03 acceptance remain open.

The current-source standalone `testing-environ,sys` package gate now also
passes on native macOS 27.2 arm64 and Workhorse Linux 7.2.11 x86_64 with
Rust/Cargo 1.77.2. The same 448 source files and exact generated lock matched
fork-main `669c10a78`; each host compiled five Sys integration targets, failed
the deliberately wrong fresh host-file readback at the intended assertion
(101), then passed all restored targets: 126 tests on macOS and 134 on Linux.
The process targets retain one and three ignored cases respectively. macOS
Cargo reported all valid results before a post-test helper parser rejected
the `--nocapture` name/readback/`ok` line split; independent original-log
readback accepted those results without another build. Linux's bounded outer
runner returned zero and its original export hashes passed. Both own scopes,
and the Linux stage, were retired. One independent combined Standards/Spec
review passed these named slices. See
`.scratch/all-tickets/release-matrix-20261028/posix-sys-alone-proof.md`.
This does not close ignored tests, other feature rows or full release acceptance.

Native Windows 11 `10.0.26300.0` / Rust-Cargo 1.77.2 now also has a
current-source `testing-environ,sys,net` Managed-process control run. The
448 archived source files and Cargo.lock matched fork-main `7dacf2ae`.
One compiled `sys_process_windows` executable produced four expected RED
results (exit 101 with intended assertions) for Managed kill, timeout and
both final-drop policies, then passed the restored 32-test suite with real
Windows parent, worker and sentinel readbacks. The bounded Driver exited 0;
225 ordered COM1 frames reconstructed 19 hash-checked originals, and the
eight-record journal reached `REMOVED`. The exact own guest scope, host ISO
and stage were retired; original `sdc` and foreign `sdb` were verified in
live and inactive VM views. The independent combined Standards/Spec review
passed this named slice.
See `.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/managed-controls-attempt01/proof.md`.
This closes only the named native Windows Managed behavior and controls;
other Windows faults, argument/IO cases, feature combinations and the full
A–F/Ticket03/release campaign remain open.

Native Windows 11 / Rust-Cargo 1.77.2 also accepts one DirectChild
early-stdin-close case at base `421c4159` plus the new test overlay. A real
child observed 12,288 buffered bytes, then closed its stdin after the host
opened its exact live process handle. Public `spawn`/`try_wait` retained the
typed `write child stdin` BrokenPipe, a matching child exit and a cached error
kind. The intended wrong-expectation control exited 101 and restored GREEN
passed 1/1 on the same executable. The 206-frame/16-original export, eight
journal records, exact guest/host cleanup and combined independent review
PASS are recorded in
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/stdin-close-attempt01/proof.md`.
This is not a kernel-pending-write proof or closure of other feature and
process fault cases, Ticket03 or release acceptance.

Native Windows 11 / Rust-Cargo 1.77.2 now accepts one Managed stdout
output-limit case at base `f7c42546` plus the new test overlay. After exact
live parent/worker handle observation, the child exceeds a 1,024-byte cap;
the public result retains `OutputLimit` and bounded child output while both
owned processes stop and an independent sentinel survives. The wrong worker
closure expectation failed 101; the restored full affected Windows process
target passed 35/0/0. The 212-frame/16-original export, eight journal records,
exact guest/host cleanup and independent combined review PASS are recorded in
`.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/managed-overflow-attempt01/proof.md`.
This closes only that named Managed case; other faults, profiles and full
X34/Ticket03/release acceptance remain open.

All P1–P14, E1–E5, F1–F23, X1–X38, R1–R7 and the six accepted local ticket contracts
remain represented. This crosswalk is a coverage plan, not an executed acceptance
matrix or closure count. Historical implementation notes and estimates follow.

### Windows process environment removal — 2026-10-29

Native Windows Rust/Cargo 1.77.2 under `testing-environ,sys,net` now accepts the named public `env_remove` cases: case-insensitive removal, explicit override, unchanged parent, invalid-option denial and host-PATH search for DirectChild and Managed. A locked full `sys_process_windows` run passed 41/0/0, with real child records and applicable earlier assertion-sensitivity controls. The exact source, control limitations, Job and cleanup evidence, and independent combined review are in [the proof](../../../.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/env-remove-fix-attempt04/proof.md).

The preceding diagnostic observed incomplete lifetime-membership capture in an additional outer nested Managed controller; the final PATH test uses a different guarded controller and does not close that separate issue. Windows `no_index`, unexecuted OS/feature/MSRV rows, remaining process behavior, Ticket03 and full release acceptance remain open.

### Windows no_index scalar process — 2026-10-29

Native Windows Rust/Cargo 1.77.2 `testing-environ,sys,net,no_index` accepts named Direct/Managed scalar `run` hostname readback and typed `env_remove` denial with four intended wrong controls; the affected target passed 3/0/0. `run_raw` absence was observed without a separate wrong control. Source binding, custody, cleanup, review and limitations are in [the proof](../../../.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/noindex-scalar-env-attempt01/proof.md). This does not close independent process-lifecycle/no-spawn evidence, other feature/OS rows or R3/release.

### Windows process arguments — 2026-10-29

Native Windows x86_64 MSVC and Rust/Cargo 1.77.2 with `testing-environ,sys,net` now accepts the named X4–X6 argument cases through `run`, `run_raw` and `spawn` in DirectChild and Managed modes. Six wrong-expectation controls and a restored GREEN verified the real child's argument record, exit and absent shell marker; the target passed 2/0/0. The [proof](../../../.scratch/all-tickets/windows-rhai-native-20261028/release-matrix-windows-20261028/argv-attempt01/proof.md) records source and lock binding, custody, cleanup, limitations and combined review. Other OS/feature rows, Ticket03 and release acceptance remain open.

### 6.9 Historical phases — retained, superseded as execution instructions

| Phase | Deliverable | Exit criteria | Effort |
|---|---|---|---|
| 0 | This document; D1 and D2 signed off | owner reply | done |
| 1 | `sys` feature, `SysConfig`, `SysError`, env and fs functions, policy enforcement via `cap-std`, tests P1-P12, E1-E3, E5, F1-F18, R1, R2, R7 | `cargo test --features sys` green on Linux; `cargo build` without `sys` unchanged | done (30 tests in `tests/sys_policy.rs`, `tests/sys_env.rs`, `tests/sys_fs.rs`; verified under `sys`, `sys,sync`, `sys,no_index`, `sys,metadata,serde`, `sys,no_float,only_i32` and a combined minimal set) |
| 2 | `run`, `run_raw`, `spawn`, `Child`, timeout, output cap, stdin, kill-on-drop, self-reexec fixture, tests X1-X31, R3-R5 | green on Linux and macOS | one session |
| 3 | Windows pass: batch refusal, quoting, path quirks, non-UTF-8 rows, tests P13, E4, F19-F21, X32-X33; CI matrix rows | CI green on all three OS | half a session plus CI turnaround |
| 4 | Streaming file handles compatible with rhai-fs (`open_file`, `read_string`, `read_blob`, `write`, `seek`), doc-comments, `examples/sys.rs`, CHANGELOG entry, `README` section | R6; example runs | one session |
| 5 | Optional: `net` package as its own feature and plan; upstream discussion on rhaiscript/rhai issue 451 | separate document | not scheduled |

Owner time across phases 1 to 4: about three hours, mostly API review after phase 1 and
after phase 2. Names are cheap to change before phase 4 and expensive after.

## 7. Resolved questions

All five questions put to the owner on 2026-09-29 were answered with the recommendation:
in-tree behind `sys` (D1), deny-by-default (D2), `kill_on_drop` true (D9), MSRV 1.77.2 for
the gated feature only (D8), and `sys` incompatible with `no_object` via `compile_error!`
(R4, now part of D10).

## 8. Implementation notes from phase 1

- Layout: `src/packages/sys/{mod,config,error,env,fs}.rs`. Functions are closures capturing
  a `Shared<SysState>` and are registered through `FuncRegistration`, because plugin
  functions written with `#[export_module]` cannot carry per-instance configuration.
- `SysPackage::new(config)` returns `Result`, failing early when a root cannot be opened.
  `Package::init` is a no-op for the same reason.
- At that review's pinned source, absolute script paths matched configured and
  canonical root prefixes, while the equivalent macOS-prefix test spellings were
  not actually distinct under the scoped TMPDIR. The later F23 test correction
  and its narrow RED/GREEN proof are recorded in §§6.3 and 6.6; remaining F23
  variants and matrix rows stay open.
- Relative paths are checked lexically for `..` escapes before `cap-std` sees them, so the
  common case fails without touching the filesystem (P6); symlink escapes are caught by
  `cap-std` and mapped to `Denied` by inspecting its `PermissionDenied` error (P7).
- `read_file` is lossy on invalid UTF-8; `read_file_blob` is exact. `metadata().modified`
  is Unix seconds as `INT`, since Rhai's own time type is a monotonic `Instant`.
- Inside a confined root, symbolic links must have relative targets. `cap-std` treats an
  absolute link target as an escape even when it points back into the root. Documented in
  the module docs and covered by a test. The confined limitation remains accepted;
  unrestricted symlink handling has a reviewed defect and must satisfy F22.
- On Windows, `std::fs::canonicalize` returns verbatim paths (`\\?\C:\...`). Roots store
  the canonical form with that prefix stripped. The current configured-root lexical
  normalization is not the accepted contract for symlink/parent paths: P14 requires
  OS-selected root semantics. Wine evidence does not replace native Windows proof.
- The reviewed pre-repair unrestricted implementation opened the nearest existing
  ancestor as an ambient `Dir`, imposing unintended symlink restrictions. F22
  requires ordinary host semantics. The Linux result below verifies the repaired
  source at its stated scope; other-platform evidence remains independently required.
- F19 requires a native filesystem that supports creating the non-UTF-8 fixture.
  The reviewed APFS fixture-creation failure is a coverage limitation; repair the
  fixture handling and obtain appropriate native evidence without weakening NotUtf8.

### Explicit WASM rejection result (2026-10-25)

The missing unsupported-WASM compiler cases now pass at the three-file cfg repair
bound to base198232f3d: sys-only, net-only and combined each produce exactly their
intentional diagnostics. The initial real sys RED additionally emitted three
cap_std import failures; selecting unsupported modules caused those incidental
errors. Guards now live before module selection. Existing installed native host
Rust1.97.1/wasm32 target performs the compiler checks; no toolchain installation or
WASM execution occurred. Core-only WASM remains compilable, and native sys+net
passes under1.77.2. Native selection is equivalent and implementation/tests remain
unchanged, so the combined reviewer retains applicable native Engine evidence.
[Original RED, fixed results, exact source/lock and cleanup](../../../.scratch/all-tickets/wasm-rejection-20261025/proof.md)
close only these three compiler cases; no1.77.2 WASM or full release claim is made.

### Native Linux F19/F22 result (2026-10-25)

The F19/F22 native Linux/Rust1.77.2 row is now accepted at Rust source
`fbb0af29e1a54922875e673bb27e17ed9b102bf0`: three intended assertion controls and
restored full `sys_fs`, `sys_policy`, `sys_env` in base, sync, unchecked and
sync+unchecked profiles, all with testing-environ,sys,metadata. Real btrfs supports
the byte-name fixture; all three targeted regressions actually ran in every
profile. See [the source/lock-bound proof and combined review](../../../.scratch/all-tickets/linux-filesystem-msrv-20261025/proof.md).
The APFS fixture limitation above remains platform-specific. This result closes
only the named Linux row; it neither certifies Windows/macOS nor the full release
matrix. Both pre-assertion dependency preparations and cumulative consumption are
preserved. The final runtime, source-transfer and staging copies are retired;
reuse the accepted evidence rather than historical deleted build paths.

### Native Darwin F22 result (2026-11-30)

At clean fork-main `0a6ce374929c805f86a90665080f34e93e81f4b4`, native
Darwin arm64/Rust-Cargo 1.77.2 accepts the three named F22 real-OS path cases
under `testing-environ,sys,metadata` plus base, `sync`, `unchecked` and
`sync,unchecked`. Three private wrong host-readback expectations failed at
their intended assertions after the public Engine scripts wrote through an
absolute symlink, a symlink followed by `..`, and a configured-root symlink
followed by `..`. The original test bytes were restored; `sys_fs`,
`sys_policy` and `sys_env` passed 73/0/0, 74/0/0, 71/0/0 and 72/0/0.
The optional lock, 35 original hashes, 1,800-second scoped runner, exact own
cleanup and one combined independent Standards/Spec review passed; see
[`darwin-f22-20261130/proof.md`](../../../.scratch/all-tickets/darwin-f22-20261130/proof.md).
Every restored suite also printed the F19 `EILSEQ` fixture-creation skip;
its `NotUtf8` assertion did not run. Thus macOS F19, native Windows and
other feature/toolchain and broader ticket/release rows remain open. The
earlier Linux F19/F22 proof keeps its original source/lock scope.

An additional owned 64 MiB writable HFS+ image preflight on native macOS
created a byte name containing `0xFF`, but the host's directory listing
returned the printable `%FF` spelling. It therefore did not provide an
invalid-UTF-8 `read_dir` entry and cannot close F19. The image was detached
and removed after exporting the raw create/list/readback and exact cleanup
records to
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-f19-hfs-probe/`.
This is a filesystem-fixture limitation, not a product `NotUtf8` result.

A separate owned 64 MiB MS-DOS FAT image probe on native macOS also created
the raw `0xFF` name but listed `rhai-invalid-%FF` and its AppleDouble companion,
not an invalid UTF-8 name. Its actual public `read_dir` behavior was therefore
not run or accepted for F19. The image was ejected and its exact mount/scope
removed; original create/list/mount/detach/cleanup receipts are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-f19-fat-probe/`
(`SHA256SUMS` SHA-256
`654f1c6763b039ae6be7739fb3edb4041464cafe72a0dda53c05d299c85a1500`).
APFS, HFS+ and this FAT route do not supply the required fixture. Preserve
the macOS F19 requirement and seek a verified native filesystem route before
claiming acceptance; do not repeat these three preparations unchanged.

A distinct owned ISO9660/Rock Ridge route now exposes an actual raw `0xFF`
directory name on native Darwin. The current public Engine/registered
`SysPackage` F19 test validates the raw host name and payload before and
after `read_dir(".")`, then requires typed `SysError::NotUtf8` and script
kind `NotUtf8`. Native Darwin arm64/kernel 27.2.0, Rust/Cargo 1.77.2,
returned one intended post-readback wrong-kind RED 101 and five restored
GREEN 0 selected tests across base `testing-environ,sys,net` and its
`sync,unchecked`, `metadata,serde`, `f32_float`, `only_i32,no_float`
extensions. None took the APFS EILSEQ skip. The [source-bound ISO proof](../../../.scratch/all-tickets/darwin-f19-rockridge-20261130/proof.md)
retains the image, original commands/logs/manifest, bounded runner and
exact mount/build cleanup; combined Standards/Spec review PASS. This closes
only these five named macOS F19 rows. The default APFS fixture still
skips without the external image; other profiles, Windows, Ticket 02 and
release remain open.

### Native POSIX E4 result (2026-11-30)

At clean fork-main base `d34858c2c84a65cb7950cb9f3719d58c4cd77ad8`,
the E4 environment test now reads the child's actual invalid UTF-8 OS bytes
before checking `env_var() == ()` and omission from `env_vars()` through the
public Engine. Native Darwin arm64 and LLLM Linux x86_64 on Rust/Cargo
1.77.2 each returned intended RED 101 for a private wrong-map expectation,
then passed full `sys_env` and `sys_policy` targets in the base, `sync`,
`unchecked` and `no_index,sync` profiles. The initial evaluators returned 1
after valid RED and base GREEN because they expected child debug output in a
successful parent log; bounded follow-ups rechecked inputs and ran only the
three missing profiles, each with runner 0. The
[bound proof and independent review](../../../.scratch/all-tickets/posix-e4-raw-env-20261130/proof.md)
record original hashes, exact cleanup and limits. The README documents the
existing non-UTF-8 behavior. This accepts those four POSIX profile rows only;
the remaining Ticket 02, native Windows, macOS F19 and release gates stay open.

### Native POSIX sync/unchecked integration (2026-11-30)

Current fork-main `fa4248cd116b9470dde067c5f7e1e70adf38a652` has native
Darwin/Linux Rust 1.77.2 proof for `testing-environ,sys,net,sync,unchecked`
and `testing-environ,sys,net,no_index,sync,metadata,unchecked`. Each host and
profile produced a deliberate Cargo 101 at the fresh host-file readback,
followed by Cargo 0 for all ten affected integration targets. Restored
top-level results were Darwin 164/0/2 and 105/0/0, Linux 171/0/3 and
103/0/0. The combined GREEN uses a real Rhai Engine, host file and independent
TCP peer; the E4 child also passed. The initial source-inventory typo stopped
both first runners before Cargo, with no product assertion; the corrected
scoped runners returned 0 and cleaned their exact private resources. The
[bound proof, combined review and focused wording recheck](../../../.scratch/all-tickets/posix-current-sync-unchecked-20261130/proof.md)
preserve the originals and limits. `no_index` excludes many tests, and macOS
F19 still skips on APFS. These four profile rows do not close native Windows,
other feature/MSRV paths, Ticket 02/03, A–F or release.

### Native POSIX X13 four-MiB process streams (2026-11-30)

The new public-Engine `run_raw` contract uses a real child in both DirectChild
and Managed scopes. Two writer threads complete 1,024 barrier-synchronized
4,096-byte waves, yielding 4 MiB each on stdout and stderr while the child
consumes 128 KiB of stdin. Independent host readback verifies the child's
input record and reaping before output assertions. Native Darwin arm64 and
LLLM Linux x86_64, both Rust/Cargo 1.77.2, each produced two intended
wrong-byte RED 101 controls and restored 2/0/0 results for base,
`sys,net,sync,unchecked`, `sys,net,only_i32,no_float`, and
`sys,net,f32_float` profiles. The retained 256 KiB cap test was the second
test in each green result; an adjacent Blob-stdin fixture regression also
passed in the combined sync/unchecked profile. The same optional lock and
source/test overlays were hash-bound; original logs and exact scope cleanup
are recorded in [the X13 proof](../../../.scratch/all-tickets/posix-x13-four-mib-20261130/proof.md).
The combined independent review passed. This closes no Windows, other
process behavior, unrun profile or full Ticket 03/release criterion.

### Native POSIX P14 configured-root resolution (2026-11-30)

The P14 test now independently checks that `lexical/link/../allowed` selects
the OS-resolved `real/allowed` root, writes only there, and preserves the
lexical substitute's original marker. A test-only wrong expectation after
the real file readbacks returned the intended RED 101 on Darwin and LLLM
Linux, both Rust/Cargo 1.77.2. Restored complete `sys_policy` targets passed
27/0/0 and 25/0/0 respectively under `testing-environ,sys`, and 29/0/0 and
27/0/0 under `testing-environ,sys,net,no_index,sync,metadata,unchecked`.
Source/lock, exact commands and cleanup are in [the P14 proof](../../../.scratch/all-tickets/posix-p14-root-20261130/proof.md).
The combined review passed. This is the P14 POSIX root-selection slice;
Windows, other F23 spellings and full Ticket 02/release remain open.

### Native POSIX F23 alias/canonical root spelling (2026-11-30)

The public-Engine root test now checks relative, absolute alias and absolute
canonical reads beneath a symlinked ancestor with `..`, denies an alias write
under a read-only grant, and independently reads the unchanged host file. A
test-only wrong host-byte expectation returned the intended RED 101 on native
Darwin and LLLM Linux/Rust 1.77.2. Complete `sys_policy` targets passed
Darwin 27/0/0 and Linux 25/0/0 under `testing-environ,sys`, plus Darwin 29/0/0
and Linux 27/0/0 under `testing-environ,sys,net,no_index,sync,metadata,unchecked`.
The adjacent dot-component and symlink-root tests also ran green. Source,
lock, original logs and exact cleanup are in [the F23 proof](../../../.scratch/all-tickets/posix-f23-alias-root-20261130/proof.md).
The combined review passed. This is one alias/canonical spelling slice;
other F23 paths, Windows, Ticket 02 and release remain open.

### Native Darwin P2/P10/X2/X8 process no-start contract (2026-11-30)

At Rust/Cargo 1.77.2, native Darwin public-Engine `run` tests now accept
default-policy and nonmatching allow-list denial, missing executable and
missing cwd under `testing-environ,sys` and `testing-environ,sys,sync,unchecked`.
Denied and failed starts leave child records absent; exact allow-list and
valid-executable controls write independent records and are reaped. Four
wrong-marker base RED controls exited 101 after host readbacks; two selectors
passed under each profile. Source, optional lock, commands, original logs,
exact cleanup and combined PASS are in [the process no-start proof](../../../.scratch/all-tickets/darwin-process-no-start-20261130/proof.md).
The earlier Linux baseline remains accepted at its recorded revision.
Windows, other profiles, Ticket 03 and A–F/release remain open.

### Native Darwin X4–X6/X11 argv and environment contract (2026-11-30)

Native Darwin/Rust 1.77.2 now accepts exact argv bytes for spaces, quotes,
literal shell metacharacters and a trailing empty argument, plus real-child
`PATH` removal with an inherited-value control. Public-Engine `run` calls,
independent host records, child reaping and four separate wrong-expectation
RED 101 controls precede four restored GREEN results under
`testing-environ,sys` and `testing-environ,sys,sync,unchecked`.
[The bound proof](../../../.scratch/all-tickets/darwin-process-argv-env-20261130/proof.md)
records source/lock, original logs, exact cleanup and combined PASS. Prior
Linux acceptance keeps its historical scope. Windows, other profiles,
Ticket 03 and A–F/release remain open.

### Native POSIX P11/X7 opened-root cwd (2026-11-30)

On Darwin and LLLM Linux/Rust 1.77.2, the public Engine now has a
child-written PID and physical-CWD readback for a relative cwd inside an
opened root after the root pathname is replaced by an outside symlink.
An escape through another symlink returns typed `Denied` without the fixture
marker. Both `run_raw` calls have finite five-second timeouts. Each host
produced two wrong-expectation RED 101 controls and restored base and
`sync,unchecked` GREENs, with exact source/lock and cleanup evidence.
The first candidate was blocked by independent review for unbounded waits;
the focused corrected review passed after both native cases were repeated.
[The P11/X7 proof](../../../.scratch/all-tickets/posix-p11-x7-cwd-20261130/proof.md)
preserves both attempts. This closes only the named root-replacement and
symlink-escape path; other cwd forms, Windows, Ticket 03 and release remain open.

### Native POSIX P11 absolute outside-root cwd (2026-11-30)

The public Engine rejects an absolute `cwd` in a sibling directory as typed
`Denied` before the fixture child writes any record, while its outside
sentinel remains unchanged. An allowed in-root absolute cwd starts a real
child, returns success and exact stdout, writes its PID and is independently
observed reaped. Native Darwin and Workhorse Linux/Rust 1.77.2 each have one
intended assertion RED 101 and three restored GREENs under the combined
`net,no_index,sync,metadata`, base, and `only_i32,no_float` profiles.
[The source-bound proof](../../../.scratch/all-tickets/posix-p11-absolute-cwd-20261130/proof.md)
records exact source/optional lock, original logs, checksum validation,
owned-scope cleanup and combined Standards/Spec PASS. This accepts six
named P11 rows, not full P11, Windows, Ticket 03 or release.

### Native POSIX P11 spawned-child cwd denials (2026-11-30)

The public Engine now also denies `spawn` with either an absolute cwd in a
sibling directory or `../outside`, with typed `Denied`, preserved sentinel
and no fixture child record. An allowed in-root cwd starts a real Child whose
public and child-written PID match; bounded wait reports success/code 0 and
the host observes `ESRCH`. Native Darwin and Workhorse Linux/Rust 1.77.2
each have two assertion RED 101 controls and three GREENs under the
combined `net,no_index,sync,metadata`, base and `only_i32,no_float` profiles.
[The bound proof](../../../.scratch/all-tickets/posix-p11-spawn-cwd-20261130/proof.md)
retains both Standards BLOCKs, the pre-assertion compile stops, final
checksummed originals, exact cleanup and focused Standards/Spec PASS. The
unreached cleanup failure branches were reviewed statically. This accepts
six named P11 rows, not full P11, Windows, Ticket 03 or release.

### Native POSIX P11 scalar run parent-escape cwd denial (2026-11-30)

The prior absolute-outside `run` test now also checks `cwd: "../outside"`
through the public Engine. Both spellings return typed `Denied`, leave their
child-written records absent and preserve the sibling sentinel. An allowed
in-root cwd still starts a real child; its recorded PID is reaped and the
result reports success/code 0. On each of native Darwin and Workhorse Linux,
Rust/Cargo 1.77.2, two intended wrong-assertion REDs and three restored
GREEN profiles passed: base `testing-environ,sys`, combined
`testing-environ,sys,net,no_index,sync,metadata`, and
`testing-environ,sys,only_i32,no_float`. The earlier absolute-only selector
name remains in its historical proof; the current source uses the combined
name in the P11 map above. [The source-bound proof](../../../.scratch/all-tickets/posix-p11-run-cwd-20261130/proof.md)
records original logs, source/lock/feature binding, exact cleanup and a
combined Standards/Spec PASS. This adds six named host/profile rows, not a
claim that no transient process existed. Other cwd forms, native Windows,
full P11, Ticket 03 and release remain open.

### Native POSIX P11 spawned-child symlink cwd denial (2026-11-30)

The current public `spawn` selector also checks a symlink inside the granted
root that points to a sibling outside directory. The call returns typed
`Denied`, leaves the child-written record absent and preserves the outside
sentinel. Existing absolute and `../outside` denials and the permitted
child/PID/reaping control remain in the same test. Native Darwin and
Workhorse Linux/Rust 1.77.2 each passed one intentional symlink-assertion
RED 101 and three restored GREEN profiles: base, combined
`net,no_index,sync,metadata`, and `only_i32,no_float`. Earlier absolute and
parent controls remain at their original selector/source binding; the
current selector name is in the P11 map above. [The proof](../../../.scratch/all-tickets/posix-p11-spawn-symlink-20261130/proof.md)
records the original logs, exact source/lock, cleanup and the combined
review, including its corrected traceability finding. This adds six named
host/profile rows, not a transient-process census or full P11/Windows/release
acceptance.

### Native POSIX P11 scalar symlink denial and spawned opened-root cwd (2026-11-30)

The current public scalar `run` selector now also denies `cwd: "escape"`
when `escape` is a symlink inside the grant to the outside sibling. The
existing absolute and `../outside` denials, preserved sentinel, absent
denied-child records and permitted PID/`ESRCH` control remain. The opened-root
test now additionally calls public `spawn` after the configured root has been
renamed and its old path replaced by an outside symlink. Independent child
PID and cwd files, public output and bounded `wait` prove the spawned child
used the renamed root and was reaped. Native Darwin and Workhorse Linux/Rust
1.77.2 each returned two intended post-readback assertion RED 101 results,
then seven GREEN 0 results: four `run` profiles including `no_index` and
three `spawn` profiles. Both scoped runners and exact cleanup passed with
matching test/production source and optional lock. The [source-bound proof](../../../.scratch/all-tickets/posix-p11-cwd-completion-20261130/proof.md)
retains original logs, statuses and checksum manifests. The combined
independent Standards/Spec review passed for these exact rows. Native Windows,
other feature combinations, full P11, Ticket 03 and release stay open.

### Native POSIX X1/X3/X12/X15 capture and result data (2026-11-30)

The public-Engine process test now writes separate child PID/exit records for
each `run_raw` and `run` call at exit 0 and 7. Independent readback and
`ESRCH` follow each call. Native Darwin and LLLM Linux/Rust 1.77.2 each
produced four intended wrong-expectation RED 101 controls and restored
base and `sync,unchecked` GREENs for successful/nonzero results, exact
separate binary streams and lossy text. Source/lock, original logs, exact
cleanup and combined PASS are in [the capture proof](../../../.scratch/all-tickets/posix-process-capture-20261130/proof.md).
Other profiles, Windows, Ticket 03 and A–F/release remain open.

### Native POSIX X9/X10 process environment (2026-11-30)

The public Engine `run` test now gives a real child an inherited `PATH`
control, an exact `PATH` override and an `env_clear` case. The child writes
its PID/exit, queried value and sorted environment names; the cleared case
contains exactly the six explicit fixture variables and no inherited names.
Native Darwin and LLLM Linux/Rust 1.77.2 each produced two intended RED 101
controls and restored base and `sync,unchecked` GREENs, with child reaping,
bounded calls, exact source/lock and owned-scope cleanup. The first reviewed
candidate covered only `PATH` absence; the focused corrected review passed
after a new child census and affected native runs. [The process environment
proof](../../../.scratch/all-tickets/posix-process-env-20261130/proof.md) preserves
both attempts. X11 is unchanged and retains its prior evidence. Other
profiles, Windows, Ticket 03 and A–F/release remain open.

### Native POSIX X14/X16/X17 process I/O (2026-11-30)

The three public-Engine `run`/`run_raw` tests now have opt-in final wrong
expectations after real child records and direct-child reaping. Native Darwin
and LLLM Linux/Rust 1.77.2 each produced three intended RED 101 controls
and a restored `3 passed; 0 failed` result under both `testing-environ,sys`
and `testing-environ,sys,sync,unchecked`. The cases independently verify
empty output, exact 51-byte string stdin and a varied 1 MiB Blob stdin
while 256 KiB per output stream are captured. [The process I/O
proof](../../../.scratch/all-tickets/posix-process-io-20261130/proof.md) binds
source, lock, original logs, cleanup and combined PASS. The old Linux
RED-control directory cited by the 1.93.0 Darwin proof is absent, so this
package uses fresh controls. Other profiles, Windows, Ticket 03 and
A–F/release remain open.

### Native POSIX X18 current integration evidence reuse (2026-11-30)

The original Darwin X18 attempt02 RED and attempt03 GREEN remain accepted at
their recorded 1.93.0 source, lock and base profile; the parser error in
attempt02 did not invalidate its actual failing assertion. The X18 test
body and the child's stdin-reading branch are byte-identical to those
originals. Fourteen already reviewed native Darwin/Linux Rust 1.77.2
integration GREEN rows across seven feature profiles run the unchanged test
and reach its child record and reaping assertions. Their original logs,
statuses, source/lock bindings and manifests were rechecked. The old RED
transfers only assertion sensitivity; each distinct behavior row relies on
its own native GREEN. [The X18 reuse proof](../../../.scratch/all-tickets/posix-x18-reuse-20261130/proof.md)
records the exact profiles and the combined PASS. No new build was needed.
Windows, `no_index`, other profiles, Ticket 03 and A–F/release remain open
beyond the separate scalar acceptance below.

### Native POSIX X18 scalar `no_index` stdin EOF (2026-11-30)

A new public scalar `run(program, options)` test passes `stdin: ()` without
array APIs. A real script child writes its exact PID and EOF observation to
an independent host file; the host checks success/code 0, complete captures,
`stdin-eof` output and PID `ESRCH` after the bounded run. Native Darwin and
Workhorse Linux/Rust 1.77.2 each have one post-readback wrong-output RED101
under combined `no_index,sync,metadata,unchecked` and three Cargo GREEN0
profiles: that combined profile, base `no_index` and `no_index,only_i32,no_float`.
The first outer runners stopped after valid combined GREEN because their
copied checker required an unrelated P11 marker. Those results were reused;
one follow-up per host ran only the two missing profiles and exited zero.
[The source-bound packet](../../../.scratch/all-tickets/posix-x18-noindex-stdin-20261130/proof.md)
retains both outer statuses and exact cleanup. The combined Standards/Spec
review passed and accepted these six exact rows. Windows, other X18
profiles, Ticket 03 and release remain open.

### Native POSIX X19/X20 process deadline contract (2026-11-30)

The public Engine now has opt-in result-classification RED controls after
real child readback and reaping for X19 timeout and X20 normal completion.
The first Darwin/Linux1.77.2 base and `sync,unchecked` run passed both
behavioral cases, but the combined review blocked X19 because the held
fixture had no independent per-test watchdog. X20's results stayed valid.
The corrected X19 case supplies a ten-second child fallback and runs each
prebuilt test under an independent 30-second supervisor inside the scoped
runner. Both hosts again produced the intended X19 RED 101 and restored
GREEN 0 under base and `sync,unchecked`; the focused review passed. The
watchdog failure path was inspected rather than triggered. [The deadline
proof](../../../.scratch/all-tickets/posix-process-deadline-20261130/proof.md)
binds both attempts, original logs, source/lock, review and exact cleanup.
The 100 ms API deadline is not a scheduler-independent latency guarantee.
Other profiles, Windows, Ticket 03 and A–F/release remain open.

### Native POSIX X22–X24 terminal contract (2026-11-30)

The current `sys_process` example and exact X22/X24 public-Engine tests
accept three Rust/Cargo 1.77.2 profiles on each native Darwin and LLLM Linux
host: `testing-environ,sys`, `sync,unchecked` and
`only_i32,no_float` added to that base. X23 has six final wrong-exit
RED 101 and restored GREEN 0 example runs, independent child-written
records, pending/released wait, cloned result equality and after-run
child-absence probes. X22/X24 have twelve exact current-body wrong-expectation
RED 101 controls plus twelve already passed restored GREENs, including
immediate child PID/ESRCH readback. The first Darwin attempt stopped after
its actual RED because its shell checker overwrote a case label; it had no
GREEN and its build was retired. The combined review accepted X23 and
requested current-body controls for X22/X24; the focused follow-up accepted
those controls without repeating GREENs. [The terminal proof](../../../.scratch/all-tickets/posix-process-terminal-20261130/proof.md)
binds source, optional lock, profiles, original logs, reviews and exact
cleanup. The after-run X23 PID probes cannot establish the instant of
reaping. Other profiles, Windows, Ticket 03, Package C and A–F/release
remain open.

### Native POSIX X25/X26 direct-child kill contract (2026-11-30)

The public-Engine direct-child test now accepts six native Darwin/LLLM
Linux Rust/Cargo 1.77.2 rows across base, `sync,unchecked`, and
`only_i32,no_float` profiles. A live child publishes its PID before the
first kill; a bounded public wait returns signal 9 with immediate exact
PID `ESRCH`; two further kills are harmless and timed cached `wait` and
`try_wait` retain every result field. Each profile has a deliberate
wrong-signal RED 101 and restored GREEN 0. An extra early-failure control
per host verifies exact child cleanup after a body assertion fails.
The first combined review blocked unbounded waits, unverified failure
cleanup, and delayed ESRCH observation; the corrected test and native
evidence passed a focused follow-up. [The direct-kill proof](../../../.scratch/all-tickets/posix-direct-kill-20261130/proof.md)
binds both reviews, attempts, source and lock hashes, original logs and
exact scoped cleanup. Other profiles, Windows, `no_index`, managed
behavior, Ticket 03, Package C and A–F/release remain open.

### Native POSIX X27–X29 current-source lifecycle reuse (2026-11-30)

Thirteen preserved native Darwin/LLLM Linux Rust/Cargo 1.77.2 full-suite
GREENs now also accept their exact X27 final true-policy child drop,
shared X28 false-policy retention/reaping and X29 live-child script throw
rows. Eleven additionally execute the direct X28 capture/retention test;
that test is `cfg`-excluded in two `only_i32,no_float` rows. The shared
fixture and direct X28 function are unchanged at their relevant source
seams; the selected Unix runtime and optional lock are pinned. Prior
meaningful controls calibrate X27/X28 and the stronger X29 gate, with
each native GREEN supplying its own child/controller/watchdog readback.
One combined independent Standards/Spec review passed this bounded
reuse after checking the original logs and nine manifests. [The lifecycle
reuse proof](../../../.scratch/all-tickets/posix-lifecycle-reuse-20261130/proof.md)
lists every host/profile and original. The older Linux base suite has a
different runtime hash and is excluded. No new build was performed;
Windows, `no_index`, other profiles/toolchains, full Ticket 03, Package C
and A–F/release remain open.

### Native POSIX X31 combined `sync` wait entry (2026-11-30)

Four additional native Darwin/Workhorse Linux Rust/Cargo 1.77.2 rows now
accept the exact public-Engine X31 wait-entry contract under
`testing-environ,sys,sync,unchecked` and the same profile with `no_float`.
Each has a reversed wait-entry assertion RED 101 after nonterminal child
readback and exact cleanup, then restored GREEN 0 with actual Condvar
entry, public cancellation/wakeup and child ESRCH. The first Darwin
runner stopped after a valid RED because its shell case label was
overwritten; the corrected runner reused that RED and ran only the
missing GREEN plus the other profile. Workhorse ran both pairs in one
scope while foreign LLLM Cargo work was left alone. [The X31
proof](../../../.scratch/all-tickets/posix-x31-sync-combined-20261130/proof.md)
binds original logs, source/lock/features, combined PASS and exact
cleanup. Bounded completion does not prove one particular notification
caused wakeup. Earlier accepted base X31 rows retain their scope;
other profiles, Windows, `no_index`, Ticket 03, Package C and
A–F/release remain open.

### Native POSIX managed-scope lifecycle and capture reuse (2026-11-30)

The four previously saved current-source full process suites on native Darwin
arm64 and LLLM Linux x86_64, Rust/Cargo 1.77.2, under
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde`, each passed the same four public
managed spawn kill, final-clone-drop, escaped-pipe kill/capture and post-reap
cancel/capture selectors. The original Cargo and scoped-runner statuses are all
zero; the saved logs include exact member/sentinel/holder observations and
fixture cleanup. Source manifests bind both heads to the same optional lock,
Cargo manifest and Unix runtime; the selected tests and relevant helpers are
unchanged at the current fork head. The whole process test file changed later,
so whole-file identity is not inferred.

The initial combined review blocked acceptance only because its source/helper
and historical assertion-RED check was incomplete. A focused independent
follow-up completed both Standards and Spec review and passed all 16 exact
selector/host/profile rows. Historical REDs calibrate the same assertions;
each current native GREEN proves behavior with its own manifest and lock. The
older Linux X34 fixture-reaper RED has a different selector and is not used
as a RED for the named kill test. No build or test was repeated for the review.
The original receipts, review history, exact scope and limits are in
`../.scratch/all-tickets/posix-managed-scope-reuse-20261130/proof.md`.

These rows extend only X27 managed true-policy, the X34 matching kill/drop/
capture subset, X37 group/sentinel and the two named X38 escaped capture
paths. X34 deadline/output-limit/fault breadth, Windows, excluded `no_index`
and `no_float` paths, other profiles/toolchains, Package C, Ticket 03,
A–F and release remain open.

Two current-source native Darwin/Rust 1.77.2 public `run` tests now exercise
X34 Managed deadline and stdout-cap cancellation with real leader, worker
and leaf. The observer anchors kernel PID/parent/group/microsecond-start
identity before either trigger. At API return all three members and their
group are absent, while the host and unrelated sentinel remain live; the
output case checks typed `OutputLimit` and its exact capped prefix. A
separate post-run host reader found all 30 recorded PIDs and ten groups
absent. Attempt 01 built but filtered zero tests due a misspelled selector;
its runner failure is retained, and attempt 02 passed two post-cleanup
wrong-expectation RED 101 controls plus eight GREEN 0 cases across base,
`sync`, `unchecked` and `sync,unchecked` in one scoped build. The
[source-bound proof](../../../.scratch/all-tickets/darwin-x34-managed-cancel-20261130/proof.md)
retains scripts, commands, manifests and exact cleanup; combined
Standards/Spec review PASS. These are named native X34 rows only, not whole X34/Package C,
Windows, Ticket 03 or release acceptance.

A current-source native Darwin and Workhorse Linux/Rust 1.77.2 public `run`
test adds X34 Managed single-leader behavior under an injected non-consuming
cleanup-wait failure. Before the output cap triggers, an independent observer
confirms the child's separate process group; the error retains primary
`OutputLimit`, its exact prefix and frozen incomplete report while custody is
held. After service release, exact child and group `ESRCH` are checked. A
paired missing-ACK test proves the fixture exits with code 92 before the
public deadline and closes its exact group. Each host has two post-cleanup
wrong-expectation RED 101 controls and eight GREEN 0 results across base and
`sync,unchecked,no_index,metadata,net`, including the two affected DirectChild
regressions. A separate host readback found ten child PIDs and six child-led
groups absent per host. The first Darwin archive lacked an include fixture;
the initial FIFO ACK design then failed independent review, and its first
file-ACK correction ran too near the deadline. The final bounded design,
original outcomes, exact cleanup and combined Standards/Spec **PASS** are in
[the source-bound proof](../../../.scratch/all-tickets/posix-managed-wait-fault-20261130/proof.md).
The named fault subset has no descendant, natural kernel-fault or Windows
claim; whole X34, Package C, Ticket 03 and release remain open.

The same Managed single-leader wait-fault and missing-ACK tests now run with
integer `timeout: 3` when `no_float` is enabled. Native Darwin and Workhorse
Linux/Rust 1.77.2 each passed two post-cleanup wrong-expectation RED 101
controls under `testing-environ,sys,no_float`, followed by eight GREEN 0
cases across base float, `no_float`, `only_i32,no_float`, and combined
`no_index,sync,metadata,unchecked,no_float,net` profiles. A fresh host
process found ten exact child PIDs and ten managed groups absent per host.
The unchanged DirectChild float selectors retain their prior proof but remain
cfg-excluded under `no_float`. The [source-bound profile proof](../../../.scratch/all-tickets/posix-managed-no-float-20261130/proof.md)
records commands, manifests, cleanup and combined Standards/Spec **PASS**.
Those feature rows do not prove descendant faults, Windows, whole X34,
Package C, Ticket 03 or release acceptance.

A native Darwin arm64/Rust 1.77.2 X34 descendant-fault slice now runs the
public Engine `run` path with a Managed leader, worker and leaf. Before the
4,096-byte output cap, an independent kernel observer verifies their exact
parent chain, shared child-led group and start identities. A non-consuming
cleanup-wait fault then preserves primary `OutputLimit`, the exact captured
prefix and a frozen incomplete report. Retained ownership later retires and
all three PIDs and their group are absent. One deliberately false post-cleanup
assertion returned RED 101; restored base and `sync,unchecked` returned GREEN
0. Separate host readbacks found nine exact PIDs and three groups `ESRCH`.
The first candidate's review BLOCK and the corrected source-bound rerun are
preserved in [the proof](../../../.scratch/all-tickets/darwin-managed-desc-fault-20261130/proof.md).
The focused combined Standards/Spec review recheck **passed**. That earlier
Darwin-only proof did not cover Linux descendant-fault behavior, natural kernel
wait faults, Windows Jobs, other profiles or whole X34.

The same X34 injected descendant wait-fault selector now runs on native
Workhorse Linux/Rust 1.77.2. The fresh nested Engine test host sets a
fixture-local subreaper policy and waits on the exact adopted worker and leaf
after their live `/proc` identities are acknowledged. That policy applies to
the Engine process during this test; no product runtime code changes. Darwin
was rerun at the shared current source. Each host has one
post-cleanup assertion RED 101, two GREEN 0 results in base and
`sync,unchecked`, and a separate host readback of nine PIDs and three groups
at `ESRCH`. Linux recorded six exact descendant waits. The source and
results are in [the POSIX proof](../../../.scratch/all-tickets/posix-managed-desc-fault-20261130/proof.md);
the combined Standards/Spec review **passed** after correcting the description
of the fixture-local subreaper. Other fault modes/profiles, Windows Jobs and
whole X34 remain open.

The same native Darwin/Workhorse Linux descendant-fault selector now compiles
with integer Rhai timeout under `no_float`; the float path keeps its prior
literal. Each host has one deliberate post-cleanup no-float RED 101 and four
restored GREEN 0 results: base, `no_float`, `only_i32,no_float`, and
`net,sync,metadata,unchecked,no_float`. Separate host readbacks found 15
PIDs and five groups `ESRCH` per host; Linux recorded ten exact adopted-child
waits. The [source-bound profile proof](../../../.scratch/all-tickets/posix-managed-desc-no-float-20261130/proof.md)
retains commands, manifests and scoped cleanup; combined Standards/Spec review
**passed**.
That proof did not cover `no_index`, other fault modes, Windows Jobs or whole
X34.

The named descendant-fault test now uses the public scalar `run(program,
options)` API under `no_index`. A mode-0700 script in the owned fixture root
`exec`s the exact self-reexec leader, preserving its PID and Managed group;
the ordinary argument-array path remains for other profiles. Native Darwin
and Workhorse Linux/Rust 1.77.2 each passed one post-cleanup no-index RED 101
and five GREEN 0 results: base, `no_index`, `no_index,no_float`,
`no_index,sync,metadata`, and
`net,no_index,sync,metadata,unchecked,no_float`. Separate host readbacks
found 18 PIDs and six groups `ESRCH` per host, and Linux recorded 12 exact
adopted-child waits. The [source-bound profile proof](../../../.scratch/all-tickets/posix-managed-desc-no-index-20261130/proof.md)
retains scripts, commands, manifests and cleanup; combined Standards/Spec
review **passed**.
Natural wait faults, held-zombie boundaries, Windows Jobs and whole X34
remain open.

The same native Darwin/Workhorse Linux/Rust 1.77.2 fixture now also tests a
real deadline while its Managed leader, worker and leaf remain live in their
verified group. The leader flushes one output byte before the two-second
deadline; an injected non-consuming cleanup wait failure leaves the primary
`Timeout` cause and exact partial output in an immutable incomplete report.
Each host passed one post-cleanup wrong-expectation RED 101, then four GREEN 0
cases for the new timeout and affected OutputLimit selectors under base and
`net,no_index,sync,metadata,unchecked,no_float`. Independent host readback
found 15 exact PIDs and five groups `ESRCH` per host; Linux recorded ten
adopted-child waits. The [source-bound proof](../../../.scratch/all-tickets/posix-managed-desc-timeout-fault-20261130/proof.md)
retains original results, source/lock binding and scoped cleanup. Combined
Standards/Spec review **passed**. Natural kernel faults, held-zombie boundaries,
Windows Jobs and full X34/Package B/Ticket 03/release remain open.

### Native Darwin X35 foreign-held zombie boundary (2026-11-30)

A separate parent holds an exact worker as a zombie in the Managed leader's
process group while a different process runs the public Rhai Engine. At the
two-second deadline the Engine returns primary `Timeout` with an incomplete
group diagnostic and exact partial output; the leader is reaped, the Engine
host remains live. Native `ps` confirms leader absence while showing the
worker as `Z` under its separate parent. The group returns `EPERM` at API
return and `ESRCH` only after
that parent exactly reaps the worker. The initial public attempt stopped at a
fixture `proc_pidinfo` read of the held zombie; it is not an accepted RED. A
corrected native observer yielded an intended post-cleanup RED 101 and two
GREEN 0 profiles (`testing-environ,sys` and
`testing-environ,sys,net,sync,metadata,unchecked,no_float`). Separate host
readback found nine PIDs and three groups `ESRCH`. The
[source-bound proof](../../../.scratch/all-tickets/darwin-managed-held-zombie-20261130/proof.md)
preserves all four attempts, the kernel probe, exact cleanup and limits. The
initial combined review passed attempt 02; the focused attempt 03 recheck
blocked a silent `ps` failure classification. Attempt 04 requires the observed
no-match exit code 1 and empty output; its focused recheck **passed**. This
tests a foreign group member, not an actual leader descendant; other
X35/platform/release claims remain open.

### Current-source Linux X35 held descendants (2026-11-30)

The public Engine test for a Managed leader with worker/leaf zombies held by a
separate fixture reaper no longer accepts a successful report at its API
return boundary. It requires the typed incomplete-group
`observe_process_group_closure` / `TimedOut` error and matching diagnostic.
Current Workhorse Linux/Rust 1.77.2 passed a deliberately wrong post-cleanup
success expectation RED 101 and restored GREEN 0 under base and
`net,sync,metadata,unchecked` profiles. Native PIDFD/start/parent/group,
direct-leader reap, exact held zombie states and complete captures were checked
at return; separate host readback found 12 PIDs and three groups `ESRCH` after
exact cleanup. The
[source-bound proof](../../../.scratch/all-tickets/linux-managed-held-zombie-current-20261130/proof.md)
retains the saved-trace parser preflight, commands and scope cleanup. Combined
Standards/Spec review **passed**. This extends the historical Linux proof to
the tested current-source profiles only; other X35/platform/release work is open.

### Native POSIX natural child-custody loss (2026-11-30)

An isolated Engine host ignores `SIGCHLD` while public `run` starts a real
child under `DirectChild` or `Managed`. A separate process verifies that exact
child live with the expected parent/group before release. On native Darwin
and Workhorse Linux/Rust 1.77.2, the OS automatically reaps it; the Engine
returns a typed process error carrying the actual `ECHILD` wait failure, no
invented exit status or completed timeout, and a lost-custody diagnostic.
Each host passed four intended post-cleanup RED 101 controls and four GREEN 0
cases across `testing-environ,sys` and
`testing-environ,sys,net,sync,metadata,unchecked,no_float`. A fresh observer
found 16 recorded PIDs and four Managed groups absent per host. The earlier
offline-cache and result-parser stops are retained separately; their outputs
were not counted as RED. The
[source-bound proof](../../../.scratch/all-tickets/posix-natural-echild-20261130/proof.md)
includes original logs, manifests, scoped cleanup and a single independent
combined Standards/Spec **PASS**. This closes only the named natural fault
mechanism, not arbitrary wait faults, `no_index`, Windows Jobs, whole B/C,
Ticket 03 or release acceptance.

### Native POSIX Child.wait natural ECHILD diagnostic (2026-11-30)

The public `spawn`/`Child.wait` route uses a different background pump from
`run`. A native Darwin test with an isolated `SIGCHLD`-ignoring Engine host
showed that real OS auto-reaping produced the correct primary `ECHILD` wait
error but published no lost-custody cleanup diagnostic. The child was observed
live under that host before release and absent after the failing assertion.
The Rust pump now adds the diagnostic before terminal publication without
replacing a previously committed process cause or abandoning its quarantined
owner. Native Darwin and Workhorse Linux/Rust 1.77.2 then passed eight
post-cleanup wrong-cause RED 101 controls and eight GREEN 0 cases each:
`run` and `spawn`/`Child.wait`, Direct and Managed, base and
`net,sync,metadata,unchecked,no_float`. An independent process found 32
recorded PIDs and eight Managed groups `ESRCH` per host. The earlier `run`
proof remains historical at its source; the affected current-source `run`
cases were rerun with the corrected pump and changed shared test fixture.
The [source-bound proof](../../../.scratch/all-tickets/posix-natural-childwait-20261130/proof.md)
preserves the product RED, original commands, manifests and exact cleanup.
The independent combined review's initial documentation BLOCK was corrected;
its focused recheck returned Standards/Spec **PASS**. Other faults,
`no_index`, Windows Jobs, whole B/C, Ticket 03 and release stay open.

### Native POSIX natural ECHILD under no_index (2026-11-30)

The scalar `run(program, options)` and `spawn(program, options)` routes now
cover the same real OS child-custody loss without array arguments. A mode-0700
script in the owned root uses quoted `exec` to start the exact self-reexec
child while preserving PID and Managed group; the public allowlist names that
script. Native Darwin and Workhorse Linux/Rust 1.77.2 each passed four
deliberately wrong post-cleanup RED 101 controls in the `no_index` profile,
then twelve GREEN 0 results across base, `no_index` and
`net,no_index,sync,metadata,unchecked,no_float`. A fresh host process found
32 recorded PIDs and eight Managed groups `ESRCH` per platform. The earlier
base cause assertion is unchanged; its affected argument-array path was
rechecked GREEN under the changed test source. The
[source-bound proof](../../../.scratch/all-tickets/posix-natural-echild-noindex-20261130/proof.md)
records commands, manifests and scoped cleanup. The independent combined
Standards/Spec review passed for these named rows. Other faults, Windows,
B/C, Ticket 03 and release stay open.

### POSIX OutputLimit followed by cleanup ECHILD (2026-11-30)

The public DirectChild `run` route now checks that a committed 1,024-byte
stdout `OutputLimit` remains primary when the existing test-only cleanup-wait
seam subsequently returns `ECHILD`. A real child reaches the limit; the
public report keeps the captured prefix, no observed exit code or signal,
`timed_out == false`,
and lost-custody diagnostic while the owner is quarantined. Native Darwin and
Workhorse Linux/Rust 1.77.2 each passed one post-cleanup wrong-cause RED 101,
four GREEN 0 results across base and `net,no_index,sync,metadata,unchecked`,
and fresh readback of five absent child PIDs. The changed helper's earlier
Timeout variant passed again in both profiles. The
[source-bound proof](../../../.scratch/all-tickets/posix-echild-primary-overlap-20261130/proof.md)
records original commands and scoped cleanup. The initial combined review
BLOCKed an unsupported exit-status claim; two new assertions and a full
affected-case rerun resolved it. Focused Standards/Spec recheck **PASS**.
That injected proof alone did not establish natural ECHILD with a prior cause,
the separate `spawn` pump or Managed scope; the native test below covers the
named cases. Other faults, Windows and whole B/Ticket 03 remain open.

### Native POSIX OutputLimit before natural ECHILD (2026-11-30)

A separate public-Engine test now makes stdout `OutputLimit` occur before
natural OS `ECHILD`: an allowed child script emits one byte above a zero-byte
cap and remains alive until the Engine cancels it, while only its isolated
Engine host ignores `SIGCHLD`. Both `run` and `spawn`/`Child.wait` retain the
first cause and report lost custody under DirectChild and Managed on native
Darwin and Workhorse Linux/Rust 1.77.2. The report has zero captured stdout,
no observed exit status and no completed timeout. The observer checked the
child's parent/group before release, its output marker, no voluntary-exit
marker, and exact child/group absence afterward. Each host has four intended
post-cleanup wrong-cause RED 101 controls, a ten-test base GREEN 0 and a
ten-test combined GREEN 0 under
`testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float`. The
changed fixture's four no-primary routes also passed in both profiles. Fresh
readback found 40 host/child PIDs and ten Managed groups `ESRCH` per host.
The [source-bound proof](../../../.scratch/all-tickets/posix-natural-echild-output-overlap-20261130/proof.md)
retains the two earlier fixture mistakes and the base-run checker-count error
without counting them as product failures or intentional RED. Valid base logs
were rechecked offline; only the missing combined profile was rebuilt. The
single independent combined Standards/Spec review **passed** without findings.
Other faults, Windows, B/C, Ticket 03 and release acceptance remain open.

### Native POSIX Timeout before natural ECHILD (2026-11-30)

The same real-OS public-Engine boundary now also accepts `run` Timeout before
natural `ECHILD` under DirectChild and Managed on Darwin and Workhorse Linux,
Rust/Cargo 1.77.2. The observer confirmed a live child and its parent/group,
withheld release until the deadline, then checked no voluntary-exit record,
exact PID `ESRCH` and Managed-group `ESRCH`. The typed report retained the
first Timeout cause, no observed exit, `timed_out=false` because cleanup
custody was lost, and an explicit diagnostic. Each host's base and combined
profiles passed two wrong-cause RED 101 controls and a restored full 12/0/0
target. The first Darwin attempt stopped at a fixture stdout assumption and
is excluded. The [source-bound originals and cleanup proof](../../../.scratch/all-tickets/posix-natural-echild-timeout-overlap-20261130/proof.md)
passed one independent combined Standards/Spec review. `Child.wait` has no
automatic cancellation deadline; no such case is claimed. Other faults,
Windows, Package B/Ticket 03 and release remain open.

### Current native POSIX core Rust 1.66 gates (2026-11-30)

The infrastructure split changed `Cargo.msrv.lock` at `5b8a8bb74`, so the
earlier Darwin core proof could not certify the current lock. A curated
current-head archive containing the complete local `codegen` workspace
member passed the exact CI core command
`cargo +1.66.0 check --locked --features decimal,metadata,serde,debugging,grain`.
The default-feature `cargo +1.66.0 test --locked --lib --target aarch64-apple-darwin`
target passed its one unit test. A real Engine example rejected a
deliberately wrong 43 after evaluating 42, then
passed the restored 42 on the same Rust 1.66 binary in a focused follow-up.

The first attempt was a pre-compile archive omission. The second finished the
check and library test and produced a valid RED, but its parser expected a
different Rust panic format and stopped before GREEN. The third built only
the example, ran its own same-binary RED/GREEN, and retired the exact private
runtime and empty scope. Original status, source/lock/toolchain/host, archive
comparison, cleanup and one combined independent PASS are bound at
`../.scratch/all-tickets/core-msrv-current-20261130/proof.md`. No product
source changed.

Workhorse Linux x86_64 used the same reviewed 441-file archive, generated
Engine example and current core lock. The exact CI core check and native
default library target passed under Rust/Cargo 1.66.0; one unit test passed.
The same Linux binary rejected wrong 43 after evaluating 42 (status 101)
and passed restored 42 (status 0). Its scoped runner returned zero; the
private runtime and exact empty own scope were retired after export.
The independently reviewed original logs, source/lock/host/toolchain,
status and cleanup records are bound at
`../.scratch/all-tickets/core-msrv-linux-current-20261130/proof.md`.

The later current default Core suite proof covers the remaining standard
Core test command on these two native hosts. Windows, other Core feature
combinations, Windows optional-package MSRV, other release feature rows, Ticket 03
and full release remain open.

### Current native POSIX default Core Rust 1.66 suite (2026-11-30)

The current fork source passed `cargo +1.66.0 test --locked --
--test-threads=1` with the separate Core lock on native Darwin arm64 and
Workhorse Linux x86_64. Each run returned Cargo 0 with 77 top-level result
groups totaling 379 passed, zero failed and one explicitly ignored
context-dependent documentation example. The unchanged prior public
Engine wrong-expectation control remains applicable to its original
behavior; the new suites were independently run at the current revision.
Both private runtimes were retired after verified evidence export. One
combined independent Standards/Spec review passed both host cells; see
[`core-msrv-full-suite-20261130/proof.md`](../../../.scratch/all-tickets/core-msrv-full-suite-20261130/proof.md).
This is default Core compatibility. The subsequent optional-package
compiler gate is recorded below; Windows and other feature combinations
remain open.

### Current native POSIX sys/net Rust 1.77.2 compiler gate (2026-11-30)

The two native POSIX cells of the `sys_net_msrv` CI job now pass at the
current fork source: Darwin arm64 and Workhorse Linux x86_64 each ran
`cargo +1.77.2 check --locked --features testing-environ,sys,net --lib`
with the separate optional-package lock. Both commands and private scoped
runners exited 0, the lock remained unchanged, original manifests were
verified on their hosts and after Workhorse export, and exact owned build
scopes were removed. A single independent Standards/Spec review passed
both cells; see
[`sysnet-msrv-current-20261130/proof.md`](../../../.scratch/all-tickets/sysnet-msrv-current-20261130/proof.md).
This is the combined optional compiler gate only. Native Windows,
package-alone/negative cells beyond the POSIX proof below, other feature
gates, behavior coverage and full
release remain open at their respective bindings.

### Current native POSIX package and negative compiler gates (2026-11-30)

The current source and optional lock passed eight feature checks per
native host at Rust/Cargo 1.77.2. On Darwin and Workhorse Linux,
`testing-environ,sys`, `testing-environ,net` and
`testing-environ,net,no_object` compiled. `sys,no_std`, `net,no_std`,
`sys,net,no_std`, `sys,no_object` and `sys,net,no_object` each returned
101 with the exact intentional diagnostic, using `--no-default-features`.
The first Darwin runner returned 1 because its classifier also rejected
cascading compiler errors. Saved-log replay applied the previously
accepted exit-plus-diagnostic rule and passed without rebuilding;
Workhorse's corrected runner returned 0. One combined independent
Standards/Spec review accepted all 16 cells. See
[`package-negative-current-20261130/proof.md`](../../../.scratch/all-tickets/package-negative-current-20261130/proof.md)
for the original statuses, replay, source/lock binding, manifests and
exact cleanup. The extra compiler errors make the rejection noisy; a
clean single-error diagnostic is not claimed. These are compiler gates,
not runtime behavior, Windows/WASM or whole release acceptance.

### Current-lock Windows target compiler preflight (2026-11-30)

With the already installed `x86_64-pc-windows-msvc` target, Darwin/Rust-Cargo
1.77.2 checked the current library and optional lock under eleven package,
feature and combined profiles, including `sys` alone, `net` alone,
`net,no_object`, `no_index+sync+metadata`, `only_i32+no_float`, `unchecked`
and `f32_float`. All eleven locked Cargo checks returned 0; source, target,
toolchain, logs and exact owned-scope absence are bound in
[`windows-cross-current-20261130/proof.md`](../../../.scratch/all-tickets/windows-cross-current-20261130/proof.md).
The empty outer log did not preserve a separate runner-status receipt; the
initial combined review blocked that narrower evidence claim, not the eleven
compiler results. Focused combined Standards/Spec recheck **passed** without
another build.
The earlier native Windows lock differs in a Windows dependency selected by
`cap-primitives`, so its runtime evidence cannot by itself certify this
current lock. This cross-target check does not
run a Windows guest or close any Engine/OS behavior, Windows runtime matrix
or release gate.

A same-source, same-lock follow-up also ran `cargo +1.77.2 check --locked
--target x86_64-pc-windows-msvc --tests --features <profile>` for default `sys+net`, the combined
`no_index,sync,metadata,unchecked,no_float` profile, and `net,no_object`.
All three exact Cargo statuses are 0. The changed Unix-only test files were
overlaid; Windows test sources match the curated archive. The separate
22-file original manifest and exact scope-absence readback are linked from
the same proof. The independent combined Standards/Spec review **passed**.
This compiles enabled
test targets but does not execute them or replace native guest acceptance.

### Current native POSIX package-alone runtime profiles (2026-11-30)

The current source and optional lock also pass real public-Engine
package-alone behavior on Darwin and Workhorse Linux/Rust 1.77.2. Each
host ran three intentional wrong-expectation controls followed by the
restored selected targets: `testing-environ,sys` (host file and real
child, 139/0/2 Darwin and 146/0/3 Linux), `testing-environ,net`
(independent TCP peer, 30/0/0 each) and
`testing-environ,net,no_object` (explicit-handle script and TCP peer,
3/0/0 each). All six REDs returned 101 at the intended assertion after
host observation; all six full target commands and the two private
scoped runners returned 0. The source/lock, original manifests,
readbacks, watchdogs and exact cleanup passed one independent combined
Standards/Spec review; see
[`package-alone-runtime-current-20261130/proof.md`](../../../.scratch/all-tickets/package-alone-runtime-current-20261130/proof.md).
The macOS F19 fixture skipped its invalid-UTF8 assertion on APFS; that
criterion and native Windows, other profiles, full Tickets 02/03 and
release remain open.

### Current native POSIX X36 setup-failure profiles (2026-11-30)

The four public-Engine managed setup selectors now pass on native Darwin
arm64 and Workhorse Linux x86_64 at Rust/Cargo 1.77.2 under both
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde`. Each profile ran the common unit
target and independently checked eight exact child PIDs and process groups
for ESRCH after public `run` and `spawn` failure. The initial curated
archives omitted `build.template` and stopped in `build.rs` before tests;
the corrected identical source archive passed on both hosts with private
builds, exported original results, exact cleanup and one combined independent
PASS review. The earlier native assertion REDs calibrate unchanged setup
assertions only; current GREENs establish the new source, lock and profiles.
See `../.scratch/all-tickets/posix-x36-current-matrix-20261130/proof.md`.
This adds sixteen named X36 rows, without closing X36, Ticket 03, B/C/F or
the Windows/release matrix.

### Current native POSIX X35 pipe-closed contrast reuse (2026-11-30)

The existing full integration suites under
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde` each contain the paired X35
pipe-closed parent-exit selectors on native Darwin and LLLM Linux x86_64 at
Rust/Cargo 1.77.2. DirectChild returns with its exact descendants alive;
Managed returns after closing them. The Darwin observer uses kernel start
identity and records host/sentinel survival; Linux uses pre-release PIDFDs
and exact fixture reaping. The Linux paired Managed selector does not observe
an unrelated sentinel, which remains a separate X37 claim. Current
source/lock-bound GREENs reuse earlier reviewed package-level assertion REDs
without a new build. The combined independent review initially blocked four
rows under wider requirements, then a focused X35/X37 and package-RED
correction passed them; both decisions are retained. See
`../.scratch/all-tickets/posix-x35-current-reuse-20261130/proof.md`. This
accepts eight named X35 rows only, not full X35, Ticket 03, B/C/F or release.

### Current native POSIX F19/F22 filesystem profiles (2026-11-30)

The current `f32_float` and `metadata,serde` integration suites at
Rust/Cargo 1.77.2 first accepted ten exact rows: Linux F19
`test_non_utf8_file_name` twice and two unchanged F22 unrestricted
symlink/parent selectors twice on each of Darwin and Linux. Saved full
`sys_fs` suites then added five Linux F19 rows (`base`, `unchecked`,
`sync,unchecked`, `only_i32,no_float`, `sync`) and 28 F22 rows on both
hosts across those five profiles plus `no_index,sync,metadata` with and
without `unchecked`. The accepted current-source total is **43 named
rows**: seven Linux F19 and 36 F22 selector/host/profile rows. Linux
created the raw byte-name fixture and public `read_dir` reached `NotUtf8`;
Darwin printed EILSEQ and skipped F19, while `no_index` cfg-excludes it.
The F22 scripts use real host symlinks and fresh host-file readbacks.
Selected `sys_fs` tests, helper, production path, manifest and optional
lock match the retained source archives and current fork. Earlier native
REDs calibrate only the identified assertions. The initial and focused
extension combined reviews passed without a new build; see
`../.scratch/all-tickets/posix-f19-f22-current-reuse-20261130/proof.md`.
macOS F19, full F19/F22, Ticket 02, Windows and release remain open.

### Current native POSIX P14/F23 policy profiles (2026-11-30)

The strengthened `sys_policy` P14 configured-root and F23 alias/canonical
readback assertions now pass at Rust/Cargo 1.77.2 on native Darwin and
Workhorse Linux under `testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde`. Each of the eight exact rows has
its own wrong-expectation RED101 after real Engine/host-file readback;
restored full `sys_policy` targets pass 27/28 tests on Darwin and 25/26
on Linux, all with zero failures. Both hosts reused the same corrected
current-source archive and optional lock in bounded private build scopes,
then exported and checksum-verified the results before exact cleanup.
The independent combined review passed; see
`../.scratch/all-tickets/posix-p14-f23-current-20261130/proof.md`.
The earlier broad-suite logs predate these two assertions and were not
used for their acceptance. Full P14/F23, Ticket 02, Windows and release
remain open.

### Current native POSIX process-target delta (2026-11-30)

The earlier large `f32_float` and `metadata,serde` suites predated changes
to `tests/sys_process.rs`, so they could not certify the strengthened
process assertions. A current-source full `sys_process` target now passes
on native Darwin arm64 and Workhorse Linux x86_64 at Rust/Cargo 1.77.2
under both profiles: Darwin 58/0/2 and 57/0/2, Linux 66/0/3 and 65/0/3
(passed/failed/ignored). Twelve selected public-process selectors ran
in every suite, covering kill/cache, capture, argv/environment, no-start,
stdin/I/O, exact stream caps, deadline and opened-root cwd.

The independent combined review initially accepted 36 of 48 exact
selector/host/profile cells. It blocked four Linux selectors for lack of
native Linux wrong-expectation controls and the new 256-KiB exact-cap
selector on both hosts for lack of its own assertion control. A focused
native follow-up ran eight Linux RED101 controls, plus a private
post-child-readback exact-cap RED101 and restored targeted GREEN0 on
both hosts. The source archive, optional lock, statuses, exact input
restoration and cleanup bind the phases. The focused read-only review
accepted the remaining twelve cells: **48 PASS / 0 BLOCK**. The original
BLOCK decision and later correction remain separate at
`../.scratch/all-tickets/posix-current-process-delta-20261130/proof.md`.
No product source changed, and the four broad GREENs were not repeated.
Whole Ticket 03, B/C/F, Windows and release remain open.

### Current native POSIX X34 managed cancellation reuse (2026-11-30)

The same four current-source full `sys_process` suites also accept 14
previously uncounted managed-cancellation rows: six named Linux selectors
under each of `f32_float` and `metadata,serde`, plus the group-changing-leader
timeout selector under those profiles on Darwin. Linux rows observe public
kill, final clone drop, deadline, escaped-pipe reader closure, output limit
and changed-group leader cleanup, with independent member/reaper/host/sentinel
readbacks. Earlier exact assertion REDs calibrate the unchanged assertions;
the Linux group-change cells reuse the byte-identical Darwin assertion RED
but have their own native Linux GREEN behavior. One read-only combined review
passed all 14 exact cells. The original four suites were **not rerun**;
see `../.scratch/all-tickets/posix-x34-current-reuse-20261130/proof.md` for
source/lock/feature binding, original receipts, review and limits. Full X34,
Ticket 03, B/C/F, Windows and release remain open.

### Current native POSIX R5 public Child type (2026-11-30)

The new public-Engine `type_of(child)` regression now proves the literal
`"Child"` under native Darwin and Workhorse Linux at Rust/Cargo 1.77.2,
each in the base, `no_index+sync+metadata+net` and `only_i32+no_float`
profiles. A real child wrote its PID; the public handle matched it and
bounded wait/reaping left it absent. A private wrong-type assertion failed
on each host after those readbacks; restored targeted GREENs passed all six
profile rows. The first Darwin compile failure and the initial independent
review's unbounded-wait BLOCK remain recorded. The focused test correction
and renewed RED/GREEN packet received Standards and Spec PASS. See
`../.scratch/all-tickets/posix-r5-child-type-20261130/proof.md` for original
source/lock binding, reviews and cleanup. The timeout failure branch was not
exercised. Native Windows, other feature rows, full R5/Ticket 06 and release
remain open.

### Native POSIX R5/P11 feature expansion (2026-11-30)

Three unchanged public Engine tests—R5 `type_of(Child)`, P11 absolute
outside-root `run` and P11 absolute/parent-escape `spawn`—now pass on native
Darwin and Workhorse Linux/Rust 1.77.2 under each of `f32_float`,
`metadata,serde` and `sync,unchecked`. All 18 exact selector/host/profile
commands returned Cargo 0 with independent child PID/reaping or denial and
sentinel readbacks. Earlier host-specific assertion REDs calibrate the same
unchanged test functions and product paths; no new RED run is claimed for
the added profiles. [The bound matrix proof](../../../.scratch/all-tickets/posix-r5-p11-feature-expansion-20261130/proof.md)
records original logs, optional-lock and source hashes, exact cleanup and
combined Standards/Spec PASS. Other profiles, native Windows, whole R5/P11,
Tickets 03/06 and release remain open.

### Native POSIX X23 example feature expansion (2026-11-30)

The unchanged public `examples/sys_process.rs` now executes on native
Darwin and Workhorse Linux/Rust 1.77.2 under both `f32_float` and
`metadata,serde` with `testing-environ,sys,net`. Each of the four
host/profile cells built with the optional locked dependency set,
returned 101 for the final wrong-exit expectation after real child and
host-file readbacks, then returned 0 when restored. All eight after-run
child-PID probes reported absence. One independent combined Standards
and Spec review passed all four cells; the source, lock, manifests,
watchdogs and exact cleanup are bound in
[`posix-x23-example-feature-expansion-20261130/proof.md`](../../../.scratch/all-tickets/posix-x23-example-feature-expansion-20261130/proof.md).
The earlier accepted X23 cells were reused without rerunning them.
The delayed PID probe and unexercised watchdog path limit the claim;
Windows, other profiles, whole Ticket 03/Package C and release remain open.

### Current native POSIX `no_index` alone (2026-11-30)

The current integrated source also passes the exact
`testing-environ,sys,net,no_index` profile without `sync` or `metadata` on
native Darwin arm64 and LLLM Linux x86_64, Rust/Cargo 1.77.2. Three controlled
public-Engine assertion REDs per host failed as intended after real host-file,
scalar-process or TCP-peer effects. The restored eleven-target integration
suites passed **106/0/0** on Darwin and **104/0/0** on Linux; the
`net_metadata` target selected zero tests because `metadata` is off. The
combined test read fresh host-file bytes and independent TCP-peer bytes; the
full process target observed a public Child PID match and reaping. The clean
source archive, optional-package lock, exact commands, raw statuses, 23 remote
and 22 local original checksums, later exact scope-absence readbacks, and
initial BLOCK plus focused PASS review are bound in
[`posix-current-noindex-only-20261130/proof.md`](../../../.scratch/all-tickets/posix-current-noindex-only-20261130/proof.md).
Only this profile and its selected assertions are accepted. Native Windows,
other feature rows, all of Ticket 03 and release closure remain open.

### Native POSIX X21 scalar zero cap under `no_index` (2026-11-30)

The new public-Engine regression exercises `run(program, options)` without
array arguments, using a real `/bin/sh` child that writes its PID. At cap
zero, silence succeeds with complete empty streams; one-byte stdout and
stderr independently produce typed `OutputLimit`, an empty retained prefix
and incomplete affected stream. The test observes each PID reaped before
its prefix assertion. Native Darwin and Workhorse Linux/Rust 1.77.2 passed
two deliberate post-readback assertion REDs and the full seven-test
`sys_process` target GREEN under each of `no_index`,
`no_index,sync,metadata` and `no_index,sync,metadata,unchecked` with
`testing-environ,sys,net`: **12 RED101, six GREEN0** across both hosts.
The source archive, optional lock, 39 original files per host, remote
checksum/cleanup receipt and combined Standards/Spec PASS are in
[`posix-x21-noindex-zero-cap-20261130/proof.md`](../../../.scratch/all-tickets/posix-x21-noindex-zero-cap-20261130/proof.md).
This closes those named default-DirectChild X21 rows only; Managed,
Windows, other paths and full Ticket 03/release remain open.

### Native POSIX X21 `no_index` Managed zero cap (2026-11-30)

The scalar zero-cap regression now also runs with host-selected
`ProcessScope::Managed`. The real shell writes PID and PGID; the test checks
the public call's terminal outcome, exact PID absence, `PGID == PID` and
process-group absence before its output-prefix assertion. The existing
DirectChild test runs through the same helper in this current source.
Across native Darwin and Workhorse Linux/Rust-Cargo 1.77.2 under `no_index`,
`no_index,sync,metadata` and `no_index,sync,metadata,unchecked`, 24 selected
wrong-prefix controls failed at their intended post-readback assertion.
All six full `sys_process` targets then passed **8/0/0**, covering both
scopes and silent/stdout/stderr branches. The independent combined review
returned Standards/Spec PASS; the source/lock, 51 originals per host,
remote checksum, group readbacks and exact scoped cleanup are bound in
[`posix-x21-noindex-managed-20261130/proof.md`](../../../.scratch/all-tickets/posix-x21-noindex-managed-20261130/proof.md).
This closes those named POSIX rows, not Windows, other output-limit paths,
full X21/Ticket 03 or release.

## Appendix A: precedents, condensed

What each reference contributed to sections 3 and 4. Nothing was copied; each row was
written against the contract above.

| Reference | Taken | Not taken |
|---|---|---|
| Rust `std::process::Command`, `std::fs` | API vocabulary (`env_clear`, `env_remove`, `current_dir`, `kill_on_drop`), non-zero exit as data, concurrent pipe draining in `output()`, `try_wait`, `ExitStatusExt::signal`, the self-reexec fixture pattern | nothing; this is the substrate |
| Deno `Deno.Command` and permissions | Options-object style, `--allow-run` and `--allow-read` as the authority model, `clearEnv`, signal degradation on Windows | async surface, `Deno.ChildProcess` streams |
| `cap-std` | Root-confined `Dir` handles; symlink-safe path resolution | its own I/O traits; scripts see strings only |
| rune-modules `process` | Confirmation that the builder style is awkward in a scripting binding; `kill_on_drop`; `Output` field names | builder API, tokio dependency |
| rhai-fs | Function names for overlapping fs operations, `Shared<Locked<File>>` handle pattern, `sync` handling | `PathBuf` opaque type in v0.1 |
| Lua 5.4 `io`/`os` and `testes/files.lua` | Failure-path cases: missing file, empty file, binary data, remove and rename errors, cleanup after many operations | `os.execute` and `io.popen` shell semantics |
| QuickJS `std`/`os` | Feature checklist: cwd, env, stdin/stdout/stderr control, `waitpid`, `stat`, `mkdir`, signals | fd-level API, POSIX-only errors |
| mruby `mruby-io`, `mruby-socket` | Confirmation that fs and net belong in separate optional packages | packaging and test layout (dictated by Cargo and Rhai here) |
| CVE-2024-24576 (Rust advisory) | D8 and P13 | |

## Appendix B: sources

- Rust `std::process`: https://doc.rust-lang.org/std/process/struct.Command.html
- Rust advisory for batch-file argument injection: https://blog.rust-lang.org/2024/04/09/cve-2024-24576.html
- Deno `Deno.Command`: https://docs.deno.com/api/deno/~/Deno.Command
- Deno permissions: https://docs.deno.com/runtime/fundamentals/security/
- cap-std: https://github.com/bytecodealliance/cap-std
- rune-modules process: https://github.com/rune-rs/rune/blob/main/crates/rune-modules/src/process.rs
- rhai-fs: https://github.com/rhaiscript/rhai-fs
- rhai-net (stalled, TCP only): https://github.com/emesare/rhai-net
- Lua 5.4 manual, I/O and OS libraries: https://www.lua.org/manual/5.4/manual.html#6.8
- Lua file tests: https://github.com/lua/lua/blob/master/testes/files.lua
- QuickJS `std` and `os` modules: https://bellard.org/quickjs/quickjs.html
- mruby gems: https://github.com/mruby/mruby/tree/master/mrbgems
- Original issue: https://github.com/rhaiscript/rhai/issues/451
