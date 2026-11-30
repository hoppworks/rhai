# Current-source POSIX combined numeric profiles — 2026-11-30

Status: accepted for the four named current-source native POSIX numeric
profile integration rows. The [combined independent review](independent-review.md)
returned Standards PASS and Spec PASS; its SHA-256 is
`bf5a326e3a5ca5242f4468cfd7c062b65aed5e7054db94c55641e0a736ce391d`.
This package checks the current fork source and optional lock on native Darwin
and Linux. Earlier numeric-profile evidence remains valid at its recorded
inputs; changed process fixtures and the new optional lock justified this
current-source integration check. This is not whole Ticket 03 or release
acceptance.

## Bound inputs and route

Both hosts used clean fork-main
`5fbc738f1110a68216c6634aab67fea719f6dcd1` from one tracked archive
excluding `.scratch` (SHA-256
`8ee358e260d604d6107760077b34e23678e61a8f6e591cb8d7c5b33f6bdfce52`).
Rust/Cargo was 1.77.2. The private `Cargo.lock` was copied from tracked
`Cargo.sys-msrv.lock` (SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`)
and remained unchanged under `--locked`. `Cargo.toml` SHA-256 was
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
The selected public integration test hashes are recorded in both original
`inputs.sha256` files; the `combined_sys_net`, `net_reads`, `sys_process` and
Unix process hashes agree across hosts. No project source, test or runner was
modified for this package.

The same saved `run.sh` compiled and ran these ten targets for each profile in
one private build scope per host:

```sh
cargo +1.77.2 test --locked --features "$features" \
  --test sys_policy --test sys_env --test sys_fs --test combined_sys_net \
  --test net_connect --test net_listen --test net_reads --test net_writes \
  --test sys_process --test sys_process_report --no-run
# Then targeted wrong-expectation controls, followed by the same ten targets:
cargo +1.77.2 test --locked --features "$features" \
  --test sys_policy --test sys_env --test sys_fs --test combined_sys_net \
  --test net_connect --test net_listen --test net_reads --test net_writes \
  --test sys_process --test sys_process_report \
  -- --nocapture --test-threads=1
```

`features` was exactly `testing-environ,sys,net,f32_float` and then
`testing-environ,sys,net,only_i32,no_float`. The current contributor route is
Cargo; the unpublished old Windows custody archive was not used.

## Assertion sensitivity and observed effects

On each host the `f32_float` profile had three intended Cargo-101 controls:
the combined public Engine script wrote `filesystem-payload` and fresh host
readback disagreed with deliberately wrong expected bytes; a real TCP peer
supplied `Z` while fractional/nonfinite millisecond timeouts were rejected
without consuming it, then the deliberately inverted Boolean assertion failed;
and the public process test denied five invalid durations before launch,
completed a finite fractional child, then retained the exact four-byte `abcd`
host-cap prefix from an `abcde` child while the deliberately wrong three-byte
expectation failed. The process control read its child records and reaping.
The combined control fails before the peer join, so it calibrates the host-file
assertion only; its restored case checks peer bytes in both directions.

On each host the `only_i32,no_float` profile used the same combined host-file
wrong-expectation control (Cargo 101). Existing X21 numeric-overlap proof at
the same current process-test/Unix-source and lock hashes supplies separate
process cap/deadline assertion sensitivity for this profile; it does not prove
every integer boundary. Every RED log has the intended assertion and a
separate top-level `0 passed; 1 failed` result. The runner does not require
the test name and `FAILED` on one line.

Restored ten-target suites all exited Cargo 0:

| Native host and feature profile | Top-level passed | Failed | Ignored |
|---|---:|---:|---:|
| Darwin arm64/kernel 27.2.0, `f32_float` | 166 | 0 | 2 |
| Darwin arm64/kernel 27.2.0, `only_i32,no_float` | 142 | 0 | 2 |
| LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45, `f32_float` | 173 | 0 | 3 |
| LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45, `only_i32,no_float` | 141 | 0 | 2 |

Counts include only the ten Cargo target results with zero filtered tests.
Nested `FAILED` lines are deliberate child panic controllers inside the
passing `sys_process` target. The suites exercised public Rhai Engine scripts
through registered `sys`/`net` packages against host files, OS-selected TCP
peers and real child processes, with independent readbacks in the named tests.
This is profile integration evidence, not exhaustive numeric-domain coverage
or evidence for Windows, omitted cfg paths, other feature combinations or the
whole A–F/release gate.

## Original records and lifecycle

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-numeric-darwin/`.
  Its 35 original files verified against `SHA256SUMS`, manifest SHA-256
  `c2ab275c44c4768ef6205e79b4b5fd1619e4c2c0b4234e8faa6fb8896053b4c7`.
- Linux originals: `/home/Daniel/projects/rhai-dev-infra/verification-20261130-current-numeric-linux-lllm/`,
  exported to the matching local `rhai-dev-infra` directory. Its 35 original
  files verified locally and remotely against `SHA256SUMS`, manifest SHA-256
  `a84e3cc3e210c458072efba6b07ed2ee9b263cca17dd9aa44f4a3b5442a292da`.

Both saved `launch.sh` files show a 1,800-second outer bound; each
`run_scoped.py` invocation exited 0. Each used a unique absolute `TMPDIR`
under `~/.local/share/agent-builds/rhai/`, private Cargo home and target
under `AGENT_RUNTIME_DIR`, and three Cargo jobs. The recorded preflight had
ample free disk above the project 16 GiB reserve and the provisional 8 GiB
additional-peak estimate. Both private runtimes were removed; the exact empty
outer scopes were removed and independently read back absent before each
original manifest was made. Earlier valid proof, foreign work and Windows VMs
were untouched.
