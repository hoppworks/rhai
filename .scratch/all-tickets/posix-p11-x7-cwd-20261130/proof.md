# Native POSIX P11/X7 cwd capability — 2026-11-30

Accepted named slice: a valid relative process cwd remains inside the opened
filesystem root after that root is renamed and its old pathname is replaced
by an outside symlink (X7), while `escape/subdir` through an outside symlink
is denied before the fixture child writes its record (P11). This covers
native Darwin arm64/kernel 27.2.0 and LLLM Linux x86_64/kernel
7.3.5-ogc3.1.fc45, Rust/Cargo 1.77.2, under `testing-environ,sys` and
`testing-environ,sys,sync,unchecked`. It does not cover every cwd spelling,
Windows, Ticket 03, A–F or release.

The public Rhai Engine registers `SysPackage` with an allowed filesystem
root and exact executable allow-list. After replacing the root pathname,
`run_raw` starts real `/bin/sh` with `cwd: "subdir"` and `timeout: 5`.
The child writes its PID/exit and physical `pwd -P` into two independent host
files and prints the cwd through the API. The host reads the files, compares
both cwd observations to the canonical renamed-root path, and checks the
direct child is reaped (`ESRCH`). A second public call with `cwd:
"escape/subdir"` and `timeout: 5` returns typed `Denied`; its fixture marker
remains absent. Marker absence is not a census of every transient process.

The test-only `RHAI_PROCESS_CWD_WRONG_EXPECTATION=valid` expects the outside
directory instead of the child-written cwd; `escape` expects the denied
fixture marker to exist. Each native host produced both intended Cargo 101
controls after positive child readback, denial, marker absence and reaping,
with `0 passed; 1 failed` from libtest. Each host then passed the restored
selector under base and `sync,unchecked` (Cargo 0, `1 passed; 0 failed`).
The exact source/test overlay SHA-256 is
`45ac984f4e933ddb226d78c7e501ff72b49dabf7016268f18c1c11f595513e95`;
the fork parent was `56f6a4814f70dffcf277f1857d822417d5ad01d3`.
No product code changed.

The immutable base archive SHA-256 was
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`.
Env and policy test overlays were
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`
and `305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`.
The optional lock copied to Cargo.lock was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Pre/post input manifests agree. Both hosts used one bounded
`tools/run_scoped.py --timeout 1200` invocation, a unique absolute `TMPDIR`,
private Cargo home and target under `AGENT_RUNTIME_DIR`, then removed the
exact own runtime and session scope after result export.

The first candidate, overlay `36b6deb2b306fa1f9c717199bfc0e1bf760f3e66bab22fe7179fc1e2c4794357`,
produced the expected test outcomes but its combined independent review
**blocked acceptance** because neither public call specified a finite
process timeout. Its original Darwin and Linux evidence and the review
remain under `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-cwd-{darwin,linux-lllm}/`.
The correction changed only the two timeout options. Both affected native
controls and both GREEN profiles were repeated, and the focused independent
follow-up review returned PASS. The earlier incomplete result is not counted
as an accepted row.

Corrected Darwin originals are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-cwd-darwin-attempt02/`;
its final `SHA256SUMS` inventories 30 files and hashes to
`dd79bbd3a3709b2bd00c25b5b450f09d0377e5dac73f953b616c4ce6213a4241`.
Corrected LLLM originals are at
`/home/Daniel/projects/rhai-dev-infra/verification-20261130-p11-cwd-linux-lllm-attempt02/`;
the hash-verified local copy has 24 files and manifest SHA-256
`89c625251a46ec7e99703143dc75b7af7a650d1cfd5e35b7175515e1d9c3fb99`.
The Darwin evidence also records a fresh post-review SSH readback of the
absent exact Linux scope, runner status 0 and remote manifest hash.
The historical Linux process-options proof retains its original source and
its then-valid no-positive-PID caveat; this corrected named slice supplies
a new positive child PID/cwd record at its own source identity.
