# POSIX X13: two concurrent 4 MiB process streams

Status: accepted for the named Darwin/Linux `run_raw` DirectChild/Managed X13
profiles after a combined independent Standards/Spec/acceptance PASS. This is
not complete Ticket 03 or release acceptance.

## Input and execution identity

- Fork `main` was `b2afc88205dfe8314250ddd207df7ee683de46da` before this
  test-only change. The reused source archive SHA-256 is
  `f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`.
  The current `sys_env.rs` overlay is
  `d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`;
  the candidate `sys_process.rs` overlay is
  `ff094e912ce963b5f3a5883be027c8474f5d032313d53af083aa45ccdd1439b9`.
  `git diff d34858c2c..b2afc8820 -- Cargo.toml Cargo.sys-msrv.lock build.rs src tests codegen`
  names only `tests/sys_env.rs`. The archive plus two overlays therefore binds
  the tested executable inputs to this candidate. The staged optional lock is
  `Cargo.sys-msrv.lock`, SHA-256
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- Both machines used Rust/Cargo 1.77.2. Darwin was native arm64/kernel 27.2.0;
  LLLM was native x86_64/Linux kernel 7.3.5-ogc3.1.fc45. The two source,
  lock and production-process file hashes match in `inputs.sha256` and
  `post-inputs.sha256`. The original outputs and `run.sh` are at
  `$HOME/projects/rhai-dev-infra/verification-20261130-x13-four-mib-darwin/`
  and `$HOME/projects/rhai-dev-infra/verification-20261130-x13-four-mib-linux-lllm/`
  on their respective hosts; a hash-checked copy of the Linux originals is on
  Darwin at the matching path.
- Each host ran its saved `run.sh` under `tools/run_scoped.py --timeout 1800`
  with an absolute, unique `TMPDIR` session scope under
  `~/.local/share/agent-builds/rhai/`. Private `CARGO_HOME` and
  `CARGO_TARGET_DIR` were inside `AGENT_RUNTIME_DIR`; Cargo used
  `--locked --test sys_process --features <profile> -- --nocapture --test-threads=1`.
  The runner and all expected Cargo return codes are saved separately.

## Sensitivity, real effects and result

The new fixture mode launches two writer threads. A two-party barrier requires
both 4096-byte writes to finish before either thread begins the next wave;
1024 completed waves write exactly 4,194,304 `o` bytes to stdout and the same
number of `e` bytes to stderr. A public Rhai `run_raw` call supplies 128 KiB of
stdin to the real re-executed child. The child atomically records validated
input and its PID. Before any deliberately wrong output-byte assertion, the
parent independently reads that record and checks the exact PID is absent
(`ESRCH`). The returned map must report exit 0, success, no timeout, both
streams complete, and exact raw bytes, including the libtest stdout prefix.

On each host, `RHAI_X13_WRONG_SCOPE=direct` and then `managed` made the exact
new test exit 101 with `0 passed; 1 failed`. Each failure was the intended
`stdout payload mismatch` after the corresponding child record/reaping
readback; the Managed RED first passed the DirectChild case. The control
changes only the test's expected byte; the child output and product source are
unchanged. The restored base and three feature-profile invocations each passed
`2/0/0`: the new 4 MiB test plus the retained exact-cap 256 KiB test. A
separate adjacent Blob-stdin/concurrent-output regression passed `1/0/0` in
the combined sync/unchecked profile, checking the old fixture path after the
writer branch change. Both scopes emitted exact 4 MiB readbacks in every green
profile.

| Profile | Darwin | Linux |
|---|---:|---:|
| `testing-environ,sys` | 2/0/0 | 2/0/0 |
| `testing-environ,sys,net,sync,unchecked` | 2/0/0 | 2/0/0 |
| `testing-environ,sys,net,only_i32,no_float` | 2/0/0 | 2/0/0 |
| `testing-environ,sys,net,f32_float` | 2/0/0 | 2/0/0 |

Both outer runners exited 0. Their scoped runtimes were removed by the
runner; each exact empty session directory was then removed and read back
absent. The original log/status/input manifests were SHA-256 inventoried; the
Linux copy passed local `shasum -a 256 -c SHA256SUMS`. No retained build is
available. The preflight discovered an old IP-specific SSH host key on Darwin;
the existing `lllm` alias key matched both direct and Workhorse fingerprints,
so execution used `HostKeyAlias=lllm` without changing trust files.

This proof does not observe a cross-pipe timestamp ordering beyond the enforced
writer barrier, nor an individual process-handle census. It does not exercise
Windows; the separate native Windows X13 proof remains at its own source and
feature binding. It does not close other process causes, unrun feature profiles,
F19, or overall release gates.

The combined read-only review is preserved in the Darwin original evidence
directory as `review-final.md` (SHA-256
`9361c0d77719546b54667044dcb961b568eecd31f3171111be6e96c6189ff268`)
with `review.status` 0. It checked the source/lock/overlay binding, both RED
assertions after child readback, all GREEN scope/profile results, the barrier,
adjacent fixture coverage, and exact owned cleanup. It found no blocking
Standards or Spec issue and no concrete need for a broader rerun.
