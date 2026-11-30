# POSIX process fault-path controls — 2026-11-30

## Accepted scope

Three existing injected fault-path selectors pass on native Darwin arm64
(kernel 27.2.0) and Workhorse Linux x86_64 (kernel 7.3.5), each under
Rust/Cargo 1.77.2 and `testing-environ,sys,net`. These are the initial six
host/selector rows, not acceptance of every process fault, Package B, Windows,
or release.
The initially selected `src/packages/sys/process/unix.rs` SHA-256 was
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`;
the optional `Cargo.sys-msrv.lock` SHA-256 is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The immutable source archive SHA-256 is
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
The original and restored input records match the relevant current checkout
files. The source archive was extracted into an owned, disposable runtime;
`Cargo.sys-msrv.lock` was copied to `Cargo.lock` there.

| Selector suffix | Public behavior and independent observation |
| --- | --- |
| `non_consuming_cleanup_wait_failure_publishes_frozen_snapshot` | An injected non-consuming cleanup wait failure after timeout returns within two seconds. Its published timeout cause, unavailable exit and incomplete report remain frozen after the retained owner retires and the child PID reaches `ESRCH`. |
| `post_spawn_pipe_setup_failure_preserves_cause_and_reaps_child` | A real child signals readiness before an injected pipe-configuration failure. The public error preserves the typed configuration cause and incomplete report; the owner retires and that child PID reaches `ESRCH`. |
| `kill_refusal_returns_boundedly_and_retains_real_child_after_package_drop` | An injected one-shot termination refusal returns a bounded timeout error and incomplete report. The real child and owner remain present after package drop; after release, the owner retires and the PID reaches `ESRCH`. |

Each selector used the canonical command below from the extracted source root,
with an explicit working directory, private `CARGO_HOME` and `CARGO_TARGET_DIR`
under `AGENT_RUNTIME_DIR`, and `TMPDIR` set to its unique owned scope for
`tools/run_scoped.py --timeout 1800`:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,net --lib \
  "packages::sys::process::unix::tests::<selector>" \
  -- --exact --nocapture --test-threads=1
```

