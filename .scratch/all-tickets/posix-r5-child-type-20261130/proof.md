# Public Child type name on native POSIX (2026-11-30)

Status: the combined independent Standards and Spec review, followed by a
focused correction review, accepts **six exact R5 host/profile rows**. The
public Rhai `type_of(child)` is `"Child"` after `spawn` through the registered
SysPackage on native Darwin arm64 and Workhorse Linux x86_64 at Rust/Cargo
1.77.2, each under:

- `testing-environ,sys,net,no_index,sync,metadata`;
- `testing-environ,sys`;
- `testing-environ,sys,only_i32,no_float`.

The new `tests/sys_process.rs::spawned_child_has_public_type_name_and_is_reaped`
keeps the public Child handle in a Rhai Scope. It evaluates a real `/bin/sh`
child with a host-selected private record path; the child writes its PID.
The test compares that record with the public `child.id`, checks successful
exit and independent `ESRCH` after a bounded public wait, then checks the
literal type name. The normal wait is five seconds; on timeout the test
requests public `kill`, makes one more bounded five-second wait and fails
with the PID, child record and cleanup result. Under `no_float` it selects
the integer-seconds overload. The timeout branch was **not** exercised by
these successful runs.

## Final source-bound execution

The valid final originals are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-child-type-r5/darwin-attempt03/`
and its `workhorse-attempt02/` sibling. Both hosts reused the corrected
immutable archive SHA-256
`cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`
from fork source `bab7fe85525b7f6ab78771f2ce1a94c979d0895e` and overlaid
the same new-test snapshot SHA-256
`a50935618888e47d9474703d2079329c23484eacd657f84ec8e6d2db05c3b423`.
The product, manifest and other test inputs match the current fork; only this
new test differs from the archive. Both used the optional lock SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`,
unchanged after execution.

Each host first changed only the final type assertion in its private source
copy from `Child` to `WrongChild`. The combined-profile Cargo command exited
101 at `public type_of(Child)` after the matching child PID and reaping
observations; libtest reported one failed test. Exact snapshot restoration
preceded three targeted GREENs per host. Every restored command exited 0
with one passed test, `kind=Child`, equal public/child-written PID and
`reaped=true`. The combined-profile RED calibrates the identical type
assertion in the base and integer-profile GREENs; no separate RED in those
two profiles is claimed. The earlier broad process suites predate the test
and are not used as its GREEN evidence.

Each native invocation used an absolute unique `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, `tools/run_scoped.py --timeout 1200`,
two Cargo jobs and private source, Cargo home and target under
`AGENT_RUNTIME_DIR`. Both runner statuses are zero. The original logs,
source/lock/host manifests and statuses were exported outside the runtime.
Both `SHA256SUMS` validate; the Workhorse packet is a verified mirror of its
original under `/root/projects/rhai-dev-infra/`. Each exact private runtime
and empty session scope was retired and read back absent. No foreign build
or process was changed. The sampled wall time and model cost are unavailable;
no duration or cost total is inferred.

## Review and causes

The first Darwin attempt (`darwin/`) stopped before testing with Rust E0277
because the new diagnostic formatted an immutable-string deref wrapper with
`Display`. It is a compile failure, **not** an assertion RED or product result.
The corrected Darwin attempt02 and first Workhorse run passed the behavioral
rows, but their combined review BLOCKED the unbounded `child.wait()` in the
new test. Both packets remain in the evidence tree as history. A focused
test-only correction retained the Child in Scope, added the bounded wait and
bounded cancellation path, and reran only the changed R5 test. The focused
independent review reports **Standards PASS / Spec PASS in all six final
rows**, with no additional affected rerun required; original review and
follow-up are retained at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-child-type-r5/review-final.md`
and `focused-review-final.md` (focused review SHA-256
`5d7346232d4cb37d073dfb0b5dc58ec49b0ac20ae6dea896ef42a9c130160ad7`).

This closes only the named Unix R5 rows. Native Windows, other features,
whole Ticket 03/06, Packages B/C/D/F and release remain open.
