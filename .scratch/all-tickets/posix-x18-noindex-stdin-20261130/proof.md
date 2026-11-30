# Native POSIX X18 scalar unit-stdin acceptance — 2026-11-30

This packet supplies six exact host/profile results for the previously
cfg-excluded `no_index` X18 route. The public Rhai Engine executes
`run(program, #{ stdin: (), ... })` with registered `SysPackage` and an
exact executable allow-list. A private executable shell fixture reads its
stdin and writes `child-pid=<pid> stdin-eof=1` to an independent host file
only after observing EOF. The result has success/code 0, complete captures,
empty stderr and `stdin-eof` stdout. The host checks the child record and
the exact PID's `ESRCH` after the bounded five-second `run` call. This
proves EOF within the test bound, not scheduler-independent latency.

The new test is
`tests/sys_process.rs::scalar_unit_stdin_reaches_child_eof_without_collections`
at fork parent `e737883c0d20e8169d25eb58aacd648b666d71a9`. The prior
array-based `run_raw` X18 evidence remains applicable at its original
source/feature bindings. This package changes only the test file; product
code is unchanged.

Both native hosts used the same archived 515-file source SHA-256
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
Only the plan document, Unix process source and process test differed from
this checkout before extraction; the two Rust files were overlaid byte for
byte with current source snapshots SHA-256
`778e7a52ac2066b9e594b2a51493ce4712235d912730c327577a2a197cfddb2b`
and `9df6d5126c536249d8ea200da28d56a11a48a7afc0c46c0db190357f34dc6f96`.
`Cargo.sys-msrv.lock` was copied to the private source as `Cargo.lock`;
its SHA-256 was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Both hosts used Rust/Cargo 1.77.2. The two attempts on each host have
identical recorded source, manifest, build-template, test and lock hashes.

| Native host | Deliberate control | Restored profiles |
|---|---|---|
| Darwin arm64/kernel 27.2.0 | One intended wrong-output assertion RED101 under `testing-environ,sys,net,no_index,sync,metadata,unchecked` after child-file EOF and `ESRCH` | Combined GREEN0; `testing-environ,sys,no_index` GREEN0; `testing-environ,sys,no_index,only_i32,no_float` GREEN0 |
| Workhorse Linux x86_64/kernel 7.3.5 | Same intended RED101 and child/readback sequence | Same three GREEN0 results |

The first scoped invocation per host produced valid RED101 and combined
GREEN0 Cargo results. Its outer runner exited 1 **after** the GREEN because
the copied result checker still required `allowed_child_reaped=true` from
the previous P11 test. The actual X18 log instead recorded
`child_stdin_eof=true reap=ESRCH`; libtest reported one passing test.
The saved result was replay-classified against the corrected markers and
was not rerun. A follow-up used a checked separate script with only the
two previously unstarted base and integer profiles; both passed per host.
The first outer statuses remain 1, the follow-up outer statuses are 0.
No product defect is inferred from the stale checker.

Each invocation used `tools/run_scoped.py --timeout 1200` with an explicit
source cwd, a unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, private Cargo home and target in
`AGENT_RUNTIME_DIR`, and two Cargo jobs. Original outputs were exported
before exact own runtime/session cleanup. Both Workhorse scopes and the
original manifests were read back independently; foreign resources were
untouched. No build was retained or falsely claimed reusable.

Original Darwin evidence is under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x18-noindex-stdin/`
in `darwin/` and `darwin-followup/`.
Their verified manifest SHA-256 values are
`8927d1ed6ccf6800fd07e294c54547fc9c4e6c8fe9188c4afb0fb6f01b74edea`
and `51dafda624a212cb8b767e41ff69735e934605649ba07e76ec91a5f3937a5200`.
Workhorse originals are under
`/root/projects/rhai-dev-infra/verification-20261130-x18-noindex-stdin/`
in `workhorse/` and `workhorse-followup/`.
Their verified local mirror manifest SHA-256 values are
`c384c0beb3a15a61fad6db4b0a3dc7f71a956709af99b7075ece55cda9903444`
and `90cc4392afbbff3fff1bb7c3a4ba1f0941d6ec343630af668155eecc0a167b6c`.

The [independent combined review](independent-review.md) SHA-256
`f5721c0e356be503165d19ae6aa061cd6c80deef19b3ca8206fdafc3249f11f7`
returned Standards PASS and Spec PASS. It confirmed the saved RED/GREEN
classification, source/feature/lock binding, cleanup and proof links without
another build. **Six named native host/profile X18 rows are accepted.**
Windows, other profiles, all X18/Ticket 03 and release remain open.
