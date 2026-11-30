# Native POSIX Managed descendant deadline with cleanup wait fault — 2026-11-30

## Candidate and scope

The public Rhai `Engine` calls the registered `SysPackage` Managed `run` API.
Its real leader starts a worker and leaf in the same child-led process group.
Before the trigger, a native observer records each PID, parent, group and start
identity. The leader writes one flushed `T` byte, then remains blocked until its
two-second public deadline. An injected non-consuming cleanup wait failure tests
whether the primary `Timeout` cause survives secondary cleanup failure, the
immutable incomplete report retains the exact libtest header and `T`, and the
owner remains held at return before service retirement. The existing
`OutputLimit` case shares the modified fixture and is an affected regression.
This changes test code only; the production process implementation is unchanged.

Source: private-fork HEAD `af209d129139a5456e647a6779e92d30dc6518a5` plus the
test-only `src/packages/sys/process/unix.rs` overlay SHA-256
`8e4eaa5a926b146d70c8c226b801902ed151f8e8cbe74917b8d3c136ea266af7`.
The predecessor 516-file source archive is SHA-256 as recorded in
`source.sha256`; between its base `0a70d0a783269415e376f39c665bfb0674b6a60b`
and HEAD, only this test source plus documentation/proof files changed. The
overlay replaces the archive's Unix source before compilation. Both hosts use
the unchanged optional `Cargo.sys-msrv.lock` SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

## Results

Native Darwin arm64/kernel 27.2.0 and Workhorse Linux x86_64/kernel 7.3.5
each used Rust/Cargo 1.77.2. On each host the timeout selector under
`testing-environ,sys` returned intended RED 101 at the deliberately false
worker-absence assertion *after* exact cleanup. Its restored GREEN and the
affected OutputLimit regression returned 0 under both
`testing-environ,sys` and
`testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float`:
four one-test GREEN cases per host. Every case checked the native pre-trigger
chain, retained/retired owner, frozen typed report, secondary diagnostic and
exact outer cleanup without fallback participation. A separate Python host
process read back all 15 recorded PIDs and five groups as `ESRCH` per host;
Linux additionally recorded ten exact adopted-child `waitpid` receipts.
Both private runners exited 0 and removed their empty owned session scopes.

Original source archive, overlay, scripts, commands, full logs, statuses,
per-case host readback, tool versions and cleanup receipts are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-desc-timeout-fault-posix/`
for Darwin and the `linux-workhorse/` mirror of
`/root/projects/rhai-dev-infra/verification-20261130-managed-desc-timeout-fault-posix-linux-workhorse/`
for Linux. The Mac root contains 73 files with manifest SHA-256
`11f4f38d2b140cda800d022e1257a33cb44e7bc0889030f0c2912e3b0d8a82b2`;
the mirrored Linux root contains 36 files with manifest SHA-256
`986938c996ddda28e27a2f9ae67270b61158044b8eed6cb1b1b1b2054a558fb8`.
The scoped runner SHA-256 matched on both hosts at
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

Combined independent Standards/Spec review: **PASS**. The reviewer rechecked
the source/lock and both manifests, intended post-cleanup RED, affected GREENs,
native identities and exact cleanup without another run. This is one injected
deadline-fault slice of X34/Package B. It does not prove a natural kernel wait
failure, held-zombie boundary, native Windows Job behavior, whole X34, Ticket
03, Package C, or release acceptance.
