# Native POSIX X22–X24 current terminal contract — 2026-11-30

Accepted named rows: native Darwin arm64 and LLLM Linux x86_64, Rust/Cargo
1.77.2, each under `testing-environ,sys`,
`testing-environ,sys,sync,unchecked` and
`testing-environ,sys,only_i32,no_float`. X23 runs the real
`examples/sys_process.rs` Engine/registered `SysPackage` flow: a
self-executed `run` child exits 7, a spawned child publishes readiness,
wait is initially pending, the host releases it, and both cloned handles
return the same completed result map. The host reads both child-written
effect records. Six final wrong-exit 8 controls returned 101 after those
observations; six restored examples returned 0.

The same six host/profile combinations passed the current exact X22 and
X24 integration selectors, one test each. X22 observed a real self-SIGKILL
child with `success=false`, unit code, signal 9, no timeout, complete
streams, child-written PID and immediate `ESRCH` after the API returned.
X24 observed a held child alive with pending unit `try_wait`, terminal
`try_wait` before `wait`, cached result code 0, and immediate `ESRCH`.
The corresponding twelve current-body controls changed only X22's
expected signal from SIGKILL(9) to SIGTERM(15), or X24's expected cached
wait code from 0 to 1. Each returned Cargo 101 and libtest
`0 passed; 1 failed` at its intended assertion. Each restored GREEN
returned Cargo 0 and `1 passed; 0 failed`. The REDs stop before the
final independent PID probe; the GREENs contain that readback. These
controls calibrate the two changed expectations, not every assertion
individually.

## Source, execution and review

Fork parent: `02f57f89aae0d2f69853f9c828f2c404a68ad46b`.
Both native hosts used the previously verified tracked source archive
SHA-256 `f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`.
The archive base `d34858c2c84a65cb7950cb9f3719d58c4cd77ad8` has no
`src/packages/sys`, example or Cargo input difference from that fork
parent. The current `tests/sys_process.rs` overlay is
`01cea5be0cf8394d602c470a516c86b1cf4fabc5369e3f4a1ebcb7f4b069fb1a`;
the wrong-expectation overlay is
`6fb50eb7359fb3b8501f121184574d1982e42c5b776f76b34575a1c3dde50186`,
with the exact two-line patch saved in the control originals. The example
source is `02f6b6b77341977248c46fb06e0b3c51b258c9cf33ba3023f53c12c5fc3de2a4`.
Each private source copied `Cargo.sys-msrv.lock` to `Cargo.lock`,
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`,
and `--locked` left it unchanged. Pre/post selected input manifests
match on both hosts.

The corrected saved runner builds each profile's example and exact test
target once, executes the example binary RED/GREEN and exact X22/X24
selectors with independent 30-second case watchdogs, and checks status,
assertion and libtest output separately. It runs from the extracted source
root with private `CARGO_HOME` and target inside `AGENT_RUNTIME_DIR`,
three jobs and an outer 1200-second `tools/run_scoped.py` bound.
The first Darwin attempt built the base example and test target and even
reached the intended example RED, but shell function variables overwrote
the case label; its status 2 is a pre-GREEN runner bookkeeping failure,
not a product defect. Its private build was removed. The corrected script
isolates those function variables; no earlier build or GREEN is claimed
reusable. The six control builds are separate because the exact current
test assertion needed a private wrong-expectation overlay.

One combined independent Standards/Spec review at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-example-darwin-attempt02/review-final.md`
passed X23 for the six rows and accepted X22/X24 only as current GREEN
corroboration; it requested current-body controls. The focused independent
follow-up at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-terminal-control-darwin/followup-review-final.md`
passed X22/X24 after the twelve controls, without repeating the GREENs.
Review text SHA-256 values are `e5d2ad994a34d532a2658357a686594a0debcc041e47b4543338f9bcbc80dc40`
and `935ef8118a3682b17bb88932701da1b99a6e5e06838bc10605a554ef3ffdebca`.

## Original evidence and limits

- Darwin stopped example attempt:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-example-darwin/`,
  `SHA256SUMS` SHA-256 `ddcd6194d60c84f93ceb3b3682c0c1dc584445f2e4217a74b9de78852189b42e`.
- Darwin accepted example and GREENs:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-example-darwin-attempt02/`,
  manifest `08b04cdd93eaf2d78ba0bdc97ffa699aaab3b81c24b8e0a621d86e9dd26b7481`.
- LLLM Linux accepted example and GREENs:
  `/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-process-example-linux-lllm/`,
  exported to the matching Mac path, manifest
  `a77896c8655559e26340fb82830c9bd75966b3c9e4d2fca85991b117d21af052`.
- Darwin wrong-expectation controls:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-terminal-control-darwin/`,
  manifest `7529602a7b022877ef0ad4a46d174d435773ea06257a3d9152971b2dd5c64a7a`.
- LLLM Linux wrong-expectation controls:
  `/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-terminal-control-linux-lllm/`,
  exported to the matching Mac path, manifest
  `7d769c1228fb2f7b144eb35fbf1d2544349dc4e0e4774b748fc63f61bc825c87`.

Every manifest was checked on its source host and both Linux exports were
checked again locally. The example-child PID probes returned ESRCH after
the runs; their delayed timing and possible PID reuse limit precise
reaping-time attribution. X22/X24 include immediate in-test ESRCH.
Both accepted and control runners returned 0, and their exact private
runtimes and empty outer sessions were removed/read back absent. No
foreign process, VM, shared build or public upstream was changed. The
watchdog timeout path was configured but not exercised.

This accepts only the six named rows per criterion. Other POSIX profiles,
native Windows, macOS F19, the full Ticket 03/Package C/A–F and release
remain open.
