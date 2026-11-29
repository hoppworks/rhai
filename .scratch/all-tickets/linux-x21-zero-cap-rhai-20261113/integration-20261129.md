# X21 zero-cap integration review — 2026-11-29

The seven commits from local `task/x14-zero-cap-linux` preserve the original
Linux and Darwin RED/GREEN receipts. Their original `proof.md` was provisional
because its independent review had not run. That review has now checked both
project standards and the X21 contract against the source and saved artifacts.

The reviewer found the named behavioral evidence sound within its exact
profiles: 26 Linux RED/GREEN pairs across attempts 06–09 reached the deliberately
wrong silent-output assertion only after a real child record and ESRCH readback;
the restored test passed and observed `none`, `stdout` and `stderr` zero-cap
branches. The native Darwin `unchecked` RED and GREEN provide one further named
row with separate scoped builds. Source and exported lock hashes were checked.
The reviewer inspected the linked Ticket 03 `unchecked` stdin record and
distinguished a genuine assertion RED from its wrapper's later parser error.
That row remains provisional because this review did not accept its full
Package B lifecycle and cache-custody criteria. This does not accept unexecuted
platforms, modes or the entire X21/Ticket 03/release matrix. The older Darwin
proof path reported missing in the original packet remains unconfirmed.

The reviewer also found one integration defect: candidate `tests/sys_process.rs`
could deliberately fail a normal contributor Cargo test when
`RHAI_X21_ZERO_CAP_WRONG_EXPECTATION` was set. The integrated test removes that
proof-only environment hook and its `silent_stdout_len` state. Its existing
positive assertions and child PID/ESRCH checks match the base test; the only
effective test diff from `db0c4604d` is the `x21_zero_cap` readback diagnostic.
The deliberate RED control remains in the historical proof overlay, not in the
normal test. The integrated test-file SHA-256 is
`586cdca1c9267e075e42613d216185c8b998ece3dbe1ee318b4846d781010029`.

Current-source native macOS 27.2.1 / Rust and Cargo 1.93.0 ran the exact selector
with `testing-environ,sys` from fork-main base `d0e93b3e735eaf1345078f1e30dad512bf69ed43`
plus that final test overlay:

```sh
cargo test --features testing-environ,sys --test sys_process \
  zero_output_cap_reports_output_limit_with_an_empty_retained_prefix \
  -- --exact --nocapture
```

The command and scoped runner exited 0; one test passed. The three modes
recorded independent exact child absence, and a separate post-run check found
all three PIDs ESRCH. The generated Cargo.lock was exported and rehashed at
`1f7014d7558c65c2a507e7a0036222509fbcde9e8126b08b82c8866a54b20866`.
One heavy run used three Cargo jobs, a 600 s outer limit, and private source,
target and Cargo home; its exact scope was removed. Raw logs, lock, limits,
hashes and PID readback are retained locally under
`$HOME/projects/rhai-dev-infra/verification-20261129-x21-integration/`.

The original Workhorse attempts 04–08 did not establish a private Cargo home.
Their behavior and source/lock proofs remain useful, but the missing cache
isolation is not retroactively certified. Archived raw proof files include
whitespace diagnostics under `git diff --check`; they remain byte-for-byte
originals. Neither limitation is hidden by this integration review.
