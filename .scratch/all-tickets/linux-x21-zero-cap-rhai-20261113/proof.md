# X21 Linux zero-cap silent-output evidence

**Status at creation: provisional.** The later independent review and clean
integration are recorded in [integration-20261129.md](integration-20261129.md).
This evidence covers the previously missing native Linux x86_64 zero-cap
silent-output branch of X21 on nine feature rows. It does not close the
remaining X21 rows, Ticket 03, or A–F.

## Bound source and environment

- Base fork commit: `db0c4604dd5d631a98423e5c2b1d0ef2bf006c12`. The tested source archive is that curated base plus the exact test-only change in `attempts/08/inputs/test-overlay.diff` (SHA-256 `20b2cf91fbcfdcb3744664c1d6cae064156cb1b52f3181b9c4751a3707f34bdf`); the archive already contains the overlaid `tests/sys_process.rs` and the separately resolved root `Cargo.lock`. The test-file overlay is byte-identical to the candidate branch change in `tests/sys_process.rs`; the later integration removes only its proof-only environment hook and state, as described in `integration-20261129.md`.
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

## Attempt 06: additional checked feature rows

One bounded Workhorse `run_scoped.py` invocation ran the same selector under four additional rows. Each compile, intentional RED and restored GREEN used the same source archive, test SHA, Rust/Cargo 1.77.2, and resolved lock as the base-profile proof. All four resolved lock files are byte-identical to the base lock; each saved lock diff is empty.

| Features | RED | GREEN | Independent child absence |
|---|---|---|---|
| `testing-environ,sys,sync` | status 101; deliberate assertion and exact failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,metadata,serde` | status 101; deliberate assertion and exact failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,net,sync,metadata,serde` | status 101; deliberate assertion and exact failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,f32_float` | status 101; deliberate assertion and exact failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |

The RED assertion runs after the child record readback and direct-child `ESRCH` check. GREEN independently records and confirms child absence for each of the three stream modes. All 16 log and resolved-lock files match the runner's saved SHA-256 manifest. The 439-file source manifest was verified before execution; post-build verification found the 438 non-lock source files unchanged. Attempt 06 ran from 2026-11-13 16:53:40 to 16:54:18 CET, within its 900-second bound. Build outputs were inside the runner's private `AGENT_RUNTIME_DIR` and were automatically cleaned; logs, lock snapshots, runner, manifest and Cargo metadata were exported under `attempts/06/`.

## Attempt 07: no-float and unchecked rows

One bounded Workhorse `run_scoped.py` invocation covered the four explicit `no_float` and `unchecked` gaps from the process-options proof, including their `sync` combinations. All profiles use the same source archive, test SHA, Rust/Cargo 1.77.2 and resolved lock SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`; all saved feature locks are byte-identical and their lock diffs are empty.

| Features | RED | GREEN | Independent child absence |
|---|---|---|---|
| `testing-environ,sys,no_float` | status 101; deliberate assertion and exact failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,sync,no_float` | status 101; deliberate assertion and exact failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,unchecked` | status 101; deliberate assertion and exact failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,sync,unchecked` | status 101; deliberate assertion and exact failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |

The runner's SHA-256 manifest verifies all 16 logs and resolved locks. It verified the 439-file source manifest before execution and confirmed that the 438 non-lock files remained unchanged. Attempt 07 ran from 2026-11-13 17:02:02 to 17:02:33 CET under its 900-second bound; its private build output was automatically cleaned after logs and locks were exported to `attempts/07/`. The exact test is compiled out under `no_index` by its source `cfg`, so this evidence makes no `no_index` claim. A local script-generation guard initially found two archive-path occurrences instead of the assumed one; it stopped before upload or runner launch, the count was corrected, and no build or test ran during that preparation error.

## Attempt 08: same nine rows on Rust/Cargo 1.93.0

One bounded Workhorse `run_scoped.py` invocation reran the same nine feature rows on Rust/Cargo 1.93.0, since the X21 matrix still has other toolchains open. The tested source is base commit `db0c4604dd5d631a98423e5c2b1d0ef2bf006c12` plus the test-only overlay: the archive already includes that overlaid test file, and its SHA `9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736` matches the committed candidate. Exact comparison against the 439-entry curated manifest found no other source difference from the base; the missing root `Cargo.lock` is separately resolved and bound. Source archive SHA `7412fbf15e1bad49d811117eff67956bbda09b330b0c637c169c9ad6df71680e`, source manifest SHA `70963e904bf38f161038c008daaafd6cd9255bf878200da4c0f8e6ebaee06512`, test overlay SHA `20b2cf91fbcfdcb3744664c1d6cae064156cb1b52f3181b9c4751a3707f34bdf`, runner SHA `eac4c1ff98c655ffd430513130c1dba8d92dc8e9e0bc57350b990fcdae382248`, Cargo metadata SHA `b9604b2780a5649470efcf59ee871797f2536ee6960f47c055fb835029e6702e`, and resolved lock SHA `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff` match the exported attempt inputs. The platform was Workhorse Linux x86_64, kernel `7.3.3-ogc1.1.fc45.x86_64`; the run started at 2026-11-13 17:17:46 and finished at 17:18:56 CET under a 900-second bound.

| Features | RED | GREEN | Independent child absence |
|---|---|---|---|
| `testing-environ,sys` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,sync` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,metadata,serde` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,net,sync,metadata,serde` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,f32_float` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,no_float` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,sync,no_float` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,unchecked` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |
| `testing-environ,sys,sync,unchecked` | status 101; deliberate assertion and failed-test summary | 1 passed, 0 failed | `none`, `stdout`, `stderr` |

