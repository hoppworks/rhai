# Current native POSIX managed cancellation reuse (2026-11-30)

One combined independent Standards and Spec review accepts **14 exact X34
selector/host/profile rows**, and no complete X34, Ticket 03, Package C/F or
release claim. This reuses already exported native full `sys_process` target
results. No build or test was repeated for this review.

| Host/profile rows | Exact selectors and observed boundary |
|---|---|
| Workhorse Linux x86_64, each of `testing-environ,sys,net,f32_float` and `testing-environ,sys,net,metadata,serde` (12 rows) | `managed_child_kill_reports_group_closed_under_fixture_reaper` (unsuccessful public child report, exact PIDFD/group closure and reaper waits); `managed_spawn_final_clone_drop_closes_group_under_fixture_reaper` (nonfinal lease preserves members, final lease closes them); `managed_run_deadline_reaps_group_under_fixture_reaper` (timeout, partial captures, exact group/reaper closure); `managed_run_deadline_cancels_escaped_pipe_holder_under_fixture_reaper` (timeout closes capture readers while escaped holder remains live and independently sees EPIPE on both writers); `managed_run_output_limit_reaps_group_under_fixture_reaper` (typed limit, exact 4096-byte prefix, incomplete captures and exact group closure); `managed_timeout_kills_leader_after_it_changes_process_group` (changed-group leader absent, unrelated sentinel live). |
| Darwin arm64, each of those same two profiles (2 rows) | `managed_timeout_kills_leader_after_it_changes_process_group`: public Engine timeout leaves changed-group leader absent and unrelated sentinel live, then exact cleanup. |

The first five Linux paths observe a real Rhai script through Engine and the
registered host package. Linux fixtures independently record PID/start/group,
PIDFD exits or live escaped-holder challenge, host/reaper/sentinel survival,
exact reaper waits and post-fixture cleanup. The group-changing leader path
records its process-group change, leader ESRCH and sentinel survival on both
native hosts. `--nocapture` interleaves nested fixture output and some
intentional nested controller `FAILED` summaries; the **outer** full target
results and Cargo statuses are the acceptance results.

## Input, controls and review binding

The four original GREEN packets and `SHA256SUMS` are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-process-delta/{darwin,workhorse}/`.
Both hosts ran Rust/Cargo 1.77.2 from corrected immutable archive SHA-256
`cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`
at source `bab7fe85525b7f6ab78771f2ce1a94c979d0895e`, with optional lock
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
All four Cargo statuses and both scoped-runner statuses are zero. The final
suite totals are Darwin 58/0/2 and 57/0/2, Linux 66/0/3 and 65/0/3
(pass/fail/ignored). Original manifests bind test source
`86b61f1f1caa9c84c61bc1468f30300ba25ca0bac5247787b4bc7b004cd37f0c`
and Unix runtime
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`.
Relevant product, test and build inputs are unchanged through this fork HEAD;
intervening commits touch documentation/proofs only.

Earlier accepted deliberate assertion RED101s are in
`linux-x34-base-current-20261015/`, `linux-x34-kill-base-20261015/`,
`linux-managed-final-drop-proof.md`, `linux-managed-escaped-pipe-proof.md`,
`darwin-x34-group-escape-20261129/` and
`darwin-x34-group-escape-msrv-sync-20261130/`. The selected Linux test bodies
are byte-identical or changed only by formatting/comment; the reviewed
relevant helpers preserve their assertions. The group-change test body and
fixture are byte-identical to the Darwin RED source. That RED calibrates
assertion sensitivity for the two Linux group-change rows, while their native
Linux GREENs prove the Linux behavior; **no Linux-specific group-change RED**
is claimed.

The read-only combined review at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-x34-reuse/review-final.md`
(SHA-256 `266af83108b6de6a3a37bf4ff4e9ec65e476da66dd367720f32fd9d6ba926491`)
reports **14 PASS / 0 BLOCK**, including that cross-host control limitation.
Its exact prompt and original output are retained beside it. The review
explicitly excludes the separate 16 previously accepted managed-scope rows.
Both original native test scopes had already been retired after proof export;
this read-only reuse allocated no new build or OS fixture.

Other features, faults and platforms, native Windows Job behavior, macOS F19,
Ticket 03, Packages C/F and release remain open.
