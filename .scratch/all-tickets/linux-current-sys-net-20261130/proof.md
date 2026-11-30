# Native Linux current-source `sys`/`net` integration slice — 2026-11-30

## Accepted claim proposed for review

At fork commit `84c1c8511a774ee1fbc1ca563e8dd994f3bdae62`, native LLLM
Linux x86_64, Rust/Cargo 1.77.2, and the pinned optional-package lock,
the ten named Cargo integration targets pass under
`testing-environ,sys,net`. A deliberately wrong expected host-file value
first makes the exact combined public-Engine test fail at its intended
assertion. The restored suite passes 171 tests, fails 0, ignores 3. This is
one Linux integrated compatibility slice and current-source regression
check, not a full feature matrix, native Windows/macOS acceptance, or whole
Ticket 03/A–F/release closure.

## Source and environment

- Source is an archive of 515 tracked source files at the clean fork-main
  commit above, excluding `.scratch` evidence, SHA-256
  `f783e5e6b7c4366d4a340c36b54a4fb5cbae0b9e46c8d87fd532ad9f7dbda0d0`.
  The source was extracted inside the scoped runtime. `Cargo.sys-msrv.lock`
  was copied to that private source's `Cargo.lock` before `--locked` Cargo.
- `Cargo.toml` SHA-256 `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
  resolved `Cargo.lock` before and after SHA-256
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
  `tests/sys_process.rs` SHA-256
  `647d91f2de01bb7e9cda67696218229018e2db5897f4d781a1fbb548a43cbb26`;
  `tests/combined_sys_net.rs` SHA-256
  `4197b3793a6bc00f4357fe9bdaae625417d6e7c792335516760d8b4792962f51`.
- Host is `Linux lllm 7.3.5-ogc3.1.fc45.x86_64`, x86_64 GNU/Linux;
  `rustc 1.77.2 (25ef9e3d8 2024-04-09)` and
  `cargo 1.77.2 (e52e36006 2024-03-26)`.

## Invocation and observed result

The exported `run.sh` sets a private `CARGO_HOME` and `CARGO_TARGET_DIR`
under `AGENT_RUNTIME_DIR`, `CARGO_BUILD_JOBS=3` and `CARGO_INCREMENTAL=0`.
It runs from the extracted source working directory. The outer command was
the current central `tools/run_scoped.py --timeout 1800 /bin/sh run.sh`,
with a unique absolute `TMPDIR` under
`/home/Daniel/.local/share/agent-builds/rhai/`.

1. `RHAI_COMBINED_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --features testing-environ,sys,net --test combined_sys_net sys_and_net_packages_coexist_in_one_engine_with_os_readback_and_typed_errors -- --exact --nocapture`
   returned Cargo 101. The test reached the real host-file readback and
   reported actual `filesystem-payload` versus deliberately incorrect
   `incorrect filesystem expectation`, then `0 passed; 1 failed`. Because
   the assertion precedes the peer join, the RED alone is only a host-file
   sensitivity control.
2. Without the wrong-expectation variable, `cargo +1.77.2 test --locked
   --features testing-environ,sys,net --test sys_policy --test sys_env
   --test sys_fs --test combined_sys_net --test net_connect --test net_listen
   --test net_reads --test net_writes --test sys_process
   --test sys_process_report -- --nocapture --test-threads=1` returned 0.
   The ten top-level targets passed respectively 25, 10, 36, 1, 5, 8, 7,
   10, 62 and 7 tests; `sys_process` ignored 3. The same combined test
   independently read back exact host-file bytes and TCP peer bytes and
   asserted typed `SysError`/`NetError` through the public Engine.
   Process tests include real child records, live fd-0 absence on the
   pending-stdin selector, and bounded cleanup readbacks.

`green.log` also contains `test result: FAILED` from two deliberately
failing nested shared-child controllers: the unrelated-panic rejection
control and the owned-fixture panic-cleanup case. Their parent tests check
the expected panic payloads and child reaping. The top-level `sys_process`
target passed 62/0/3 and Cargo returned 0; these inner statuses are not
failed top-level tests.

## Evidence custody and limits

Original logs, statuses, invocation script, source archive, source revision,
input hashes, host/toolchain readbacks, runner output, cleanup receipt, and
`SHA256SUMS` are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-linux-current-sys-net-lllm/`.
The remote export at the matching path under `/home/Daniel/projects/`
produced the manifest; the local copy passed `shasum -a 256 -c SHA256SUMS`
for all 17 listed files. The private runtime was removed by the runner;
its empty owned outer session was removed, then independently read back
absent in `post-cleanup-readback.txt` (SHA-256
`e0c8bee7be0514f322d5f52364c5dcadc8f5f72a0413f6d8469a169ae8ffac9a`).

Of the three top-level ignored process tests, the X30 isolated case was
executed successfully in a fresh child by its passing public parent test.
The overhead measurement and retained-resource census remain under their
dedicated drivers and are not claimed by this run.
This run does not prove unexecuted feature profiles, core Rust 1.66, native
Darwin/Windows, or production release approval. Earlier accepted rows retain
their original source and profile bindings.
