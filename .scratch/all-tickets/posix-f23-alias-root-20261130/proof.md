# F23: absolute alias and canonical spelling of an OS-selected root

Status: accepted for the named native Darwin/Linux absolute-alias/canonical-root
slice after combined independent Standards/Spec/acceptance PASS. This is not
every F23 spelling or full Ticket 02/release acceptance.

## Source and bounded route

The fork was at `cc5ff3a3fe443f7a493ffcd9c63449f36ba74900` before this
test-only overlay. Both hosts reused the immutable source archive from
`d34858c2c84a65cb7950cb9f3719d58c4cd77ad8` (SHA-256
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`)
plus committed `sys_env.rs` (`d1ab960c…`) and `sys_process.rs`
(`ff094e91…`) overlays and candidate `sys_policy.rs`
`305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`.
The pre-package `git diff d34858c2c..cc5ff3a3f -- Cargo.toml
Cargo.sys-msrv.lock build.rs src tests codegen` names only these three test
files. The staged optional `Cargo.sys-msrv.lock` is SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Pre/post manifests agree on Cargo, lock, all overlays, `fs.rs`, and
`config.rs`. No product code changed in this package.

Darwin was native arm64/kernel 27.2.0; LLLM was native x86_64/Linux kernel
7.3.5-ogc3.1.fc45. Both used Rust/Cargo 1.77.2. The saved `run.sh` invokes
locked Cargo from an owned source copy inside `tools/run_scoped.py --timeout
1200`, with unique absolute `TMPDIR` session scopes, private `CARGO_HOME`,
and private target under `AGENT_RUNTIME_DIR`. Original commands, logs,
statuses, input manifests, host/tool versions and hash inventories are at
`$HOME/projects/rhai-dev-infra/verification-20261130-f23-root-darwin/` and
`$HOME/projects/rhai-dev-infra/verification-20261130-f23-root-linux-lllm/`
on their respective hosts. The Linux originals were hash-checked after copy
to the corresponding Darwin path.

## Public behavior and results

The public Rhai Engine registers `SysPackage` with a root configured through
a symlinked ancestor plus `..`. The script reads `a.txt` relatively, by its
alias absolute spelling and by its canonical absolute spelling. A script
write through the alias under a read-only grant returns `Denied`. A separate
host file read then observes the original byte `a`. The control variable
`RHAI_F23_WRONG_HOST_READBACK=1` changes only the test's expected host byte
to `changed`, after the public reads and denied write. The external test process
environment is not modified by the fixture.

Both native base controls exited 101 at `F23 independent host readback must
retain the original payload`, after printing `host_readback=[97]` and before
the trailing outside-root denial check. The expected libtest result was
`0 passed; 1 failed`; there was no compile or infrastructure RED. Restored
complete `sys_policy` targets passed:

| Profile | Darwin | Linux |
|---|---:|---:|
| `testing-environ,sys` | 27/0/0 | 25/0/0 |
| `testing-environ,sys,net,no_index,sync,metadata,unchecked` | 29/0/0 | 27/0/0 |

The exact F23 selector, the adjacent root-dot/symlink cases, and the already
accepted P14 selector visibly run green in those full targets. The RED
classifier checks exit status, intended assertion and libtest result
separately. The two outer runners returned 0. The original log/status/input
files have SHA-256 inventories; the Linux copy passed local manifest
verification. Each runner removed its private runtime; each exact empty
session directory was removed and read back absent. No build is retained.

This proof does not demonstrate a separate wrong-assertion control for every
adjacent root spelling, the macOS system-prefix spelling, Windows root paths,
other features, or all of F23/Ticket 02. The prior native Darwin system-prefix
acceptance retains only its original source/evidence scope; its historical
result was not rerun here.

The combined read-only review is preserved as `review-final.md` in the Darwin
original evidence directory (SHA-256
`d865871bfcb720904e0eea46a873de77947ae7e3d144fe00d94b1d0a071e5217`)
with `review.status` 0. It verified both manifests, source/lock/product hashes,
the intended RED after host readback, all named GREEN assertions, exact owned
cleanup and P14 proof applicability. It found no blocking Standards or Spec
issue and no specific reason for a broader rerun.
