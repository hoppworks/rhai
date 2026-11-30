# Native POSIX Managed descendant fault under no_float — 2026-11-30

## Named acceptance candidate

The previously reviewed public Engine/registered `SysPackage` X34 test for
an injected non-consuming cleanup-wait failure now runs when `no_float` is
enabled. Its Rhai script uses integer `timeout: 6` in that mode and retains
`timeout: 6.0` in float builds. The real Managed leader, worker and leaf,
native pre-trigger parent/group/start identities, output cap, typed primary
`OutputLimit`, exact 4,096-byte prefix, secondary cleanup diagnostic, frozen
incomplete report, retained and retired owner, and exact group closure have
the same assertions as the prior
[`POSIX descendant fault proof`](../posix-managed-desc-fault-20261130/proof.md).
Only test `cfg` and the script's timeout literal selection changed.

The tested source is private-fork HEAD
`4bd7604735f95d18ddcb37a1b012b0a6b19da107` plus test-only
`src/packages/sys/process/unix.rs`, SHA-256
`4fc2c05f1294f08d4cb7f13d7828743c278b6631f8cedd7b9cecdc0ea2f6d0f7`.
The same 516-file current-source archive SHA-256
`612a7a61beee526904460a0a25ded8f1542a1b499859b825bcbd0267eadcbfa8`
ran on native Darwin arm64/kernel 27.2.0 and Workhorse Linux
x86_64/kernel 7.3.5 with Rust/Cargo 1.77.2. Each host copied the tracked
`Cargo.sys-msrv.lock` to `Cargo.lock`; its final SHA-256 remained
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Each host compiled and listed the exact selector under
`testing-environ,sys,no_float`. With
`RHAI_MANAGED_DESC_WRONG_EXPECTATION=1`, that profile returned Cargo 101
with a final one-test FAILED at the deliberately false worker-absence
assertion *after* exact cleanup. The restored selector returned Cargo 0 and
final one-test PASS in four profiles:

1. `testing-environ,sys` (affected float-path revalidation);
2. `testing-environ,sys,no_float`;
3. `testing-environ,sys,only_i32,no_float`;
4. `testing-environ,sys,net,sync,metadata,unchecked,no_float`.

The no-float RED calibrates the unchanged assertions across its three
no-float GREENs; separate REDs for every profile are not claimed. A separate
host process queried the exact child-written PIDs and their groups after
each Cargo result: **15 PIDs and five groups were `ESRCH` per host**. Linux
also recorded ten exact fixture-subreaper `waitpid` receipts for the adopted
workers and leaves. The fallback release did not participate in any case.

Original source archive/patch, scripts, commands, full logs, statuses,
per-case host readback, tool versions and cleanup receipts are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-desc-no-float-posix/`
for Darwin and
`/root/projects/rhai-dev-infra/verification-20261130-managed-desc-no-float-posix-linux-workhorse/`
for Linux. A byte-identical Linux mirror is under the Darwin proof root's
`linux-workhorse/` directory. The Linux 40-entry manifest SHA-256 is
`91fb14eea7c2cdf3f8bd8be59dcb64ac9e226219bde0da3bdf8e60ef98c32a51`;
the 83-entry Darwin-root manifest SHA-256 is
`2ca99b52d5f2987af813bcf8bd3b68ea7f5f8237a2f31757889be2cfeabbf3dc`.
The scoped runner SHA-256 matched at
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
Each host used one bounded 900-second runner with an absolute unique
`TMPDIR`, private Cargo home and target in `AGENT_RUNTIME_DIR`, two build
jobs and exported results; both outer runners exited 0 and removed only
their empty owned session directories. No reusable build remains.

Combined independent Standards/Spec review **passed** for the named feature
extension. It confirmed the integer/float literal selection, source/lock and
selector binding, intended RED, four GREENs, independent host readbacks and
Linux's ten exact adopted-child waits without another build. Earlier accepted
base/sync+unchecked POSIX proof remains at its
source binding. This package does not claim `no_index` descendant-fault
profiles, natural kernel wait faults, held-zombie boundary behavior, Windows
Jobs, whole X34, Package C, Ticket 03 or release acceptance.
