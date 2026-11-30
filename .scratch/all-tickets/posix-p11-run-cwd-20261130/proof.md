# Native POSIX P11 scalar run cwd denial — 2026-11-30

The public Rhai Engine with a registered `SysPackage`, one read-only filesystem
root and an exact `/bin/sh` program allow-list rejects both an absolute cwd in
a sibling directory and `cwd: "../outside"` as typed `SysError::Denied`.
The outside sentinel stays unchanged and neither denied fixture writes a child
record. A permitted in-root cwd starts a real child, returns success/code 0
with exact stdout, writes its PID independently and is reaped (`ESRCH`). The
`run` call has a five-second timeout. Missing child-written records establish
the absence of the fixture effect, not a census of every transient process.

The test is
`tests/sys_process.rs::scalar_run_denies_outside_and_parent_escape_cwd_before_child_start`.
It extends and renames the previous absolute-only test at parent fork commit
`f9091253357f1ba684f89a7e2a3f240ded4ea678`. No product code changed.
The prior absolute-only proof remains accepted at its recorded source and
selector name. The added parent-escape branch is the new criterion.

Both native hosts used the existing source archive SHA-256
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
Comparison of its 515 files with this checkout found only three differences:
this test, `src/packages/sys/process/unix.rs`, and the non-build plan document.
The first two were overlaid byte-for-byte with current snapshots SHA-256
`cbd09a089cf2ee2dd63736a879e6fe5eb32789b9b64b12eb7c3792be9c429ee6`
and `778e7a52ac2066b9e594b2a51493ce4712235d912730c327577a2a197cfddb2b`.
The private `Cargo.lock` copied from tracked `Cargo.sys-msrv.lock` remained
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Both hosts used Rust/Cargo 1.77.2. The original input and final hashes match.

On each host the combined `testing-environ,sys,net,no_index,sync,metadata`
profile ran two deliberate wrong-expectation controls. Cargo returned 101
twice at the intended final absence assertion, after both typed denials,
sentinel readback, successful allowed-child run, matching child-written PID
and `ESRCH`. The restored test then passed three exact profiles:

| Native host | Feature profile | GREEN result |
|---|---|---|
| Darwin arm64/kernel 27.2.0 | `testing-environ,sys,net,no_index,sync,metadata`; `testing-environ,sys`; `testing-environ,sys,only_i32,no_float` | Three Cargo 0, one passed each |
| Workhorse Linux x86_64/kernel 7.3.5 | Same three profiles | Three Cargo 0, one passed each |

The combined-profile RED calibrates the same assertions used by the other
two GREEN profiles; it does not claim separate REDs for those profiles. Each
host used one `tools/run_scoped.py --timeout 1200` invocation with explicit
source cwd, a unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, private Cargo home and target inside
`AGENT_RUNTIME_DIR`, and two Cargo jobs. Both outer runners returned zero,
exported their logs and removed their exact owned runtime and empty session.
No foreign process, worktree or VM was changed.

Original Darwin results are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-run-cwd/darwin/`;
its validated `SHA256SUMS` SHA-256 is
`514e5e83dca83ad2f403efd829fe3cd33dd91e67fb67a4d7de0c3952be23bab6`.
Workhorse originals are at
`/root/projects/rhai-dev-infra/verification-20261130-p11-run-cwd/workhorse/`;
the validated local mirror's manifest SHA-256 is
`dcf4bb1c81e6659f830c999c07658fa07662a009f84845dc038e8eb419af1812`.
The original remote manifest and absent scope were independently read back
after export. The combined read-only [review](independent-review.md) SHA-256
`cb7e48a284ddc60cbfdadd359cb49f9160ef9c13c41fa34e7e40c49fea713334`
returned Standards PASS and Spec PASS, without rerunning tests. It noted a
minor stale selector reference, corrected in the current P11 map.

This accepts six named native host/profile P11 rows. Other cwd forms,
Windows, full P11/Ticket 03 and release remain open.
