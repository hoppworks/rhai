# Native Darwin Managed cancellation on deadline/output cap — 2026-11-30

Two current-source public `Engine`/registered `SysPackage` tests drive a real
managed leader, worker and leaf on native macOS. The existing re-exec fixture
waits for a native observer to read each member's kernel PID, parent, process
group and microsecond start identity before it writes or waits. A separate
sentinel and the test host are observed independently. `run` then meets a
six-second deadline or a 4,096-byte stdout cap. At API return all three
exact members and the group are absent (`ESRCH`); the host and unrelated
sentinel are live. The output case requires typed `ProcessCause::OutputLimit`
and exactly 4,096 captured bytes with the libtest prefix followed only by
`X`, with incomplete stdout and no timeout flag. The deadline case requires
either a successful report with `timed_out=true` and both fixture output
markers, or a typed `ProcessCause::Timeout` error; the recorded marker does
not distinguish which accepted branch occurred. Fixture cleanup and sentinel
reaping precede every contract assertion. A separate post-run host process
queried all 30 recorded member PIDs and ten managed groups with signal zero:
all returned `ESRCH` in the [readback](postrun-readback.txt).

Only `tests/sys_process.rs` changed for this package, SHA-256
`ebafacd50bf8b1d8afcb025d0e1fd0a8d06ea06e925e63750a1ed675cf2b32e0`.
The Unix source and Darwin shell fixture SHA-256 values were
`2f1af0fe0330e98ab7658dd4714731bd48803f15fd1f55f6497ebf26fbc672c8`
and `86400866ef47b0b5e519555a53adf4934d1946f0e1b27ac5a452144e9d3d577a`.
The [source comparison](source-archive-comparison.txt) lists the overlays
against the 515-file archive SHA-256
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
The optional `Cargo.sys-msrv.lock` was used as `Cargo.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Attempt 01 was a **pre-assertion runner preparation failure**. It built the
test target but composed `darwin_managed_run_output_closes_group_before_return`
instead of the actual `...output_limit...` selector. Cargo returned 0 for
zero selected tests; the checker rejected it and the outer runner exited 1.
No product or assertion result is inferred. Its original 20-entry
[manifest](attempt01-SHA256SUMS), SHA-256
`faca485a6d9cadba3596203b9df5b0f95916909d06e8a1a4f4c45947ac81dea5`,
and [scripts](attempt01-run.sh) preserve the cause. The exact own runtime
and empty session were removed. Before attempt 02, a static preflight
verified both exact test names, `--exact`, and all four selected feature
profiles against the source. Its new owned scope could not reuse the already
removed build; this is one documented correction, not a product retry.

Attempt 02 ran on Darwin arm64/kernel 27.2.0 with Rust/Cargo 1.77.2. The
base `testing-environ,sys` wrong-boundary controls returned two intended
Cargo 101 results only after live identity observation, API return and
exact fixture cleanup. Restored `testing-environ,sys` plus `sync`,
`unchecked`, and `sync,unchecked` profiles passed both selectors: eight
Cargo 0 results with one selected test each. The single base RED per
selector calibrates the same assertion in the additional profiles; no
separate profile RED is claimed. [Commands](commands.log) record the exact
source cwd, selectors and features before every invocation.
[Validation](validation.txt) checks statuses, markers, input/lock hashes,
runner result, scope cleanup and the post-run readback. The 44-entry
[original manifest](attempt02-SHA256SUMS), SHA-256
`d2abc24ea0ca97da337af5031909c9b46fcdebb0d9058ea2e1285b4e025a8740`,
validates at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-x34-managed-cancel/evidence/`.

The retained [run script](run.sh), [launcher](launch.sh) and
[post-run reader](postrun.py) used one 1,800-second scoped runner with an
absolute unique `TMPDIR` under `~/.local/share/agent-builds/rhai/` and
private Cargo home/target under `AGENT_RUNTIME_DIR`; two Cargo jobs shared
the build. Runner SHA-256 was
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
The outer runner exited zero and removed its exact owned runtime and empty
session after export. Original attempt 01 evidence is in the sibling
`attempt01/evidence/` directory under the same external proof root.

Independent read-only combined [Standards/Spec review](independent-review.md)
returned PASS/PASS with no concrete blocker. It validated both original
manifests, pre-trigger native identities, API-return group and host/sentinel
observations, post-cleanup REDs, eight selected GREENs, post-run ESRCH and
both scoped cleanup receipts. These are
eight named native Darwin X34 deadline/output rows, not other cancellation
faults, `no_index`/`no_float`, Windows, whole X34/Package C, Ticket 03 or
release acceptance.
