# Native POSIX X21 scalar zero-output cap under `no_index` — 2026-11-30

Status: accepted for the named native POSIX profiles after the independent
combined Standards/Spec review returned **PASS/PASS** in
`independent-review.md`. This adds a real public-Engine zero-cap regression
to the `no_index` path, which
cfg-excludes the existing array-enabled zero-cap test. It covers the default
DirectChild scope only; full X21, Ticket 03 and release remain open.

## Source and exact test boundary

The sole repository code change is
`tests/sys_process.rs::scalar_zero_output_cap_reports_limit_and_reaps`.
It calls `run("/bin/sh", options)` through a registered `SysPackage` with no
array argument. A real shell writes its PID to a unique fixture file; after
the public call returns, the test reads that record and observes `ESRCH`
before any prefix assertion. It checks a silent child succeeds with empty
streams, then stdout/stderr one-byte writers each report typed
`ProcessCause::OutputLimit`, retain an empty prefix at cap zero, and mark
their affected stream incomplete. The deliberate wrong-prefix controls use
`RHAI_NO_INDEX_ZERO_CAP_WRONG_STREAM=stdout` or `stderr` and change only
the expected byte at the final assertion.

Both hosts used the same 515-file tracked working-tree archive excluding
`.scratch`, SHA-256
`358727f89123010c89bde83e1a59af2957b3f9fe5e1482fe75a0c8f28ea552c4`,
based on private fork main `38999f918bfc2dd3802e060c71980e119e8fca9e`.
The archive includes the uncommitted test change, also preserved as
`test.patch` in each original evidence directory. The test SHA-256 is
`d9bf015641e12ce867edf4b33d7d02bfe7e1afa03d7aff81362dd1c9382dd779`;
the Unix process implementation is unchanged at
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`.
The private `Cargo.lock` was copied from tracked `Cargo.sys-msrv.lock`,
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
All Cargo commands used `--locked`; per-host pre/post input manifests match.
The first archive-preparation command exited before any build after naming a
nonexistent `src/packages/sys/process/mod.rs` in its manifest step. The
archive itself was already complete and verified; its manifest was corrected
to `src/packages/sys/process.rs` before either scoped run.

## Native execution and sensitivity

Native Darwin arm64/kernel 27.2.0 and Workhorse Linux x86_64 used Rust/Cargo
1.77.2. Each host ran the same bounded `run.sh` in its own source/build/cache
scope via `tools/run_scoped.py --timeout 1800`, with an absolute unique
`TMPDIR`, private `CARGO_HOME`/target under `AGENT_RUNTIME_DIR`, three Cargo
jobs and disabled incremental compilation. Workhorse's runner SHA-256
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`
matches Darwin's. The preflight found over 277 GiB free on Darwin and
605 GiB on Workhorse, above the 16-GiB reserve and planned build occupancy;
Workhorse had no other heavy Cargo process. LLLM's foreign `cargo-nextest`
was left running and untouched.

For each profile below, the exact named selector ran twice with a wrong
stdout or stderr prefix expectation. Each Cargo command exited **101**, had
the corresponding `no-index scalar {stream} prefix` assertion and a separate
top-level `0 passed; 1 failed` result. The restored command ran the full
affected `sys_process` target with `--nocapture --test-threads=1` and exited
**0**. Each GREEN includes all three PID/ESRCH readbacks in the new test.

| Profile suffix after `testing-environ,sys,net` | Darwin stdout/stderr RED | Darwin target GREEN | Linux stdout/stderr RED | Linux target GREEN |
|---|---:|---:|---:|---:|
| `no_index` | 101 / 101 | 7/0/0 | 101 / 101 | 7/0/0 |
| `no_index,sync,metadata` | 101 / 101 | 7/0/0 | 101 / 101 | 7/0/0 |
| `no_index,sync,metadata,unchecked` | 101 / 101 | 7/0/0 | 101 / 101 | 7/0/0 |

The controls run the silent branch and reach their selected output stream
after independent child absence; the stderr control also passes the stdout
branch first. The assertion is inspected using exit status, named failure
and libtest result separately, so `--nocapture` line interleaving cannot
misclassify a valid RED. The GREEN target includes six other public
`sys_process` tests per profile. It does not rerun the ten- or eleven-target
integration suites accepted at their earlier source/test identities.

## Original evidence and lifecycle

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-zero-cap-darwin/`.
  Its 39 original files match `SHA256SUMS`, manifest SHA-256
  `bb9760c7b24fab2a65e246ca6f37410e0df525540b574810d456f233066fe9e8`.
- Workhorse originals:
  `/root/projects/rhai-dev-infra/verification-20261130-noindex-zero-cap-workhorse/`;
  local mirror under the matching `rhai-dev-infra` directory. Its 39 files
  match `SHA256SUMS` in both places, manifest SHA-256
  `1b2f3a0a8a6bd22e70cb80514b4621f0412533118039e305c4858996275f5389`.

Both scoped runners and all restored targets returned 0. Their private
runtimes and exact empty outer sessions were removed; subsequent traced
absence probes are in each original `post-cleanup-readback.txt`. The
`post-export-check.sh` and its transcript bind 117 checksum `OK` lines
across Darwin originals, the Linux mirror and Workhorse originals; the
Workhorse SSH key matched the pinned ED25519 entry and both exact session
paths were absent. No compiled build is retained. These later checks do
not assert contemporaneous absence during the test itself.

This is a targeted regression and profile slice. It proves neither Managed
scope under `no_index`, Windows behavior, other feature combinations, all
process output-limit paths, nor full X21/Ticket 03/A–F/release acceptance.
