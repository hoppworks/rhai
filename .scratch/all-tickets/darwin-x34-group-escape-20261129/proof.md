# Native Darwin managed timeout after leader group change

This is one X19/X34 process row, not Ticket 03 or release acceptance. Source is
fork-main `4afb205e80372a3b43379ef97921d090339a7198`. The test body is
`tests/sys_process.rs::managed_timeout_kills_leader_after_it_changes_process_group`.
`Cargo.toml` SHA-256 is `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
the restored `tests/sys_process.rs` SHA-256 is
`3758585e5038f70a01f22bb6cafaa12794375bc6ee42de64930991ccbc49cb08`;
the generated `Cargo.lock` SHA-256 in the source copy is
`1f7014d7558c65c2a507e7a0036222509fbcde9e8126b08b82c8866a54b20866`.
The lock bytes were not exported before runtime deletion, so that recorded
hash cannot be independently rehashed from this packet.
Host: native arm64 macOS 27.2.1, rustc 1.93.0, default Cargo features plus
`testing-environ,sys`.

The exact targeted command, first with only the final `timed_out == true`
expectation changed to `false`, then with the original test file restored, was:

```sh
cargo test --features testing-environ,sys --test sys_process \
  managed_timeout_kills_leader_after_it_changes_process_group -- --exact --nocapture
```

The public Engine ran the registered `sys` package against a real child. The
child recorded its original process group and its move to the separate fixture
sentinel's group. Both runs observed the sentinel live at the API boundary and
the exact leader absent before return. The deliberate wrong expectation failed
at the `timed_out` assertion (`left: true`, `right: false`), after those
observations. The restored command passed 1/1 in 0.53 s with `timed_out: true`.
Both test logs record exact fixture and sentinel cleanup with ESRCH. A separate
post-run readback checked the test, sentinel and leader PIDs from both runs:
all six returned ESRCH, and no owned session scope remained.

One scoped invocation ran RED then GREEN sequentially, with three Cargo jobs,
a 600 s outer deadline, and source/target/Cargo home in its private runtime.
The Rhai script set `max_output: 4096`. The runner exited 0 and retired its
exact empty session scope. Raw logs, statuses, source and lock hashes, limits,
the runner script and PID readback are retained locally at
`$HOME/projects/rhai-dev-infra/verification-20261129-managed-escape/`.
Earlier setup attempts are excluded from product proof: one invoked the
non-executable runner path directly; another archived large historical
`.scratch` files under a 32 MiB file-size limit; a later attempt omitted those
files but sent SIGXFSZ to rustc under the same limit before tests. Only the
compiler-abort logs are retained. A successful earlier
RED/GREEN attempt without exported lock hash is retained as `attempt03-*`.

This does not verify escaped descendants, fault-injection paths, output-limit
cancellation, Windows Jobs, other feature profiles or the release OS/MSRV
matrix. The test's 0.5 s timeout is not a scheduler-independent latency bound.

An independent read-only review passed the named behavior claim after checking
the source hashes, exact RED/GREEN assertion sites, cleanup logs and six PID
readbacks. Its documentation corrections are reflected above. The review did
not accept a broader X34, Ticket 03 or release claim.
