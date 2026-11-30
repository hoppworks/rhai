# Native POSIX primary OutputLimit after kill refusal — 2026-11-30

The public Rhai `Engine` with registered `SysPackage` runs a real `/bin/sh`
child. In the new case the child records its PID, writes 1,025 stdout bytes
against a 1,024-byte cap, then waits on an owned FIFO. A test-only fault
refuses the first termination attempt. Public `run` returns within two seconds
with typed `ProcessCause::OutputLimit`, the exact 1,024-byte `x` prefix,
unavailable completion and an injected-refusal cleanup diagnostic. The owner
and real child remain live after package drop. The test releases its FIFO,
observes owner retirement and exact-PID `ESRCH`, and checks that the returned
cause and report did not change. An eight-second outer watchdog did not need
to release its fallback gate. The existing Timeout-primary refusal test runs
through the same changed helper and retains its own behavior.

Only `#[cfg(test)]` code in `src/packages/sys/process/unix.rs` changed.
Its SHA-256 is `2f1af0fe0330e98ab7658dd4714731bd48803f15fd1f55f6497ebf26fbc672c8`.
The unchanged integration test and Darwin fixture SHA-256 values are
`e0ee41daba58a1f20038edb1dbfb486c80d7ebe793ed83b576aefeff3a92b416`
and `86400866ef47b0b5e519555a53adf4934d1946f0e1b27ac5a452144e9d3d577a`.
The 515-file archive SHA-256 is
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`;
the [comparison](source-archive-comparison.txt) lists the only changed
archived files and the overlays. The optional `Cargo.sys-msrv.lock` was used
as `Cargo.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Native Darwin arm64/kernel 27.2.0 and Workhorse Linux x86_64/kernel 7.3.5
used Rust/Cargo 1.77.2. Each host ran the exact library selectors
`kill_refusal_returns_boundedly_and_retains_real_child_after_package_drop`
and `output_limit_survives_kill_refusal_and_retains_owner`. Two base-profile
`testing-environ,sys` wrong-cause controls returned intended Cargo 101 only
after the child/owner readback and reaping assertions; each selected test
failed on `deliberately wrong primary cause after secondary kill refusal`.
Restored base and combined
`testing-environ,sys,net,no_index,sync,metadata,unchecked` tests each
returned Cargo 0 and one selected test passed: four GREEN cases per host.
Base RED calibrates the assertions reused in combined; there is no separate
combined-profile RED claim. The [Darwin](darwin-commands.log) and
[Linux](linux-commands.log) command logs record the exact source cwd and
every invoked Cargo command before execution. [Saved validation](validation.txt)
checks statuses, assertion/readback markers, hashes and cleanup.

Each host used one `tools/run_scoped.py --timeout 1200` invocation with an
absolute unique owned `TMPDIR` under `~/.local/share/agent-builds/rhai/`,
private Cargo home/target under `AGENT_RUNTIME_DIR`, two Cargo jobs and an
explicit source cwd. The runner SHA-256 on both hosts was
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
The retained [test script](run.sh), [Darwin launcher](darwin-launch.sh) and
[Workhorse launcher](workhorse-launch.sh) match originals by hash. Both
runner statuses were zero and both exact owned scopes were removed after
proof export. Original Darwin logs and [manifest](darwin-SHA256SUMS) are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-primary-kill-fault/darwin/`;
Workhorse originals and [mirrored manifest](linux-SHA256SUMS) are at
`/root/projects/rhai-dev-infra/verification-20261130-primary-kill-fault/workhorse/`.
The Linux original is mirrored at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-primary-kill-fault/workhorse-mirror/`.
Original and mirrored Linux manifest SHA-256 both equal
`1ec4488794a042668d161784c10f7ec5a93bc0a216a50e64c5f7876d36c41078`;
Darwin's is
`582a1334ad5ccd541b7b33faeba910df1289af90f0068c470b45de7a7a687d16`.
Both manifests validate.

Independent read-only combined [Standards/Spec review](independent-review.md)
returned PASS/PASS with no actionable findings for this narrow native case.
It checked the source/test/lock and script hashes, original Darwin and
mirrored Linux manifests, saved commands and post-reaping RED/GREEN markers.
The fault is an
injected single termination refusal, not an independently occurring kernel
refusal. It does not close other cleanup faults, Windows, whole Package B,
Ticket 03 or release acceptance.
