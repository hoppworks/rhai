# Native POSIX X25/X26 direct-child terminal contract — 2026-11-30

Accepted named rows: native Darwin arm64 and LLLM Linux x86_64, Rust/Cargo
1.77.2, each under `testing-environ,sys`,
`testing-environ,sys,sync,unchecked`, and
`testing-environ,sys,only_i32,no_float`. The committed public-Engine test
spawns a real held fixture child through the registered `SysPackage`, reads
its independently written PID/readiness record, and confirms that exact
process is alive before the first `Child.kill()`. A feature-appropriate
timed public `wait` returns a failed, signal-9 terminal map. The first OS
PID probe after that result is `ESRCH`; two more public kills return unit
without error; zero-duration cached `wait` and `try_wait` preserve the
result fields. Each restored GREEN also verifies exact child absence at
cleanup. This closes X25/X26 only for these direct-child host/profile rows.

Each native profile was built once and has one wrong-final-signal RED:
Cargo status 101, the intended SIGTERM-versus-SIGKILL assertion, and
libtest `0 passed; 1 failed` after real child readback. The corresponding
restored GREEN is Cargo status 0 and `1 passed; 0 failed`. The extra base
profile control on each host deliberately panics after live readiness;
the cleanup handler releases the fixture and observes `ESRCH` for its
recorded PID before resuming that expected failure. Both controls returned
101. The cleanup handler also runs after the ordinary RED and GREEN bodies.

## Source and execution binding

Fork parent: `073d7c0ff9cac046d6db746a73ec0bf5e152dadb`.
Both hosts reused the existing verified source archive SHA-256
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`.
Its base `d34858c2c84a65cb7950cb9f3719d58c4cd77ad8` has no relevant
`src/packages/sys` or Cargo-input difference from the fork parent. Both
private sources used the identical test overlay SHA-256
`86b61f1f1caa9c84c61bc1468f30300ba25ca0bac5247787b4bc7b004cd37f0c`,
manifest `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`,
optional lock `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`,
and process runtime files `481861dd0b328d7508130211f84a26c52236507996ff90bdc8ab2c808f52b4a4`
and `d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`.
Pre/post input manifests match; runtime diff patches are empty.

The identical saved `run.sh` (SHA-256
`1f1dac514b22eee76b11ee241bcb3769739d53747e9789deaf105010baffff67`)
extracts the archive into a private `tools/run_scoped.py` scope, overlays
the test, copies `Cargo.sys-msrv.lock` to `Cargo.lock`, and prebuilds the
exact target under each profile. It runs from the extracted source root
with private Cargo home and target, three jobs, a 30-second supervisor
per case, a 1200-second outer bound, and unique absolute `TMPDIR`.
All six builds and both outer runners returned 0. Original case logs show
the named assertion and libtest result separately. Both exact owned
runtime scopes and empty outer sessions were retired after export; no
foreign work was stopped or removed.

## Review, attempt history, and original evidence

The initial candidate test SHA-256
`80de220908bdee3f332cd99c3225764aa5e6e3d2b4676195b236cd1adda7a341`
produced behavioral RED/GREEN on both hosts but its combined independent
Standards/Spec review BLOCKed acceptance: blocking public waits lacked a
local deadline, failure-path child cleanup was unverified, and the first
post-wait ESRCH probe was not recorded. That review is at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-direct-kill-darwin/review-final.md`,
SHA-256 `3064f8f3b431f2d58b3ea1989888987a596aa6ae62e7db44acb8ae824358903e`.
The original candidate results remain partial observations only.

The first corrected Darwin launch stopped before extraction or Cargo:
its script compared the valid 64-digit test hash against a truncated
59-digit copy. The actual hash and owned-scope retirement are preserved
in `verification-20261130-posix-direct-kill-darwin-attempt02/`; no product
result or build is claimed from that attempt. The corrected Darwin
attempt03 and LLLM Linux attempt02 passed the full seven-case sequence.
The focused read-only follow-up reviewed those native originals against
the three blockers and passed all six named rows without another build:
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-direct-kill-darwin-attempt03/followup-review-final.md`,
SHA-256 `4df716b684b202d2157844a4b303733689d7b6215ac98d491d2e99235f083313`.

- Initial Darwin: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-direct-kill-darwin/`, `SHA256SUMS` SHA-256 `2cbb7536f5455af2c4f77f57d1cecdc4122ae84a906d0b326b68b86714cb0fc7`.
- Initial Linux: `/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-direct-kill-linux-lllm/`, exported to matching Mac directory, manifest `bb34b8e8f19772c8da3655386ff2218079e9c59d3108b6c70f54335f3ecdbf1f`.
- Corrected pre-build stop: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-direct-kill-darwin-attempt02/`, manifest `57a7fa090b3a26768b184a644c28733f3829041c7552ddf3e5bdb183fba15d24`.
- Accepted Darwin: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-direct-kill-darwin-attempt03/`, manifest `2d347537bae4dc9c8b8391678a670a06a114e1a3ae386a115556ee86ec83a381`.
- Accepted Linux: `/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-direct-kill-linux-lllm-attempt02/`, exported to matching Mac directory, manifest `748edb1df5471c8dd2abf2a0f2b00434183f49e2f729ecc97a557e9149dde234`.

Every final manifest verified on its source host, and Linux exports
verified locally. The finite timed calls still rely on each call returning;
the 30-second outer watchdog bounds the invocation but cannot by itself
prove descendant cleanup after a hung API call. Cleanup before a usable
PID record fails the test instead of asserting exact absence. These are
evidence limits, not observed failures in the accepted runs. No Windows,
managed-selector, `no_index`, full Ticket 03/Package C/A–F, or release
acceptance is inferred.
