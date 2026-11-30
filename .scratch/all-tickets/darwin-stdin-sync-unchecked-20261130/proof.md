# Darwin pending-stdin BrokenPipe under `sync,unchecked`

Status: combined independent Standards/Spec review PASS. This extends only
the native Darwin `spawn` pending-stdin closure row from the accepted
[`unchecked` proof](../darwin-stdin-unchecked-20261130/proof.md) to
`testing-environ,sys,sync,unchecked`. Package B/C/F, Ticket 03 and release
acceptance remain open.

## Exact inputs and command

- Clean fork-main source `0490487c50222ac5a67a5e64318ef3f9067ffbe0` was
  copied to one private runtime without `.git`, `.scratch`, `target` or an
  ignored `Cargo.lock`. No repository product or test source changed.
- Native Darwin arm64/kernel 27.2.0, Rust/Cargo 1.77.2; Cargo defaults plus
  exact features `testing-environ,sys,sync,unchecked`.
- `Cargo.toml` SHA-256 `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
  `tests/sys_process.rs` SHA-256 `9ad494250fe2ad7b827b3148f05c38f3de70796462a683f1c261965bff5b0b3e`;
  Unix process source SHA-256 `f167f6514ee1e4c83d211e9449c84b26c6a82031d23687bb3388dd36b47a8f6a`.
  The tracked `Cargo.sys-msrv.lock` supplied private `Cargo.lock`; both initial
  and post-run SHA-256 were
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- The current test body is byte-identical to the accepted `unchecked` body's
  SHA-256 `5a0d73bb42a5f84b661655ea11fd01e41ca35dc3cba367ae5457ab1d941bc51e`.
  Helper and production binding is supplied by the current source hashes above.
- Both phases used the same command from the private source root:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,sync,unchecked \
  --test sys_process spawn_retains_error_when_child_closes_stdin_with_unsent_input_darwin \
  -- --exact --nocapture
```

The external `tools/run_scoped.py` bounded the sequence to 900 seconds with
three Cargo jobs. Private source, `CARGO_HOME`, target and test input lived
under `AGENT_RUNTIME_DIR`. The test itself uses a bounded child handshake,
4 MiB supplied stdin, the SDK's 65,536-byte maximum pipe size, a 1 MiB output
cap, and a 3-second public `Child.wait`.

## Observed RED/GREEN

One private test-only overlay inverted the final independently checked
sentinel-absence assertion. RED exited Cargo 101, one named test failed. It
first observed the same live child after fd 0 closed through `lsof`, with the
child's post-close receipt and 65,536 unread pipe bytes; then it reached the
deliberately wrong `.is_some()` assertion after checking the typed retained
BrokenPipe result, captured streams, cached `wait`/`try_wait`, idempotent
`kill`, direct-child/group absence, unchanged host and unrelated sentinel,
and sentinel reaping. The wrong assertion failed as intended.

The original test file was restored to the recorded SHA-256 in the same
runtime. GREEN exited Cargo 0, 1/1. Its log records live fd-0 absence, typed
`BrokenPipe` for `write child stdin`, both captured stream markers, direct
child reaped, group empty, host unchanged and sentinel preserved. The test
also asserts retained cached errors and exact sentinel cleanup before exit.
The scoped runner exited 0, the private lock stayed byte-identical, and the
exact owned outer scope was empty and removed. No foreign process or VM was
touched.

The original runner, source/mutation hashes, host/toolchain information,
statuses, RED/GREEN logs, cleanup receipt and verified `SHA256SUMS` are local
and unpublished at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-stdin-sync-unchecked/`.
The read-only independent review is `independent-review.md` in that directory;
it found no material issue for this named row. Cached-error checks compare
rendered error text, not every report field independently.
This one profile does not establish Windows, other feature combinations or
whole-ticket completion.
