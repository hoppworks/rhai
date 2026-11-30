## Standards — PASS

No findings for the 12 additional rows. The recorded runs use bounded private scopes, meaningful assertion-only RED controls, restored GREENs, child readback, and exact-scope cleanup records, consistent with [AGENTS.md](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/AGENTS.md).

Across both hosts and both profiles, all 12 REDs recorded Cargo **101**, the intended assertion, and a final **0 passed / 1 failed** result. All 12 restored GREENs recorded Cargo **0** and **1 passed / 0 failed**. The logs include child and exact-PID `reap=ESRCH` readback. The controls test the three selected expectations; they do not independently establish sensitivity to every report field.

Both evidence manifests verify locally; pre- and post-input hashes match, and the recorded inputs match the current checkout, including `unix.rs` and the optional lock. Both outer runners recorded status **0** and absence of their exact owned scopes. The saved [live Workhorse readback](/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-faults-unchecked-darwin/remote-live-readback.txt) verifies the original manifest and scope absence; my direct file inspection was of the Linux mirror.

## Spec — PASS

No findings for the stated expansion: the three existing selectors on native Darwin arm64 and Linux x86_64, each with `testing-environ,sys,net,unchecked` and `testing-environ,sys,net,sync,unchecked`, using Rust/Cargo 1.77.2. This accepts **12 host/profile/selector rows**, in addition to the six base-profile rows accepted in the [baseline review](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/.scratch/all-tickets/posix-process-faults-20261130/independent-review.md).

The evidence supports the selected frozen-snapshot, pipe-setup cause and reaping, and bounded kill-refusal ownership behaviors through real public Rhai runs and child effects. The faults are injected seams; it does not establish that the kernel independently produced them.

Acceptance does not extend to other feature profiles, Windows, `no_float`, `no_index`, all Package B behavior, Ticket 03, or release completion. No files were modified, Cargo run, VM started, or other sessions operated during this review.

**Findings:** Standards 0; Spec 0.