# Native POSIX `run_raw` zero-output-cap contract

Status: accepted for DirectChild and Managed under six exact feature profiles on
native Darwin arm64 and Workhorse Linux x86_64, Rust/Cargo 1.77.2. Combined
independent reviews returned Standards PASS and Spec PASS. This is a
named X21 process-path slice, not all of X21, Ticket 03, Windows, or release.

## Source and public behavior

The private fork base is `445085744fbdf2152621367e69170cadc1b0652f`.
Only `tests/sys_process.rs` changed (SHA-256
`c451d22345270cc2e16f59f7f1436d469627f31848078fc4edf25fd72c597bf6`).
Both hosts used the same 515-input source archive, SHA-256
`c3046a1fa752fd10db1dd4d896889a055b66ab39f56c4e5145d6c4908a5c69a2`,
and copied tracked `Cargo.sys-msrv.lock` to private `Cargo.lock` (SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`).
The run scripts verified archive and selected source hashes before Cargo;
pre/post build-input manifests are identical. No production source changed.

`raw_zero_output_cap_closes_direct_child_and_managed_group` invokes public
`Engine` with registered `SysPackage` and real `/bin/sh` through `run_raw`.
It covers a silent child and one byte on each output stream under host-selected
DirectChild and Managed scope. The shell first writes its PID and OS-reported
PGID to a unique record. After the API returns, the host reads that record and
probes PID absence (`ESRCH`); Managed also requires PGID=PID and group absence.
Only then does the selected assertion compare raw bytes. Silent output returns
complete empty Blobs; one byte raises typed `ProcessCause::OutputLimit` with an
empty retained prefix and incomplete overflowing stream. `no_index` excludes
`run_raw`; its separate scalar `run` proof remains unchanged.

## Controls and full targets

Each host/profile ran six deliberately wrong expectations, selecting the exact
scope and stream after the independent OS probe. Every Cargo command returned
101, the named assertion failed, and the top-level test result was 0 passed,
1 failed. Restored full `sys_process` targets returned Cargo 0:

| Features after `testing-environ,sys,net` | Darwin | Workhorse Linux |
|---|---:|---:|
| base | 6 RED101; 61/0/2 GREEN | 6 RED101; 69/0/3 GREEN |
| `sync,unchecked` | 6 RED101; 60/0/2 GREEN | 6 RED101; 68/0/3 GREEN |

The three GREEN result numbers are passed/failed/ignored; all four targets
filtered zero tests. Each full target logged six child readbacks and three
Managed group-absence readbacks. Existing tests ran as part of the full target;
no unaffected profile or Linux foundation was repeated merely for this package.

## Custody, originals and limitations

Original Darwin output is in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-raw-zero-darwin/`:
51 files match `SHA256SUMS` (manifest SHA-256
`f866b7541969727efb29747e52e65d19eadea5cc92e3e20938864b7f988002d6`).
Original Workhorse output is in
`/root/projects/rhai-dev-infra/verification-20261130-x21-raw-zero-workhorse/`;
its 43-file manifest was verified there and in the Mac mirror (SHA-256
`2091c485498324ae657fb8fd3d7f3c3152d4d7145a6592ff9385541c7c37d5a9`).
The independent review is in the Darwin directory as `independent-review.md`,
SHA-256 `83e066fac4e76c7b0530f1efcd3470fde9a64333f7b5d96718742e5c9c567060`.

Darwin kernel 27.2.0 and Workhorse Linux kernel 7.3.5 used separate absolute
`TMPDIR` session scopes and private Cargo homes/targets under the existing
bounded `tools/run_scoped.py`. Workhorse's runner returned 0 and its exact
scope was read back absent. On Darwin the scoped script printed its completion
marker and exported every Cargo status, but the outer zsh wrapper attempted to
assign its read-only `status` parameter and failed before recording the runner
exit. The private runtime was gone; a later exact empty-scope `rmdir` and
absence probe succeeded. The Darwin runner's numeric exit is **unrecorded**;
the reviewed Cargo, source and cleanup evidence supports this narrower claim
without repeating the build. The old Rust 1.77 rustfmt component is absent;
stable rustfmt reports unrelated whole-file baseline differences, not a
failed package test.

The review notes two nonblocking limits: the test does not check the unaffected
report stream, and its Managed fixture proves group absence for one leader,
not closure of a surviving descendant. Existing separate X34/X35 evidence
covers descendant behavior at its own source/profile binding. Other X21
paths, feature combinations, macOS F19 and native Windows remain open.

## Current-source metadata and numeric profile extension

At fork-main `4474d89dd1f564a6a0a8547376594f32350f197d`, both hosts reused
the immutable final R6 source archive (SHA-256
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`)
and the same pinned optional lock. All 515 archive regular files match this
revision except the later `docs/sys-package-plan.md` updates; relevant code,
test, manifest and lock inputs are unchanged. Each private build scope used
Rust/Cargo 1.77.2, its own Cargo home and target, three jobs and a 30-minute
scoped runner. The exact commands are in each exported `run.sh`.

| Features after `testing-environ,sys,net` | Darwin full target | Workhorse Linux full target |
|---|---:|---:|
| `metadata,serde` | 61/0/2 | 69/0/3 |
| `f32_float,metadata,serde` | 62/0/2 | 70/0/3 |
| `only_i32,no_float,metadata,serde` | 39/0/2 | 39/0/2 |
| `sync,metadata,serde,unchecked` | 60/0/2 | 68/0/3 |

Each host/profile first ran the public selector with a deliberately wrong
DirectChild/stdout retained-prefix expectation. All eight controls exited
Cargo 101 with the named `raw stdout prefix` assertion and top-level libtest
0/1, after the child's PID/PGID and absence were observed. The restored full
`sys_process` target then exited Cargo 0 with the counts above and zero
filtered tests. Every GREEN logged six distinct DirectChild/Managed ×
silent/stdout/stderr cases, child absence, and Managed group absence. The test
checks silent empty Blobs and typed `OutputLimit`, empty retained prefix and
incomplete overflowing stream. The one RED per profile calibrates one
assertion; it is not an independent sensitivity control for every stream.

Darwin originals are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-raw-zero-feature-matrix-darwin/`,
with original `SHA256SUMS` hash
`e1ae3f17d0dd6ec259f2f510ba74df55795c95107904c400c33feac54b995012`.
Workhorse originals are at
`/root/projects/rhai-dev-infra/verification-20261130-x21-raw-zero-feature-matrix-workhorse/`,
mirrored and hash-checked at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-raw-zero-feature-matrix-linux-mirror/`,
with original manifest hash
`b345197cca6cedb2e8bce35e7abd00a6e81748d4a61ab75bac5ae847b643f612`.
Pre/post selected input hashes match. Both outer runners returned 0; the
private runtime and exact outer session on each host are absent. A later
read-only Workhorse check reconfirmed original hashes, the source archive and
exact scope absence in the Darwin folder's `remote-live-readback.txt`.

The feature-extension independent combined review in the Darwin folder,
SHA-256 `b99ed153709dc3ea8e97d3ee5567e30fc0179f19d9a12bc10cfeb0eff8722e03`,
returned Standards PASS / Spec PASS for these four additional profiles on
each host. Its attempted parallel code-review workflow could not load its
sub-agent thread context, so the same reviewer performed both axes; no
acceptance was inferred from that failed dispatch. The earlier proof's
unaffected-stream and surviving-descendant limits remain. If an absence
assertion fails, the test alone does not clean up the remaining child/group;
the successful scoped runs recorded no such failure. Windows, other X21
paths/profiles, whole Ticket 03 and release remain open.
