# Native POSIX Child.wait custody diagnostic — 2026-11-30

## Contract and source

An isolated Engine host ignores `SIGCHLD`; the public `spawn`/`Child.wait`
path then observes a real child that the OS automatically reaps after a
separate observer verifies its live PID, parent and process group. When no
earlier error was committed and the wait returns `ECHILD`, `SysError::Process`
must retain the OS wait error and
publish a `ProcessReport` with no invented exit status or completed timeout
and an explicit lost-custody cleanup diagnostic. The same fixture also checks
the previously accepted public `run` path at the new integrated source.

The base private-fork commit is `644c8d0770c8ddeb4ae9653a3e68a8847f0bcb00`.
The owned 516-file archive at `af209d129139a5456e647a6779e92d30dc6518a5`
was overlaid with the exact Unix and integration-test snapshots. The
pre-fix Unix SHA-256 was
`8e4eaa5a926b146d70c8c226b801902ed151f8e8cbe74917b8d3c136ea266af7`;
the corrected Unix SHA-256 is
`baef6cea549bb864fa292f8c80bc19a09bf6b031b7493abfb40742345de183ad`.
The test SHA-256 is
`df9de5b198e4de22e13c1bb7d6c3cb5eb9920c2a361d8218ac0ae3da530b3d44`
for both RED and GREEN. The optional Cargo lock remains SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
`Cargo.toml`, `build.rs`, `tests/sys_support/mod.rs` and other product source
are unchanged from the archive base at this commit. The external originals,
snapshots, commands, OS/toolchain records and manifests are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-natural-childwait-posix/`.
The Workhorse originals are under the same basename at
`/root/projects/rhai-dev-infra/` and are mirrored under `evidence/linux-workhorse/`.

## Failing contract and minimal fix

The native Darwin/Rust 1.77.2 pre-fix command in `evidence/darwin-red/commands.log`
selected only `direct_spawn_wait_reports_natural_echild_without_success`.
Cargo exited 101. The inner host reached the intended assertion: the report
had the real `ECHILD` wait error but `cleanup_diagnostics: []`. The outer test
recorded the exact child exit and `ESRCH` before failing on the host's status.
A later independent process checked the recorded host and child PIDs at
`ESRCH`. This is a product RED, not a setup or parser stop. Its runner
returned zero because its explicit expected-RED checker passed and removed
the empty owned scope. The one product change adds the lost-custody diagnostic
to the `pump_spawned_record` `ECHILD` branch before terminal publication;
the existing first `ProcessCause` and quarantined owner remain unchanged.

## Restored public behavior and readback

`run-posix.sh` executed `cargo +1.77.2 test --locked --test
sys_process_natural_echild --features <features> <selector> -- --exact
--nocapture --test-threads=1` from an explicit archived source directory.
The base features were `testing-environ,sys`; the combined features were
`testing-environ,sys,net,sync,metadata,unchecked,no_float`. Each of the four
API/scope selectors ran one deliberately wrong post-cleanup cause expectation
and its restored GREEN in each profile. The evaluator required Cargo exit,
the selected test, the intended assertion and libtest summary separately;
nested `--nocapture` output splits the `test ... ok` line.

| Native host | API/scope/profile cells | RED | GREEN | Separate OS readback |
|---|---:|---:|---:|---|
| Darwin arm64/macOS 27.2 | `run`/`spawn_wait` × Direct/Managed × base/combined | 8 status 101 | 8 status 0 | 32 host/child PIDs, 8 Managed groups `ESRCH` |
| Workhorse Linux x86_64/kernel 7.3.5 | same | 8 status 101 | 8 status 0 | 32 host/child PIDs, 8 Managed groups `ESRCH` |

Each Engine host asserts the actual `ECHILD` error category/message, no exit
code/signal, no completed timeout and the lost-custody diagnostic. The outer
test checks the child live under its host before release, its own exit record,
immediate PID absence, and the typed API result after host exit. A fresh
Python process then queried every recorded PID and Managed group on each
native machine. Both scoped runners exited zero and removed their empty
private build scopes. No foreign process, VM or worktree was changed.

The 12-file Darwin product-RED manifest SHA-256 is
`20e0e79b60ced716b2ad79732438c725f9e2ebe1110c60557cbc0e5ef8b40475`.
The 45-file Darwin final manifest SHA-256 is
`07d99f62b51d4e61928c0033697014c8589ebb59436e8ad60b8d96bf85728096`.
The 45-file remote Linux final manifest SHA-256 is
`7384f5e53e1235518925e2d9625b3c636efc78dc38cd290ca6dd347de2ba8fd5`.
The original remote manifest and its Mac mirror both validated. The installed
scoped runner SHA-256 is
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

The first combined review accepted the Spec but blocked an overbroad API-doc
sentence that implied `ECHILD` always displaces an earlier primary cause.
The sentence was narrowed to the proven first-cause behavior; the focused
documentation recheck returned Standards **PASS**, preserving Spec **PASS**.
The combined review and recheck are recorded in `combined-review.md`. This acceptance is
limited to natural auto-reap `ECHILD` in these two public APIs, scopes,
platforms and profiles. Other wait faults, `no_index`, Windows, Package B/C,
Ticket 03 and release acceptance remain open. The earlier `run`-only proof
remains historical; the current-source `run` cells above replace its exact
source applicability after this code/test change.
