# Native POSIX X31 combined `sync` wait entry — 2026-11-30

Accepted four named Rust/Cargo 1.77.2 rows: native Darwin arm64 and
Workhorse Linux x86_64, each with `testing-environ,sys,sync,unchecked`
and `testing-environ,sys,sync,unchecked,no_float`. The exact test
`packages::sys::process::unix::tests::public_wait_is_cancelled_after_entering_condvar`
registers `SysPackage` in a public Rhai `Engine`, starts a real held
`/bin/sh` child and shares cloned `Child` handles and the Engine across
threads. A test-only wait-entry counter and snapshot-mutex acquisition
while the child is nonterminal establish actual entry into
`Condvar::wait` before another public handle calls `child.kill()`.
The waiter wakes within its bound, joins and the recorded child PID is
independently `ESRCH`.

| Host/profile suffix | RED Cargo/PID | GREEN Cargo/PID |
|---|---|---|
| Darwin `sync,unchecked` | 101 / 83922 | 0 / 86104 |
| Darwin `sync,unchecked,no_float` | 101 / 86242 | 0 / 86362 |
| Workhorse `sync,unchecked` | 101 / 3498707 | 0 / 3499724 |
| Workhorse `sync,unchecked,no_float` | 101 / 3500973 | 0 / 3501523 |

Each RED reverses only the positive wait-entry assertion and changes
its message. It reports the named failed test, `0 passed; 1 failed`,
a positive nonterminal checkpoint, the intended `X31 RED` assertion
and exact child cleanup to `ESRCH`. Each restored GREEN reports
`1 passed; 0 failed`, the checkpoint, public cancellation, waiter
wakeup and `ESRCH`. Spurious wakeups prevent attribution to one exact
notification or a claim of uninterrupted sleep at the kill instant.

## Bound source and execution

Fork parent: `73cb2ca4be76c8b6e589a4ec651e448f32aa0a8e`.
Both hosts used the existing immutable source archive SHA-256
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`
from base `d34858c2c84a65cb7950cb9f3719d58c4cd77ad8`. The relevant
`src/packages/sys` and Cargo inputs have no diff from that base to the
fork parent. Staged `Cargo.toml` is SHA-256
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
`src/packages/sys/process/unix.rs` is
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`.
The optional `Cargo.sys-msrv.lock` was copied to private `Cargo.lock`,
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
All restored input and post-input digests match. The private mutant Unix
source hash is `2575e3e4ad7ba4380840149efa9d3a3cef2f4fae60e741c779d979fe57759f2c`.

The saved scripts ran Cargo from the extracted source root with
private `CARGO_HOME` and target in `AGENT_RUNTIME_DIR`, three build
jobs, locked dependencies, a 180-second process-group case watchdog,
an outer 1200-second `tools/run_scoped.py` bound and unique absolute
`TMPDIR`s under `~/.local/share/agent-builds/rhai/`. The Workhorse
runner SHA-256 is `25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

## Attempts, review and custody

The first Darwin run reached a valid `sync,unchecked` RED 101 and
exact child ESRCH but stopped with runner status 2 before GREEN: its
shell `run_case` overwrote the caller's label and the checker sought
`sync-unchecked-red-red.status`. The corrected Darwin attempt02
isolated function variables, verified the original RED against
matching source/lock/features/host/toolchain and copied its exact log
without rerunning RED. It then ran the missing GREEN and both
`no_float` cases in a new clean scope, runner 0. The extra clean build
followed retirement of attempt01's private build; this was runner
bookkeeping, not a product failure. Workhorse ran all four cases in
one bounded scope, runner 0.

- Darwin first RED: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x31-sync-combined-darwin/`, `SHA256SUMS` SHA-256 `736f950044853388c2f3e8a65830a7d1cb0e6fe1befe8f8ba95ab3e3c1c83dbe`.
- Darwin corrected: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x31-sync-combined-darwin-attempt02/`, manifest `a26c184d79ccc449621e187b1af46098269a0cd7c2ab01ffdfba50735a44f957`.
- Workhorse original: `/root/projects/rhai-dev-infra/verification-20261130-x31-sync-combined-workhorse/`, exported to the same-named local directory, manifest `e3f0e6cc29a20ce2b81e80310b36c25682377042f30bd315a57fdc686b0e6457`.

One combined independent read-only Standards/Spec review passed all
four rows: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x31-sync-combined-review/review-final.md`,
SHA-256 `bb1655cd37a3f172a11a2f6c49a30d302a317dcdf65e5eb0639e08572dc6126b`;
review manifest `3bc714a27b3eaedf9cd8bca32d695a91e19037af37a838704a6f641ccf2156a6`.
The reviewer directly checked both axes after parallel subagent
initialization failed. After review, the coordinator checked all
three exact outer session paths absent. Scoped runners removed their
private builds after export. Workhorse's existing own Windows QEMU VM
remained running and was not modified. LLLM's unrun X31 preparation
was removed by exact path; no LLLM X31 result is claimed.

Previously accepted base `sync` and `sync,no_float` X31 evidence keeps
its original binding. Other hosts/features/toolchains, native Windows,
`no_index`, complete X31/Ticket 03/Package C/A–F and release remain open.
