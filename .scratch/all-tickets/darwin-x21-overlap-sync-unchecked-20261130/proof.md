# Native Darwin X21 overflow/deadline and cap under `sync,unchecked`

Status: combined independent Standards/Spec review PASS. This is a named
native feature row, not completion of X21, Ticket 03 or release acceptance.

## Bound inputs

- Clean fork-main source `ebff5c3ae945fd5d14de58c111ae1032ace1e29c`,
  copied without `.git`, `.scratch`, `target` or an ignored `Cargo.lock` into
  one private scoped runtime. No repository source change was made.
- Native Darwin arm64/kernel 27.2.0; Rust/Cargo 1.77.2. The exact features
  were `testing-environ,sys,sync,unchecked` with Cargo defaults.
- `Cargo.toml` SHA-256 `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
  `tests/sys_process.rs` SHA-256 `9ad494250fe2ad7b827b3148f05c38f3de70796462a683f1c261965bff5b0b3e`;
  `src/packages/sys/process/unix.rs` SHA-256 `f167f6514ee1e4c83d211e9449c84b26c6a82031d23687bb3388dd36b47a8f6a`.
  The tracked `Cargo.sys-msrv.lock` was copied to private `Cargo.lock` and
  remained SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- All six commands ran from the private source root with `--locked`, one
  private `CARGO_HOME`, one private `CARGO_TARGET_DIR`, three Cargo jobs and
  one 1200-second outer `tools/run_scoped.py` bound.

## Public and controlled behavior

The two synchronized library selectors were run together with:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,sync,unchecked --lib \
  readable_output_overflow_wins_when_deadline_expires -- --nocapture --test-threads=1
```

Each selector calls the public `Engine` and registered `SysPackage` against
a real `/bin/sh` child. The test adapter synchronizes readable stdout and an
expired deadline in the same poll step. Both DirectChild and Managed recorded
child readiness, expired deadline, readable output, observed overflow, owner
closure and PID `ESRCH`; Managed also checks the original group absent.

The two Cargo integration selectors ran separately as:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,sync,unchecked \
  --test sys_process process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one -- --exact --nocapture
cargo +1.77.2 test --locked --features testing-environ,sys,sync,unchecked \
  --test sys_process run_deadline_with_blocked_stdin_and_active_stdout_stderr -- --exact --nocapture
```

The cap selector uses a public Engine script and a real child requesting 4097
bytes under a 4096-byte per-stream bound. It reads each child's record and
checks PID `ESRCH` before comparing the retained prefix. The timeout selector
uses public `run_raw` and text `run` with blocked stdin and active stdout and
stderr; it reads the child record and checks `ESRCH` before result assertions.
These integration tests supply public API and real OS companions; they do not
themselves force the same-step interleaving.

One private source overlay deliberately changed the library expected cause
from `OutputLimit` to `Timeout`, the cap expected prefix to empty, and the
timeout expected `timed_out` value to false. All three RED Cargo commands
exited 101 at the intended assertions after the preceding readbacks: library
0/2, cap 0/1 and timeout 0/1. The library RED observed `OutputLimit` in both
modes. The cap RED reached the stdout child-reaped marker; the timeout RED
reached its `run_raw` wrong-deadline assertion.

Both files were restored to the recorded source hashes in the same runtime.
The three GREEN Cargo commands exited 0: library 2/2, cap 1/1 across stdout
and stderr, timeout 1/1 across `run_raw` and text `run`. Library GREEN retained
the one-byte prefix `x` and reported `OutputLimit` rather than timeout;
integration GREEN retained each 4096-byte cap prefix and bounded active
streams. The scoped runner exited 0, the private lock hash stayed unchanged,
and the exact owned outer session was empty and removed. No foreign build,
process or VM was touched.

Original commands, source and mutation hashes, statuses, stdout/stderr,
cleanup receipt and verified `SHA256SUMS` are retained locally at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-darwin-sync-unchecked/`.
The independent read-only review is `independent-review.md` in the same
directory. It found no material Standards or Spec issue for the named row.
The RED integration selectors stop at their first iteration; restored GREEN
covers both streams and both public run forms.
The run does not establish Windows or Linux behavior, other feature profiles,
every scheduling interleaving or a hard wall-clock process deadline.
