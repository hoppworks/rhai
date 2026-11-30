# Native POSIX X21 `no_index` DirectChild and Managed zero cap — 2026-11-30

Status: accepted for the named native POSIX profiles after the independent
combined Standards/Spec review returned **PASS/PASS** in
`independent-review.md`. The earlier DirectChild-only package remains
accepted at its recorded source;
this revised current test exercises both host-selected process scopes under
the scalar `no_index` script API. Full X21, Ticket 03 and release remain open.

## Change and boundary

The only repository change is `tests/sys_process.rs`. The earlier public
`Engine` regression now calls a shared test helper with explicit
`ProcessScope::DirectChild`, and a new `managed_scalar_zero_output_cap_closes_group`
test calls it with `ProcessScope::Managed`. Each uses the registered `sys`
package and scalar `run("/bin/sh", options)` without array arguments. The
real shell writes its PID and OS-reported PGID to a unique record before
remaining silent or writing one byte on stdout/stderr. After the public call,
the test independently reads that record and observes `ESRCH` for the exact
PID. In Managed mode it also checks `PGID == PID` and `ESRCH` for the negative
process-group ID. These observations precede the deliberately wrong prefix
assertion. A silent child must succeed with complete empty streams; each
one-byte writer must return typed `ProcessCause::OutputLimit`, an empty
retained prefix and an incomplete affected stream.

The test controls select an exact scope and output stream with
`RHAI_NO_INDEX_ZERO_CAP_WRONG_SCOPE` and
`RHAI_NO_INDEX_ZERO_CAP_WRONG_STREAM`; they change only the final expected
prefix from empty to `x`. The saved `test.patch` contains the full current
test delta from private fork main
`bd1212f5b517e26d008178edad32ec132aff5582`. The 515-file tracked
working-tree source archive excludes `.scratch`; its SHA-256 is
`04233c29cc1633ac04322de61dabc8bfa62572282a70c427d5b8239ef8b98175`,
and the test SHA-256 is
`10f2cfa11e010218a354a19c02497929c0fd8f4c65143d810955055be417ef49`.
The Unix process implementation remains
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`.
The private `Cargo.lock` was copied from tracked `Cargo.sys-msrv.lock`,
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
All Cargo commands used `--locked`; each host's pre/post input manifest matched.

## Exact execution and results

Native Darwin arm64/kernel 27.2.0 and Workhorse Linux x86_64 used
Rust/Cargo 1.77.2. Each host used the same frozen archive and saved `run.sh`,
an absolute unique `TMPDIR`, `tools/run_scoped.py --timeout 1800`, private
`CARGO_HOME` and target under `AGENT_RUNTIME_DIR`, three Cargo jobs and no
incremental compiler cache. The runner SHA-256 on both hosts was
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
The just-in-time preflight saw over 277 GiB free on Darwin and 590 GiB on
Workhorse, above the project 16-GiB reserve; Workhorse had no foreign heavy
Cargo process when this run started. An earlier Workhorse preparation and
LLLM preparation were not run while foreign Tauron builds occupied those
machines; only their exact unexecuted own directories were retired.

Each host/profile ran four targeted assertion controls (DirectChild stdout
and stderr, Managed stdout and stderr), all Cargo **101** with the intended
named prefix assertion and a separate top-level `0 passed; 1 failed` result.
Each restored full affected `sys_process` target returned Cargo **0**, with
**8 passed, 0 failed, 0 ignored, 0 filtered**. The GREEN log has six
independent PID-absence readbacks and three Managed group-absence readbacks.

| Suffix after `testing-environ,sys,net` | Darwin controls | Darwin full target | Linux controls | Linux full target |
|---|---:|---:|---:|---:|
| `no_index` | 4 × 101 | 8/0/0 | 4 × 101 | 8/0/0 |
| `no_index,sync,metadata` | 4 × 101 | 8/0/0 | 4 × 101 | 8/0/0 |
| `no_index,sync,metadata,unchecked` | 4 × 101 | 8/0/0 | 4 × 101 | 8/0/0 |

The controls' exit status, exact assertion and test summary are checked
separately because `--nocapture` interleaves output. The unchanged broader
integration suites were not repeated. The first DirectChild-only proof remains
bound to its original test source; the six current full-target GREENs cover
the refactored DirectChild test as well as the new Managed test.

## Originals, custody and limits

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-managed-zero-cap-darwin/`.
  Its 51 files match `SHA256SUMS`; manifest SHA-256
  `677a523bf44bde4076fd3ccdf716fb19f3f4351ba7899493f2a4f0ded6f697de`.
- Workhorse originals:
  `/root/projects/rhai-dev-infra/verification-20261130-noindex-managed-zero-cap-workhorse/`,
  mirrored to the corresponding Mac `rhai-dev-infra` directory. Its 51 files
  match `SHA256SUMS` both on Workhorse and in the mirror; manifest SHA-256
  `eaab21afefe0589af1ab88919b688c1882bc7ee4a4e18189b0ab62d55e1801`.

Both scoped runners and all restored targets returned 0. The private
runtimes and exact empty outer sessions were removed. Each original
`post-cleanup-readback.txt` traces a later absence probe; the local
`post-export-check.sh`/transcript bind **153 checksum OK** results across
Darwin originals, Linux mirror and Workhorse originals, a pinned Workhorse
ED25519 host-key match, both exact outer-session absence paths and exit 0.
No compiled build is retained. The later probes do not claim absence at the
instant of test execution.

This closes only the named DirectChild and Managed zero-cap behavior on the
three selected `no_index` POSIX profiles. Windows, other feature profiles,
other output-limit paths, whole X21/Ticket 03/A–F and release remain open.
