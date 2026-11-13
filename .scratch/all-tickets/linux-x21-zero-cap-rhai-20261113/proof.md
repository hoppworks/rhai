# X21 Linux zero-cap silent-output evidence

**Status: provisional; combined independent review is still pending.** This evidence covers only the previously missing native Linux x86_64 zero-cap silent-output branch of X21. It does not close the remaining X21 rows, Ticket 03, or A–F.

## Bound source and environment

- Fork source commit: `db0c4604dd5d631a98423e5c2b1d0ef2bf006c12`.
- Public test: `tests/sys_process.rs::zero_output_cap_reports_output_limit_with_an_empty_retained_prefix`; source SHA-256 `9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736`.
- Platform: Workhorse, Linux x86_64, kernel `7.3.3-ogc1.1.fc45.x86_64`; Rust/Cargo `1.77.2`.
- Features and selector: `testing-environ,sys`; exact selector `zero_output_cap_reports_output_limit_with_an_empty_retained_prefix`.
- The source manifest contains 439 files, including all 118 Cargo metadata targets. Archive SHA-256 `7412fbf15e1bad49d811117eff67956bbda09b330b0c637c169c9ad6df71680e`; manifest SHA-256 `70963e904bf38f161038c008daaafd6cd9255bf878200da4c0f8e6ebaee06512`.
- `Cargo.msrv.lock` input SHA-256 `b137b249846d9ec0efd0f30c900ad968468f0773182f3f01f11e647beceac275`. Cargo 1.77.2 resolved the complete `testing-environ,sys` target graph to lock SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`; the 598-line diff is retained in attempt 04. GREEN compiled and ran with that resolved lock under `--locked`.

## RED and GREEN applicability

`attempts/04-red/red-replay.json` validates the saved RED trace against the GREEN source, lock, features, toolchain, selector, and assertion. Only the deliberate control environment differs: RED sets `RHAI_X21_ZERO_CAP_WRONG_EXPECTATION=none`; GREEN leaves it unset.

- RED returned Cargo status 101 on the deliberately wrong assertion. The exact `FAILED` test line and failure summary are present in `attempts/04-red/zero-cap-red.log`. Before the deliberate assertion, the test read the child record, required `kill(pid, 0) == -1` with `ESRCH`, and emitted `child_absent=true`.
- GREEN returned 0 with one exact test passed. `attempts/05-green/zero-cap-green.log` records independent `child_absent=true` markers for `none`, `stdout`, and `stderr`.
- Both runs bind to test SHA-256 `9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736` and resolved lock SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

## Attempt history

Attempts 01–03 stopped before the assertion: the first source slice omitted Cargo-declared examples; the second used an unnecessary `--locked` flag before resolving the complete target graph; the third reached Rust compilation and found a test-only temporary-borrow error, fixed by retaining the returned string guards. Attempt 04 compiled and produced valid expected RED, but an `ERR` trap intercepted the intentional 101 before GREEN. The saved RED was replayed against the final source and lock, avoiding a duplicate RED; attempt 05 then compiled and ran GREEN. Exact runner logs and failure causes are retained under `attempts/`.

Each Cargo compile ran through Workhorse `tools/run_scoped.py` with a 900-second bound, `CARGO_TARGET_DIR` inside its private `AGENT_RUNTIME_DIR`, and exported logs/locks outside that runtime before automatic cleanup. No runtime or Cargo/Rust process remained after the final run.

The two required Expert subagent launches failed before starting with service error `403 Daybreak isn't available for this model` (configured Expert model and the user's preferred Terra model). No independent review conclusion was obtained; keep this criterion provisional until a combined Standards/Spec review can run.
