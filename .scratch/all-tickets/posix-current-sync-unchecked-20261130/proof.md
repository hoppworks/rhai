# Current-source POSIX combined sync/unchecked integration — 2026-11-30

Status: accepted for the four named native POSIX integration rows. The
combined independent [review](independent-review.md), SHA-256
`1ba716ed182d3ea5398147593339300fce7943235a86012670b4933712c24ca1`,
found two proof-wording blockers. The focused [follow-up](followup-review.md),
SHA-256 `2eb4e1a103b4a552636c0a7aa3dd3e95ad690839b3f245b8580f9e8f8a068249`,
confirmed both corrections without repeating builds or tests.
This package checks two related `sys`+`net` integration profiles on native
Darwin and Linux. It does not declare Ticket 02/03, A–F or release complete.

## Source and execution binding

Current fork-main is `fa4248cd116b9470dde067c5f7e1e70adf38a652`.
Both hosts reused the previously verified E4 tracked source archive from
base `d34858c2c84a65cb7950cb9f3719d58c4cd77ad8`, SHA-256
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`,
and overlaid the now-committed `tests/sys_env.rs` bytes, SHA-256
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`.
The saved `current-executable-diff.patch` shows that E4 test as the only
`src`/`tests`/Cargo input difference between base and current HEAD. README,
plan and proof text postdate the archive and are not executable inputs.
The private `Cargo.lock` was copied from `Cargo.sys-msrv.lock` SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`;
`--locked` left it unchanged. The 18 selected source/test/manifest/lock input
digests match across hosts, and each host's input/post-input manifests match.
The source archive and overlay remain under the original E4 evidence roots,
not in either deleted private build.

Both native hosts used Rust/Cargo 1.77.2: Darwin arm64/kernel 27.2.0 and
LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45. The corrected saved `run.sh`
uses `CARGO_HOME` and `CARGO_TARGET_DIR` inside `AGENT_RUNTIME_DIR`, three
jobs, and a fresh private source under the external scoped runner. For each
profile it ran the exact `combined_sys_net` case with
`RHAI_COMBINED_WRONG_EXPECTATION=1`, followed by the full ten-target suite:

```sh
env RHAI_COMBINED_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked \
  --features "$features" --test combined_sys_net \
  sys_and_net_packages_coexist_in_one_engine_with_os_readback_and_typed_errors \
  -- --exact --nocapture
cargo +1.77.2 test --locked --features "$features" \
  --test sys_policy --test sys_env --test sys_fs --test combined_sys_net \
  --test net_connect --test net_listen --test net_reads --test net_writes \
  --test sys_process --test sys_process_report \
  -- --nocapture --test-threads=1
```

`features.txt` records the exact two values:
`testing-environ,sys,net,sync,unchecked` and
`testing-environ,sys,net,no_index,sync,metadata,unchecked`.

## Real behavior and results

All four RED commands returned Cargo 101 at the deliberately wrong host-file
expectation: the independent host read `filesystem-payload`, not `incorrect
filesystem expectation`, and each target printed its own `0 passed; 1 failed`
result. The public Engine script had already opened/written a real file and
sent/received bytes through a real OS-selected TCP port. The RED fails before
the independent peer's assertions, so it calibrates the fresh host-file
readback only. The GREEN case joins the independent TCP peer and verifies both
directions, a typed Sys `Io` result for a missing file, and a typed Net
`Denied` result for a forbidden endpoint.

| Native host and profile suffix after `testing-environ,sys,net` | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Darwin, `sync,unchecked` | 164 | 0 | 2 |
| Darwin, `no_index,sync,metadata,unchecked` | 105 | 0 | 0 |
| LLLM Linux, `sync,unchecked` | 171 | 0 | 3 |
| LLLM Linux, `no_index,sync,metadata,unchecked` | 103 | 0 | 0 |

Each restored ten-target command returned Cargo 0 and visibly passed the
combined Engine/file/TCP case and E4's isolated invalid-OS-byte case. Counts
are anchored to ten top-level target summaries with zero filtered tests;
intentional nested child `FAILED` records inside passing process controllers
are not counted as top-level failures. The lower `no_index` count reflects
cfg-excluded tests beyond array-taking APIs, including many process cases.
Darwin `sync,unchecked` printed the F19
`EILSEQ` fixture-creation skip; `no_index` excludes F19 entirely. Neither is
macOS F19 acceptance. Existing process-specific proofs keep their original
bindings; these broad suites do not individually close their remaining paths.

## Preparation history, custody and limits

Attempt 01 on each host stopped **before Cargo** because the newly written
source inventory named a nonexistent `src/packages/sys/process/mod.rs`.
Its runner returned 1 and its exact empty scope was removed. The logs and
cause are preserved in each `attempt01-preassertion/`. After a complete
archive-path inventory, the script corrected that path to `process.rs` and
added `process/unix.rs`. It did not change product or test source. The
corrected invocation on each host returned runner 0; neither first invocation
contains a product RED/GREEN result or reusable compiled artifact.

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-sync-unchecked-darwin/`.
  All 36 files verify against `SHA256SUMS`, manifest SHA-256
  `2876db3c93033161e13802b503af6020b2cae6150e17672b13584fa9361ba82d`.
- Linux originals:
  `/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-sync-unchecked-linux-lllm/`,
  exported to the same-named local directory. All 37 files verify remotely
  and locally against `SHA256SUMS`, manifest SHA-256
  `0d6037b386cfe86834b9e0d8fb74457e6a7740a73d55d4c395b8901bae8015a1`.

Both corrected launches used the unchanged external `tools/run_scoped.py`
(SHA-256 `25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`),
a unique absolute owned `TMPDIR` under `~/.local/share/agent-builds/rhai/`,
and a saved 1,800-second bound. Preflight measured available disk/RAM/CPU
and foreign activity; disk exceeded the project 16 GiB reserve plus the
provisional 8 GiB additional-peak estimate. The runner removed each private
runtime, then the exact empty outer scope was removed and read back absent.
No foreign checkout, build or VM was changed by these two runs.

Native Windows, macOS F19, unsupported/ignored paths, other feature/MSRV
combinations and the rest of Ticket 02/03, A–F and release remain open.
