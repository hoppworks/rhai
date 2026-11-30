## Standards: PASS

No blocking findings. The [candidate proof](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/.scratch/all-tickets/darwin-f22-20261130/proof.md) records the commands, native platform and toolchain, controls, readbacks, cleanup, and limits required by the project instructions.

All 35 entries in the original `SHA256SUMS` verified. The saved archive’s 515 non-`.scratch` entries match commit `0a6ce374929c805f86a90665080f34e93e81f4b4`, including file contents, modes and types. The private lock hash remained `0b18f344…adceff`; the recorded clean and restored input manifests are identical. The saved launcher specifies the 1,800-second outer bound, and the records report successful scoped execution and independent absence of the exact owned session after cleanup.

## Spec: PASS

No blocking findings for the stated scope. Each of the three private expectation mutations produced Cargo status 101, its distinct intended host-readback assertion, and a separate one-failed test result. The restored runs produced twelve successful top-level target results across the four feature profiles. The selected tests run Rhai scripts through the registered host package against real filesystem fixtures and use fresh `std::fs` readbacks and lexical-path checks.

**Accepted scope:** the three named native Darwin F22 cases—unrestricted absolute and sibling-relative symlinks, unrestricted symlink followed by parent resolution, and configured-root symlink followed by parent resolution—on Darwin arm64 with Rust/Cargo 1.77.2, under `testing-environ,sys,metadata` with base, `sync`, `unchecked`, and `sync,unchecked`.

**F19 is not accepted on macOS:** all four suites returned early after the filesystem rejected the non-UTF-8 fixture with `EILSEQ`, before the `NotUtf8` assertions. The earlier [Linux proof](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/.scratch/all-tickets/linux-filesystem-msrv-20261025/proof.md) remains applicable only at its own recorded source and lock binding; it does not establish the Darwin binding or expand that proof’s stated scope. Windows, other feature/toolchain rows, broader ticket acceptance and release gates remain open.

No files were modified, no builds or tests were run, and no VMs were accessed.