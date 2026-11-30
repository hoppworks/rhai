# Native Linux pending-stdin BrokenPipe under `sync,unchecked`

Status: combined independent Standards/Spec review PASS. This is one
Package B/F and Ticket 03 behavior row on native LLLM Linux x86_64 at Rust
1.77.2 with `testing-environ,sys,sync,unchecked`; no whole-ticket or release
completion is claimed.

## Exact source, host and one scoped run

- Clean fork-main source `585782c7dc72d46228dc0b3512b8cef5bb4274ea`
  was exported as a tracked-source tarball excluding `.scratch`; archive
  SHA-256 `60cb4ccfd8a54f14242d3b10a26a689b5ad0b0598e5bd0aaac7f235a85549623`.
  The 1,492,941-byte archive was independently hash-checked after transfer
  to LLLM and before extraction into the private scoped runtime.
- Native LLLM Linux kernel `7.3.5-ogc3.1.fc45.x86_64`, Rust/Cargo 1.77.2.
  `Cargo.toml` SHA-256 `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
  `tests/sys_process.rs` SHA-256 `9ad494250fe2ad7b827b3148f05c38f3de70796462a683f1c261965bff5b0b3e`;
  `src/packages/sys/process/unix.rs` SHA-256 `f167f6514ee1e4c83d211e9449c84b26c6a82031d23687bb3388dd36b47a8f6a`;
  Linux child fixture SHA-256 `5401a450f681204f59118a4cd8340206e5c922a07bcac4732e145ae198cd274c`.
- The tracked `Cargo.sys-msrv.lock` was copied to private `Cargo.lock` and
  remained SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
  One scoped invocation used three Cargo jobs, `--locked`, private
  `CARGO_HOME` and target under `AGENT_RUNTIME_DIR`, and a requested
  900-second outer runner limit. The exact outer invocation was not separately
  archived; its status and cleanup receipt were.

The exact RED and restored GREEN Cargo command was:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,sync,unchecked \
  --test sys_process spawn_retains_error_when_child_closes_stdin_with_unsent_input \
  -- --exact --nocapture
```

## Behavior and limits

The existing test calls public `Engine` `spawn` and `Child.wait` against a real
child with 4 MiB supplied stdin and a measured 65,536-byte pipe. It observes
child readiness, a full open pipe and close intent, then checks bounded wait,
explicit kill, terminal result, direct-child reaping, group absence, host and
unrelated sentinel survival, sentinel reaping and both captured stream markers
before the primary-cause assertion.

The private test-only RED replaced that last typed-BrokenPipe expectation
with an intentionally wrong Unit expectation. Cargo exited 101; one named
test failed at `LINUX_SYNC_UNCHECKED_EXPECT_UNIT_CONTROL` after the final
cleanup marker. The current correct test file was restored to its original
hash in the same private runtime. GREEN exited 0, 1/1. Its assertions require
the typed `ProcessCause::Io` for `write child stdin`, the exact executable
target, a nonempty OS message and unchanged cached terminal errors. Both
logs record a 65,536-byte pipe, 4 MiB input, stream markers, child/group
cleanup, live host and unrelated sentinel, and no timeout.

Neither RED nor GREEN independently observes fd 0 absent **while the same
child is live** (`fd0_absent_while_live=false`). The evidence supports the
pending-input BrokenPipe behavior and close intent, not that stronger live-fd
custody claim. This is the same limit recorded for the earlier Workhorse
`unchecked` row. The test's exact cleanup and successful final result are
separately recorded.

The scoped runner exited 0 and removed its private runtime; the exact empty
outer session was removed. The original source archive, runner script,
source/mutation hashes, statuses, logs, host/toolchain record, cleanup receipt
and `SHA256SUMS` were hash-verified on LLLM and again after copying to
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-linux-stdin-sync-unchecked-lllm/`.
The independent read-only review is retained there as `independent-review.md`.
It found no material issue for the narrow behavioral row. A later exact
remote readback (`postreview-remote-readback.txt`) also found the owned scope
absent and the source archive hash unchanged.
The LLLM original evidence directory remains as the source of the transfer;
no foreign build or process was interrupted. Other platform/feature rows and
the full Package B/F, Ticket 03 and release criteria remain open.
