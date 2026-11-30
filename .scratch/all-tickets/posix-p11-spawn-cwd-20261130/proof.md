# Native POSIX P11 spawned-child cwd denials — 2026-11-30

The final focused independent review accepts **six exact host/profile P11
rows** with Standards PASS and Spec PASS. Public Rhai `Engine` plus registered
`SysPackage` rejects `spawn("/bin/sh", options)` with both an absolute cwd in
a sibling directory and `cwd: "../outside"` as typed `SysError::Denied`.
Neither denied fixture writes a child record and the sibling sentinel stays
unchanged. A valid in-root absolute cwd starts a real child; the public PID
matches its child-written PID, the result reports success/code 0, and an
independent `ESRCH` check observes reaping after a bounded public wait.
Missing fixture records prove no observed child-start effect for these two
commands, not absence of every possible transient process.

The test is
`tests/sys_process.rs::spawn_denies_outside_and_parent_escape_cwd_before_child_start`.
The fork parent is `cf91effc87aac79dd221df92792194b9ace1d29b` and
only this new test changed; no product code changed. Both hosts used the
corrected immutable source archive SHA-256
`cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`
from source `bab7fe85525b7f6ab78771f2ce1a94c979d0895e`, with the
identical final test overlay SHA-256
`8b25359356e8a8c7f27b580c3953b53bad1b3dadc789a61760b7d0c7f0afa198`.
Their private `Cargo.lock` was copied from the tracked optional
`Cargo.sys-msrv.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`,
and was unchanged after execution. Input manifests bind the Cargo manifest,
build inputs, Unix process implementation and test to the same hashes on
both hosts. Rust and Cargo were 1.77.2.

Two wrong-expectation environment controls invert only the final absence
assertion, first for the absolute path, then for the parent escape. Each
native host returned Cargo 101 twice at the named assertion after the typed
denials, sentinel and allowed-child PID/reaping readbacks; libtest reported
one failed test each time. The same unmodified test snapshot then passed
three exact profiles per host:

| Native host | Restored feature profiles | Result |
|---|---|---|
| Darwin arm64/kernel 27.2.0 | `testing-environ,sys,net,no_index,sync,metadata`; `testing-environ,sys`; `testing-environ,sys,only_i32,no_float` | Three Cargo 0; one passed each |
| Workhorse Linux x86_64/kernel 7.3.5 | Same three profiles | Three Cargo 0; one passed each |

The test retains an unexpectedly returned Child in a Rhai Scope, requests
bounded public kill/wait on unexpected success, PID-query failure or wait
failure/timeout, and checks independent PID absence when an identity is
available. Its diagnostics say `complete=false` if terminal cleanup and
reaping cannot be established. The terminal-map shape, PID conversion and
public/child-record identity comparison are checked before reporting
complete cleanup. The normal positive path checks `ESRCH` before parsing the
result map. These **failure paths were reviewed statically**; the successful
native runs did not dynamically exercise them.

## Attempts, review and resource custody

The original candidate passed its behavioral RED/GREEN rows on both hosts,
but the combined independent review BLOCKED Standards because unexpected
Child success discarded the handle and a timed-out wait lacked verified
cleanup. Darwin attempt02 stopped before assertions at a test-only Rust
syntax error. Corrected attempt03 passed both native behavioral packets;
its focused review still BLOCKED two adjacent cleanup paths: failed public
PID lookup and malformed terminal result before `ESRCH`. A cheap static
preflight found three more diagnostic risks in the same helper (terminal
shape, PID range and identity mismatch). Darwin attempt04 stopped before
assertions at test-only `Result` versus `Option` type errors. The final
attempt05 corrected those issues and passed both native packets. Neither
pre-assertion compile error is counted as an expected RED or a product
failure. Two requested fresh advisory launches failed before analysis with
service status 403; they contributed no finding. The original BLOCKs and
all attempts remain in the evidence tree.

Each native invocation used `tools/run_scoped.py --timeout 1200`, a unique
absolute `TMPDIR` under `~/.local/share/agent-builds/rhai/`, private source,
Cargo home and target under `AGENT_RUNTIME_DIR`, and two Cargo jobs. The
history contains five Darwin and three Workhorse owned build scopes: two
Darwin scopes stopped at compilation, and the other six host runs reached
their intended tests. Each runner removed its private runtime and empty
session scope; the exact final session paths were read back absent. Foreign
work and the Windows VMs were untouched. No cost or wall-time total was
measured, so none is inferred.

Final Darwin originals are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-spawn-cwd/darwin-attempt05/`;
its validated `SHA256SUMS` SHA-256 is
`5542b69b967bb99c2861627ddd6d983e74cf7b0b7bdf874f71ea55da93e691a7`.
Workhorse originals are at
`/root/projects/rhai-dev-infra/verification-20261130-p11-spawn-cwd/workhorse-attempt05/`;
its validated local mirror has `SHA256SUMS` SHA-256
`ab91f3d24e74316636217341a114a9e7eee1933e3f9126e70d698343a504471d`.
The final review at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-spawn-cwd/final-review.md`
is SHA-256
`cd4c89a6bfb06cd8cec9d113d47b8347db5c2b5638ebc38312c1bc37d3884309`.
The earlier absolute-`run` and opened-root/symlink proofs remain separate
at their recorded source/profile scope. Other cwd forms, native Windows,
whole P11/Ticket 03, A–F and release remain open.
