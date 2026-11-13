# Current Rhai implementation state

## Next action
- X21 Linux zero-cap silent-output has RED/GREEN on nine Linux profiles; its combined review remains blocked because both fresh reviewer launches returned Daybreak 403. Export attempt 07, commit its proof/status update, then continue independent acceptance work. Do not push X21 until its combined review passes.

## Mode and boundaries
- Autonomous implementation of the user's all-tickets goal remains active. Rust is the product language. Use real OS behavior, public Engine/script paths, independent readback, assertion sensitivity, bounded cleanup, exact source/lock/features/toolchain binding, and one combined review per coherent package.
- Push/integrate only to `https://github.com/hoppworks/rhai.git` `main`, never public upstream. Commit author and committer exactly lowercase `hoppworks`, configured email, no coauthors. User explicitly authorized fork-main integration and branch cleanup; preserve foreign work.
- Do not touch the shared Windows quality VM. The dedicated CWD VM was shut down untouched after its RhaiTest login showed an expired-password gate; its candidate stays open in sibling worktree `rhai-windows-cwd-20261113`.

## Current progress
- X21 zero-cap silent-output candidate: Workhorse Linux x86_64, kernel `7.3.3-ogc1.1.fc45.x86_64`, Rust/Cargo 1.77.2, public Engine `run`, exact selector `zero_output_cap_reports_output_limit_with_an_empty_retained_prefix`; five checked plus four `no_float`/`unchecked` profiles have bound RED/GREEN and child-reap evidence on the same resolved lock. The test is cfg-excluded under `no_index`. Provisional pending review.
- RED and GREEN bind to source commit `db0c4604dd5d631a98423e5c2b1d0ef2bf006c12`, test SHA-256 `9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736`, and resolved lock SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`. RED is status 101 on the deliberate assertion after independent child record/ESRCH readback; GREEN is status 0, one test passed, and records child absence for `none/stdout/stderr`. Proof: `.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/proof.md` and `attempts/`.
- Full Cargo target inventory required 29 additional entrypoint sources in the compact snapshot (439 files/118 targets). Cargo 1.77.2 resolved from baseline `Cargo.msrv.lock` during no-run compile; the resolved lock and 598-line diff are retained. Final GREEN compiled with that resolved lock `--locked`.
- Attempt history: 01 incomplete curated source; 02 agent-added `--locked` blocked Cargo resolution; 03 exposed a test-only E0716; 04 valid RED but `ERR` trap aborted before GREEN; 05 replayed the bound RED trace and ran GREEN; 06 added four checked rows; 07 added four `no_float`/`unchecked` rows. A local path-count guard stopped 07 before launch and was corrected. Root causes/evidence remain distinct under the X21 proof folder.
- Fresh Expert, Standards, and Spec reviewer launches with configured Sol and preferred Terra failed before execution with service 403 `Daybreak isn't available for this model`; no independent conclusion. No review criterion is closed.
- X30 has combined-review PASS for Linux x86_64/Bazzite 44, Rust/Cargo 1.77.2, `testing-environ,sys,unchecked`; details at `.scratch/all-tickets/linux-x30-unchecked-20261029/`. Existing platform/profile slices and remaining gaps are in `docs/sys-package-plan.md`.

## Completion and retained history
- All A–F, Ticket 03, release, remaining P/E/F/X/R rows, and the Windows CWD criterion stay open until their own applicable proof, review, integration, and cleanup. Production release approval remains separate.
- The detailed pre-compaction history is `.scratch/all-tickets/coordinator-state-history-20261030-precompact.md`; accepted evidence, budgets, causes, and resource records remain in `.scratch/all-tickets/`, `docs/sys-package-plan.md`, and `docs/development/history/expired-build-invocations-20261009.md`.
