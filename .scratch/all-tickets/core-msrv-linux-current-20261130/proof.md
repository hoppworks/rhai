# Current core Rust 1.66 gate on native Workhorse Linux (2026-11-30)

Status: one independent combined Standards and Spec review **PASS** for the
native Workhorse Linux x86_64/Rust-Cargo 1.66.0 current-source core compiler
gate, default library unit target and real Engine arithmetic example. This
is one narrow release-matrix slice.

## Binding and execution

The Linux run reused the exact curated 441-file source archive from the
reviewed Darwin core gate: source head
`a1ec76af444f4941fe34bfb673973488fc1a3701`, archive SHA-256
`332baaf1033a10d35d8823990bdccce8a4131fb514a9fe46fbb396d5c579ad03`,
and generated example SHA-256
`63e1f8672247e6be9183687b9c9c2f5222c29397ac5b5f42e2cd03ba7c71739d`.
Only documentation changed between that source head and the current fork
head at review; Cargo manifests, `Cargo.msrv.lock`, build inputs, codegen,
source, tests and example inputs are unchanged. The current core lock and
staged `Cargo.lock` each hash to
`10167743cc915c557eeebd14917e4c8ee8d036d026fc1c1082c0a30f140410b3`.

The original Workhorse run used the existing
`/home/workhorse/projects/agent-skills/tools/run_scoped.py` with a unique
absolute `TMPDIR` scope and a 900-second bound. Its private `CARGO_HOME`
and target stayed under `AGENT_RUNTIME_DIR`; shared registry and Git
downloads were only read and cloned into the private Cargo home. The
source and example hashes were checked before Cargo. Workhorse had Rust
and Cargo 1.66.0 installed and 638 GiB free on the actual build
filesystem before launch. The own runner returned zero and removed
its private runtime.
The exact empty owned session scope was retired after original evidence
export and its absence read back.

The current CI core command,
`cargo +1.66.0 check --locked --features decimal,metadata,serde,debugging,grain`,
exited 0. The default-feature
`cargo +1.66.0 test --locked --lib --target x86_64-unknown-linux-gnu -- --test-threads=1`
exited 0 with one passed unit test. The generated public
`Engine::new().eval` example built 0; the same binary's deliberately
wrong expected value 43 failed at observed 42 with status 101, then the
restored expected 42 returned 0 and printed `core-msrv-engine value=42`.
The exact binary hash is exported, although the binary itself was removed
with the runner's private runtime. The selected default and CI core
features do not enable `sys` or `net`.

## Evidence and limits

The original Workhorse folder
`/root/projects/rhai-dev-infra/verification-20261130-core-msrv-current-linux/`
contains the run script, archived source, host/toolchain/input/lock receipts,
all Cargo and Engine logs/statuses, runner status, exact cleanup record and
`SHA256SUMS`. A verified local mirror is at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-core-msrv-current-linux-workhorse/`.
The independent reviewer checked the local mirror without remote contact,
builds or tests and passed both axes. The prior native Darwin proof remains
separate at `../core-msrv-current-20261130/proof.md`.

Only the named Linux core compiler, one library unit and Engine example
are accepted. The complete core test suite, optional `sys`/`net` minimum,
Windows, other feature rows, Ticket 03 and full release remain open.
