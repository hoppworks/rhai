## Standards — PASS for these six rows

The follow-up cures the prior missing-control block for this scope. On each host, all three deliberately wrong post-cleanup expectations produced Cargo **101**, with the intended assertion panic and a final result of **0 passed / 1 failed**. After restoration, all six corresponding GREENs produced Cargo **0** and **1 passed / 0 failed**. Each log records the child and exact-PID `reap=ESRCH` readback.

The controls are meaningful but narrow: they invert the frozen cause comparison, the configure-pipe cause expectation, and the post-reap owner-retirement expectation. They do not individually test sensitivity of every report field.

The [prior review](/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-faults-darwin/replay/independent-review.md) remains part of the record: its original outer runners exited **1** because of the filtered-count checker error. Saved-result replay validated the six original Cargo results; it did not turn those runners into successful runs. Both **new follow-up** runners exited **0**.

## Spec — PASS for the stated fault paths

The tests exercise real Rhai `run` calls and children. Their assertions support bounded error return and the claimed post-cleanup effects:

- The wait-failure case compares the published cause **and report** with their snapshots after owner retirement and PID reaping.
- The pipe-setup case checks the captured configure-pipe cause and incomplete report after reaping.
- The kill-refusal case checks that the child and owner remain present after package drop, then checks retirement and reaping after release.

See [unix.rs](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/src/packages/sys/process/unix.rs:5145). The faults themselves are injected test seams; the evidence does not establish independently occurring kernel failures.

Both 33-entry evidence manifests verify, recorded source checks pass, and pre/post input hashes agree across hosts. The five source inputs match the current checkout; the recorded `Cargo.lock` matches the current `Cargo.sys-msrv.lock` that the runner copied into place. The archive hash matches the supplied SHA-256. Both records report Rust/Cargo 1.77.2 and removal of their exact session scopes.

The Linux evidence is a post-run **mirror**: its files verify locally, but I did not independently inspect the original Workhorse directory or its live cleanup state. These verdicts do not accept all of Package B, Windows, other feature profiles, real OS fault incidence, or release readiness. No Cargo tests, VM, or other sessions were run or operated for this review.