The first runs had six valid Cargo 0 GREENs, but both outer runners exited 1
because their checker incorrectly required zero filtered tests. The saved-result
replay corrected that classification without rerunning Cargo; it did not turn
the original runner exits into zero. Those original logs and replay are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-faults-darwin/`
and `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-faults-linux-mirror/`. Their manifest
hashes are `4dce7ac7679451e794fd9c6d7ff0231c3461fb08d7829e67b4cd7be6e70502c5`
and `b76ceb76057181e98d124907d8dd711e41c0fdf612dff17d2ccadc9b7ac2025f`.

The focused follow-up made three assertion-only changes in a *private test
copy*: wrong frozen cause, wrong configure-pipe cause, and wrong post-reap
owner-retirement expectation. The mutant source SHA-256 was
`eaf974d88185129fed9f6a663421949a6c8c01b1523c0c6222b95acd916971aa`.
On each host all three REDs returned Cargo 101 with the respective deliberate
assertion, final libtest `0 passed / 1 failed`, child marker and exact-PID
`reap=ESRCH`. The original source was restored byte-for-byte before all three
GREENs per host; each returned Cargo 0, final `1 passed / 0 failed`, and the
same child/reap readback. Darwin reported 28 other tests filtered per selector;
Linux reported 30. Both new outer runners exited 0. The pre/post input hash
records match, source manifest checks passed, and the unique empty own session
scopes were removed. No repository product code or tests changed.

Original follow-up files are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-faults-followup-darwin/`
and `/root/projects/rhai-dev-infra/verification-20261130-posix-process-faults-followup-workhorse/`;
the latter is mirrored locally at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-faults-followup-linux-mirror/`.
The 33-entry follow-up manifest hashes are
`f05b6b5e0c65c58452c7d3e9452ff585df7c17c43a309912f4d381c31849d323`
and `be81045b08fe4deb63ec59be92ae20e172cb142bb49cbc4b3995ad630fe873c7`.
A later live Workhorse readback verified its original manifest and absence of
its exact session scope; the saved readback SHA-256 is
`5f730b0225c5a2ffc6ed1cca830609808a4f00d7575985ee467198b4c71cfdb1`.
The [combined independent review](independent-review.md) returned Standards
PASS and Spec PASS for these six narrow rows, while retaining the original
checker failure and source/environment limitations.

## `unchecked` and `sync,unchecked` expansion

The same three selectors add 12 native host/profile/selector rows under
`testing-environ,sys,net,unchecked` and
`testing-environ,sys,net,sync,unchecked`, on the same Darwin and Workhorse
Linux hosts with Rust/Cargo 1.77.2. The source archive, relevant source files
and optional lock hashes above still apply. Each host ran both profiles in
one bounded private build scope with the same exact selector command, except
for its `--features` value. In each profile, the same three private
assertion-only mutations produced three RED Cargo 101 outcomes with intended
panic text, final `0 passed / 1 failed` and child/`ESRCH` readback. Byte-exact
restoration produced three GREEN Cargo 0 outcomes with final
`1 passed / 0 failed` and child/`ESRCH` readback. Both outer runners exited 0;
pre/post inputs match and the exact own scopes were removed after export.

Original logs, statuses, feature names, source checks, runner scripts and
cleanup records are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-faults-unchecked-darwin/`
and `/root/projects/rhai-dev-infra/verification-20261130-posix-process-faults-unchecked-workhorse/`.
The Linux original is mirrored at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-faults-unchecked-linux-mirror/`.
The Darwin and Linux manifest hashes are
`2f3d2724f750498181bd0a16d7ed9ee3771516593d95773270566af8d6889032`
and `981126e424a06e028228109c486de6b8c84a3ee946b1ab2dba0b49b6c52b7dc8`.
A later live readback of the Workhorse original verified that manifest and
exact scope absence; the saved readback SHA-256 is
`24c85020657c9a2b1abedcf12d00b7c293ab342dae4742c46ccd3dce5e082486`.
The [combined expansion review](unchecked-independent-review.md) returned
Standards PASS and Spec PASS, zero findings, for the 12 additional rows.

## ECHILD quarantine addendum

The `echild_quarantine_performs_no_later_numeric_child_operations` selector
adds four native host/profile rows: Darwin and Workhorse Linux each ran
`testing-environ,sys,net` and
`testing-environ,sys,net,no_index,sync,metadata,unchecked` under Rust/Cargo
1.77.2. It uses the scalar `run` overload, a real `/bin/sh` child and the
existing injected ECHILD seam. The public error asserts a timeout cause,
incomplete report and lost-custody diagnostic. After an acknowledged later
worker traversal, the numeric wait/signal operation count remains unchanged
and the owner remains retained. The outer test reads the recorded child PID
back as absent with `ESRCH`.

The private-source [mutation](echild-mutation.diff) inverted only the
post-quarantine operation-count equality. Its SHA-256 was
`d3538f714b2c3fed62017675c2a1336f410dc5fed2f58621f3c9d2de79c837d2`.
On both hosts and both profiles, the intended assertion produced Cargo 101
and final `0 passed / 1 failed` after the worker/child readbacks; byte-exact
restoration produced Cargo 0 and final `1 passed / 0 failed`, with the same
readbacks. Both outer runners exited 0. The immutable source archive,
relevant source hashes and optional lock above still apply; pre/post inputs
match, both profiles shared one bounded private build scope per host, and both
exact own scopes were removed after export.

Original evidence is under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-echild-quarantine-darwin/`
and `/root/projects/rhai-dev-infra/verification-20261130-posix-echild-quarantine-workhorse/`;
the latter is mirrored at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-echild-quarantine-linux-mirror/`.
Their manifest hashes are
`2a6960d64d72c8fb15b525fd7e947842ab7f46b7398658ff837b634a6d1a0e7f`
and `c17168d4d0672840bdf9cefeb162b585b7f3497429331353370ea73dd714c0da`.
A later live Workhorse original-manifest and scope readback has SHA-256
`80e42e36a1874315a4a5a1fc474cc5d6784a31d36b6026bac7d9bb95cbf37d76`.
The [combined ECHILD review](echild-independent-review.md) returned Standards
PASS and Spec PASS for the four narrow rows.

## Numeric profile expansion

Darwin and Workhorse Linux each add the post-spawn pipe-setup selector under
`testing-environ,sys,net,only_i32,no_float`, and all three initial fault
selectors under `testing-environ,sys,net,f32_float,metadata,serde`: eight
host/profile/selector rows. The frozen-snapshot and kill-refusal selectors
are cfg-excluded under `no_float`, so they are not claimed there. Both hosts
used Rust/Cargo 1.77.2, the same immutable source archive, selected source
hashes and optional lock. The existing three assertion-only controls ran in
disposable source. Each of the eight REDs returned Cargo 101 with its
deliberate post-cleanup assertion, final `0 passed / 1 failed`, a child
marker and exact-PID `reap=ESRCH`; byte-exact restoration gave eight Cargo 0
GREENs, final `1 passed / 0 failed` and the same readbacks. Both outer
runners exited 0, pre/post inputs match, and the exact own scopes were
removed after export.

Original records are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-fault-numeric-darwin/`
and `/root/projects/rhai-dev-infra/verification-20261130-posix-fault-numeric-workhorse/`;
the Linux mirror is
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-fault-numeric-linux-mirror/`.
The Darwin and Linux manifest hashes are
`6856acc7f1940084fd955aa129f0f28dd960c4b50941bdd9b3b23772d6647a3b`
and `9e1b1c606ed9c53a9484e7b53e9a89d976295c67704c9b0811cc6547e8dcab31`.
A later live Workhorse original-manifest/scope readback has SHA-256
`def746cb900616a721db7930a3910270d3f4a5a89bd75dee3cf8b5958e6e7c1d`.
The [combined numeric review](numeric-independent-review.md) returned
Standards PASS and Spec PASS, zero findings, for these eight rows.

## `no_index` pipe-setup fixture repair

The original post-spawn pipe-setup selector under
`testing-environ,sys,net,no_index,sync,metadata,unchecked` failed on native
Darwin before child startup: Cargo 101 reported
`ErrorParsing(BadInput(UnexpectedInput("[")))` for the test fixture's array
literal. The outer diagnostic runner exited 0 because it recorded that Cargo
failure; it did not claim acceptance. Its exact private scope was removed.
The original diagnostic manifest SHA-256 is
`04f4d07d41b573fd9ba52e65a36e708a540e4f51bf08ec80117d03c4e69dece5`.

The fixture now creates a `0700` shell script beside its child record under
the unique temporary directory when `no_index` is enabled. It invokes that
program through scalar public `run`, so the child executes independently of
the injected pipe-configuration failure. Other profiles construct the same
Rhai `run("/bin/sh", ["-c", ...], options)` call as before. No product code
changed. The patch SHA-256 is
`d8217d80a0a5e9480a6ebb692c8ea873b85911592bc7b97f73940761dfe877c1`;
applying it to the pinned original archive yielded the current test-source
SHA-256 `778e7a52ac2066b9e594b2a51493ce4712235d912730c327577a2a197cfddb2b`.
A preflight applied the patch to that archive source and compared it
byte-for-byte with the worktree.

On each native host, the new `no_index,sync,metadata,unchecked` and base
profiles each produced an intentional post-reap wrong-cause RED (Cargo 101,
`0 passed / 1 failed`) and a restored GREEN (Cargo 0,
`1 passed / 0 failed`). The four other affected prior profiles—`unchecked`,
`sync,unchecked`, `only_i32,no_float`, `f32_float,metadata,serde`—each passed
a current-source GREEN. Every saved outcome includes a real child marker and
exact-PID `reap=ESRCH` readback. Both successful outer runners exited 0;
pre/post input hashes match and the exact own build scopes are absent. This
adds two `no_index` host rows and revalidates ten earlier post-spawn rows at
the current source. The unaffected fault selectors retain their previous
source-bound evidence; their test bodies and production behavior did not
change. Rust/Cargo 1.77.2 and the optional lock above apply throughout.

Darwin used the verified patch with the immutable source archive. Workhorse
attempt 01 stopped **before Cargo** with outer exit 127 because `patch` is
unavailable there; its exact scope was removed and its manifest SHA-256 is
`e48b44702f95748d3f56877bb7341c578dcef17dba0fb2ef7657ea7000dfd329`.
Attempt 02 overlaid the byte-identical current Rust test file and passed; no
package installation occurred. The successful Darwin and Linux manifest
hashes are `7eb1e1440819c29238dbed5268c081ed3405ac1bba4da90d5a6dedf070be9a30`
and `3bf3d558af7f97421929d70f127a308f5bad5173cf4070e7d841917e33fa4741`.
Their original files are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-pipe-setup-fix-darwin/`
and `/root/projects/rhai-dev-infra/verification-20261130-noindex-pipe-setup-fix-workhorse-attempt02/`;
the Linux attempt 01/02 mirrors are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-pipe-setup-fix-linux-attempt01-mirror/`
and `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-pipe-setup-fix-linux-attempt02-mirror/`.
A later live original-manifest and scope readback has SHA-256
`715e07355aa8d5f9ea782a7e7bcc7262758e11156181e51e5f5f9c96b7a148bb`.
The [combined fixture review](noindex-fix-independent-review.md) returned
Standards PASS and Spec PASS, with no further rerun required for the affected
post-spawn rows.

The 32 accepted named rows use injected fault seams with real public Rhai
`run` calls and child processes. The ECHILD operation-count assertion covers
an observed post-quarantine worker traversal, not unlimited future time.
`ESRCH` establishes PID absence at readback, not which actor reaped it.
Independently occurring kernel faults, other profiles, Windows, remaining
Package B semantics, full Ticket 03 and release remain open.
