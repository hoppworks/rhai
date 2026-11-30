# Native POSIX OutputLimit before natural ECHILD — 2026-11-30

## Named acceptance

The public Engine `run` and `spawn`/`Child.wait` routes now exercise a real
stdout `OutputLimit` followed by natural OS loss of child custody on native
Darwin and Workhorse Linux. Both `DirectChild` and `Managed` are covered. An
isolated Engine host ignores `SIGCHLD`; the allowed mode-0700 child script
writes one byte and stays alive until the Engine cancels it for the zero-byte
output cap. The script does not receive its voluntary exit release in an
accepted case. This ordering makes the output cause prior to the OS `ECHILD`
observed during cleanup. The returned typed process report retains
`OutputLimit`, zero captured stdout bytes, no observed exit code or signal, no
completed timeout, and a lost-custody diagnostic. The separate observer checks
parent and group before release, the child-output marker, absence of the
voluntary-exit marker, and exact child and Managed group absence afterward.
The earlier no-primary natural `ECHILD` cases are rechecked with the changed
shared fixture.

## Source and execution binding

The private-fork base HEAD before this test-only change is
`65b322ecc1aae692fb7a618f30c131e07639b027`. A curated 516-file source
archive from `af209d129139a5456e647a6779e92d30dc6518a5` has SHA-256
`f2a3f0b5e2879365f4212c8d5a919c0aa5826b7e11ccb5b1469b6632ee79598b`.
The final current Unix source overlay is
`6426c1ed589fdbe6cddb2819cd4458f05b1f7250c8cf83f3052f4430b081fc33`;
the changed integration test overlay is
`66e1027d0967e6529112f22c93b815587684b5d78c10fc55338235ad0e086f2a`.
The optional `Cargo.sys-msrv.lock` is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
`src/packages/sys/process/unix.rs` is the only product source changed between
the archive commit and current HEAD; that complete file was overlaid before
building. The imported `tests/sys_support/mod.rs` matches the archive at
SHA-256 `316c7cc75590b2a0a37dec8a7eed664ac43268d9f9e07159c56d29149f57a811`.
No product source changed in this package. The project is the
private `hoppworks/rhai` fork; no public upstream write occurred.

Both machines used Rust and Cargo 1.77.2. The native hosts are Darwin arm64
kernel 27.2.0 and Workhorse Linux x86_64 kernel 7.3.5-ogc3.1.fc45. The
`run_scoped.py` SHA-256 on both hosts is
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
Each run set `TMPDIR` to its unique absolute session directory under
`~/.local/share/agent-builds/rhai/` and used private `CARGO_HOME`, target and
source under `AGENT_RUNTIME_DIR`. `commands.log` in each evidence directory
records the actual source CWD and Cargo command. The first run per host used
`testing-environ,sys`; the separate combined run used
`testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float`.

## Results and independent readback

| Host | Intended RED | Base GREEN | Combined GREEN | Separate OS readback |
|---|---:|---:|---:|---|
| Darwin | Four Cargo 101, each wrong cause after cleanup | Cargo 0, 10 passed | Cargo 0, 10 passed | Base: 24 PIDs and 6 groups `ESRCH`; combined: 16 PIDs and 4 groups `ESRCH` |
| Workhorse Linux | Same | Same | Same | Same |

Eight of the ten green tests per profile are the public Engine routes: four
new prior-cause rows and four existing no-primary rows. The other two are the
role fixture and existing temporary-directory support check. The final
verifier checks each selected RED by Cargo exit 101, intended post-cleanup
assertion and final libtest failure separately; for GREEN it checks Cargo 0,
ten passed tests and all eight route markers. It does not require the test name
and `FAILED` on one line. An independent process checks recorded host/child
PIDs and Managed groups via OS `kill(..., 0)`/`killpg(..., 0)` after scoped
cleanup. All named processes and groups were absent.

Original logs, statuses, source snapshots, scripts and input hashes are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-natural-echild-output-overlap/`.
Workhorse originals are under `/root/projects/rhai-dev-infra/` with the same
basename; verified local mirrors are in `evidence/linux-workhorse/` and
`evidence/linux-combined/`. The Darwin 59-file manifest SHA-256 is
`ed07b189443f565dbd9a17ae76ff138d51e679c274c7c09ef65751fc09a417ea`;
the Workhorse 38-file original manifest SHA-256 is
`00412bed9144e169e67e12448499b4bebfaddbcc12652c44320683258b82a2db`.
Both original manifests and the Linux mirror validated. Final verification
results are stored beside the logs. Both combined runners exited 0; each
base Cargo suite passed even though its outer runner exited 1 for the
checker-only reason below. All six private runtime directories were removed
by `run_scoped.py`, and their empty owned session directories were removed.

## Attempt and cause history

Darwin attempt01 used test SHA-256 `d26ba3af9bf92329c5f44050a01fea43ead78f6c9b7d7660f2f8361fd9f92a43`.
The real child and first `OutputLimit` were observed, but the new assertion
expected the wrong text for the `run` route. It failed inside the Engine host,
not at the intended outer wrong-cause control, and is not accepted as RED.
Darwin attempt02 used test SHA-256
`4f24690e6b2a2e5679176b2b89b659ed88e4afc420287a7629dbd7d1355e93c9`.
That fixture stopped the host until the child had exited; after resumption the
host legitimately observed `ECHILD` before reading buffered output. The
fixture did not establish a prior committed cause, so this is not a product
failure or accepted RED. Both failed attempts retain original logs and source
snapshots. The final child script remains alive after emitting output, making
the primary cause ordering observable and stable.

The final base run on each host produced four valid RED 101 controls and a
valid GREEN 0 suite. Its original external checker then expected nine rather
than ten passing tests because it missed the existing support test. This
checker error stopped the outer script before the combined profile; it does
not invalidate either Cargo result. The corrected verifier was run against
the saved unmodified base logs on each host. Only the missing combined profile
was executed in a new bounded build scope using the identical source and lock
inputs. Both combined Cargo suites and outer runners exited 0. No earlier
valid case was rebuilt merely because the checker failed.

## Review and scope

The [single independent combined review](combined-review.md) returned
Standards **PASS** and Spec **PASS** without actionable findings. It checked the
two-stage fixture ordering, named source/lock and native evidence, intended
REDs, GREEN route markers, and independent PID/group readbacks. The reviewer
made no edits or builds. This package closes only the named native POSIX
natural-`ECHILD` prior-`OutputLimit` routes. It does not certify every
wait/cleanup fault, Windows Jobs, the entire B/C package, Ticket 03, the
release feature matrix or production approval.
