# Native POSIX P11 spawned-child symlink cwd denial — 2026-11-30

The public Rhai Engine and registered `SysPackage` with one read-only
filesystem root and an exact `/bin/sh` program allow-list rejects
`spawn("/bin/sh", #{ cwd: "escape", ... })` when `escape` is a symlink
inside the granted root pointing to a sibling outside directory. The error
is typed `SysError::Denied`. The outside sentinel stays unchanged and the
denied child writes no fixture record. The same test preserves its prior
absolute outside-root and `../outside` denial cases. A permitted in-root
cwd starts a real Child; its public PID equals the child-written PID, a
bounded public wait returns success/code 0, and `ESRCH` confirms reaping.
Absent fixture records prove no observed fixture effect, not a census of
every transient process.

The selected current test is
`tests/sys_process.rs::spawn_denies_outside_parent_and_symlink_escape_cwd_before_child_start`.
It extends and renames the prior selector at fork parent
`d9304e41d223897a029e2688a50d43091a233e45`. No product code changed.
The prior absolute/parent RED controls and their original selector remain
at [the earlier proof](../posix-p11-spawn-cwd-20261130/proof.md). Their two
record-absence assertions and the public route remain present; this package
adds one new symlink assertion control per host and reruns the complete
current selector in three profiles per host.

Both native hosts used source archive SHA-256
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
Comparison of its 515 files with this checkout found differences only in
the plan document, Unix process source and process integration test. The
latter two were overlaid from the current checkout with SHA-256
`778e7a52ac2066b9e594b2a51493ce4712235d912730c327577a2a197cfddb2b`
and `465e91221c1f3ed15032201894aa722e00380ceb35c17a25f8844302b32890f3`.
`Cargo.sys-msrv.lock` was copied into the private source as `Cargo.lock`;
its pre/post SHA-256 was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Both hosts used Rust/Cargo 1.77.2, and the recorded final source hashes
match their inputs and this checkout.

Under combined `testing-environ,sys,net,no_index,sync,metadata`, native
Darwin and Workhorse Linux each returned Cargo 101 at the deliberate wrong
symlink-record assertion after all three typed denials, sentinel readback,
permitted-child result and exact PID `ESRCH` readback. Libtest reported one
failed test. The restored source passed all three native profiles per host:

| Host | Feature profiles | Restored result |
|---|---|---|
| Darwin arm64/kernel 27.2.0 | Combined above; `testing-environ,sys`; `testing-environ,sys,only_i32,no_float` | Three Cargo 0, one passed each |
| Workhorse Linux x86_64/kernel 7.3.5 | Same three | Three Cargo 0, one passed each |

The combined-profile RED calibrates the identical symlink assertion used
by the other two GREEN profiles; it is not a profile-specific RED for those
profiles. Each host used one bounded `tools/run_scoped.py --timeout 1200`
invocation with explicit source cwd, a unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, private Cargo home/target inside
`AGENT_RUNTIME_DIR`, and two Cargo jobs. Both outer runners returned zero,
exported their logs and removed their exact owned runtime and empty
session. No foreign resource was changed. Unexpected-success cleanup
branches were reviewed statically; these successful runs did not exercise
them.

Original Darwin results are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-spawn-symlink/darwin/`;
its validated `SHA256SUMS` SHA-256 is
`ccad108177048c5ad2121be05af831e25d8ecb135ebf96015d5e833808c08143`.
Original Workhorse results are at
`/root/projects/rhai-dev-infra/verification-20261130-p11-spawn-symlink/workhorse/`;
their verified local mirror's manifest SHA-256 is
`4066e32398c7ce55cbc5e575462f97183c92f6cfacdbe84801f2cc73a356d04c`.
The original remote manifest, runner status and absent owned scope were
read back after export. The [initial independent review](initial-review.md)
reported Spec PASS but Standards BLOCK solely for a stale selector name
in the current P11 map; that reference is now corrected. The
[first focused follow-up](first-followup-review.md) confirmed the map fix
and found this proof link missing before the proof was added. Both
findings and corrections are retained. The [final focused review](final-review.md)
SHA-256 `f0585d207426331a15218e93b26f31f0c5a0c4c1c2d5328ab7684b8d2ebac4c4`
returned Standards PASS and confirmed Spec PASS remains applicable. It ran
no build or test.

This adds six named native host/profile P11 rows only. Other cwd forms,
Windows, full P11/Ticket 03 and release remain open.
