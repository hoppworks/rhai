# Native Darwin X21 same-step overflow/deadline precedence — 2026-11-30

Status: combined independent Standards/Spec follow-up review PASS for the
named Darwin DirectChild and Managed overlap row. The initial review found
that the library test alone needed a current-source Cargo integration
companion; the companion below closed that evidence gap.
This packet covers only the named DirectChild and Managed same-step precedence
selectors on native Darwin. X21, Ticket 03 and release acceptance remain open.

## Bound inputs

- Fork-main base: `1006aa87b8314a79af8819d768d142923b6ef746`. The candidate
  changes only the unit-test module of `src/packages/sys/process/unix.rs`:
  it opens the existing real-Engine/OS overlap test to Darwin, supplies a
  Darwin shell readiness record, and checks Managed group absence.
  Linux retains its original fixture and assertion path.
- Native host: Darwin arm64, kernel 27.2.0; Rust/Cargo 1.77.2; Cargo default
  features plus `testing-environ,sys`.
- `Cargo.toml` SHA-256: `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
  The pinned optional `Cargo.sys-msrv.lock` was copied to the private ignored
  `Cargo.lock` and stayed at SHA-256
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- Restored `src/packages/sys/process/unix.rs` SHA-256:
  `f167f6514ee1e4c83d211e9449c84b26c6a82031d23687bb3388dd36b47a8f6a`.
  The private wrong-cause source SHA-256 was
  `16f0303fb55ec677bb7e3fe44c6eb5a38c72652255b7de50604bba9523de15be`.
- The runner copied the checkout without `.git`, `.scratch`, `target` or an
  ignored lock. Source, Cargo home and target stayed under its own
  `AGENT_RUNTIME_DIR`. The unique outer `TMPDIR` was
  `~/.local/share/agent-builds/rhai/x21-overlap-darwin-20261130-sWpUvj`.
  Both phases shared one private target; the existing external
  `tools/run_scoped.py` had a 900-second outer limit and used three Cargo jobs.

Both phases ran from the private source root with sequential libtest selectors:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys --lib \
  readable_output_overflow_wins_when_deadline_expires -- \
  --nocapture --test-threads=1
```

## Observed contract and control

Each public Rhai `Engine` and registered `SysPackage` call launched a real
`/bin/sh` child. It wrote `xy` to stdout, then atomically wrote its PID, PGID and
readiness record before sleeping. The test-only synchronization adapter waited
for that record and the 100 ms API deadline, then let the ordinary poll observe
readable stdout. Its observation bits proved the deadline had expired, stdout
was readable, overflow was seen and the owner closed. The test read the
child-written record and observed `kill(pid, 0)` returning ESRCH. Managed also
checked child PID equalled PGID and the process group returned ESRCH.

The private control changed only the expected primary cause to `Timeout`.
Both selectors reached the deliberate wrong-cause assertion after their
readbacks and failed: Cargo 101, 0 passed/2 failed. The restored current-source
GREEN passed 2/2 with Cargo and runner exit 0. It checked
`ProcessCause::OutputLimit`, a retained one-byte stdout prefix `x`,
`timed_out == false`, incomplete stdout and all four observation bits.
The RED and GREEN shared source, lock, features, toolchain and host except
for the intentional test-only cause expectation.

The original logs, statuses, source delta, hashes and exact runner script are
retained locally at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-darwin/`
with `SHA256SUMS`. The private runtime was removed by the runner; the owned
outer session was verified empty and removed. Foreign resources were untouched.
The synchronization adapter establishes this controlled same-step case; this
does not claim every scheduler interleaving or a hard wall-clock deadline.

## Cargo integration companion

The initial independent review (local
`verification-20261130-x21-overlap-darwin/independent-review.md`) passed
Standards but did not accept the library test alone under the project
integration-test contract. A separate private source scope then ran the
existing `tests/sys_process.rs` public-Engine/real-OS selectors with the same
candidate Unix source SHA-256
`f167f6514ee1e4c83d211e9449c84b26c6a82031d23687bb3388dd36b47a8f6a`,
`tests/sys_process.rs` SHA-256
`9ad494250fe2ad7b827b3148f05c38f3de70796462a683f1c261965bff5b0b3e`,
Cargo manifest and lock hashes listed above, Darwin arm64 and Rust/Cargo 1.77.2.
The features were again `testing-environ,sys`.

```sh
cargo +1.77.2 test --locked --features testing-environ,sys --test sys_process \
  process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one -- --exact --nocapture
cargo +1.77.2 test --locked --features testing-environ,sys --test sys_process \
  run_deadline_with_blocked_stdin_and_active_stdout_stderr -- --exact --nocapture
```

One test-only overlay inverted each selector's own expected result after its
independent child record/ESRCH readback. The cap+1 wrong-prefix control failed
101 (0/1), and the blocked-stdin/active-stream wrong-timeout control failed
101 (0/1). With the original integration file restored, cap+1 passed 1/1
for both stdout and stderr 4096-byte prefixes; the blocked-stdin timeout
passed 1/1 for `run_raw` and text `run`, retaining their active output markers,
bounded output and reaping. Both GREEN Cargo commands and the scoped runner
exited 0. The pinned lock was unchanged. These integration tests prove
public-API cap and deadline behavior on current source; the library test above
supplies the deterministic same-poll-step challenge.

Raw integration logs, commands, input hashes and cleanup are retained locally
under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-darwin-integration/`
with `SHA256SUMS`. Its separate owned runtime was removed; the outer session
was verified empty and removed. Neither integration selector alone claims to
force the same poll interleaving.

The focused independent follow-up review is retained at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-darwin-integration/independent-followup-review.md`.
It accepted the composite evidence for this named row and found no remaining
standards or contract issue within that scope. No product-code change or
native Windows/other-feature claim is inferred.
