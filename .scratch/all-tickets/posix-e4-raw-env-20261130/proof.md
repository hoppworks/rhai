# POSIX E4 invalid-byte environment readback — 2026-11-30

Status: accepted for the named POSIX E4 rows after one combined independent
Standards/Spec review, PASS, SHA-256
`3639f43fcc1a345b371c3eba89b29733dafa849b359ae5559eeee5960a16a6e2`.
The test-only change in `tests/sys_env.rs` reads the isolated OS environment
value as raw bytes before exercising Rhai's public `env_var` and `env_vars`
APIs. It strengthens the existing E4 fixture prerequisite; no product logic
or package API changes. The README and plan document the existing encoding
behavior. This package checks four native POSIX feature rows,
not all environment behavior or Ticket 02/release completion.

## Source, assertion and effects

Both hosts used fork-main base
`d34858c2c84a65cb7950cb9f3719d58c4cd77ad8`, tracked archive SHA-256
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`,
plus the identical candidate `tests/sys_env.rs` overlay SHA-256
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`.
The private `Cargo.lock` came from `Cargo.sys-msrv.lock` SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`
and remained unchanged under Rust/Cargo 1.77.2 with `--locked`. The original
`green-inputs.sha256` files agree across hosts on the overlay, `Cargo.toml`,
the shared environment fixture helper and the product env module. The final
overlay is byte-identical to the working-tree test change. The subsequent
README/plan text changes are documentation only; they do not alter the tested
Engine or package sources.

The isolated child receives the exact raw bytes `[102, 255, 111]` (`f`,
invalid UTF-8 byte, `o`) via `Command::env_clear`/`env`. It now independently
reads `std::env::var_os("RHAI_SYS_TEST_E4")` and asserts those bytes, then a
real Rhai script through `Engine` and the registered `SysPackage` observes
`env_var(...) == ()` and an `env_vars()` map without the invalid entry. The
fixture helper checks its exact selector, child completion/reaping and the
requested parent keys/cwd after a successful child. The test does not claim
that every unrelated parent environment key was snapshotted.

Each host's first bounded invocation made only a private wrong-assertion
overlay: `env_vars()` was deliberately expected to contain the invalid
entry. The exact selected `test_env_var_non_utf8` under
`testing-environ,sys,metadata` returned Cargo 101 with
`E4_WRONG_MAP_EXPECTATION_CONTROL`, the raw OS byte print and a separate
one-failed test result. Restoring the original overlay passed the full
`sys_env` and `sys_policy` targets under that base profile. The initial
runner then exited 1 because its evaluator incorrectly demanded the child
debug print in the successful parent log; `run_env_fixture` intentionally
suppresses child output on success. This is an evidence-parser stop **after**
valid RED and base GREEN, not a product failure or clean initial runner exit.

One bounded follow-up per host rechecked the exact source/test/lock digests
and ran only the missing `sync`, `unchecked` and `no_index,sync` profiles.
It did not repeat the RED or base GREEN. Each profile ran the same full
`sys_env` and `sys_policy` targets with the current candidate test:

```sh
cargo +1.77.2 test --locked --features "$features" \
  --test sys_env --test sys_policy -- --nocapture --test-threads=1
```

| Native host and suffix after `testing-environ,sys,metadata` | Top-level passed | Failed | Ignored |
|---|---:|---:|---:|
| Darwin arm64/kernel 27.2.0, base | 38 | 0 | 0 |
| Darwin, `sync` | 39 | 0 | 0 |
| Darwin, `unchecked` | 38 | 0 | 0 |
| Darwin, `no_index,sync` | 39 | 0 | 0 |
| LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45, base | 36 | 0 | 0 |
| Linux, `sync` | 37 | 0 | 0 |
| Linux, `unchecked` | 36 | 0 | 0 |
| Linux, `no_index,sync` | 37 | 0 | 0 |

All eight restored top-level two-target results returned Cargo 0, and the
exact E4 test visibly passed in each. The deliberately wrong assertion was
run in the base profile only; its sensitivity is not separately measured in
the other three profiles. These counts do not substitute for the raw-byte
prerequisite, API result and parent-isolation checks.

## Original custody and limits

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-e4-posix-darwin/`.
  All 45 files verify against `SHA256SUMS`, manifest SHA-256
  `9711e4b661b9e9b46543ae0920609ddfa35ae52b6cceb315f249b3efe849802d`.
- Linux originals:
  `/home/Daniel/projects/rhai-dev-infra/verification-20261130-e4-posix-linux-lllm/`,
  exported to the matching local directory. All 46 files verify remotely
  and locally against `SHA256SUMS`, manifest SHA-256
  `f1aab97b06210902bebb621eab74114711142f0852ff42f3c90098d3db514a94`.

Each invocation used the external `tools/run_scoped.py` with a saved
1,800-second launcher, a unique absolute owned `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, private Cargo home/target in
`AGENT_RUNTIME_DIR`, and three jobs. The two first runners returned 1 only
for the evaluator issue; the two follow-up runners returned 0. All four
private runtimes and exact empty outer sessions were removed and read back
absent. Current disk and memory preflights supported the provisional 8 GiB
additional-peak estimate and project 16 GiB reserve. Other work and both
Windows VMs were untouched.

The wrong-map control does not separately prove sensitivity of `env_var`'s
unit assertion. Invalid-name omission follows the implementation but was not
exercised by this fixture. The documentation-only final-tree delta does not
change the tested executable sources; no exact final documentation-tree run is
claimed. Native Windows, macOS F19, other feature combinations and the
remaining Ticket 02, Ticket 03, A–F and release requirements remain open.
