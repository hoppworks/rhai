# POSIX X30 repeated public `run` FD stability — 2026-11-30

Status: accepted for the named Darwin/Linux base and `unchecked` endpoint-FD
rows. The combined independent Standards/Spec review passed; its original is
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x30-darwin-fd/independent-review.md`.
The named X30 criterion is 200 sequential public Rhai `run` calls without
an increase in the host test process's descriptor count. This package adds
a native Darwin census and rechecks the affected Linux path at the same
candidate source. It does not establish a process-handle census on Windows,
all feature profiles, whole Ticket 03 or release readiness.

## Source and test design

The base is clean fork-main
`dab1616d4058f408b2145bd9de7e0869833cdad4`; the only candidate change
is `tests/sys_process.rs`, SHA-256
`7446054c56689909c3f95076954144190dfedd7e26a4fe0081b5aa51730f6309`.
No production source, public API, Cargo manifest, lock or runner changed.
Both hosts used `Cargo.sys-msrv.lock` copied to a private `Cargo.lock`,
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`,
unchanged after `--locked` Rust/Cargo 1.77.2 commands.

The existing public test still re-executes one isolated test process with
a 60-second parent deadline, owned process-group kill and direct-child reap
on timeout.
Inside it, the registered `SysPackage` runs the OS `true` executable once
to establish a post-initialization baseline, then 200 times through
`Engine::eval`; each result must report success and exit 0. Linux retains
the `/proc/self/task`/`fd` and cleanup-worker census. Darwin now uses a
fresh `/dev/fd` directory read to count the same process's descriptors,
with a bounded two-second wait for its baseline, and calls `/usr/bin/true`.
The isolated `true` executions do not write a separate PID record: this
package claims the kernel descriptor census and returned process results,
not independent per-child PID reaping or other lifecycle behavior.

For each host, the exact public parent selector was run under both
`testing-environ,sys` and `testing-environ,sys,unchecked`:

```sh
cargo +1.77.2 test --locked --features "$features" --test sys_process repeated_public_run_calls_keep_fd_count_stable -- --exact --nocapture --test-threads=1
```

The private RED source changed only the platform's final expected FD count
from `baseline` to `baseline + 1`, with a diagnostic marker. On **each host
and profile**, the isolated test first completed the 200 public calls and
observed equal baseline/after counts, then failed at the deliberately wrong
assertion. Its parent reported the exact isolated failure; Cargo returned
101 and the top-level summary was 0/1. After restoring the candidate test
file to its initial hash, each exact parent selector passed 1/1 and Cargo
returned 0. The two REDs and two GREENs on each host shared one private
build scope; both scoped runners exited 0.

The restored Darwin base and unchecked runs each observed FD count `4→4`.
The restored Linux base and unchecked runs each observed tasks `3→3`, FDs
`4→4` and cleanup workers `1→1`. These are counts inside the isolated test
process; the baseline used in an intentionally failing control can differ
because that control is a separately compiled executable. The test verifies
stability within each run rather than requiring one universal absolute FD
count. No sampled peak between snapshots or unrelated process resource is
claimed.

## Original custody and cleanup

- Native Darwin arm64/kernel 27.2.0 originals, statuses, source hashes,
  private wrong-expectation script, toolchain/host readback, runner 0 and
  exact cleanup are at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x30-darwin-fd/`.
  Its 28-file `SHA256SUMS` verified locally. The owned outer session was
  removed and read back absent after the external scoped runner removed
  its private runtime.
- Native LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45 originals are at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x30-linux-lllm/`.
  The source archive of 515 tracked files excludes `.scratch`, SHA-256
  `04944ea25e5a31670127281a8d110a79d2c3078d98924eac1d8929888b66b3e4`;
  the candidate test was overlaid at the exact hash above. Its 30-file
  export passed `shasum -a 256 -c SHA256SUMS` after remote copy; runner 0,
  private runtime removal, outer-session cleanup and later absence
  readback are saved.

Both machines used unique absolute outer `TMPDIR`s under
`~/.local/share/agent-builds/rhai/`, with private Cargo home and target in
`AGENT_RUNTIME_DIR`, three Cargo jobs and a 30-minute bound. Foreign
processes, resource scopes and earlier evidence were untouched. The
existing Linux X30 proofs retain their original source bindings; the new
Linux runs verify that this test change did not regress its two named
profiles.
