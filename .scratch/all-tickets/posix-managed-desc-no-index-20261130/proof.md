# Native POSIX Managed descendant fault under no_index — 2026-11-30

## Named acceptance candidate

The previously reviewed public Engine/registered `SysPackage` X34 test for
an injected non-consuming cleanup-wait failure now exercises `no_index`.
That feature has no argument-array `run` overload. The fresh fixture host
writes a mode-0700 script in its owned temporary root; the script uses shell
`exec` to start the exact self-reexec leader selector without changing its
PID or process group. The public Rhai script calls the available scalar
`run(program, options)` overload with that wrapper path allowlisted. The
normal feature path retains its argument-array call. Both use the same
native leader/worker/leaf identities, output cap, typed primary error,
frozen report, retained then retired custody, exact member/group closure
and bounded fallback. No product runtime path changed.

The tested source is private-fork HEAD
`0a70d0a783269415e376f39c665bfb0674b6a60b` plus only the test-code
change in `src/packages/sys/process/unix.rs`, SHA-256
`9de1236c4c40a26e0df32bfddc28a99fe9f25a1fc6661c2fe22ea3917f936190`.
The same 516-file current-source archive SHA-256
`f2a3f0b5e2879365f4212c8d5a919c0aa5826b7e11ccb5b1469b6632ee79598b`
ran on native Darwin arm64/kernel 27.2.0 and Workhorse Linux
x86_64/kernel 7.3.5 with Rust/Cargo 1.77.2. Each host copied the tracked
`Cargo.sys-msrv.lock` to `Cargo.lock`; its final SHA-256 remained
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Each host compiled and listed the exact selector under
`testing-environ,sys,no_index`. With
`RHAI_MANAGED_DESC_WRONG_EXPECTATION=1`, that profile returned Cargo 101
with final one-test FAILED at the deliberately false worker-absence
assertion *after* exact cleanup. The restored selector returned Cargo 0 and
final one-test PASS in five profiles:

1. `testing-environ,sys` (affected normal-path revalidation);
2. `testing-environ,sys,no_index`;
3. `testing-environ,sys,no_index,no_float`;
4. `testing-environ,sys,no_index,sync,metadata`;
5. `testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float`.

The no-index RED calibrates unchanged assertions across its four no-index
GREENs; separate REDs for every profile are not claimed. A separate host
process queried the exact child-written PIDs and their groups after each
Cargo result: **18 PIDs and six groups were `ESRCH` per host**. Linux also
recorded 12 exact fixture-subreaper `waitpid` receipts for the adopted
workers and leaves. Each inner run verifies the exact 4,096-byte stdout
prefix (libtest header followed only by `X`), primary `OutputLimit`,
secondary cleanup diagnostic, frozen incomplete report, and retained then
retired owner. The outer fallback did not participate in any case.

Original source archive/patch, scripts, commands, full logs, statuses,
per-case host readback, tool versions and cleanup receipts are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-desc-no-index-posix/`
for Darwin and
`/root/projects/rhai-dev-infra/verification-20261130-managed-desc-no-index-posix-linux-workhorse/`
for Linux. A byte-identical Linux mirror is under the Darwin proof root's
`linux-workhorse/` directory. The Linux 43-entry manifest SHA-256 is
`4a7812d1beed7c0f713df5d78f72095f6c67c7bfc15eceb3e1cfbb40883ad5c8`;
the 89-entry Darwin-root manifest SHA-256 is
`a54a13babb2b83a6147aba5e6b753c3fa6ecb37f197434b3e10ed67a40014a84`.
The scoped runner SHA-256 matched at
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
Each host used one bounded 900-second runner with an absolute unique
`TMPDIR`, private Cargo home and target in `AGENT_RUNTIME_DIR`, two build
jobs and exported results; both outer runners exited 0 and removed only
their empty owned session directories. No reusable build remains.

Combined independent Standards/Spec review **passed** for the named feature
extension. It confirmed the owned quoted `exec` wrapper, public scalar API,
source/lock/selector binding, intended RED, five GREENs, independent host
readbacks, Linux exact waits and scoped cleanup without another build.
Earlier accepted POSIX base and `no_float` proofs remain at their
source bindings. This package does not claim natural kernel wait faults,
held-zombie boundary behavior, Windows Jobs, whole X34, Package C, Ticket 03
or release acceptance.
