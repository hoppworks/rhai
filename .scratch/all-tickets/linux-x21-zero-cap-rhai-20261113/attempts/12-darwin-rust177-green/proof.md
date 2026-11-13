# X21 zero-cap silent-output — native Darwin unchecked slice

**Status: provisional pending the combined independent Standards/Spec review.** This adds one native macOS feature row; it does not close X21, Ticket 03, or A–F.

## Contract and bound inputs

- Public path: `Engine` with `SysPackage`, executing `/bin/sh` through the Rhai `run` function.
- Test: `tests/sys_process.rs::zero_output_cap_reports_output_limit_with_an_empty_retained_prefix`.
- Source: base fork commit `db0c4604dd5d631a98423e5c2b1d0ef2bf006c12` plus the exact test-only overlay already present in the archived source. Test source SHA-256 `9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736`; overlay SHA-256 `20b2cf91fbcfdcb3744664c1d6cae064156cb1b52f3181b9c4751a3707f34bdf`.
- Source archive SHA-256 `7412fbf15e1bad49d811117eff67956bbda09b330b0c637c169c9ad6df71680e`; 439-file manifest SHA-256 `70963e904bf38f161038c008daaafd6cd9255bf878200da4c0f8e6ebaee06512`.
- Resolved `Cargo.lock` SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`; compile used `--locked`.
- Host: native Darwin arm64, macOS 27.2.0; Rust/Cargo 1.77.2; exact Cargo feature flags `testing-environ,sys,unchecked`; exact selector shown above. No `no_index` claim is made because this test is cfg-excluded there.

## RED and GREEN

Attempt 10 compiled the bound test target and executed the intentional RED. Its log SHA-256 is `03f91154626f39868b5624e800398f62e26d3512d8cd7ed300303e2198da7847`. The test recorded the child PID, read the child-written file, observed `kill(pid, 0) == -1` with `ESRCH`, and emitted `child_absent=true` before the deliberate wrong zero-cap assertion. The log includes the exact assertion message and `test result: FAILED. 0 passed; 1 failed; 0 ignored; ...`; the selected test was the only test run.

The attempt-10 runner used `set +e` around the intentionally failing command but had an active Bash `ERR` trap. The trap treated status 101 as fatal before the runner could save its RED status or continue to GREEN. This is an execution-control defect, not a product failure. Attempt 10 therefore supplies valid RED only; no GREEN is attributed to it.

Attempt 11 stopped before source extraction or Cargo because its prior-RED verifier used the wrong runner path. It changed no source and made no build. Its failure and cleanup are recorded in `../11-darwin-rust177-green/evidence/`.

Attempt 12 revalidated attempt-10 RED against the source revision, archive, manifest, overlay, test SHA, resolved lock, feature flags, selector, native OS/toolchain, assertion, child readback, and saved runner hash. It did not rerun RED. The restored GREEN used a fresh scoped build because attempt 10's `run_scoped.py` cleanup had removed its executable. Compile completed in 13.87 seconds; the exact selected test passed once in 0.16 seconds. The green log SHA-256 is `4067811ab8000b08dfc2496514e0fa865e9fe7aeb0a3733ddbe7df1128958d8a`.

GREEN independently recorded child absence for `none`, `stdout`, and `stderr`; the output-limit branches for stdout/stderr retained an empty prefix. The 439-file source manifest passed before compilation; all 438 non-lock source files remained unchanged afterward. The resolved lock is byte-identical to the bound input and the attempt's lock/log checksum manifest passes.

RED and GREEN were built in separate clean `AGENT_RUNTIME_DIR`s because the mandatory scoped cleanup retired the RED executable before GREEN could run. Their executable SHA-256 values are respectively `8632d0db494975a7be2c705884246a9562513a6127b78b8a296ab139455227d4` and `8f669d82a640a756a87405c3922cf2c2aa6348561d88dd4be39ca700a7163d96`; this proof does not claim byte-identical executables. The test source, source archive/overlay, lock, requested features, selector, assertion, host, and toolchain match. The deliberate wrong-expectation variable is set only for RED and unset for GREEN; the per-run temporary and runtime paths necessarily differ.

## Resource custody and limitations

Both build invocations used the repository's `tools/run_scoped.py` from Agent Skills commit `d6024420e9a829e97e1857ae3a853d832348c83f` (SHA-256 `25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`), with a 900-second bound. The absolute session directory under `~/.local/share/agent-builds/rhai/` was passed as outer `TMPDIR`; `CARGO_HOME` and `CARGO_TARGET_DIR` were inside `AGENT_RUNTIME_DIR`. The scoped runtime and its private caches were removed automatically. Each exact outer session was checked empty and retired with `rmdir`; no shared Cargo cache or unrelated process was changed.

The plan cites `.scratch/all-tickets/darwin-x21-cap-20261008/attempt-01/proof.md` for earlier Darwin zero-cap rows. That file was not present in either the active worktree or `/Users/hoppworks/projects/rhai` when checked on 2026-11-13. This addendum preserves the plan's prior accepted status without reconstructing or extending those missing artifacts.

Evidence files for RED are under `../10-darwin-rust177/evidence/`; GREEN, scoped cleanup, capacity, invocation, and hash inventory are under this proof's `evidence/` directory.
