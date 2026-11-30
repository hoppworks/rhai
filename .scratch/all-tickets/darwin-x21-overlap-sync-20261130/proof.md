# Native Darwin X21 same-step precedence under sync — 2026-11-30

Status: independent combined Standards/Spec review PASS for the named row. This
extends only the named Darwin DirectChild and Managed overflow/deadline
precedence row to `testing-environ,sys,sync`. X21, Ticket 03 and release
acceptance remain open.

## Bound source and command

- Fork-main source `b33d62513d2c5a0b1895399779112346bebf3e47`, copied to an
  owned private runtime without `.git`, `.scratch`, `target` or an ignored lock.
  Candidate `src/packages/sys/process/unix.rs` SHA-256:
  `f167f6514ee1e4c83d211e9449c84b26c6a82031d23687bb3388dd36b47a8f6a`.
  Integration `tests/sys_process.rs` SHA-256:
  `9ad494250fe2ad7b827b3148f05c38f3de70796462a683f1c261965bff5b0b3e`.
  `Cargo.toml` SHA-256:
  `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
- The current pinned optional `Cargo.sys-msrv.lock` was copied to private
  `Cargo.lock`. Its SHA-256 stayed
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- Native Darwin arm64/kernel 27.2.0, Rust and Cargo 1.77.2. All six Cargo
  commands used `--locked --features testing-environ,sys,sync` and one private
  Cargo home/target under `AGENT_RUNTIME_DIR`. The existing external scoped
  runner bounded the entire sequence to 1200 seconds with three Cargo jobs.

The two library selectors ran together through:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,sync --lib \
  readable_output_overflow_wins_when_deadline_expires -- --nocapture --test-threads=1
```

The two public Engine/real-OS companion selectors ran separately through
`--test sys_process` with `--exact --nocapture`:
`process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one`
and `run_deadline_with_blocked_stdin_and_active_stdout_stderr`.

## RED, GREEN and limits

One private overlay inverted the library primary-cause expectation from
`OutputLimit` to `Timeout` and inverted each integration selector's own
post-readback expectation. The library RED failed both DirectChild and Managed
at the intended wrong-cause assertion after child PID ESRCH and Managed
group-absence checks (Cargo 101, 0/2). Its poll observations show the expired
deadline and readable stdout in the same step, overflow seen and owner closed.
The cap+1 integration RED failed after the stdout child record and ESRCH
(Cargo 101, 0/1); the blocked-stdin/active-output timeout RED failed after its
child record and ESRCH (Cargo 101, 0/1). No RED was counted from compilation
or fixture preparation.

After both source files were restored to their original hashes, the library
selectors passed 2/2 with `OutputLimit`, one-byte prefix, no timeout and
completed DirectChild/Managed cleanup. The cap+1 integration selector passed
1/1 for both 4096-byte stdout and stderr prefixes. The active-stream timeout
selector passed 1/1 for `run_raw` and text `run` with bounded output and
reaping. All three GREEN Cargo commands and the scoped runner exited 0.
The integration cases prove the public cap and timeout behaviors at this exact
profile; the controlled library case supplies the deterministic same-poll
interleaving. Neither integration selector alone forces that interleaving.

Original logs, statuses, input hashes, private mutation script and cleanup
receipt are retained locally at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-darwin-sync/`
with `SHA256SUMS`. The owned outer session
`~/.local/share/agent-builds/rhai/x21-overlap-sync-darwin-20261130-tmYpAc`
was verified empty and removed after the runner removed its private runtime.
Foreign processes and builds were untouched. No other OS, feature profile or
hard wall-clock deadline is inferred.

The read-only independent review is retained as `independent-review.md` in
the same local evidence directory. It found no material issue for this row.
The RED controls stopped on the first integration iterations (stdout and
`run_raw`); restored GREEN covered both output streams and both run forms.
