# Current-source POSIX `no_index+sync+metadata` — 2026-11-30

Status: accepted for the named current-source Darwin/Linux combined feature
slice. The independent combined [review](independent-review.md) found two
proof-wording issues, and its focused [follow-up](followup-review.md) accepted
both corrections without a test rerun. The saved reviews match their
originals, SHA-256 `7586910cbc89cc8f1cdeea7875a16dfc41e77d4520e766dbd694c9eb47dd8062`
and `d840a17b3204821372328e34e669e36313a83c6ecd0f95e2e28e626d9bf253bd`.
Earlier Darwin/Linux/Windows rows remain accepted at their recorded source
and lock bindings. This package rechecks the affected native POSIX targets
at the current fork source and optional lock; it does not claim a current
Windows run, all feature combinations, Ticket 03, A–F or release readiness.

## Why this run was needed

The earlier profile rows predate the tracked `Cargo.sys-msrv.lock`. Since
their source revisions, the Unix process test module, environment fixtures
and TCP connect fixture changed. The current source also adds the reviewed
X30 test import under `no_float`. This run covers the relevant public Engine
targets together under the required combined feature identity while leaving
unchanged historical results at their original scope.

## Inputs and command

Both hosts used clean fork-main
`4a745f8687e8badcd13423b771a916308799afad`, a matching tracked source
archive excluding `.scratch` (SHA-256
`0cc5b56ccb10008920141b74e498d172073882aca3189666d193608a7c17cb70`),
Rust/Cargo 1.77.2, and a private `Cargo.lock` copied from
`Cargo.sys-msrv.lock` (SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`).
`Cargo.toml` was
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
The lock stayed unchanged under `--locked` commands. No repository code,
test, manifest or runner was changed in this package.

Each host used one private build scope and feature list
`testing-environ,sys,net,no_index,sync,metadata` for three existing
assertion controls, then the integrated GREEN:

```sh
RHAI_COMBINED_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --features "$features" --test combined_sys_net sys_and_net_packages_coexist_in_one_engine_with_os_readback_and_typed_errors -- --exact --nocapture
RHAI_SYS_NO_INDEX_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --features "$features" --test sys_process run_without_arguments_works_and_array_overloads_are_absent -- --exact --nocapture
RHAI_NET_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --features "$features" --test net_connect authorized_connect_is_observed_and_clone_close_is_shared -- --exact --nocapture
cargo +1.77.2 test --locked --features "$features" \
  --test sys_policy --test sys_env --test sys_fs --test combined_sys_net \
  --test net_connect --test net_listen --test net_reads --test net_writes \
  --test sys_process --test sys_process_report --test net_metadata \
  -- --nocapture --test-threads=1
```

On each host, the three controls returned Cargo 101 with the intended
top-level `0 passed; 1 failed` result: the deliberately wrong fresh
host-file bytes, scalar process exit code and independently accepted TCP
peer EOF expectation. The host-file control stops before the peer join;
the process-code control runs a real OS `true` but does not itself record
that child's PID. The restored suite supplies the wider readbacks.

The eleven top-level GREEN targets all returned 0. Darwin arm64/kernel
27.2.0 passed **110/0/0**, and LLLM Linux x86_64/kernel
7.3.5-ogc3.1.fc45 passed **108/0/0**. The difference is two Darwin-specific
`sys_policy` tests. Both ran the combined real file/TCP peer/typed-error
test, the changed environment and TCP fixtures, `sys_policy` sync and
metadata tests, two `net_metadata` tests, and the `sys_process_report`
no-index diagnostic test. Their scalar process test read a child-written
PID record, compared captured `pwd` stdout with the canonical CWD,
independently observed ESRCH after reaping and checked the absence of
`run_raw`; the no-argument scalar path checked exit and array
overload absence. The suite does not execute cfg-excluded collection APIs.

## Evidence and cleanup

- Darwin originals are at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-sync-metadata-darwin/`.
  Its 26 original files verified against `SHA256SUMS` (manifest SHA-256
  `91d5d3e77abca010ae2c5478dbb151fcf1bbda55bedf8306d255ccb7c835cab8`).
- LLLM Linux originals were exported from
  `/home/Daniel/projects/rhai-dev-infra/verification-20261130-noindex-sync-metadata-linux-lllm/`
  to the same-named local directory. Its 22 original files verified against
  `SHA256SUMS` (manifest SHA-256
  `7793f60a0e7218cd0893a5828b4a6e3231d08f3c655fe6737aa09c225f5a670e`).

The external `tools/run_scoped.py` bounded each host's invocation to 30
minutes, with a unique absolute `TMPDIR`, private `CARGO_HOME` and target
under `AGENT_RUNTIME_DIR`, and three Cargo jobs. Both runners exited 0 and
removed their private runtimes. Cleanup logs report removal of the empty
owned outer sessions. A later independent read-only check found each exact
path absent; the two `post-cleanup-readback.txt` files have SHA-256
`0ad094b63ea0d1b0cde88991cf27c8ce4f73706b66a5525c5d11bb9a9b5c5c55`
and `51042422d61f8fc61f8632963bf040b2e9e0da57fc07959eea08664d40261385`
for Darwin and Linux respectively. These later files are outside the
original `SHA256SUMS` manifests. Foreign work and VMs were untouched.
