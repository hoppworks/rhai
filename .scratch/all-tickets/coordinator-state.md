# Current Rhai implementation state

## Update — 2026-11-30

- Native Darwin 1.77.2 X21: cap+1 `unchecked` and same-step
  overflow/deadline DirectChild/Managed in base and `sync` accepted with
  RED/GREEN and combined reviews. Proofs: `darwin-x21-cap1-unchecked-20261130/`,
  `darwin-x21-overlap-20261130/`, `darwin-x21-overlap-sync-20261130/`.
- Linux 1.77.2 `unchecked` pending-stdin BrokenPipe is accepted by reuse and
  combined review. Cache custody and live fd-0 absence remain unproven; see
  `linux-spawn-stdin-unchecked-20261113/proof.md`.
- Next: continue uncovered Unix/process and Windows source criteria. Full
  X21/Ticket 03 remain open; retain accepted evidence.

## Update — 2026-11-29

- The X21 zero-cap candidate received an independent Standards/Spec review.
  Its named Linux and Darwin behavioral rows are supported at the exact
  profiles in `linux-x21-zero-cap-rhai-20261113/integration-20261129.md`;
  X21 and Ticket 03 remain open. The integrated test removes the proof-only
  environment hook. Current-source native macOS GREEN and exact child ESRCH
  readback passed with a private Cargo home and target.
- The X19/X34 group-changing-leader timeout has one reviewed native macOS
  27.2.1 row at `darwin-x34-group-escape-20261129/proof.md`.
- Continue the open ticket and release criteria using the current crosswalk in
  `docs/sys-package-plan.md`. The Windows CWD candidate remains in its foreign
  worktree; no shared Windows VM was touched by this update. Push only to the
  authorized `hoppworks/rhai` fork, never public upstream.

## Historical 2026-11-13 snapshot (retained, not current instructions)

## Next action
- Native Darwin arm64/macOS 27.2.0, Rust/Cargo 1.77.2 now has a bound X21 zero-cap RED/GREEN slice for testing-environ,sys,unchecked. Attempt 10 produced the valid deliberate RED after child ESRCH; attempt 12 reused it and passed GREEN 1/1 with child reaping in none/stdout/stderr. Separate executable hashes and full binding are documented; the slice remains provisional.
- A combined Standards/Spec review has no result: fresh Terra and Sol reviewers failed before analysis with Daybreak 403. Do not retry those routes without an availability change. X21 and Package B stay provisional.
- The next adjacent X21 feature gap is the native Darwin sync+unchecked row; do not start another macOS build in this batch. When work resumes, first check the current crosswalk and machine capacity, reuse the attempt-08 archive/overlay/lock where applicable, and do not repeat valid RED evidence.
- Push or merge only after the combined review passes, to fork main only; never write upstream.
- Current rules read from project AGENTS.md and active installed agent-tooling manifest: mattpocock-skills 4ae2317ddb22b046e26455e4f9c9b3aaaf62212d, impeccable e89e3ada3e875a89ac2c5d33d11e65ebef6fe285. The legacy central repository says its former skill distribution is retired. ~/.agents/AGENTS.md is absent.

## Mode and boundaries
- Autonomous implementation of the user's all-tickets goal remains active. Rust is the product language. Use real OS behavior, public Engine/script paths, independent readback, assertion sensitivity, bounded cleanup, exact source/lock/features/toolchain binding, and one combined review per coherent package.
- Push/integrate only to `https://github.com/hoppworks/rhai.git` `main`, never public upstream. Commit author and committer exactly lowercase `hoppworks`, configured email, no coauthors. User explicitly authorized fork-main integration and branch cleanup; preserve foreign work.
- Do not touch the shared Windows quality VM. The dedicated CWD VM was shut down untouched after its RhaiTest login showed an expired-password gate; its candidate stays open in sibling worktree `rhai-windows-cwd-20261113`.

