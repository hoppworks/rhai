# Current-source native POSIX X27–X29 lifecycle evidence reuse — 2026-11-30

Accepted named behavior rows: X27 shared-child final true-policy drop,
X28 shared-child false-policy retention and eventual reaping, and X29
script throw with a live child each pass on 13 selected native
Darwin/Linux Rust/Cargo 1.77.2 host/profile rows. The additional X28
direct-child capture/retention test passes on 11 of those rows; it is
`cfg`-excluded under the two `only_i32,no_float` rows. This is an
applicability review of already recorded full-suite GREENs, not a new
test or complete X27–X29 criterion closure.

| Native profile (suffix after `testing-environ,sys,net`) | Darwin | LLLM Linux | X28 direct capture |
|---|---|---|---|
| base | accepted | older runtime excluded | Darwin only |
| `unchecked` | accepted | accepted | both |
| `metadata,serde` | accepted | accepted | both |
| `sync` | accepted | accepted | both |
| `f32_float` | accepted | accepted | both |
| `only_i32,no_float` | accepted | accepted | excluded by `cfg` |
| `sync,unchecked` | accepted | accepted | both |

Every selected original GREEN exited Cargo 0 with top-level named tests
passing, and its outer runner exited 0. The shared fixture's true-policy
test records a live operational probe after nonfinal clone drop, then
final-drop closure with exact fixture/controller ESRCH and watchdog receipt.
Its false-policy test records a still-operational child after final client
drop, fixture release, natural exit, exact PID reaping and the same
independent closure. The direct X28 test additionally records fresh
challenge acknowledgement, a child-written completion record of 524,288
bytes per output stream, and exact ESRCH. X29 records a fresh challenge
response before the public `try_wait() == ()` and intended Rhai throw;
the wrong-message expectation is rejected, then independent controller,
fixture and watchdog readbacks establish closure. Nested intentionally
failing child-controller output in a passing full suite is not counted as
a top-level failure.

## Source, controls and review

Current fork parent is `8a497e3fe46647572dff90db11a6309a8740bbb5`.
The shared fixture is byte-identical at archive base
`d34858c2c84a65cb7950cb9f3719d58c4cd77ad8` and current HEAD,
SHA-256 `59a954b18d378220d387a86245a9df7a42d7ea05a8b36630bbb98046ce684cc6`.
The direct X28 function is byte-identical between the selected
`fa4248cd116b9470dde067c5f7e1e70adf38a652` source and current HEAD;
its extracted function hash is
`11c0fcf5157e2daac9a0fd18c4bc4ed6974802a2eb9806f4fc25ce4205e8ea98`.
The selected current Unix runtime is SHA-256
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`;
the optional lock is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
All selected original manifests still exist and verify. The older Linux
base `sys/net` suite was excluded because its Unix runtime hash differs.

Prior accepted Darwin X27 final-drop assertion RED is recorded in
`../darwin-child-drop-20261009/attempt-01.md`. The X28 direct-child
wrong-live-expectation RED, identity-checked failure cleanup and restored
GREEN are in `../darwin-drop-false-unchecked-20261009/attempt-06.md`.
The X29 missing-challenge false-green control and strengthened gate are
in `../x29-script-throw-20261007-9aec531ea61d42359544757b363f2422/proof.md`;
each selected current GREEN also executes the wrong-message control.
These controls calibrate the relevant assertions, while each native
GREEN supplies its own host/profile behavior; no new profile RED is
claimed. The X28 direct control does not claim to mutate the separate
shared-child probe or the `no_float` excluded direct path.

One read-only combined independent Standards/Spec review checked all
13 selected logs, nine distinct preserved manifests, source/profile
applicability, prior controls, cleanup, and scope limits. It passed
X27, shared X28 and X29 for all 13 rows, and direct X28 for 11 rows.
Original review inventory and verdict are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-lifecycle-reuse-review/`;
`SHA256SUMS` SHA-256 is
`fda93412d848ee0f8ef6af7af8f73f3c80d3f79b852b734f4ca163b219058cdd`,
review text SHA-256 is
`4936c8123839f8a48b524f69a502c0f9376cb6f973f9b7389c539bfcbc2bf6a9`.
The inventory names each original external evidence directory and its
manifest hash. No build, test, remote action or cleanup was needed for
this reuse; the original private build scopes were already retired.

Other host/feature/toolchain rows, native Windows, `no_index`, whole
Ticket 03/Package C/A–F and release remain open. This review does not
infer those from the 13 selected rows.
