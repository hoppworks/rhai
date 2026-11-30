**PASS.** Both blockers are corrected in [proof.md](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/.scratch/all-tickets/posix-current-sync-unchecked-20261130/proof.md:56):

- The combined GREEN describes Sys `Io` for a missing file and Net `Denied` for a forbidden endpoint, matching [the test assertions](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/tests/combined_sys_net.rs:129).
- The lower `no_index` counts are attributed to additional cfg-excluded tests, including process cases.

The corrections add no unsupported acceptance claim. The proof retains its limits on macOS F19, process-specific paths, Windows, other feature gates, and release acceptance. No builds or tests were run.