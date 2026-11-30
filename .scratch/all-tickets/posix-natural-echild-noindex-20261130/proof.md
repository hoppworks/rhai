# Native POSIX natural ECHILD under no_index — 2026-11-30

## Named acceptance

The public `run(program, options)` and `spawn(program, options)`/`Child.wait`
routes now exercise natural OS `ECHILD` without array arguments. The fresh
Engine host creates a mode-0700 script in its owned fixture root. That script
uses a quoted shell `exec` to start the exact self-reexec child test, preserving
its PID, parent and process group. The public allowlist names the wrapper
path. A separate observer checks the wrapper bytes/mode and the child live
under the Engine host before release. The inner host ignores `SIGCHLD` only in
its own process; the OS auto-reaps the child. Both APIs must return typed
`ECHILD`, no invented exit or timeout, and the lost-custody diagnostic.

The base private-fork commit is `53907b64fdaec8ba64761fc75e7b508d86d62aed`.
The 516-file source archive SHA-256 is
`f2a3f0b5e2879365f4212c8d5a919c0aa5826b7e11ccb5b1469b6632ee79598b`;
its base commit is `af209d129139a5456e647a6779e92d30dc6518a5`.
It was overlaid with the unchanged current Unix source SHA-256
`baef6cea549bb864fa292f8c80bc19a09bf6b031b7493abfb40742345de183ad`
and test SHA-256
`11c2d863e3e0b83a486597f14e0d559d9f3316ca819d6fd60f707eff5e4e0cb5`.
The optional lock is SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Only this test file changed since the base commit. All native runs used
Rust/Cargo 1.77.2 and the current scoped runner SHA-256
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

## Actual results and custody

The original commands and logs are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-natural-echild-noindex/`.
The same Linux originals remain under `/root/projects/rhai-dev-infra/` with
this basename; a verified mirror is under `evidence/linux-workhorse/`.
Each host used one bounded owned scope with `TMPDIR` set to its absolute
session path and private Cargo home/target under `AGENT_RUNTIME_DIR`.
Both runner statuses were zero and both empty session directories were removed.

| Native host | `no_index` RED | GREEN | Later separate OS readback |
|---|---:|---:|---|
| Darwin arm64/macOS 27.2 | 4 status 101 after exact child cleanup | 4 base, 4 `no_index`, 4 combined status 0 | 32 host/child PIDs, 8 Managed groups `ESRCH` |
| Workhorse Linux x86_64/kernel 7.3.5 | same | same | same |

The combined features were
`testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float`.
The base was `testing-environ,sys`; the scalar-only profile was
`testing-environ,sys,no_index`. Four wrong-cause controls under the scalar-only
profile prove the assertion can fail after cleanup. The same assertion and
wrapper path run GREEN under the combined profile; the affected ordinary
argument-array path was rechecked GREEN in base without another RED. Earlier
base REDs retain their original source scope; the cause assertion itself is
unchanged. The evaluator checked Cargo status, selected test, assertion and
libtest summary separately because nested output interleaves `test ... ok`.
Each test checks actual OS `ECHILD` category/message, no exit code/signal or
completed timeout, diagnostic, child-written exit, exact PID absence and
Managed group identity. A fresh process on each host then checked the exact
recorded PIDs and Managed groups again.

The 45-file Darwin manifest SHA-256 is
`49ca5917733cc49a3facdf97c42061ec1b4df12a5cf4e115d34be1f1594e26da`;
the 45-file Workhorse original manifest SHA-256 is
`b12bd67abc3c4a9b50305ee40f2bc7085dfdf0d2a7925b792415ea1ff9bf32e4`.
Both originals and the Linux mirror validated against their manifests.

The [independent combined review](combined-review.md) returned Standards
**PASS** and Spec **PASS** for the named DirectChild/Managed `run` and
`spawn`/`Child.wait` rows on both hosts. It found no actionable issue and
performed no edits or builds. This only adds the
named `no_index` behavior cells. It does not establish other wait faults,
Windows, full Package B/C, Ticket 03 or release acceptance.
