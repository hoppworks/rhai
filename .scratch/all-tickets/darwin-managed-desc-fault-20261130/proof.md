# Native Darwin Managed descendant cleanup-wait fault — 2026-11-30

## Accepted candidate and binding

The named `managed_output_limit_wait_fault_closes_leader_worker_and_leaf`
unit test runs a real Rhai script through `Engine` and registered `SysPackage`
with `ProcessScope::Managed`. The allowlisted test binary starts a leader,
worker and leaf through exact self-reexec selectors. Before the leader writes
8,192 output bytes, an independent observer reads all three kernel
`proc_pidinfo` identities twice and confirms parent chain, separate shared
process group, start times and non-zombie state. Only then does it acknowledge
the trigger. The fault hook injects a non-consuming cleanup wait failure after
the public 4,096-byte output limit, not a synthetic product result.

The tested source is private-fork HEAD
`fcff13b66a4abb44301692d446bb8b50be7c9611` plus the test-only
`src/packages/sys/process/unix.rs` change at SHA-256
`a72b1d11abcac933b0362f1d5f8fa81d5f7c252254f2692cf978b8285cadddc9`.
The 516-file curated archive SHA-256 is
`0ab856709a6c0dd2cb16a7d9c491fec6e30cf5629733e03443b58827c923ebca`.
`Cargo.sys-msrv.lock` was copied to `Cargo.lock` and stayed at
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The test ran on native Darwin arm64/kernel 27.2.0 with Rust/Cargo 1.77.2.

The saved `--list` includes the exact selector. With
`RHAI_MANAGED_DESC_WRONG_EXPECTATION=1`, the base-profile test returned Cargo
101 and final one-test FAILED at the deliberately false worker-absence
assertion *after* the real process report and exact cleanup checks. Restored
base `testing-environ,sys` and `testing-environ,sys,sync,unchecked` each
returned Cargo 0 and final one-test PASS. The `sync,unchecked` run uses the
same assertion-sensitive source; no separate RED for that profile is claimed.

Each passing inner case verifies typed primary `OutputLimit`, exact captured
4,096-byte prefix (libtest header followed only by `X`), incomplete stdout,
no timeout, the injected secondary cleanup diagnostic and an unchanged
published report after service cleanup. Custody remains retained at the API
return and retires after releasing the cleanup service. The real leader,
worker and leaf, as well as their group, reach `ESRCH` inside the controller.
The outer test independently reads the three child-written PID records,
observes their exact absence and confirms its fallback did not participate.
After each Cargo result, a separate Python host process queried all three
recorded PIDs and the group using signal zero: **nine PIDs and three groups
were `ESRCH`**. The control case also completes exact cleanup before its
intentional assertion failure.

Original archive, source patch, scripts, commands, full logs, statuses,
readbacks, tool versions and cleanup receipt are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-desc-wait-fault-darwin/attempt02/`.
Its 34-entry `SHA256SUMS` manifest is SHA-256
`f5fce9002ae7f04f3aee39bcb36bc740ee244d92acf31b2c224878aff3226a2c`.
The outer scoped runner exited 0; its 900-second bound, private Cargo home and
target under `AGENT_RUNTIME_DIR`, absolute unique `TMPDIR` and exported
results preceded removal of its empty owned session directory. The runner
SHA-256 was `25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

The preceding `attempt01` archive and three Cargo results remain preserved at
the parent proof path. Independent review passed its examined code but blocked
current-source acceptance after the teardown changed and because its assertion
did not check every known `X` byte. `attempt02` reran the affected RED, both
GREENs and host readbacks at the corrected source. The focused recheck of the
single combined Standards/Spec review is **PASS** for the named Darwin rows:
source, lock, feature and selector binding, exact output assertion, fail-safe
teardown, independent host readback and scoped cleanup were confirmed without
another build.

This is one native Darwin X34 descendant-fault slice. It does not claim Linux
descendant-fault behavior, natural kernel wait faults, Windows Jobs, the full
X34 matrix, Package C, Ticket 03 or release acceptance.
