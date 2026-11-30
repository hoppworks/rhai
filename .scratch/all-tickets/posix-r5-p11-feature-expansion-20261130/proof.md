# Native POSIX R5/P11 feature expansion — 2026-11-30

The combined independent Standards and Spec review accepts **18 exact
selector/host/profile cells** with PASS on both axes. On native Darwin arm64
and Workhorse Linux x86_64, each of three public Rhai Engine/SysPackage
tests passed under three additional feature profiles:

| Profile | R5 public Child type/PID/reap | P11 absolute outside-root `run` | P11 absolute/parent-escape `spawn` |
|---|---|---|---|
| `testing-environ,sys,net,f32_float` | PASS on both hosts | PASS on both hosts | PASS on both hosts |
| `testing-environ,sys,net,metadata,serde` | PASS on both hosts | PASS on both hosts | PASS on both hosts |
| `testing-environ,sys,sync,unchecked` | PASS on both hosts | PASS on both hosts | PASS on both hosts |

The selectors are
`spawned_child_has_public_type_name_and_is_reaped`,
`scalar_run_denies_absolute_cwd_outside_root_before_child_start`, and
`spawn_denies_outside_and_parent_escape_cwd_before_child_start` in
`tests/sys_process.rs`. Each of the 18 exact Cargo commands returned 0 with
one passing test and no failure. R5 matched the public Child PID with a
child-written PID and observed `ESRCH` after bounded wait. P11 returned
typed `Denied` for the specified outside-root cwd forms, preserved outside
sentinels and left denied fixture records absent; allowed controls started
real children, read their PIDs and observed reaping. Absent fixture records
are not a census of every transient process.

No new RED was run for these profiles. Each unchanged assertion is
calibrated by the earlier accepted host-specific RED control: R5's wrong
type, scalar P11's reversed record absence, and the two separate spawn P11
reversed absences. Their original logs and reviews remain at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-child-type-r5/`,
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-absolute-cwd/`,
and `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-spawn-cwd/`.
Since those controls, the test file only appended later tests; the three
selected test functions and relevant product paths have not changed. The
independent reviewer accepted this exact cross-profile assertion binding.
The new GREENs prove native behavior in each profile; they are not described
as profile-specific RED/GREEN pairs.

Both hosts ran the identical current test snapshot SHA-256
`8b25359356e8a8c7f27b580c3953b53bad1b3dadc789a61760b7d0c7f0afa198`
from fork `daa8847154ca945e0f8bb4972562940480fbd3de`, over the corrected
immutable archive SHA-256
`cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`.
Only tests and documentation differ from archive source
`bab7fe85525b7f6ab78771f2ce1a94c979d0895e`; the product, Cargo
manifest and build inputs match current fork files. The private lock copied
from `Cargo.sys-msrv.lock` was SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`
before and after each host run. Both used Rust/Cargo 1.77.2. The saved input
manifests also bind `src/packages/sys/config.rs`, `fs.rs` and Unix process
implementation, plus `build.template`.

Each host used one `tools/run_scoped.py --timeout 1800` invocation, a unique
absolute `TMPDIR` under `~/.local/share/agent-builds/rhai/`, and private
source/Cargo home/target under `AGENT_RUNTIME_DIR` with two Cargo jobs.
Runner status was 0; original logs/statuses were exported and checksum
verified. Both exact private runtimes and empty outer sessions were removed,
and the session paths were read back absent. No foreign work was changed.

Darwin originals are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-r5-p11-feature-expansion/darwin/`;
its validated `SHA256SUMS` SHA-256 is
`24d47bd1e2d720e175cca6b47596d7e992c4b0476b8d65daf2d8b64dd79ab0f2`.
Workhorse originals are at
`/root/projects/rhai-dev-infra/verification-20261130-r5-p11-feature-expansion/workhorse/`;
the validated local mirror has `SHA256SUMS` SHA-256
`fbe79abed4d663cdfbc3b3550fa315c37740dccb85afe94e85e156bcb14a2ba5`.
The read-only combined review is at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-r5-p11-feature-expansion/review-final.md`
(SHA-256 `aab2faa6a3b311c6c775119ec38dd0b399508dd1ebaa5d997f5df0cfd582fc6c`).
It made no new build. R5's timeout cleanup branch and P11 spawn's failure
cleanup branches remain unexercised. This accepts the 18 named POSIX cells,
not full R5/P11, Ticket 03/06, Windows, A–F or release.
