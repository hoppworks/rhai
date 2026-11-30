# Current-source POSIX metadata/serde and sync profiles — 2026-11-30

Status: accepted for the four named current-source native POSIX feature
profile integration rows. The [combined independent review](independent-review.md)
returned Standards PASS and Spec PASS; its SHA-256 is
`8940f072fa2e1416cae43d02e1218df9e01d5c5d7ca196ed893c03ffd024a036`.
This package checks two required current-source native POSIX release-matrix
profiles. The historical metadata/serde and sync proofs remain valid at their
recorded source and lock; their old dependency lock differs materially from
the current pinned optional lock. This result does not close the Windows,
whole Ticket 03, A–F or release gates.

## Bound source, dependency and commands

Both hosts used one clean fork-main tracked archive excluding `.scratch`,
source `e6437fe3bd7935f7ef318dbfb8f7f36ac797d597` and archive SHA-256
`1842bbab069df98481b99dccc7b6641565342e8628d1fe7d5cd03e2a3eb5707d`.
The source archive includes the current Cargo contributor entry, not the
unpublished old Windows custody archive. Rust/Cargo was 1.77.2 on native
Darwin arm64/kernel 27.2.0 and LLLM Linux x86_64/kernel
7.3.5-ogc3.1.fc45. Both private `Cargo.lock` files were copied from
`Cargo.sys-msrv.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`,
and stayed unchanged with `--locked`. `Cargo.toml` was SHA-256
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
Both original `inputs.sha256` files bind the combined, TCP metadata, Serde,
process test and Unix process source; their digests agree across hosts. No
repository source, test, configuration or runner changed in this package.

For `testing-environ,sys,net,metadata,serde`, the same saved `run.sh`
compiled twelve targets (`sys_policy`, `sys_env`, `sys_fs`, `combined_sys_net`,
`net_connect`, `net_listen`, `net_reads`, `net_writes`, `sys_process`,
`sys_process_report`, `net_metadata`, `serde`). For
`testing-environ,sys,net,sync`, it compiled the first ten targets. Each
profile then ran its targeted controls and its full selected target suite in
one private build scope per host:

```sh
cargo +1.77.2 test --locked --features "$features" $targets --no-run
cargo +1.77.2 test --locked --features "$features" $targets \
  -- --nocapture --test-threads=1
```

The saved `run.sh` defines the exact constant `$targets` list and targeted
RED commands. The two profile builds shared one bounded invocation on each
host; the deleted private build artifacts are not claimed reusable.

## Controls, real effects and results

Each host's `metadata,serde` profile returned Cargo 101 twice at the intended
top-level `0 passed; 1 failed` result: the combined public Rhai Engine script
wrote `filesystem-payload`, whose fresh host-file readback disagreed with a
deliberately wrong expected value; and the Rust `Dynamic` JSON map round-trip
produced integer `123`, while the deliberately wrong assertion expected
`124`. Each `sync` profile returned Cargo 101 for the same combined host-file
wrong expectation. The combined RED fails before its independent TCP peer
join, so it calibrates the file assertion only. The restored combined case
checks host-file bytes and the peer's bytes in both directions. The Serde
control is a Rust `Dynamic` JSON test, not a Rhai-script serialization proof.

All restored selected target suites exited Cargo 0:

| Native host and profile | Top-level passed | Failed | Ignored |
|---|---:|---:|---:|
| Darwin arm64, `metadata,serde` (12 targets) | 192 | 0 | 2 |
| Darwin arm64, `sync` (10 targets) | 169 | 0 | 2 |
| LLLM Linux x86_64, `metadata,serde` (12 targets) | 199 | 0 | 3 |
| LLLM Linux x86_64, `sync` (10 targets) | 176 | 0 | 3 |

Only top-level target results with zero filtered tests are counted. Nested
`FAILED` text inside `sys_process` comes from intentional child panic
controllers; the outer target passes. The `metadata,serde` suite includes
two public Engine-generated TCP metadata JSON/signature tests and the
25-case `serde` target, including the restored JSON round-trip. The real
Engine/host/OS integration targets exercise independent file and TCP peer
readback, real child effects and their named cleanup checks. They do not
establish exhaustive Serde behavior, an API for script-level JSON
serialization, every `sync` interleaving, ignored or cfg-excluded cases,
other feature combinations or Windows behavior.

## Original records and exact resource cleanup

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-metadata-sync-darwin/`.
  All 33 original files verified against `SHA256SUMS`, manifest SHA-256
  `ad7e42e01b60973906d903899fe6f195a563b96ea41360e6a61df04797a4bdb2`.
- Linux originals:
  `/home/Daniel/projects/rhai-dev-infra/verification-20261130-current-metadata-sync-linux-lllm/`,
  exported to the matching local directory. All 33 original files verified
  remotely and locally against `SHA256SUMS`, manifest SHA-256
  `5b0675e246ca0a2fe1feea415687d3bf49c95e2d1350676b329a1d7bd2fe2990`.

Both `launch.sh` files record a 1,800-second `run_scoped.py` bound and returned
0. Each host used a unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, with private `CARGO_HOME` and target
under `AGENT_RUNTIME_DIR`, three Cargo jobs and preflight disk/RAM/process
snapshots. Available disk exceeded the project 16 GiB reserve plus the
provisional 8 GiB additional-peak estimate. The runners removed their
private runtimes; exact empty outer sessions were removed and read back
absent before manifests. Foreign resources and Windows VMs were untouched.
