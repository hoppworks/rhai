# Ticket 03 Package B: Linux unchecked pending-stdin BrokenPipe

**Status: named behavioral row accepted by combined independent Standards/Spec review on 2026-11-30.** This proves one native Linux x86_64, Rust/Cargo 1.77.2, `testing-environ,sys,unchecked` row for `spawn_retains_error_when_child_closes_stdin_with_unsent_input`. Package B and Ticket 03 remain open.

## Source and assertion

- Base source commit: `db0c4604dd5d631a98423e5c2b1d0ef2bf006c12`; the curated source archive is that base plus the exact test-only overlay at `../linux-x21-zero-cap-rhai-20261113/attempts/08/inputs/test-overlay.diff` (SHA-256 `20b2cf91fbcfdcb3744664c1d6cae064156cb1b52f3181b9c4751a3707f34bdf`). The archive already contains the overlaid test file and a separate resolved root `Cargo.lock`; its test-file SHA-256 `9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736` is therefore the candidate file, not the unmodified base file. Archive SHA-256 `7412fbf15e1bad49d811117eff67956bbda09b330b0c637c169c9ad6df71680e`; source manifest SHA-256 `70963e904bf38f161038c008daaafd6cd9255bf878200da4c0f8e6ebaee06512`.
- Test: `tests/sys_process.rs::spawn_retains_error_when_child_closes_stdin_with_unsent_input`; original test-file SHA-256 `9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736`.
- The same immutable source archive and manifest are retained at `../linux-x21-zero-cap-rhai-20261113/attempts/07/`; the attempt-specific mutation is `attempts/01-red/red-overlay.diff`.
- Resolved lock SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`; Cargo ran `--locked`. Both phases used Linux Workhorse x86_64, kernel `7.3.3-ogc1.1.fc45.x86_64`, Rust/Cargo 1.77.2, feature `testing-environ,sys,unchecked`, and the exact selector above.

## Expected RED and restored GREEN

The private RED overlay changes only the final typed-BrokenPipe expectation to the deliberately wrong expectation that the first wait returns unit. That assertion occurs after actual child record readback, full-pipe/open-fd readiness, the bounded wait, explicit kill, terminal wait, exact child reaping, group absence, host identity, sentinel identity and sentinel reaping. The RED log records the deliberate assertion and `test result: FAILED. 0 passed; 1 failed;`; it also records all those cleanup/readback markers.

The RED Cargo status was 101: the runner's explicit status-101 guard passed before it reached the later test-name output grep. The outer runner then returned 1 because that grep required `test <selector> ... FAILED` on the same line. With `--nocapture`, the fixture's detailed `eprintln!` separates the test name and libtest status; the exact line is absent, while the assertion diagnostic and failure summary are present. This is a result-parser failure, not a product failure. The control flow, diagnosis and original log are retained in `attempts/01-red/`; the RED was reused rather than rerun.

Attempt 02 validates the saved RED against source, test hash, lock, features, toolchain and cleanup markers, then runs only restored GREEN. GREEN passed exactly one test with zero failures. The original assertion requires a typed `ProcessCause::Io` for `write child stdin`, target equal to the spawned executable, and a nonempty OS message. The native log independently records child and group absence, unchanged live host and sentinel before sentinel cleanup, both output markers, and subsequent sentinel reaping. Its lock is byte-identical to the RED input; the source manifest verifies all 439 files after the run.

## Attempts and resource cleanup

- Attempt 01 (17:08:08–17:08:17 CET): compiled and executed the intended RED; stopped at the test-name parser after the valid status-101 assertion control. No GREEN was attempted in this runner.
- Attempt 02 preflight (17:12:20 CET): stopped before source extraction because the GREEN-only runner referenced the original runner under the wrong directory. The exact FileNotFoundError and correction are recorded under `attempts/02-green/runner-preflight-failure-01.txt` and `runner-preflight-failure-analysis.txt`; no Cargo command ran during this preflight.
- Corrected attempt 02 (17:13:14–17:13:23 CET): reused the saved RED, compiled and ran restored GREEN, verified source identity, then exited 0.

Both launched invocations used Workhorse `tools/run_scoped.py` with a 900-second bound and `CARGO_TARGET_DIR` under their private `AGENT_RUNTIME_DIR`. A retrospective command audit found both retained scripts omitted `CARGO_HOME`; `run_scoped.py` does not change Cargo's cache home, so dependency-cache isolation is unproven. The RED/GREEN, source, lock and lifecycle observations remain applicable; these runs do not prove private Cargo-cache cleanup. No shared/user Cargo cache was removed. Future invocations must set `CARGO_HOME="$AGENT_RUNTIME_DIR/cargo-home"` explicitly. The private runtimes were automatically removed; needed logs, lock snapshots, runner scripts and mutation diff were exported outside them. No Cargo/Rust process remained. The original two runner faults are kept distinct from the valid RED and passing GREEN.

The original 2026-11-13 reviewer launches failed with service error
`403 Daybreak isn't available for this model` before analysis. A later,
read-only combined Standards/Spec review inspected the saved raw receipts and
current-source applicability, and returned PASS for this named behavioral row.
Its original conclusion and precise limits are retained locally at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-linux-stdin-unchecked-review/independent-review.md`.
The selected test function and production Unix process prefix are byte-identical
to the reviewed old source; the Linux child fixture is unchanged, and the
current pinned optional lock matches the old resolved lock. A new build was
therefore not needed merely for a later commit ID. Cache-home isolation and
cleanup remain unproven. The logs establish full open pipe and close intent,
but do not independently observe fd 0 absent while the child is still live
(`fd0_absent_while_live=false`). No stronger custody or fd observation is claimed.
