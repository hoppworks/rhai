# P14: configured root follows OS symlink/parent resolution

Status: accepted for the named native Darwin/Linux P14 root-resolution slice
after combined independent Standards/Spec/acceptance PASS. This is not full
Ticket 02 or release acceptance.

## Source and environment

The fork was at `8cb9cdb275f7e72f0005219f50ef3c8141cd5ebf` before this
test-only overlay. Both runs reused the immutable source archive from
`d34858c2c84a65cb7950cb9f3719d58c4cd77ad8` (SHA-256
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`)
with the current `sys_env.rs` (`d1ab960c…`) and `sys_process.rs`
(`ff094e91…`) overlays and the candidate `sys_policy.rs` overlay
`249a577c300324c4b62b6183ed6eac65532403b813cd2dc8f013ad0b6ffb1b89`.
The pre-package `git diff d34858c2c..8cb9cdb27 -- Cargo.toml
Cargo.sys-msrv.lock build.rs src tests codegen` names only `tests/sys_env.rs`
and `tests/sys_process.rs`; the two existing overlays and candidate policy
overlay therefore represent the tested source inputs. Both staged copies use
the tracked optional `Cargo.sys-msrv.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
`inputs.sha256` and `post-inputs.sha256` agree for Cargo, lock, all three
test overlays, `fs.rs`, and `config.rs` on both hosts.

Darwin was native arm64/kernel 27.2.0; LLLM was native x86_64/Linux kernel
7.3.5-ogc3.1.fc45. Both used Rust/Cargo 1.77.2. The original runner, logs,
statuses, version/host receipts and SHA-256 manifests are at
`$HOME/projects/rhai-dev-infra/verification-20261130-p14-root-darwin/` and
`$HOME/projects/rhai-dev-infra/verification-20261130-p14-root-linux-lllm/`
on their respective hosts. A hash-checked copy of the Linux originals is on
Darwin at the corresponding path. The saved `run.sh` uses the existing
`tools/run_scoped.py --timeout 1200`, a unique absolute `TMPDIR` session,
private `CARGO_HOME` and target in `AGENT_RUNTIME_DIR`, and locked Cargo tests.

## Contract, sensitivity and results

The test configures a filesystem root spelled `lexical/link/../allowed`, where
`link` points to `real/child`. A host `canonicalize` confirms the OS selects
`real/allowed`, distinct from the lexical substitute. A Rhai script through
the registered `SysPackage` reads its unique marker and writes `created.txt`.
Fresh host reads confirm the real file contains `script data`, the lexical
marker remains `lexical sentinel`, and no new file appeared under the lexical
substitute. The new final assertion accepts the ordinary expected absence;
the private `RHAI_P14_WRONG_LEXICAL_EXPECTATION=1` changes only that expected
Boolean after all readbacks.

On both hosts the wrong expectation returned Cargo 101, with the exact
`configured root must not write into the lexical substitute` assertion and
`0 passed; 1 failed` after the `p14_root_selection ... lexical_created=false`
readback. Restored `testing-environ,sys` full `sys_policy` passed Darwin
27/0/0 and Linux 25/0/0. The integrated
`testing-environ,sys,net,no_index,sync,metadata,unchecked` target passed
Darwin 29/0/0 and Linux 27/0/0. Each green log shows the exact P14 test and
fresh readback marker. The RED classifier checks exit, assertion text and
libtest result separately, avoiding multiline `--nocapture` ambiguity.

Both scoped runners exited 0. The original log/status/input files were
SHA-256 inventoried; the Linux copy passed local manifest verification.
Their private runtimes were removed by the runner; each exact empty session
directory was then removed and read back absent. No build/cache was retained.

This evidence does not claim every F23 spelling, an invalid-byte filename on
macOS, Windows path behavior, unrun feature rows, or whole Ticket 02/release
closure. The historical Darwin X36 setup-failure packet already accepts its
named four selectors across four profiles; no X36 rerun was performed here.

The combined read-only review is in the Darwin original evidence directory as
`review-final.md` (SHA-256
`38b48720b0703d399277ccb8532f3c6cdf40471a484a0daba74482bf54143fbc`)
with `review.status` 0. It checked the archive/overlay/lock applicability,
scope-specific intended RED after real readbacks, both full-target GREEN
profiles per host, exact owned cleanup, and the already valid X36 proof.
It found no blocking Standards or Spec issue and no specific need to rerun
unaffected tests.
