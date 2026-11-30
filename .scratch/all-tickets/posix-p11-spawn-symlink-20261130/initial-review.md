## Standards: BLOCK

The current P11 traceability map still names the old test selector at [docs/sys-package-plan.md:1603](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/docs/sys-package-plan.md:1603). Update it to `spawn_denies_outside_parent_and_symlink_escape_cwd_before_child_start`, so readers can locate and run the current test. Keep the old selector in historical proof records, where it identifies the test actually run.

No other actionable standards issue found in the test diff.

## Spec: PASS

The test exercises the public Engine with a configured root and an in-root symlink to the outside directory. It requires typed `Denied`, checks the sentinel and child-record absence, then runs a permitted child and verifies its recorded PID, successful exit and reaping. The absolute and parent-escape cases remain in the same route and are still asserted. See [tests/sys_process.rs:7704](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/tests/sys_process.rs:7704).

Both recorded REDs reached the intended symlink absence assertion after the denials, sentinel check and permitted-child readback; they were not compile, parser or setup failures. The six restored GREENs cover the named test on Darwin and Linux under the three specified feature profiles. The recorded test and Unix source snapshots match the current checkout hashes, and both hosts used the stated Rust/Cargo and optional lock versions.

Scope remains narrow: the evidence does not establish native Windows behavior, other cwd forms or the full P11/release matrix. Absent child-record files establish no observed fixture effect, not a census of transient processes. Cleanup failure paths were reviewed statically rather than exercised by these successful runs. This review did not run builds or tests.