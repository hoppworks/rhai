# Native POSIX Managed descendant cleanup-wait fault — 2026-11-30

## Named acceptance candidate

The Darwin test accepted in
[`darwin-managed-desc-fault-20261130`](../darwin-managed-desc-fault-20261130/proof.md)
is enabled on Linux with a fixture-local subreaper. The exact public
`Engine`/registered `SysPackage` script runs a Managed leader, worker and
leaf. A native observer confirms all three live PID, parent, group and start
identities before acknowledging the real 8,192-byte stdout write. The public
4,096-byte cap triggers `OutputLimit`; a test-only hook then makes the cleanup
wait fail without consuming the leader's wait result. The host checks the
typed error, exact cap prefix (libtest header followed only by `X`), frozen
incomplete report, secondary diagnostic and retained then retired custody.

The tested source is private-fork HEAD
`70601e6fb079c4394cced0a852ffddb5dc15f336` plus only the test-code
change in `src/packages/sys/process/unix.rs`, SHA-256
`bbd95542684eacaa744af610a58dc46ab5a7721b832cba4b6d66ab4c8739483d`.
The same 516-file current-source archive SHA-256
`0a3a8e6c8b1851d9f9fa7d04487fb7a73e26d45ec15eec549e585b8a3a42d18a`
ran on native Darwin arm64/kernel 27.2.0 and Workhorse Linux
x86_64/kernel 7.3.5 with Rust/Cargo 1.77.2. On each host,
`Cargo.sys-msrv.lock` was copied to `Cargo.lock` and stayed at
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Each host first compiled and listed the exact selector. The deliberately
false post-cleanup worker assertion under `testing-environ,sys` returned
Cargo 101 with final one-test FAILED. Restored base and
`testing-environ,sys,sync,unchecked` each returned Cargo 0 with final
one-test PASS. The same source and assertion were used in both profiles;
no separate `sync,unchecked` RED is claimed. Each run recorded the three
pre-trigger identities, `owner_retained=true`, `owner_retired=true`, exact
output and diagnostic assertions, member/group closure and no participating
fallback. Separate host Python processes queried every recorded leader,
worker, leaf and group after each Cargo result: **nine PIDs and three groups
were `ESRCH` per host**. The intentionally failed control completed cleanup
before its assertion.

On Linux, only the fresh nested fixture host sets
`PR_SET_CHILD_SUBREAPER`. After the cleanup service is released it waits on
the exact adopted worker and leaf PIDs; six successful waits across the
three cases recorded raw status 9. Native `/proc/<pid>/stat` reads validate
parent chain, group and start ticks before the trigger. This makes reaping
independent of the machine's PID 1. It does not assert a separately held
zombie boundary before the exact waits. On Darwin, `proc_pidinfo` supplies
the same pre-trigger identity oracle and exact member/group absence follows
without a fixture subreaper.

Original commands, source archive/patch, scripts, logs, status files,
per-case host readback, tool versions and cleanup receipts are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-desc-wait-fault-posix/`
for Darwin and
`/root/projects/rhai-dev-infra/verification-20261130-managed-desc-wait-fault-posix-linux-workhorse/`
for Linux. A byte-identical Linux mirror is under the Darwin proof root's
`linux-workhorse/` directory. The Linux 34-entry manifest SHA-256 is
`76acc99c1641a97841280bfb286ebf8ffe5b1f63559ca9efce8f26d7c6a9b9b9`;
the 71-entry Darwin-root manifest SHA-256 is
`98672cff3eb172c566d8f3ae3a9636de8397b6f9dabba5ecdfa25b51a7c5dae8`.
The scoped runner SHA-256 matched at
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
Each host used one bounded 900-second runner with an absolute unique
`TMPDIR`, private Cargo home and target in `AGENT_RUNTIME_DIR`, two build
jobs and exported results; both outer runners exited 0 and removed only
their empty owned session directories. A read-only Workhorse preflight found
`rg` absent and used `grep` for the archive inventory before either build.

Combined independent Standards/Spec review of this final POSIX extension is
**PASS** for the named rows. The first review blocked an inaccurate plan
sentence that placed the Engine host outside the fixture's subreaper policy;
the plan now states that the fresh nested Engine host itself sets the policy.
The focused recheck passed without another build or code change. The prior
Darwin source-bound proof and its PASS remain preserved.
This package does not claim `no_float`/`no_index` descendant-fault profiles,
natural kernel wait faults, held-zombie boundary behavior, Windows Jobs,
whole X34, Package C, Ticket 03 or release acceptance.
