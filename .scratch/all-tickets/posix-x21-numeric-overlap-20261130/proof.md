# POSIX X21 numeric-feature overflow/deadline overlap — 2026-11-30

Status: accepted for the four named POSIX numeric-feature behavior rows.
The combined independent Standards/Spec [review](independent-review.md)
passed; its saved copy matches the original, SHA-256
`0fc1fd3d9c5a71b38871407f6793437e59c48a602f44d9bf90f9aaf8b172068f`.
This adds `testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,only_i32,no_float` process-behavior rows on native
Darwin and Linux. It extends the accepted X21 controlled same-step
overflow/deadline result; it does not claim new TCP behavior, whole X21,
Ticket 03, A–F or release acceptance.

## Inputs and commands

Both machines used clean fork-main
`4d148b956da5878447f5c958256712f14026f820`, Rust/Cargo 1.77.2,
`Cargo.toml` SHA-256
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`,
Unix process source SHA-256
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`,
and public process test SHA-256
`4e75df1882d53271e93e04f183a3b1eff74d8655dba320315eb63dd9dcec16a2`.
The pinned optional `Cargo.sys-msrv.lock` was copied to each private
`Cargo.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`;
it remained unchanged under `--locked`. The Linux source archive excluded
`.scratch` and has SHA-256
`57d48830f6cb24d852bb3509c97b2b5c03656b74936fbc60eba351938424d6b8`.
No repository source or test was modified in this package. Only a private
assertion overlay created the controls, then the initial hashes were restored.

For each of the two exact feature lists, each host used one private build
scope for the following selectors first under the wrong assertion and then
with the restored source:

```sh
cargo +1.77.2 test --locked --features "$features" --lib \
  readable_output_overflow_wins_when_deadline_expires -- --nocapture --test-threads=1
cargo +1.77.2 test --locked --features "$features" --test sys_process \
  process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one \
  -- --exact --nocapture
cargo +1.77.2 test --locked --features "$features" --test sys_process \
  run_deadline_with_blocked_stdin_and_active_stdout_stderr -- --exact --nocapture
```

## Observed behavior and sensitivity

On each host/profile, the private wrong-cause control returned Cargo 101
(`0 passed; 2 failed`) after public Rhai Engine/`SysPackage` calls ran real
DirectChild and Managed `/bin/sh` children. The controlled poll observed an
expired deadline and readable stdout in the same step, after child-written
readiness, identity and reaping checks. The actual committed primary cause
was `OutputLimit`; the deliberately wrong assertion expected `Timeout`.
The restored selector passed 2/2, with a one-byte retained prefix and
`timed_out=false`. The float profile used a 0.1-second script timeout;
the `no_float` profile used its integer one-second overload.

The public cap companion's intentionally wrong empty-prefix expectation
returned Cargo 101 (`0/1`) after child record and reap checks; restored
GREEN passed 1/1 with exact 4096-byte stdout and stderr prefixes. The
public active-stream deadline companion's inverted `timed_out` assertion
returned Cargo 101 (`0/1`) after real child effects; restored GREEN passed
1/1 for raw and text `run`, bounded partial output and child reaping.
All twelve Cargo statuses per host have this RED/GREEN pattern; both scoped
runners exited 0. The public companions do not independently force the
same poll-step interleaving as the controlled library test, and the feature
flags alone do not prove a TCP interaction in these selectors.

## Original evidence and cleanup

- Native Darwin arm64/kernel 27.2.0 originals are at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-darwin-numeric/`.
  All 56 original files verified against `SHA256SUMS` (manifest SHA-256
  `77069e36741131480d3d9241fa1bc3703565eb20433460ef59d685ec7f619d7c`).
- Native LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45 originals were exported
  from `/home/Daniel/projects/rhai-dev-infra/verification-20261130-x21-overlap-linux-numeric-lllm/`
  to the same-named local directory. All 55 original files verified against
  `SHA256SUMS` (manifest SHA-256
  `5f21542fdf4c941a1bd8daba7d5b801768b595a262ef62b799c3250e83d775f1`).

Each host used a unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, with private Cargo home and target
under `AGENT_RUNTIME_DIR`, three jobs and a 30-minute bound through the
external `tools/run_scoped.py`. Both runners removed their private runtimes;
their empty owned outer sessions were removed and read back absent. Foreign
work and earlier accepted proof were preserved. Native Windows and other
feature/OS paths remain open.
