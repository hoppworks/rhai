# Darwin X21 zero-cap sync + unchecked — 2026-11-29

Status: independent read-only Standards/Spec review PASS for this named native
behavior row. The reviewer rehashed source and lock, checked the intentional
post-readback RED, restored GREEN, all four PID ESRCH observations and both
absent owned scopes.
This is one X21 feature/platform/toolchain row, not completion of X21, Ticket 03
or the release matrix.

The source was fork-main `9eee88d8239f8f6c39c452d71911bfc7c702239a` on
arm64 macOS 27.2.1, Rust/Cargo 1.77.2. The features were
`testing-environ,sys,sync,unchecked`, with Cargo defaults. `Cargo.toml` SHA-256
was `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
the restored `tests/sys_process.rs` SHA-256 was
`586cdca1c9267e075e42613d216185c8b998ece3dbe1ee318b4846d781010029`.
The archived 1.77.2 `Cargo.lock` was used under `--locked` and stayed byte
identical at SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The lock bytes are retained with the raw evidence.

The exact command, once with a private assertion-control overlay and then with
the original test file restored, was:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,sync,unchecked \
  --test sys_process zero_output_cap_reports_output_limit_with_an_empty_retained_prefix \
  -- --exact --nocapture
```

The test ran real Rhai scripts through the public Engine and `sys` package.
Each script used `/bin/sh`, a real child-record file and `max_output: 0`.
The control added `silent_stdout_len` only in the private copy, then demanded
`Some(0) != Some(0)` for the silent branch **after** the test read the child
record and independently checked `kill(pid, 0)` yielded ESRCH. It failed at
that named deliberately wrong zero-cap expectation (Cargo 101; test 0/1).
The control file SHA-256 was
`4c291069b67c6b1a0b510fdffe8043e7eebf026301029d7498261efbd907a6ee`.
The restored current-source test passed 1/1 (Cargo and runner 0), checking
silent success and complete empty streams, plus `OutputLimit` on the first
stdout or stderr byte with an empty retained prefix. It read each child-written
PID and checked ESRCH before logging `none`, `stdout` and `stderr` closure.
A separate host readback after the run found all four recorded RED/GREEN child
PIDs ESRCH and the exact session scope absent.

One scoped invocation ran RED then GREEN sequentially, with three Cargo jobs,
a 600 s outer bound, and source, target and Cargo home in the runner's private
runtime. The exact empty outer scope was retired. Raw logs, statuses, source
hashes, the archived lock, runner script and post-run PID readback are local and
unpublished at
`$HOME/projects/rhai-dev-infra/verification-20261129-x21-darwin-sync-unchecked-control/`.
An earlier targeted GREEN-only run with the same source/profile/lock also
passed; it is retained at
`$HOME/projects/rhai-dev-infra/verification-20261129-x21-darwin-sync-unchecked/`.

This does not establish every output-limit branch, unrelated process-lifecycle
case, Windows Job behavior, other feature rows or release readiness. It does
not claim a scheduler-independent wall-clock bound from the script's timeout.
