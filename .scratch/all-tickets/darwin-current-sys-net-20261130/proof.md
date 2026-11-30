# Native Darwin current-source `sys`/`net` integration — 2026-11-30

Status: accepted for the named native Darwin default integration slice.
The combined independent Standards/Spec [review](independent-review.md)
passed; the saved review matches its original, SHA-256
`e188036ceee054b4b0e4c9625baa8df32d83d0b42132b0904265436cddffd35b`.
This is the current-source Darwin default `testing-environ,sys,net` slice.
Native Linux has a separately accepted older-source slice. This package
does not close other features, native Windows, Ticket 03, A–F or release.

## Source and environment

The clean fork-main source is `b9b0bdd6b73207ca95a6cd5b1faa9ab1f7b6435c`.
Its tracked archive excluding `.scratch` has SHA-256
`7e69e9226d832ce0004222af537af73a63d91b71e63dcaa0d60fc250fdea1448`.
The optional `Cargo.sys-msrv.lock` was copied to a private `Cargo.lock` before
the locked tests; its SHA-256 before and after was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
`Cargo.toml`, `tests/combined_sys_net.rs` and `tests/sys_process.rs` matched
the source-input hashes in the original evidence. The host was native Darwin
27.2.0 arm64, Rust/Cargo 1.77.2. This source includes the reviewed X30
`no_float` test-import correction but no uncommitted changes.

## Command and observed results

The source archive was extracted inside one owned private scope. From its
root, the public combined Engine/OS contract first ran with a deliberately
wrong host-file expectation:

```sh
RHAI_COMBINED_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked \
  --features testing-environ,sys,net --test combined_sys_net \
  sys_and_net_packages_coexist_in_one_engine_with_os_readback_and_typed_errors \
  -- --exact --nocapture
```

Cargo returned 101; the test reached the fresh host-file readback and
reported actual `filesystem-payload` versus deliberately wrong
`incorrect filesystem expectation`, with `0 passed; 1 failed`. The control
fails before the peer join, so it proves the host-file assertion sensitivity
only. The restored ten-target command used the same build scope:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,net \
  --test sys_policy --test sys_env --test sys_fs --test combined_sys_net \
  --test net_connect --test net_listen --test net_reads --test net_writes \
  --test sys_process --test sys_process_report \
  -- --nocapture --test-threads=1
```

Cargo returned 0. The ten top-level targets passed respectively 27, 10,
35, 1, 5, 8, 7, 10, 54 and 7 tests: 164 passed, 0 failed, 2 ignored.
The combined test independently reads the host file, joins a real OS-selected
TCP peer and checks exact bytes in both directions, and inspects typed
`SysError` and `NetError` payloads through the public Engine. Process tests
exercise real child effects and cleanup. The public X30 parent ran its
ignored isolated 200-call census child successfully, reporting Darwin
FDs `4→4`. The other ignored case is the dedicated process overhead
measurement, which this suite does not claim.

The GREEN log contains `FAILED` lines from intentional nested shared-child
panic controls. Their parent test catches the expected payload and confirms
fixture reaping; the top-level `sys_process` target passed 54/0/2 and Cargo
returned 0. These nested lines are not failed top-level tests.

## Custody and limits

The 21 original files, including archive, exact commands, logs, statuses,
input hashes, host/toolchain versions, capacity readback and cleanup receipt,
are at `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-current-sys-net/`.
All match `SHA256SUMS`, whose SHA-256 is
`cb9e94a4500d2aef5d416b5bebbf902be77b89f32ee4469a259eff5113bce96f`.
The external current `tools/run_scoped.py` used an absolute unique
`TMPDIR` under `~/.local/share/agent-builds/rhai/`, with private
`CARGO_HOME` and target under `AGENT_RUNTIME_DIR`, three jobs and a
30-minute bound. It exited 0 and removed the private runtime; the empty
outer session was removed and read back absent. No VM, shared service,
foreign process or other build was changed.
