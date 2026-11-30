# Current core Rust 1.66 gate on native Darwin (2026-11-30)

Status: combined independent Standards and Spec review **PASS** for the
current-source Darwin arm64/Rust-Cargo 1.66.0 core compiler gate, default
library unit target and a real Engine arithmetic example. This is one narrow
release-matrix slice, not complete core, platform or release acceptance.

## Source and execution

The curated source archive at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-core-msrv-current-darwin/attempt02/source.tar.gz`
was made from fork head `a1ec76af444f4941fe34bfb673973488fc1a3701`;
SHA-256 `332baaf1033a10d35d8823990bdccce8a4131fb514a9fe46fbb396d5c579ad03`.
The independent review matched all 441 regular archive files to that checkout.
The archive includes the local `codegen` workspace member, Cargo manifest,
build template, source, tests and examples. Its `Cargo.msrv.lock` SHA-256
`10167743cc915c557eeebd14917e4c8ee8d036d026fc1c1082c0a30f140410b3`
is the current lock introduced by infrastructure commit `5b8a8bb74`,
separate from the optional-package lock. The staged `Cargo.lock` and final
readback have that exact hash.

The exact current CI core command,
`cargo +1.66.0 check --locked --features decimal,metadata,serde,debugging,grain`,
exited 0 in attempt02. The same bounded private invocation ran
`cargo +1.66.0 test --locked --lib --target aarch64-apple-darwin -- --test-threads=1`;
it exited 0 with one passed library unit test. The default feature set and the
CI core feature set do not enable `sys` or `net`. The check log shows
transitive `libc`, so this is not a claim that no OS-related crate compiled.

A generated example used `Engine::new().eval` on `40 + 2`. Its source SHA-256
is `63e1f8672247e6be9183687b9c9c2f5222c29397ac5b5f42e2cd03ba7c71739d`.
Attempt02 compiled it and the deliberately wrong expected value 43 failed at
the intended Rust assertion with observed value 42 and process status 101.
The attempt02 runner then returned 1 because its output parser expected
unquoted `left: 42`; Rust 1.66 printed backticks around the value 42. The
restored case was not executed in attempt02.

Attempt03 reused the byte-identical source archive and generated example
source, built only that example under the same current lock and Rust 1.66,
and ran the **same binary** twice. Its wrong expectation failed 101 with
observed 42; its restored expectation passed 0 and printed
`core-msrv-engine value=42`. The build and outer scoped runner exited 0.
The attempt03 Cargo home was a private clone of existing download caches;
Cargo writes and target output stayed inside `AGENT_RUNTIME_DIR`. The
binary's hash is exported, but the compiled artifact was removed with its
private runtime.

Attempt01 is retained as pre-build preparation history: its first curated
archive omitted `codegen/Cargo.toml`, so Cargo could not load the workspace
and exited 101 before compilation or assertion. The corrected attempt02
archive includes this member. Neither attempt01 nor attempt02 is misclassified
as a failed core product gate. All three invocations used the existing
`tools/run_scoped.py` with unique absolute `TMPDIR` scopes and a 900-second
outer bound; exported logs, statuses, scripts, hashes and original checksums
precede exact empty-scope retirement. The original evidence and combined
review are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-core-msrv-current-darwin/`.

The earlier macOS core proof at
`../release-matrix-20261028/macos-core-166-current-attempt01/proof.md`
remains valid at its original lock and source. The new lock required this
current gate. Other core library/integration tests, Linux/Windows core rows,
optional `sys`/`net` MSRV, feature matrix, Ticket 03 and release remain open.
