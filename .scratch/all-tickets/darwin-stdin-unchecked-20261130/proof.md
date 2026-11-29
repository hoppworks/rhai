# Darwin pending-stdin BrokenPipe under `unchecked`

This is one Package B/C/F behavior row, not Ticket 03 or release closure. The
existing public-Engine regression was enabled for `unchecked`; its macOS SDK,
fd, process-identity and sentinel helpers now compile in that profile. The
Engine's string-size setter remains conditional because `unchecked` does not
expose that setter. The fixture now holds a duplicated pipe reader after
closing fd 0, writes a post-close receipt and waits for the observer to verify
the same live child before releasing the reader. No runtime process
implementation changed.

## Bound run

- Host: native macOS 27.2.1 arm64; Rust/Cargo 1.77.2.
- Fork-main base: `42680d4817ebe3a2f96b6ec6d042e01acb865257` plus the
  `tests/sys_process.rs` change, SHA-256
  `820ec1e0f12c76e1236a2c88f15fe94176eaee259828c943652a11f516441cf0`.
- Resolved `Cargo.lock` SHA-256:
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
  The unchanged Unix process implementation SHA-256 is
  `2eee89d216ab1edfab6e56b0e6f056195a3708b888395b9429c367412add25f6`.
- Both phases used `cargo +1.77.2 test --locked --features
  testing-environ,sys,unchecked --test sys_process
  spawn_retains_error_when_child_closes_stdin_with_unsent_input_darwin --
  --exact --nocapture` from one owned source copy, target and Cargo home inside
  the scoped runner. The changed fixture also passed the same targeted selector
  under base `testing-environ,sys` (exit 0, 1/1). One heavy run, three Cargo jobs and a 900-second outer
  deadline were declared before launch. The test uses a 3-second public wait,
  bounded fixture handshakes, 4 MiB of stdin and a 1 MiB output cap.

The control changed only the final independent sentinel-absence expectation
from `is_none()` to `is_some()`. It failed with exit 101 at that assertion
after the typed BrokenPipe, output, direct-child/group, host/sentinel and
sentinel-reap checks had been reached. The restored source passed 1/1 with
exit 0 in the same scoped invocation. The active SDK bounds were 16,384 and
65,536 bytes; the real child's unread pipe held 65,536 bytes before the
post-`close(0)` child receipt and independent lsof readback observed fd 0 absent
on the same live child (state `S` in RED, unchecked GREEN and base GREEN).
Only then did the observer release the held reader. GREEN retained typed
`BrokenPipe` for `write child stdin`,
complete stdout/stderr, cached wait/try_wait error, absent direct child and
group, unchanged host and unrelated sentinel, and an explicitly reaped
sentinel. The runner exited 0 and its exact owned session scope is absent.

Raw logs, statuses, source/lock hashes, control source, declared limits and
scope readback remain local and unpublished under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-stdin-unchecked-attempt05/`.
Attempts 01 and 02 in adjacent directories failed at compile time because
the newly enabled test still had cfg-gated helper/method dependencies. Attempt
03 had RED/GREEN behavior but the independent review found that its child was
already a zombie at the fd readback; attempts 04 and 05 use the corrected
handshake, with 05 the final source and cleanup order.
This proof covers only the named Darwin `unchecked`
selector. Linux `unchecked` remains provisional under its separate record;
Windows and other feature/process/release rows remain open.

The independent combined Standards/Spec follow-up review found no remaining
issue in attempt 05. It checked the post-close child receipt, live fd 0
readback, source/lock hashes, RED/GREEN/base statuses and exact cleanup.
