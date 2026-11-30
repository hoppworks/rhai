# Native POSIX X14/X16/X17 process I/O — 2026-11-30

Accepted named rows: native Darwin arm64 and LLLM Linux x86_64,
Rust/Cargo 1.77.2, under `testing-environ,sys` and
`testing-environ,sys,sync,unchecked`. The public Rhai `Engine` with registered
`SysPackage` calls `run` or `run_raw` against real OS children. This does not
close Windows, other feature profiles, Ticket 03 or A–F/release.

X14 returns empty stdout and stderr under a positive output cap. X16 sends
and exactly receives a 51-byte string. X17 sends a varied 1 MiB Blob while
the child concurrently emits 256 KiB on each stream and echoes the input;
the test compares the full 1,310,736-byte captured stdout, 262,144-byte
stderr and a separate child-written copy of the received input. Each child
writes a PID/exit or input-validation record. The host reads those records
and verifies direct-child reaping (`ESRCH`). The calls have five- or
ten-second timeouts, output bounds and unique temporary roots.

Three opt-in final wrong expectations, one per criterion, fire only after
the normal assertions and independent child readbacks. On **each** host,
all three base-feature RED controls exited Cargo 101 at the intended
assertion, with libtest `0 passed; 1 failed`. The restored three-test
selection passed under both base and `sync,unchecked` (`3 passed; 0 failed`,
Cargo 0). Both scoped runners exited 0, pre/post input manifests matched,
and exact owned build scopes were removed and independently read back absent.
The combined independent Standards/Spec/acceptance review returned PASS.

The older Darwin 1.93.0 [proof](../darwin-io-contracts-20261008/attempt-01/proof.md)
remains valid only at its original scope. Its cited Linux RED-control
directory was absent from both available checkouts; this package uses fresh
native controls and does not reconstruct that missing source. Other earlier
GREEN integration suites also retain their original feature and source
bindings; no repeat was run solely because this package was documented.

Fork parent: `805655be0bccd07bd8a3a50e4877e5fc1b3c3a6a`.
Candidate `tests/sys_process.rs` SHA-256:
`6bbef8839c8138eb524caf15f29d76a1f753b7985859ba23776c4592bdafae71`.
The reused immutable source archive SHA-256 was
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`;
the committed env and policy test overlays were
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`
and `305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`.
The optional resolved lock copied to private `Cargo.lock` was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
From the archive base to this parent, `src`, Cargo inputs and the shared
process-child fixture are unchanged. The only candidate diff is the three
test-only wrong expectations.

Darwin originals are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-io-darwin/`:
run script, input hashes, five case logs/statuses, runner/review outputs,
host/tool versions, cleanup and fresh Linux readback. Its 32-file
`SHA256SUMS` hashes to
`a69c903f75b09ebc3723e637698cf42583156bb23c98113951ca43a40fb661b0`.
Linux originals are in
`/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-process-io-linux-lllm/`;
the hash-verified local copy has 26 files and a `SHA256SUMS` hash of
`6b0c9536d4b70cd283ea51256deab9f681a62d5d90d5436ef9a3358060185506`.
Each host used one 1200-second bounded `tools/run_scoped.py` invocation,
unique absolute `TMPDIR`, private Cargo home and target, three Cargo jobs,
and exact owned cleanup after proof export. No product source changed.
