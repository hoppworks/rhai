# Native POSIX P11 cwd completion slice — 2026-11-30

Two public `Engine`/registered `SysPackage` cases extend the accepted cwd
contract. Scalar `run` now denies a symlink inside the granted root that points
to a sibling outside directory; the sibling sentinel is unchanged and the
denied child leaves no record. The test retains absolute and `../outside`
denials and a permitted real child with PID/`ESRCH` readback. A separate
`spawn` case observes the opened filesystem root after its original path is
renamed and replaced by an outside symlink: the real child writes its PID and
`pwd -P` under the renamed root, the host reads both records independently,
the public output agrees, and bounded `wait` reaps the PID. The existing
`run_raw` root replacement and symlink denial assertions remain in that test.

The selected tests are
`scalar_run_denies_outside_parent_and_symlink_escape_cwd_before_child_start`
and `process_cwd_uses_the_opened_filesystem_capability_after_root_replacement`
in `tests/sys_process.rs`. This package changes only the test source; the
Unix production source SHA-256 remains
`778e7a52ac2066b9e594b2a51493ce4712235d912730c327577a2a197cfddb2b`.
The test source SHA-256 is
`e0ee41daba58a1f20038edb1dbfb486c80d7ebe793ed83b576aefeff3a92b416`.
Both hosts used the same 515-file source archive SHA-256
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
Comparison with this checkout found only the plan, Unix process source and
process test different; the latter two were overlaid byte-for-byte. The
optional `Cargo.sys-msrv.lock` was copied to the private source as `Cargo.lock`
and stayed at SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

On native Darwin arm64/kernel 27.2.0 and Workhorse Linux x86_64/kernel 7.3.5,
each with Rust/Cargo 1.77.2, two deliberately wrong post-readback assertions
returned Cargo 101 with one failed test each: the denied symlink child record
was asserted present, and the spawned cwd was asserted to be under the
outside root. The restored assertions passed seven selected native cases per
host. `run` passed combined
`testing-environ,sys,net,sync,metadata,unchecked`, the same combination with
`no_index`, base `testing-environ,sys`, and integer
`testing-environ,sys,only_i32,no_float`. The `spawn` root replacement test,
which requires array arguments, passed the same three profiles excluding
`no_index`. The combined RED controls use the same assertions in the other
GREEN profiles; they are not separately observed REDs for every profile.
The [saved validation](validation.txt) checks all statuses, intended
assertions, test results, PID/cwd markers, source/lock hashes and runner exits.

Both hosts used one bounded `tools/run_scoped.py --timeout 1200` invocation
with an explicit source cwd, two Cargo jobs, a unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/` and private Cargo home/target under
`AGENT_RUNTIME_DIR`. Both outer runners exited zero and removed their exact
owned runtime and empty session. The original Darwin logs and
[manifest](darwin-SHA256SUMS) are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-cwd-completion/darwin/`;
the Linux originals and [mirrored manifest](linux-SHA256SUMS) are at
`/root/projects/rhai-dev-infra/verification-20261130-p11-cwd-completion/workhorse/`.
The mirrored manifest SHA-256
`b307f17de23e0cb77efc416da5977e4517d25492bff03e9fe77fb3887bef14e6`
matches a fresh read of the remote original. The Darwin manifest SHA-256 is
`6b7ef0f525d06aaf3c670a439db811c6f475334b0020ef2256537dc2d4f66dfe`.

The [independent combined review](independent-review.md) returned Standards
PASS and Spec PASS for these exact host/profile rows. The absence of denied
child records does not establish a census of every transient process.
Windows, remaining feature profiles, full P11, Ticket 03 and release stay open.
