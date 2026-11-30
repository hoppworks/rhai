# Environment fixture parent isolation

The shared `run_env_fixture` helper now reads its parent cwd, every requested
fixture key and its two selector keys before starting the child, then rereads
them after the exact selected test exits successfully. The child receives its
environment through `Command::env_clear`/`env`; the helper does not change the
parent process environment or cwd. This covers the current `sys_env` cases and
the `sys_policy::test_env_allow_list` caller. It does not certify unrelated
Windows process-controller behavior or all remaining sys regressions.

## Bound native run

- Host: native macOS 27.2.1 arm64; Rust/Cargo 1.77.2; fork-main base
  `8e68f7fd58df1cde2267112f6b78dae2ca11764d` plus the helper change.
- `tests/sys_support/mod.rs` SHA-256:
  `316c7cc75590b2a0a37dec8a7eed664ac43268d9f9e07159c56d29149f57a811`.
  `Cargo.lock` SHA-256:
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- One owned source copy and scoped runner invocation used three Cargo jobs, a
  600-second outer deadline, 30-second fixture-child deadlines and 16 KiB
  captured prefixes per stream. Target and Cargo home were private.

The private control changed only the new parent-variable `assert_eq!` to
`assert_ne!`, then ran:

```text
cargo +1.77.2 test --locked --features testing-environ,sys,metadata --test sys_env test_env_var_set_and_unset -- --exact --nocapture
```

The selected child exited successfully and wrote its selection marker; the
parent readback then failed at `RHAI_SYS_TEST_E1` with exit 101, showing the
assertion detects a wrong expectation. Restoring the source passed the full
`sys_env` target (10/10) and the affected `sys_policy::test_env_allow_list`
selector (1/1), both with exit 0, using the same feature set and lock. The
runner exited 0 and its exact session scope is absent. The parent readback
covers fixture keys and cwd; it does not claim a snapshot of every unrelated
variable in the process.

Raw source/control hashes, lock, commands, statuses, logs, declared bounds and
scope readback remain local and unpublished under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-env-parent-isolation/`.

The independent combined Standards/Spec review found no open issue in this
bounded package. It confirmed the current helper callers, exact parent
readbacks, control failure, restored results, source/lock hashes and scope
cleanup.

## Workhorse Linux applicability — 2026-11-30

The earlier accepted [package-alone runtime proof](../package-alone-runtime-current-20261130/proof.md)
contains a native Workhorse Linux/Rust 1.77.2 `testing-environ,sys` Cargo 0
run at clean source `49cb2536f0c98a02a1a514ef14c1280e0eda1caf` and the
same optional lock SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Its original `sys-green.log` records `sys_env` 10/0 and `sys_policy` 25/0,
including `test_env_var_set_and_unset` and `test_env_allow_list`; the runner
returned zero and removed its empty owned scope. The Workhorse original and
Mac mirror both validate against manifest SHA-256
`116c869536b34194d46934e80740d7d510229b91accb26219bf90ec6b3c325a8`.

`git show 49cb2536:tests/sys_support/mod.rs` has SHA-256
`316c7cc75590b2a0a37dec8a7eed664ac43268d9f9e07159c56d29149f57a811`,
equal to this proof's restored Mac helper and the current helper. The
`test_env_var_set_and_unset` and `test_env_allow_list` bodies are also
unchanged between the Mac control, Linux run and current checkout. The
helper's exact-child selection and post-child reread of requested parent
keys, selector keys and cwd are unconditional across the Mac `metadata`
profile and Linux base profile. The Mac status-101 wrong-parent assertion is
reused only as an assertion-sensitivity control; **no Linux RED is claimed**.
The Linux GREEN itself executed the parent reread in the successful callers.

An independent combined Standards/Spec applicability review returned
**PASS/PASS** for this named Linux row without another build or edit. The
source archive used by the earlier Linux run has been retired; its accepted
commit provenance and validated original manifest support this narrow reuse,
not wholesale current-tree or all-variable acceptance. Other feature
profiles, unrelated regressions and Windows remain open.
