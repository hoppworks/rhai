# POSIX X30 repeated-run feature profiles — 2026-11-30

Status: accepted for the twelve named Darwin/Linux feature-profile endpoint-FD
rows. One combined independent Standards/Spec review passed; its
[saved result](independent-review.md) matches the external original, SHA-256
`cd57d0624744ff04f9ed266d02b130241495f26ce3fccd9f1809c9d46c43f864`.
This adds six native Darwin and Linux feature rows to the previously accepted
base and `unchecked` X30 endpoint-FD stability rows. It does not close the
Windows handle criterion, all of X30, Ticket 03, or release acceptance.

## Source and contract

The fork-main base is `765cca8112a87535439db13dcdc7ee14fc4d51e2`.
The only candidate change is a `tests/sys_process.rs` Unix import split so the
existing public X30 test compiles under `no_float`; its restored SHA-256 is
`4e75df1882d53271e93e04f183a3b1eff74d8655dba320315eb63dd9dcec16a2`.
No production Rust, manifest, lock or runner was changed. Both hosts used
Rust/Cargo 1.77.2 and a private `Cargo.lock` copied from the tracked optional
`Cargo.sys-msrv.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
`Cargo.toml` SHA-256 was
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.

The exact parent selector was run under `testing-environ,sys` plus each of
`sync`, `sync,unchecked`, `no_float`, `sync,no_float`,
`unchecked,no_float`, and `sync,unchecked,no_float`:

```sh
cargo +1.77.2 test --locked --features "$features" --test sys_process \
  repeated_public_run_calls_keep_fd_count_stable -- --exact --nocapture --test-threads=1
```

The parent re-executes one isolated test process with a 60-second deadline
and group termination/reap on timeout. The isolated test registers `SysPackage`
with `Engine`, warms it up with one real OS `true` invocation, then evaluates
200 sequential public Rhai `run` calls. It asserts success and exit code 0
on every call, and compares independent kernel-visible descriptors before
and after. Darwin reads its own `/dev/fd`; Linux reads `/proc/self/fd` and
also counts tasks and the cleanup worker. This is an endpoint census: it
does not measure intermediate peaks or independently record every `true`
PID for a separate reaping claim.

## Assertion controls and restored results

Each host compiled a private source variant whose only behavior change was
the final expected FD count: `baseline + 1` instead of `baseline`. Each of
the six profile controls completed the 200 calls and failed at the intended
post-run FD assertion (`Cargo 101`, top-level `0 passed; 1 failed`). The
original test file was then restored to the initial SHA-256. Each of the
six exact selectors passed (`Cargo 0`, top-level `1 passed; 0 failed`).
The private `Cargo.lock` stayed unchanged under `--locked`. Both scoped
runners exited 0; the recorded outer sessions and private runtimes were
removed. No earlier base/unchecked build was repeated for this addition.

All six restored Darwin profiles reported 200 iterations and FDs `4→4`.
All six restored Linux profiles reported 200 iterations, tasks `3→3`,
FDs `4→4`, and cleanup workers `1→1`. Counts compare endpoints within each
isolated process; the RED and GREEN builds need not have the same absolute
baseline to prove that assertion sensitivity.

## Custody and limits

- Darwin arm64/kernel 27.2.0 originals are at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x30-darwin-feature-matrix/`.
  Its 51 original files match `SHA256SUMS` (manifest SHA-256
  `4d49895106be7fac7e16035341a6e490e51c05a73fc6bc24a63e224e9462d017`).
- LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45 originals were copied from
  `/home/Daniel/projects/rhai-dev-infra/verification-20261130-x30-linux-feature-matrix-lllm/`
  to the same-named local directory. The source archive has SHA-256
  `421f1ebb796607ac7f75d681d97d34a5f97293656941db26ab9886194b17d759`;
  the candidate test overlay matches the Darwin SHA-256. All 55 original
  files verify against `SHA256SUMS` (manifest SHA-256
  `cb5f28833f15cec84f598c521298eafcf9c30e195ebdc33bc23e0da5b7b4f9d2`).

The contributor entry point remained Cargo after the infrastructure
separation in `5b8a8bb74`. The external `tools/run_scoped.py` bounded each
host's one private build invocation to 30 minutes, with a unique absolute
`TMPDIR`, `CARGO_HOME` and target under `AGENT_RUNTIME_DIR`. Original logs,
hashes and status files were exported before exact own cleanup. The unrelated
LLLM Clippy work was left running. Native Windows and other X30 feature
combinations remain unverified by this package.
