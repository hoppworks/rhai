# Native Darwin process argv and environment contract — 2026-11-30

Accepted named slices: X4 arguments with spaces and quotes; X5 literal
`$HOME`, `|`, `;`, `&&` and command-substitution text without an injected
marker; X6 a trailing empty argument; and X11 `env_remove` of inherited
`PATH`. This is native Darwin arm64/kernel 27.2.0, Rust/Cargo 1.77.2, at
`testing-environ,sys` and `testing-environ,sys,sync,unchecked`. It does not
close Ticket 03, Windows, other feature/toolchain rows, A–F or release.

The public Rhai Engine calls `run` against real child fixtures. For X4–X6,
`/bin/sh` receives the arguments as separate argv entries; its fixed script
writes each received value as NUL-delimited bytes to a host file. The parent
reads those exact bytes, confirms the marker for `$(touch ...)` is absent,
reads the child's PID/exit record and confirms direct-child reaping with
`ESRCH`. For X11, the child writes independent records showing `PATH` absent
after `env_remove` and present in a separate inheritance control; both
children have PID/exit records and `ESRCH` checks.

The test-only opt-in controls `RHAI_PROCESS_ARGV_WRONG_EXPECTATION=spaces`,
`metachar` and `empty` invert one final argv or marker assertion after the
normal exact-byte/readback checks. `RHAI_PROCESS_ENV_REMOVE_WRONG_EXPECTATION`
expects inherited `PATH` in the removed-value child after both independent
environment readbacks. Each of four base-profile Cargo commands exited 101
at its intended assertion with `0 passed; 1 failed` in libtest. Restored
selectors under base and `sync,unchecked` each exited 0 and reported
`1 passed; 0 failed`; all four GREENs show the child-written observations.
No product code changed.

The fork parent was `e18a77c76084a513c1e6f2d033d1d404cb90ffe2`.
The candidate `tests/sys_process.rs` SHA-256 is
`4a1d095a4e9030ccea116a185d9631cebec81b08d7fb0b34d22c5dc24a02a1df`.
The reused immutable base archive SHA-256 is
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`;
the committed env/policy test overlays are
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`
and `305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`.
The optional lock copied to `Cargo.lock` is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The archive differs from current executable sources only in these three test
files; Cargo and product sources match. Pre/post input hashes agree.

The exact commands, statuses/logs, runner, source inputs, host/tool versions
and combined review are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-process-argv-env/`.
`SHA256SUMS` inventories 35 original files and hashes to
`9b68a92ba4779ce58c871ba001e0594e7a0fbca232e0ab47244af88141328710`.
One `tools/run_scoped.py --timeout 1200` invocation used an owned absolute
`TMPDIR`, private `CARGO_HOME` and target under `AGENT_RUNTIME_DIR`; it
returned 0. Its runtime and exact empty session directory were removed
after result export. The combined independent Standards/Spec/acceptance
review returned PASS without a blocking issue.

The prior Linux x86_64/Rust 1.77.2 baseline proof at
`.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md`
retains only its original revision and feature scope. Default-off controls
do not alter ordinary test behavior; this native Darwin run does not claim
a current-source Linux row or native Windows acceptance.
