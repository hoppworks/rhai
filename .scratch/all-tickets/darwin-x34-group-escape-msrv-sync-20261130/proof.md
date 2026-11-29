# Native Darwin managed timeout after leader group change: MSRV sync rows

Status: two targeted X19/X34 behavior rows on native Darwin; Ticket 03 and
release acceptance remain open. Independent read-only review passed for both
rows without findings.

Source: fork-main `709a3187c51f9dd25ca9c5b7c65b01af742344af` in an owned
source copy. Host: macOS 27.2.1 arm64. Compiler: Rust/Cargo 1.77.2. Features:
`testing-environ,sys,sync`. `Cargo.toml` SHA-256:
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
Selected and exported `Cargo.lock` SHA-256:
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The restored `tests/sys_process.rs` SHA-256 is
`586cdca1c9267e075e42613d216185c8b998ece3dbe1ee318b4846d781010029`;
the Unix product source SHA-256 is
`2eee89d216ab1edfab6e56b0e6f056195a3708b888395b9429c367412add25f6`.

The scoped invocation ran the same exact selector twice:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,sync \
  --test sys_process managed_timeout_kills_leader_after_it_changes_process_group \
  -- --exact --nocapture
```

For RED, only this test's final `timed_out == true` expectation was changed to
`false` in the private source copy. It failed at that assertion with Cargo
status 101 (`left: true`, `right: false`) after the child recorded its original
group and move into the fixture sentinel group. The sentinel was live and the
leader already absent at the public Engine return boundary. Restoring the
test file byte for byte yielded GREEN status 0, one passed test, `timed_out:
true` and the same independent observations. Both runs recorded exact fixture
and sentinel cleanup. An independent post-run `kill(pid, 0)` readback returned
ESRCH for each run's test process, sentinel and leader: six PIDs total.

The reviewed POSIX scoped runner held source, target, Cargo home and temporary
files in one owned runtime, with three Cargo jobs and a 600 s outer deadline.
It exited 0; the exact scope was removed. The Rhai script bound retained output
at 4096 bytes. The full runner script, lock bytes, source hashes, RED/GREEN
logs, statuses, limits, six-PID readback and scope record are retained locally
and unpublished under
`$HOME/projects/rhai-dev-infra/verification-20261129-managed-escape-msrv-sync/`.
The RED log SHA-256 is
`4fdb96b930a0ba0ead17e02b4d0ba5daae68287e7bf3c930972b3b039678ebe5`;
the GREEN log SHA-256 is
`a690f85fbb50c18c1687b025b41930d64a84f609e8885447c323fce078162c01`.

The independent read-only review of this checked `sync` row confirmed the exact
RED/GREEN assertion, source and selected-lock hashes, six ESRCH results and
absent scope. It requested only the lock-origin wording correction above.

## Additional `sync,unchecked` row

The same source, lock, native host, compiler, selector and private assertion
mutation were used under `testing-environ,sys,sync,unchecked` in a separate
scoped run. Its RED failed at the intended `timed_out` assertion with status
101 after the recorded group change, live sentinel and absent leader. Its
restored GREEN passed 1/1 with status 0 and the same observations. Both fixture
cleanup logs report leader ESRCH. A separate post-run readback found each
run's test, sentinel and leader PIDs absent (six ESRCH observations). The runner
exited 0 and removed the exact empty scope. The RED log SHA-256 is
`75cb0a63ce958efe36b0d73931184a113624727776fffc577526d238666e86d9`;
the GREEN log SHA-256 is
`0bad663a37853b7014241da8ec8327cdee52697ffb277cc711c42f450f0e4427`.
Raw logs, hashes, lock bytes, limits and readback are retained locally and
unpublished under
`$HOME/projects/rhai-dev-infra/verification-20261130-managed-escape-msrv-sync-unchecked/`.
The reviewer independently rechecked the source/lock and log hashes, exact
assertion site, both Cargo results, six PID absences and scope retirement.

These add only the named native Darwin Rust 1.77.2 checked and unchecked
`sync` cases to the earlier Rust 1.93.0 base-profile proof. The script's 0.5 s
timeout is an API deadline, not a scheduler-independent latency guarantee.
They do not establish other features, faults, Windows Jobs, escaped
descendants, or the release matrix.
