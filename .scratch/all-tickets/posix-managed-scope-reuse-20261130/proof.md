# Native POSIX managed-scope evidence reuse (2026-11-30)

## Accepted scope

The combined independent Standards and Spec review passes sixteen named
selector/host/profile rows: four public Engine/SysPackage selectors under each
of native Darwin arm64 and LLLM Linux x86_64, each at Rust/Cargo 1.77.2 with
`testing-environ,sys,net,f32_float` or
`testing-environ,sys,net,metadata,serde`.

| Selector | Criterion accepted at this exact scope |
|---|---|
| `managed_spawn_kill_stops_leader_worker_leaf_and_preserves_sentinel` | X34 managed public kill subset: leader, worker and leaf absent, unrelated sentinel live, then exact fixture cleanup. |
| `managed_spawn_final_clone_drop_stops_group_but_nonfinal_drop_does_not` | X27 managed true-policy and X37 group/sentinel subset: nonfinal drop retains all members; final drop closes them and preserves the sentinel. |
| `managed_spawn_kill_finishes_capture_when_escaped_descendant_holds_pipes` | X38 named kill/capture subset: escaped holder remains operational, capture completes with incomplete flags, and exact fixture cleanup follows. |
| `managed_spawn_post_reap_cancel_bounds_escaped_capture` | X38 named post-reap cancellation/capture subset: ordinary waits remain pending, leader exits before cancellation, holder remains operational, and retained partial report plus exact cleanup are checked. |

The last three selectors contribute to X34 only where their exact cancellation
and lifecycle assertions match. This proof does not establish X34 deadline,
output-limit or fault breadth, any complete X27/X34/X37/X38, Package C,
Ticket 03, the A–F campaign or release.

## Original native results

The immutable original logs and their `SHA256SUMS`, source/lock input
manifests, host and toolchain receipts, Cargo statuses, runner statuses and
cleanup receipts are in:

| Host/profile | Original GREEN log | Source head |
|---|---|---|
| Darwin `f32_float` | `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-numeric-darwin/f32-green.log` | `5fbc738f1110a68216c6634aab67fea719f6dcd1` |
| LLLM Linux `f32_float` | `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-numeric-linux-lllm/f32-green.log` | `5fbc738f1110a68216c6634aab67fea719f6dcd1` |
| Darwin `metadata,serde` | `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-metadata-sync-darwin/metadata-serde-green.log` | `e6437fe3bd7935f7ef318dbfb8f7f36ac797d597` |
| LLLM Linux `metadata,serde` | `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-metadata-sync-linux-lllm/metadata-serde-green.log` | `e6437fe3bd7935f7ef318dbfb8f7f36ac797d597` |

All four saved Cargo GREEN statuses and outer runner statuses are zero. Each
named selector passed within the full process target. The logs record real
child/worker/leaf PIDs, managed and separate sentinel groups, live/absent
readbacks, escaped-holder challenge replies, fresh stdout/stderr write probes
returning `EPIPE`, and exact fixture cleanup. The passing source assertions
also check retained markers and capture fields that are not fully printed in
the short receipt lines. Nested deliberate controller failures in the suite
are not top-level failures. Each private runtime and its own empty session
scope was retired after exported evidence; original logs remain.

The four original manifests agree on `Cargo.toml` SHA-256
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`,
optional lock
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`,
the then-current full process test file
`4e75df1882d53271e93e04f183a3b1eff74d8655dba320315eb63dd9dcec16a2`,
and Unix runtime
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`.
The corresponding files in the accepted source archives and their recorded
manifests agree. Current `Cargo.toml`, `Cargo.sys-msrv.lock` and Unix runtime
are unchanged from both original source heads. Current whole-test-file identity
is **not** claimed: other process tests were added after those full-suite runs.
The four selected selectors and their relevant managed fixture, script,
identity, liveness and cleanup helpers are unchanged from the earlier accepted
source through the original source heads and current fork HEAD. The unrelated
`DarwinProcessIdentity` impl cfg change does not modify the identity function
used by the checked-profile capture fixture.

The accepted historical assertion controls remain at
`darwin-lifecycle-profiles-20261025/`,
`darwin-x27-managed-final-drop-20261009/attempt-01/`,
`darwin-escaped-capture-cleanup-20261025/`,
`linux-x37-managed-drop-base-20261015/`, and
`linux-x38-escaped-sync-20261015/`. They demonstrate intended RED failures
after their own real observations and cleanup; they calibrate assertion
sensitivity only. Linux X34's older fixture-reaper RED uses a different
selector and is corroboration, not an exact RED for the public kill selector
named above. No fresh profile-specific RED, same historical lock or unchanged
historical production runtime is claimed. The four current native GREEN logs
establish behavior under their recorded current manifest, lock and Unix runtime.

## Review history and limits

The first read-only combined review in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-scope-reuse-review/review-final.md`
marked all sixteen rows BLOCK because it had not finished source/helper and
historical-RED binding. This was a review gap, not a native test failure. Its
focused read-only follow-up
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-scope-reuse-review/followup-final.md`
completed both axes and passed all sixteen exact rows. Original and follow-up
review prompts, outputs, statuses and checksums remain beside those reviews.
Neither review built, reran tests or touched fixture processes.

Windows, `no_index`/`no_float` excluded paths, other feature profiles,
toolchains, complete tickets and production approval remain open.
