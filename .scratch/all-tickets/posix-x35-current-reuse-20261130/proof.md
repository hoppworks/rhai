# Current native POSIX X35 pipe-closed contrast reuse (2026-11-30)

Status: combined independent Standards and Spec review, with one focused
scope-correction follow-up, accepts eight named selector/host/profile rows
for the X35 pipe-closed parent-exit contrast.

## Exact rows and public observations

Native Darwin arm64/Rust-Cargo 1.77.2 accepts
`darwin_direct_run_returns_with_pipe_closed_descendants_live` and
`darwin_managed_run_closes_pipe_closed_descendants_before_return` under
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde`. The public Engine `run` sees a
leader that exits after observer acknowledgment while its worker and leaf
have redirected captured pipes. The native start-identity observer records
the leader/worker/leaf relationship before release. At API return,
DirectChild has live descendants; Managed has all three absent. The host and
unrelated sentinel are preserved at that boundary; exact fixture and sentinel
cleanup follow.

Native LLLM Linux x86_64/Rust-Cargo 1.77.2 accepts
`direct_run_returns_with_pipe_closed_worker_live_control` and
`managed_run_closes_pipe_closed_worker_before_return` under those same two
profiles. The PIDFD observer acquires exact leader/worker/leaf identities
before parent release. DirectChild returns while worker/leaf remain live;
Managed returns only after the three identities have exited. Fixture members
are reaped in the original logs. The paired Linux Managed selector does not
observe an unrelated sentinel; these two rows establish X35 ownership closure
only, not a combined X35+X37 claim.

## Current result binding and old controls

The four original full integration-suite logs, source/lock manifests,
Cargo and runner statuses, host/toolchain receipts and cleanup receipts are:

- `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-numeric-darwin/`
- `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-numeric-linux-lllm/`
- `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-metadata-sync-darwin/`
- `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-metadata-sync-linux-lllm/`

The numeric source head is `5fbc738f1110a68216c6634aab67fea719f6dcd1`;
the metadata source head is `e6437fe3bd7935f7ef318dbfb8f7f36ac797d597`.
Each original GREEN Cargo and outer runner status is zero, and the exact
selectors passed within the full process target. The four source manifests
bind optional lock
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Current Cargo.toml, optional lock, Unix production path, selected selectors
and their relevant fixture/identity helpers are unchanged from those heads.
Other portions of the full test file changed later; whole-file equality is
not claimed. No new build or test was needed for this reuse.

The previously accepted native REDs in
`linux-x35-direct-managed-20261015/` and
`darwin-pipeclosed-20261025/` calibrate the paired contrast. Linux's
wrong-expectation DirectChild RED rejected the live worker/leaf after the
real API return. Darwin's package-level RED configured DirectChild under
the Managed-closure expectation and failed after real observations and
cleanup. The old REDs calibrate unchanged assertions only; they are not
fresh profile-specific REDs and do not assert old-lock/runtime identity
with the current GREENs.

The first read-only combined review in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x35-reuse-review/review-final.md`
passed four rows and blocked four: its prompt had required an X37 sentinel
observation inside every X35 selector and an individual RED for the Darwin
DirectChild control. The focused read-only follow-up in the same folder
checked the actual X35/X37 plan boundary and the previously accepted
package-level RED, then passed those four exact X35-only rows. Both review
texts, prompts, statuses and original source references are retained.

This accepts only the paired pipe-closed X35 behavior at the eight named
rows. It does not close complete X35, X37, Ticket 03, Packages B/C/F, other
features/toolchains, Windows or release.
