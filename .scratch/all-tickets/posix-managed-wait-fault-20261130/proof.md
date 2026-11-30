# Native POSIX Managed cleanup-wait fault and ACK fail-safe — 2026-11-30

## Accepted scope candidate

The public Rhai `Engine` with a registered `SysPackage` runs a real `/bin/sh`
in `ProcessScope::Managed`. Before the output trigger, a separate observer reads
the child's atomically published PID, verifies through `getpgid` that it leads
a group distinct from the host's, and atomically publishes an ACK file. The
child then writes 1,025 stdout bytes against a 1,024-byte cap. A test-only
fault makes the first cleanup wait fail without consuming the child. The
returned typed `SysError::Process` retains primary `OutputLimit`, the exact
1,024-byte prefix, unavailable exit status, incomplete capture flags and the
secondary `reap child` diagnostic. Ownership is retained while the cleanup
service is gated. After release, the service reaps the child, closes its group
and leaves the published cause/report unchanged. The outer test process
independently waits for exact PID and group absence.

The same real Engine path tests a deliberately absent ACK. The shell's ACK
wait has a finite 50-iteration limit and exits with code 92, before its
three-second public deadline, without writing the output trigger. The public
result is a normal nonzero-exit report with `timed_out=false`; the exact PID
and child-led group are absent at return. This is a fixture fail-safe control,
not an injected product cleanup fault. On each host, a separate post-run host
process queried all ten recorded child PIDs and six child-led groups with
signal zero: all returned `ESRCH`.

This verifies the managed **single-leader** group and report path under one
injected non-consuming wait failure. It does not cover descendants under this
fault, a naturally occurring kernel fault, Windows Jobs, or whole X34.

## Source and execution binding

Only `#[cfg(test)]` code in `src/packages/sys/process/unix.rs` changed from
private-fork HEAD `094c68d5cb0fbb26aed3c84856f66433ed468a09`; final
source SHA-256 `23134c91daa8b7fe1704f0c00c2168dbbbc98082ae601b7c2dd960820937289c`.
The 516-file current-source archive SHA-256 is
`2ecf75e15da82bcfbbc88cda96ceaa7bd24ec2c5cb0ef3f956ab6a049097cdf5`.
The optional `Cargo.sys-msrv.lock` was copied to `Cargo.lock` and stayed at
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Native Darwin arm64/kernel 27.2.0 and Workhorse Linux x86_64/kernel 7.3.5
used Rust/Cargo 1.77.2. Final Darwin original scripts, logs, statuses,
archive, manifests and readback are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-wait-fault-failsafe-v2-darwin/`.
Its 45-entry `SHA256SUMS` has SHA-256
`8789b47f9982680e1ae89ed0f571c7ada53ac05c0554d2169db46a3f0dafb1a7`.
Workhorse Linux originals are at
`/root/projects/rhai-dev-infra/verification-20261130-managed-wait-fault-failsafe-v2-linux-workhorse/`;
its 45-entry manifest has SHA-256
`2c5fcb4efb52f8a139be7273ccd2ddae2164d153b95b28ef0741777321a89cdd`.
A byte-identical mirror of the Linux originals is at the corresponding path
under `/Users/hoppworks/projects/rhai-dev-infra/`; the same manifest validates
there. The Workhorse runner SHA-256 matched the Darwin runner at
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

The exact new libtest selectors are
`managed_output_limit_survives_cleanup_wait_failure_and_closes_group` and
`managed_missing_identity_ack_exits_before_deadline_and_reaps_group`, each
under `packages::sys::process::unix::tests::`. Base
`testing-environ,sys` wrong-boundary controls returned two intended Cargo
101 results per host **after** real identity observation and exact cleanup: wrong
primary kind `Timeout` and wrong fallback exit code 93. Restored tests returned
Cargo 0 with one selected test each under both base and
`testing-environ,sys,net,no_index,sync,metadata,unchecked`. The two existing
DirectChild wait-fault selectors were rerun under each profile after their
shared helper changed. All eight final GREEN cases passed per host; the first-cause
and frozen-report checks remain in the test. The ACK-fallback inner case took
0.94–0.99 seconds on Darwin and 0.62 seconds on Linux in the recorded runs;
both returned code 92 without timeout.
The base RED controls calibrate the unchanged assertions in the combined
profile; they are not separate combined-profile REDs. Original `commands.log`
records every exact command and source cwd.

The first attempt returned runner 1 **before any test** because the curated
archive omitted a Darwin `include_str!` fixture. Its original artifacts are
under the earlier `verification-20261130-managed-wait-fault-darwin/attempt01/`.
The corrected archive passed a static check of all literal Rust include edges.
The first executable version then passed its named RED/GREEN cases, but
independent combined review **BLOCKED** its unbounded FIFO ACK failure path.
That version's original evidence and review remain at
`verification-20261130-managed-wait-fault-darwin/`. A first file-ACK
correction passed, but its approximately 1.96-second missing-ACK result was
too close to the two-second public deadline. Its evidence remains at
`verification-20261130-managed-wait-fault-failsafe-darwin/`; the final version
shortened the bounded wait and raised only the managed public deadline to
three seconds. These preparation/review/stability corrections did not reveal
a product runtime defect.

Each final run used one unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/` with the existing
`tools/run_scoped.py --timeout 1200`, private Cargo home and target under
`AGENT_RUNTIME_DIR`, two build jobs, and one bounded invocation for both REDs
and eight GREENs. Both runners returned zero, exported the evidence, removed
their private runtimes, and the empty session directories were retired.
Earlier Darwin attempt scopes were also retired. No reusable build remains.

Focused independent combined Standards/Spec follow-up review **passed** the
Darwin scope after its initial BLOCK; its Linux addendum and the combined
POSIX claim also **passed**. Both reviews were read-only and did not rerun
tests. Further Managed fault breadth, other profiles, Windows,
Package C, Ticket 03 and release acceptance remain open.
