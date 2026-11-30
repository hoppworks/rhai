# Native Darwin process no-start contract — 2026-11-30

Accepted named slices: P2 default process denial, P10 nonmatching program
allow-list denial with matching success, X2 missing executable, and X8 missing
working directory. This is native Darwin arm64/kernel 27.2.0, Rust/Cargo
1.77.2, at `testing-environ,sys` and `testing-environ,sys,sync,unchecked`.
It does not close Ticket 03, Windows, other feature/toolchain rows, A–F, or
release acceptance.

The public Rhai Engine registers `SysPackage` and invokes `run` against the
real test executable. The default and mismatching policies return `Denied`
without a child record; an exact allow-list control starts the child, reads
its record independently and verifies direct-child reaping via `ESRCH`.
For a missing executable and a missing cwd, the Engine returns `SysError::Io`
with `NotFound`, the expected operation and target, and no child record. A
valid executable control first proves that the record path works and that
the child is reaped.

The test-only `RHAI_PROCESS_NO_START_WRONG_EXPECTATION` values `default`,
`allowlist`, `program` and `cwd` each invert one final marker assertion after
all normal observations and the positive child control. On the base profile,
all four Cargo commands exited 101 at their corresponding deliberate
assertion; each libtest result was `0 passed; 1 failed`. Restoring the
ordinary expectation produced four Cargo 0 / `1 passed; 0 failed` results:
both exact test selectors under base and under `sync,unchecked`. The GREEN
logs include absent denied/missing markers, matching child records and
`ESRCH` readback. No product code was changed.

The fork parent was `b29ccf47e1fa9aecd438ef58553b5e8a59c1ced7`.
The candidate process-test overlay SHA-256 is
`3f3f838dc63894b1189b252ae1386d69f545431ea5429245377da22ce01de68d`.
The immutable base archive SHA-256 is `f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`;
the env and policy test overlays are `d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`
and `305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`.
The optional `Cargo.sys-msrv.lock` copied to `Cargo.lock` is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The archive differs from this candidate's executable sources only in those
three test files; Cargo and `src/packages/sys/process.rs` match exactly.

The exact runner, commands, status/log pairs, source and post-run input hashes,
host/tool versions, and combined read-only review are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-process-no-start/`.
`SHA256SUMS` inventories 35 original files and itself hashes to
`691668e45ade430017a43be7f334b2b0c39ec3e621ee5ee629a88209c9447a2a`.
The single `tools/run_scoped.py --timeout 1200` invocation used an owned
absolute `TMPDIR`, private `CARGO_HOME` and target directory under
`AGENT_RUNTIME_DIR`; it returned 0. Its runtime and exact empty session
directory were removed after proof export. The combined independent review
returned PASS with no blocking Standards, Spec or acceptance finding.

The earlier Linux x86_64/Rust 1.77.2 baseline proof at
`.scratch/rhai-wayfinder-replan-20261008/results/linux-process-minimum-20261008T201200Z-6e2ba1d7/proof.md`
remains valid at its recorded historical revision. The default-off test-only
hooks do not change that behavior, but this Darwin run does not establish a
current-source Linux row or any native Windows result.
