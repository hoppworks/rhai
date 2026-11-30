# Native POSIX X23 example feature expansion — 2026-11-30

Accepted four named cells: `examples/sys_process.rs` on native Darwin arm64
and Workhorse Linux x86_64, Rust/Cargo 1.77.2, each with
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde`. The real example registers
`SysPackage` into an `Engine`, runs one child that exits 7 and spawns a
second child. The second child publishes its PID, remains pending until
host release, then yields the same result through both cloned handles.
The host reads the two child-written records from the filesystem.

For each host/profile cell, `cargo +1.77.2 build --locked --features
<features> --example sys_process` returned 0. A fresh executable RED
changed only the expected run exit from 7 to 8 and returned 101 at
`RED control changes only the expected exit`, after both host readbacks
and the pending/cloned-wait observation. The restored GREEN returned 0.
All eight after-run child-PID probes reported `ESRCH`. Thus the four
builds, four intended REDs and four GREENs passed. The after-run PID
probes cannot establish the instant of reaping and are subject to PID
reuse; the watchdog timeout path was configured but not exercised.

## Binding and execution

The source archive SHA-256 is
`cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`.
It was reused from the corrected X36 source snapshot, including
`build.template`. `examples/sys_process.rs` is
`02f6b6b77341977248c46fb06e0b3c51b258c9cf33ba3023f53c12c5fc3de2a4`.
The relevant example, SysPackage, Cargo, build inputs and optional lock
do not differ between archive base `bab7fe` and fork HEAD
`482650d6b1c432ecc86b32f9aa5cb717f391c9b3`. On each host, the
private source copied `Cargo.sys-msrv.lock` to `Cargo.lock`; pre/post
SHA-256 was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The selected input manifests on both hosts match current files.

The saved `launch.sh` and `run.sh` execute from the extracted source
root under one bounded `tools/run_scoped.py` invocation per host, with
private Cargo home and target under `AGENT_RUNTIME_DIR`, two profiles
per scope, a 30-second executable watchdog and 1200-second outer bound.
The local and Workhorse Agent Skills repositories were both at
`d6024420e9a829e97e1857ae3a853d832348c83f`; the Mac worktree's
uncommitted skill-retirement migration was read but not modified. The
private fork's `origin/main` matched the candidate parent before the run.

## Original receipts and decision

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x23-example-feature-expansion/darwin/`;
  verified `SHA256SUMS` SHA-256
  `7c7ab7f769b0c95d07741ec4d80fe22dd14fbf7517c7e4c743f16e5c0983a270`.
- Workhorse originals:
  `/root/projects/rhai-dev-infra/verification-20261130-x23-example-feature-expansion/workhorse/`;
  verified on Workhorse, exported to the matching Mac `workhorse/`
  directory and verified again; manifest SHA-256
  `fbe40831d05855656042757daac3d816564d1de813c56b08247ae6e70587f194`.
- Both saved runners returned 0, exported all statuses and readbacks,
  and removed their exact private runtimes and empty outer sessions.
  No foreign process, VM, shared build or public upstream was changed.
- One read-only combined independent Standards/Spec review returned
  PASS/PASS for all four cells, with no actionable findings. Its original
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x23-example-feature-expansion/review-final.md`
  has SHA-256
  `4ff296b412209f2b6bfa2bc02c80b371f01cecca608555fe8ddbd55facaafc69`.

The previously accepted X23 base, `sync,unchecked` and
`only_i32,no_float` cells remain valid at their own recorded bindings;
they were not repeated. This acceptance covers only these four added
cells. Native Windows, other profiles, whole Ticket 03/Package C and
A–F/release remain open.
