# Native POSIX natural ECHILD through the public Engine — 2026-11-30

## Claim and source binding

The named `DirectChild` and `Managed` `run` cases use a fresh Engine host that
ignores `SIGCHLD` only in its own process. The host executes a real child through
the registered `SysPackage`. A separate test process observes the exact live
child PID, parent and process group before allowing it to exit. The OS then
automatically reaps it; the public Engine must return `SysError::Process` with
the actual `ECHILD` wait failure, no invented exit status or completed timeout,
and a lost-custody diagnostic. The test process reads the returned record and
the OS state after the host exits. This covers one natural kernel wait-fault
mechanism, not arbitrary wait errors or Windows Jobs.

The accepted base source is private-fork `main` commit
`809c8905567a9fa49a91145a5bb1f6ae31fbeeb3`. Its owned 516-file source
archive was made at `af209d129139a5456e647a6779e92d30dc6518a5` and
overlaid with the exact current Unix process source SHA-256
`8e4eaa5a926b146d70c8c226b801902ed151f8e8cbe74917b8d3c136ea266af7`
and new integration test SHA-256
`a2d573127c872c1fc03f8ac10ef79614248ce1ae8cd5e63330481347dc712d2b`.
The base-to-current diff under `src`, `Cargo.toml`, `build.rs`,
`Cargo.sys-msrv.lock` and `tests/sys_support/mod.rs` changes only that Unix
process source. The optional lock is SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The archived source, overlays, commands, Rust/Cargo versions and OS releases are
saved in `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-natural-echild-posix/`.
Both hosts used Rust/Cargo 1.77.2, the installed scoped runner SHA-256
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`,
and committed agent-skills revision `d6024420e9a829e97e1857ae3a853d832348c83f`.

## Actual execution and readback

The exact command per selector is in each `commands.log`. Its Cargo form was
`cargo +1.77.2 test --locked --test sys_process_natural_echild --features
<features> <selector> -- --exact --nocapture --test-threads=1`, from the
explicit archived source directory. The base feature set was
`testing-environ,sys`; the combined set was
`testing-environ,sys,net,sync,metadata,unchecked,no_float`. A deliberately
wrong `Timeout` expectation ran first for each selector and profile. The
recorded Cargo status, intended post-cleanup assertion and libtest summary
were evaluated separately, because nested `--nocapture` output splits the
`test ... ok` line. The unchanged assertion then ran GREEN.

| Native host | Scope/profile cells | RED | GREEN | Later independent OS readback |
|---|---:|---:|---:|---|
| Darwin arm64/macOS 27.2 | Direct/Managed × base/combined | 4 status 101, intended assertion | 4 status 0 | 16 recorded PIDs and four Managed groups `ESRCH` |
| Workhorse Linux x86_64/kernel 7.3.5 | Direct/Managed × base/combined | 4 status 101, intended assertion | 4 status 0 | 16 recorded PIDs and four Managed groups `ESRCH` |

The immediate test readback separately confirms each child was live under
its Engine-host parent before release, each Managed group was child-led, the
child's own exit record was written, and its PID was `ESRCH` after the API
return. A new Python process then read the exported test logs and queried all
recorded host/child PIDs and Managed groups again on each native machine. Both
runner statuses were zero and both private build scopes were empty and removed.
No product runtime source changed in this package.

The original Workhorse files remain at
`/root/projects/rhai-dev-infra/verification-20261130-natural-echild-posix/`;
their 29-file SHA-256 manifest is `linux-final-SHA256SUMS` (manifest SHA-256
`12d0656bae1b2c39450dfb4273b4306b6a350f9be7a45ef2277028b0f7e93b76`).
The verified Mac mirror is under `evidence/linux-workhorse/`. The 29-file
Darwin manifest is `darwin-final-SHA256SUMS` (manifest SHA-256
`d79237b70ac246f4993144d016d20e7c32631c14793565aaa4aa64174fd4da81`).
Both manifests were checked against their original or mirrored files.

## Cause history and limits

- The first Darwin invocation stopped before any test: the requested offline
  registry lacked `arbitrary`. Its checker also had a syntax error. Neither
  supplied RED evidence.
- The second Darwin invocation produced a valid Direct/base RED and GREEN,
  then its checker rejected the interleaved but successful `ok` line. Replaying
  those saved original traces fixed the parser without a new test. Those
  cases were later rerun only because the test assertion itself was strengthened
  to require the exact OS `ECHILD` error and no exit signal.
- The strengthened test passed the final Darwin and Linux matrices above. The
  early attempts remain in the external evidence directory and do not support
  the final-source claim.

Independent combined Standards/Spec review: **PASS/PASS**, with no actionable
findings. The read-only review checked the source/lock pins, original Darwin
and mirrored Linux manifests, commands, parser, post-cleanup controls,
native readbacks and custody scope. Its verdict is preserved in
`combined-review.md`. This named native fault behavior does not close Package
B, Package C, Ticket 03, the Windows product matrix or release acceptance.
