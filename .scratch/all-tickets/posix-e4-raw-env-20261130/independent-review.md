**PASS — scoped POSIX E4 change package.**

## Standards

No actionable findings. The test keeps the environment mutation inside the existing child fixture, and the proof records the control, feature profiles, cleanup, and limitations. Review was read-only; no builds or tests were run.

## Spec

No blocking findings. In [tests/sys_env.rs](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/tests/sys_env.rs:113), the child independently reads and asserts the actual OS bytes `66 ff 6f` before a registered `SysPackage` is exercised through `Engine`. The scripts check that `env_var` returns unit and `env_vars` omits the entry. On both hosts, the deliberately wrong map assertion failed with its named marker and Cargo status 101; the restored assertion passed. The control demonstrates map-assertion sensitivity, not a separate wrong `env_var` expectation.

The [README wording](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/README.md:68) matches the implementation and documents the E4 behavior. Invalid-name omission is supported by the implementation but is not exercised by this fixture.

## Evidence applicability

The recorded evidence is applicable to these four POSIX E4 profiles. I checked all **45 Darwin** and **46 Linux** entries against their respective `SHA256SUMS`; none mismatched. Both records bind base `d34858c2`, archive `f4361396…`, overlay `d1ab960c…`, optional lock `0b18f344…`, and the current manifest, fixture helper, and product environment module hashes. Restored and follow-up input hashes agree. The recorded hosts are Darwin arm64 and Linux x86_64, both using Rust and Cargo 1.77.2.

Each initial runner returned 1 after RED 101 and base GREEN 0 because its parser expected child debug output that successful parent fixtures suppress. The follow-ups returned 0 and ran only the missing `sync`, `unchecked`, and `no_index,sync` profiles. All eight green logs show the exact E4 test passing; the fixture checks child completion and reaping and the requested parent keys and working directory. Recorded cleanup readbacks report the owned sessions absent. The commands and results are preserved in the [proof](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/.scratch/all-tickets/posix-e4-raw-env-20261130/proof.md).

The README and plan edits postdate the tested archive. They are documentation-only, so the existing executable evidence remains applicable, but it does **not** prove a run of the exact final documentation tree. This review does not establish Windows, APFS F19, complete Ticket 02/03, or release acceptance.