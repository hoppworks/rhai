## Standards — PASS

No findings for the eight reviewed rows. The saved runs use private bounded scopes, assertion-only failing controls, restored sources, child and exact-PID readbacks, and recorded exact-scope cleanup, consistent with [AGENTS.md](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/AGENTS.md).

Both evidence manifests verified locally. The recorded pre- and post-run input hashes agree and match the selected current source files and optional lock. Both source checks passed, both outer runners recorded status **0**, and both cleanup records report their exact scopes absent. Rust and Cargo were **1.77.2** on both hosts.

## Spec — PASS for the eight specified rows

No findings within the requested expansion:

| Profile, including `testing-environ,sys,net` | Selectors per host | Hosts |
|---|---:|---|
| `only_i32,no_float` | Pipe-setup failure: 1 | Darwin arm64 and Linux x86_64 |
| `f32_float,metadata,serde` | Frozen snapshot, pipe setup, kill refusal: 3 | Darwin arm64 and Linux x86_64 |

For every row, the saved RED status and log show Cargo **101**, the intended deliberate assertion, and a final **0 passed / 1 failed**. Every restored GREEN shows Cargo **0** and **1 passed / 0 failed**. Each includes a child marker and exact-PID `reap=ESRCH` readback. The controls establish sensitivity to the three selected expectations, not every report field.

The tests use injected fault seams with public Rhai `run` calls and real children; they do not show independently occurring kernel faults. The PID readback establishes absence at that point, not independently which actor reaped the child. The other two selectors are cfg-excluded under `no_float`. These verdicts do not cover all Package B behavior, Windows, `no_index`, Ticket 03, or release readiness.

The Linux files inspected were the [local mirror](/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-fault-numeric-linux-mirror/SHA256SUMS). The saved [live readback](/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-fault-numeric-darwin/remote-live-readback.txt) records verification of the Workhorse original manifest and exact scope absence; this review did not directly inspect the remote host. The archive hash is recorded and enforced by the saved runner; the archive itself was not independently rehashed in this review.

**Findings:** Standards 0; Spec 0. The two axes were assessed in this review; an attempt to start a separate review agent failed. No files were modified, Cargo run, VM started, or other sessions operated.