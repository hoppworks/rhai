# POSIX X21 integer-timeout overlap with `unchecked` — 2026-11-30

Status: candidate for one combined independent Standards/Spec review. This
extends the accepted X21 controlled overflow/deadline and public cap/timeout
companion behavior to `testing-environ,sys,unchecked,no_float` and
`testing-environ,sys,sync,unchecked,no_float` on native Darwin and Linux.
It is a bounded behavior/profile claim, not whole X21, Ticket 03, A–F or
release acceptance.

## Exact inputs and commands

Both machines used clean fork-main
`2154a57bb1cbe9ee206a06f0329e9b2f535fd703`, with no repository source
overlay other than the **private wrong-assertion RED**. The Mac source status
was empty. The Linux archive contained 515 tracked source files excluding
`.scratch`, SHA-256
`4929ebbe986ac9b018e0e7a1ca6aa1faf7d96827aeed3d7d0ac8acb342e7fee7`.
`src/packages/sys/process/unix.rs` SHA-256
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`,
`tests/sys_process.rs`
`647d91f2de01bb7e9cda67696218229018e2db5897f4d781a1fbb548a43cbb26`,
`Cargo.toml`
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
Both copied `Cargo.sys-msrv.lock` to the private `Cargo.lock`; its SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`
was unchanged after the locked commands. Toolchains were Rust/Cargo 1.77.2.

For each feature list above, the single scoped script ran three Cargo test
selectors as RED with an assertion-only private source overlay, restored
both source files to their recorded initial hashes, then ran the same three
selectors as GREEN:

```sh
cargo +1.77.2 test --locked --features "$features" --lib readable_output_overflow_wins_when_deadline_expires -- --nocapture --test-threads=1
cargo +1.77.2 test --locked --features "$features" --test sys_process process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one -- --exact --nocapture
cargo +1.77.2 test --locked --features "$features" --test sys_process run_deadline_with_blocked_stdin_and_active_stdout_stderr -- --exact --nocapture
```

## Observed real behavior and assertion sensitivity

On **each** host and **each** profile, the deliberately wrong library cause
expectation returned Cargo 101, 0/2, after a public Rhai `Engine` with
registered `SysPackage` ran real DirectChild and Managed `/bin/sh` children.
Their child-written PID/PGID/readiness records and reaping were checked before
the wrong assertion. The controlled poll observed an expired one-second
integer deadline with stdout readable; the actual primary cause was
`OutputLimit`, with overflow observed and owner closed. The restored library
selectors passed 2/2, retained a one-byte prefix and `timed_out=false`.
Darwin Managed also asserted independent process-group ESRCH. Linux recorded
PGID, child start ticks, PID reaping and owner closure, without a separate
group-absence assertion in this selector.

The public cap test's private expected-prefix inversion returned Cargo 101,
0/1, after the stdout child record and reaping. Restored GREEN passed 1/1,
including exact 4096-byte stdout and stderr prefixes and both child records.
The public active-stream deadline test's private inverted `timed_out`
expectation returned Cargo 101, 0/1, after child record and reaping. Restored
GREEN passed 1/1 for `run_raw` and text `run`, with bounded partial captures,
active stdout/stderr markers, timeout and reaping. All twelve Cargo statuses
per host match that RED/GREEN pattern, and both scoped runners returned 0.
The public companions do not independently force the same poll-step
interleaving supplied by the controlled library test; this does not promise
every scheduler interleaving or hard wall-clock latency.

## Evidence and cleanup

- Native Darwin arm64/kernel 27.2.0 original logs, statuses, private
  mutation script, host/toolchain/input hashes, exact cleanup and the
  54-file `SHA256SUMS` are at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-darwin-unchecked-nofloat/`.
  The manifest verified locally; its private runtime was removed by the
  existing external `tools/run_scoped.py`, and the empty owned outer session
  was removed and read back absent.
- Native LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45 original export,
  revision/archive, statuses, restored hashes, cleanup and the 55-file
  `SHA256SUMS` are at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-linux-unchecked-nofloat-lllm/`.
  The remote export was copied locally and all hashes verified. Its private
  runtime and empty owned outer session were removed and later read back
  absent.

Each machine used one unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, a private Cargo home and target under
`AGENT_RUNTIME_DIR`, three Cargo jobs and a 30-minute scoped bound. The
machines had separate heavy-build slots. No foreign process or prior proof
was modified. Other profiles and the native Windows/release gates remain
open.