## Current progress
- X21 zero-cap silent-output candidate: Workhorse Linux x86_64, Rust/Cargo 1.77.2 and 1.93.0, plus native LLLM/Bazzite 44 x86_64 Rust/Cargo 1.96.0; each has the same nine feature rows with bound RED/GREEN, identical resolved locks and independent child-reap evidence.
- Native Darwin arm64/macOS 27.2.0, Rust/Cargo 1.77.2 now adds X21 `testing-environ,sys,unchecked`: RED status 101 after child ESRCH and deliberate assertion; restored GREEN 1/1 with none/stdout/stderr child reaping. The combined review remains pending. The older proof path cited by the plan was absent in both available checkouts when checked.
- Attempt 09 verified all 36 log/lock files, nine profile summaries and source identity; evidence is under `.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/attempts/09-lllm-rust196/`. The exact test is cfg-excluded under `no_index`. All new Linux rows remain provisional pending combined review.
- Package B: `spawn_retains_error_when_child_closes_stdin_with_unsent_input` has Linux x86_64/Rust1.77.2 `testing-environ,sys,unchecked` RED/GREEN. RED status101 passed cleanup before an adjacent-line parser failure; its trace was reused. A green-only runner first missed the saved runner input path before Cargo, then corrected and passed. Proof: `.scratch/all-tickets/linux-spawn-stdin-unchecked-20261113/proof.md`; provisional pending review.
- X21 and Package B RED/GREEN bind to base commit `db0c4604…` plus the exact test-only overlay (test SHA-256 `9916b6f9…`), and resolved lock SHA-256 `0b18f344…`. Attempt 09 used `CARGO_HOME` and target under its runtime, verified all evidence, exported proofs and removed its exact remote session. The post-run process check found a separate Cargo/Rustc group without this session's environment or file use; it was left untouched. Proof: `.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/proof.md` and `attempts/`.
- Full Cargo target inventory required 29 additional entrypoint sources in the compact snapshot (439 files/118 targets). Cargo 1.77.2 resolved from baseline `Cargo.msrv.lock` during no-run compile; the resolved lock and 598-line diff are retained. Final GREEN compiled with that resolved lock `--locked`.
- Attempt history: 01 incomplete curated source; 02 agent-added `--locked` blocked Cargo resolution; 03 exposed a test-only E0716; 04 valid RED but `ERR` trap aborted before GREEN; 05 replayed the bound RED trace and ran GREEN; 06 added four checked rows; 07 added four `no_float`/`unchecked` rows. A local path-count guard stopped 07 before launch and was corrected. Root causes/evidence remain distinct under the X21 proof folder.
- Fresh Expert, Standards, and Spec reviewer launches with configured Sol and preferred Terra failed before execution with service 403 `Daybreak isn't available for this model`; no independent conclusion. No review criterion is closed.
- Resource audit: X21 runners 05–08 and Ticket 03 runners 01–02 set `CARGO_TARGET_DIR` under `AGENT_RUNTIME_DIR` but omit `CARGO_HOME`; attempt 04 does not record it. Their behavioral/source/lock evidence remains valid, but package-cache isolation is unproven. Attempt 09 fixes the path. No shared/user `.cargo` data was removed; future runs must set `CARGO_HOME="$AGENT_RUNTIME_DIR/cargo-home"`.
- X30 has combined-review PASS for Linux x86_64/Bazzite 44, Rust/Cargo 1.77.2, `testing-environ,sys,unchecked`; details at `.scratch/all-tickets/linux-x30-unchecked-20261029/`. Existing platform/profile slices and remaining gaps are in `docs/sys-package-plan.md`.

## Completion and retained history
- All A–F, Ticket 03, release, remaining P/E/F/X/R rows, and the Windows CWD criterion stay open until their own applicable proof, review, integration, and cleanup. Production release approval remains separate.
- The detailed pre-compaction history is `.scratch/all-tickets/coordinator-state-history-20261030-precompact.md`; accepted evidence, budgets, causes, and resource records remain in `.scratch/all-tickets/`, `docs/sys-package-plan.md`, and `docs/development/history/expired-build-invocations-20261009.md`.
