# Current native POSIX package and negative compiler gates — 2026-11-30

Accepted eight exact `cargo +1.77.2 check --locked --lib` feature cells
on each of native Darwin arm64 and Workhorse Linux x86_64. The three
positive cells `testing-environ,sys`, `testing-environ,net`, and
`testing-environ,net,no_object` returned 0 on both hosts. The five
negative cells used `--no-default-features`: `sys,no_std`,
`net,no_std`, `sys,net,no_std`, `sys,no_object`, and
`sys,net,no_object`. Each returned 101 with its intended explicit
`compile_error!` diagnostic; combined `sys,net,no_std` emitted both
package diagnostics. The results prove compiler selection/rejection,
not public Engine or OS behavior under these profiles.

## Source and first-run classifier correction

Both hosts used Rust/Cargo 1.77.2 and the clean 515-file fork source
archive from commit `49cb2536f0c98a02a1a514ef14c1280e0eda1caf`,
SHA-256
`53abc0f1fd96e4d37e2eee3dfb9300260f538755f1ef6206d8f55bf5feb7f030`.
Only documentation/proof changed through the current fork HEAD; product,
Cargo and build inputs are unchanged. Each private source copied the
current `Cargo.sys-msrv.lock` to `Cargo.lock` after checking the latter
absent; its pre/post SHA-256 was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The eight related commands shared one bounded private Cargo home and
target per host.

The first Darwin runner returned **1** despite all eight individual
Cargo statuses having the expected values and diagnostics: its new
classifier additionally disallowed every other compiler error.
Unsupported combinations do emit cascading import/type errors, so the
classifier was stricter than the approved criterion and the
[historical negative-gate review](../unsupported-feature-release-20261015/proof.md).
No Darwin Cargo command was repeated. The preserved `replay.py`
re-parsed the original per-case logs and status files under the agreed
exit-plus-intended-diagnostic rule and returned 0 for all eight cells;
the independent reviewer read those originals and reached the same
result. The original `runner.status=1` remains in the evidence. The
corrected Workhorse runner returned 0 for all eight cells.

Both hosts used the existing `tools/run_scoped.py --timeout 1200`, a
unique absolute `TMPDIR` under `~/.local/share/agent-builds/rhai/`, and
private source/cache/target under `AGENT_RUNTIME_DIR`. Original
input, host, toolchain, per-command result, lock and cleanup receipts
were exported before exit. Both exact private runtimes and empty outer
sessions were removed and read back absent. No foreign work changed.

## Original receipts, review and limits

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-package-negative-current/darwin/`;
  verified `SHA256SUMS` SHA-256
  `6f98a1d9a30273fecfc762bf96d62066e329ea3cc5b2badd34f1db94b561190e`.
- Workhorse originals:
  `/root/projects/rhai-dev-infra/verification-20261130-package-negative-current/workhorse/`;
  verified there, mirrored to the matching Mac `workhorse/` directory
  and verified again. Manifest SHA-256 is
  `3b57ba03786a2ac15d34580ab664208be8e2ae41d884e5ac247fc599b825634e`.
- One independent read-only combined Standards/Spec review passed all
  16 named cells, including the Darwin saved-log replay. Its original
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-package-negative-current/review-final.md`
  has SHA-256
  `9a53947fe51c0a2bd1ff44edd5ed1d2aed4cebb754d8f5517c5f41e7f0b53321`.

The negative cases have the required explicit explanation but also
numerous cascading compiler errors. Narrower unsupported-module gating
could improve diagnostic clarity; no clean single-error result is
claimed. `net,no_object` only compiled here; its earlier script/TCP
proof keeps its own source/profile binding. Native Windows, WASM,
unrun feature/runtime cells, Ticket 03 and whole release remain open.
