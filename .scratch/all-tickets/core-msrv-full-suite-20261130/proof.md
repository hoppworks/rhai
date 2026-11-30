# Current native POSIX default Core Rust 1.66 suite — 2026-11-30

Accepted two named compatibility cells: the current default-feature
`cargo +1.66.0 test --locked -- --test-threads=1` on native Darwin arm64
and Workhorse Linux x86_64. Each host returned Cargo 0 with 77 successful
top-level result groups: 379 passed, zero failed, one ignored and zero
filtered tests. The sole ignored test is the explicitly `rust,ignore`
`EvalContext::new_frame` documentation example, which needs surrounding
context values and was not executed. The suites include default Core
integration and documentation tests; they do not exercise the optional
`sys`/`net` contracts.

## Source, control and execution

Both hosts extracted the same 515-tracked-file archive from clean private
fork HEAD `49cb2536f0c98a02a1a514ef14c1280e0eda1caf`, excluding only
`.scratch`; archive SHA-256 is
`53abc0f1fd96e4d37e2eee3dfb9300260f538755f1ef6206d8f55bf5feb7f030`.
The independent reviewer compared every regular archive file with that
commit, including `codegen` and `build.template`. The private `Cargo.lock`
was copied from `Cargo.msrv.lock` and stayed SHA-256
`10167743cc915c557eeebd14917e4c8ee8d036d026fc1c1082c0a30f140410b3`.
The prior native Core 1.66 CI check, library unit target and public
`Engine::new().eval` wrong-43 RED101/restored-42 GREEN0 remain accepted
at [the Darwin proof](../core-msrv-current-20261130/proof.md) and
[the Linux proof](../core-msrv-linux-current-20261130/proof.md): the core
implementation and build inputs have not changed since their source.
The new suites themselves ran at the current archive revision. Changed
`tests/sys_process.rs` is feature-gated out of the default Core runs.

Each host used one unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/` for the existing
`tools/run_scoped.py --timeout 1800`, with private `CARGO_HOME`, target and
extracted source under `AGENT_RUNTIME_DIR`. The original runners saved
source/lock/host/toolchain receipts, exact Cargo output and status, the
77 result groups and cleanup before exiting 0. Cargo 1.66 first updated
its Git-based registry index, then compiled and completed the suites.
The exact private runtimes and empty outer sessions were removed and read
back absent. No foreign process or shared build was changed.

## Original receipts and review

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-core-msrv-full-suite/darwin/`;
  verified `SHA256SUMS` SHA-256
  `0927e47e5fc5354c240a7443ad4c0b618f47f842b6ee20159e03044d86c0cb70`.
- Workhorse originals:
  `/root/projects/rhai-dev-infra/verification-20261130-core-msrv-full-suite/workhorse/`;
  hashed and verified there, then mirrored to the matching Mac `workhorse/`
  directory and verified again. Manifest SHA-256 is
  `a0276cf16e082594f5d92dededd0c1b5fb68303ba192565f7d2ae6fa774ff892`.
- One independent read-only combined Standards/Spec review passed both
  cells on both axes without actionable findings. Its original
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-core-msrv-full-suite/review-final.md`
  has SHA-256
  `e3c9645b8251151aa6a8a776b9050f77eb865ba49da1d78233bfc6b9c72f9fc6`.

This accepts the current default Core suite on the two named hosts at
Rust 1.66.0. Native Windows, other Core feature combinations, optional
`sys`/`net` minimum and feature gates, and whole release remain open.