For every profile, `run-meta.txt` records the expected RED assertion match, status 101, failed test, and prior child reaping; GREEN records status 0, one passed test, and child absence for all three stream modes. All nine resolved locks match initial lock SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`; each lock diff is empty. The copied 36-log/lock SHA-256 inventory and all nine profile summaries were independently checked against the local evidence. The 439-entry source manifest was checked before execution and the runner reported all 438 non-lock source files unchanged afterward. Inputs, logs and resolved locks are retained under `attempts/08/`; the private `AGENT_RUNTIME_DIR` build output was cleaned by the scoped runner. The exact test remains cfg-excluded under `no_index`. These Rust 1.93.0 rows are provisional with the entire X21 packet until its combined Standards/Spec review passes.

## Attempt 09: same nine rows on LLLM Bazzite 44 / Rust 1.96.0

One bounded LLLM `run_scoped.py` invocation ran the same nine feature rows recorded above on native Linux x86_64, Bazzite `44.20260825.0`, kernel `7.2.0-ogc6.1.fc44.x86_64`, Rust/Cargo 1.96.0. The source is the same curated base-plus-test-overlay archive and lock; attempt-specific source archive, manifest, test, overlay, runner and initial-lock hashes are recorded in `attempts/09-lllm-rust196/evidence/run-meta.txt`. The archive and manifest are reused by reference from attempt 08 rather than duplicated in this proof folder. The run started at 2026-11-13 17:36:49 and finished at 17:38:03 CET under its 900-second bound.

For each of the nine rows, the intended wrong expectation returned Cargo status 101 after the child-absence readback, matched the deliberate assertion and produced one failed test. Restored GREEN returned 0, passed the exact test once, and independently observed child absence for `none`, `stdout` and `stderr`. All nine resolved locks match SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`; lock diffs are empty. The copied 36-log/lock checksum inventory and all nine profile summaries were checked locally. The 439-file source manifest verified before the test, and the runner verified all 438 non-lock files unchanged afterward.

Unlike attempts 05–08, attempt 09 explicitly set both `CARGO_HOME` and `CARGO_TARGET_DIR` below its private `AGENT_RUNTIME_DIR`, and disabled Python bytecode output. The pre-run capacity record shows 823,272,022,016 bytes available on `/var/home`, 116,200,132,608 bytes available memory, low load, no existing Cargo/Rustc build, and a provisional 20 GiB peak estimate (not a hard cap); a foreign Flutter/Dart task was active and left untouched. Crates.io's index was reachable. The private runtime disappeared at runner exit, and the exact outer session was removed only after local export and verification. GNU tar emitted nonfatal ignored Apple provenance-xattr warnings; the source manifest passed both checks. The post-run process inspection found a separate Cargo/Rustc group without this session's environment, working directory or open files; it started after the recorded completion and was left untouched. Cleanup evidence is in `attempts/09-lllm-rust196/evidence/`.

Attempt 09 adds a native Bazzite/toolchain row only; the exact test remains excluded under `no_index`. It is provisional with the full X21 packet until combined Standards/Spec review passes.

## Attempt history

Attempts 01–03 stopped before the assertion: the first source slice omitted Cargo-declared examples; the second used an unnecessary `--locked` flag before resolving the complete target graph; the third reached Rust compilation and found a test-only temporary-borrow error, fixed by retaining the returned string guards. Attempt 04 compiled and produced valid expected RED, but an `ERR` trap intercepted the intentional 101 before GREEN. The saved RED was replayed against the final source and lock, avoiding a duplicate RED; attempt 05 then compiled and ran GREEN. Attempt 06 added four checked feature rows; attempt 07 added four `no_float`/`unchecked` rows. Its local script-generation count guard stopped before execution and was corrected. Exact runner logs and failure causes are retained under `attempts/`.

Each Cargo compile ran through Workhorse `tools/run_scoped.py` with a 900-second bound, `CARGO_TARGET_DIR` inside its private `AGENT_RUNTIME_DIR`, and exported logs/locks outside that runtime before automatic cleanup. A retrospective command audit found the retained attempt 05–08 runners set `CARGO_TARGET_DIR` but omit `CARGO_HOME`; attempt 04's invocation record does not establish a private Cargo home either. The scoped runner redirects temporary directories but does not itself change Cargo's cache home, so dependency-cache isolation is unproven for these invocations. Their source, lock, assertion, test-result and OS-readback evidence remains applicable; these runs do not prove private Cargo-cache cleanup. No shared/user Cargo cache was removed. Future invocations must set `CARGO_HOME="$AGENT_RUNTIME_DIR/cargo-home"` explicitly.

No owned private build runtime or Cargo/Rust process remained after the final run.

At the time of the 2026-11-13 packet, the required combined independent Standards/Spec review was pending. Reviewer launches failed before starting with service error `403 Daybreak isn't available for this model` for the configured Expert model and the user's preferred Terra model. No conclusion was obtained then; the completed 2026-11-29 review and its precise scope are in `integration-20261129.md`.

## Attempt 10/12: native Darwin 1.77.2 unchecked row

The native Darwin arm64/macOS 27.2.0 `testing-environ,sys,unchecked` zero-cap row now has bound RED and restored GREEN evidence. Attempt 10's deliberate assertion failed with status 101 only after child record readback and `ESRCH`; its runner ERR trap then stopped before validation. Attempt 12 reused that RED after checking its bindings and ran only GREEN, which passed 1/1 and independently reaped children in `none`, `stdout`, and `stderr`. Source, overlay, manifest, lock, toolchain, exact assertion, binary hashes, and the separate-scope limitation are documented in [the Darwin proof](attempts/12-darwin-rust177-green/proof.md). The named behavior later passed independent review on 2026-11-29; broader X21 remains open (see `integration-20261129.md`).
