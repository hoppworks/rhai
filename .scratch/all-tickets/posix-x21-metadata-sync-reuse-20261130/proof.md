# Current-source POSIX X21 metadata/serde and sync companions — 2026-11-30

Status: accepted for the four named native POSIX host/profile rows. The
[combined independent follow-up review](independent-review.md) returned
Standards PASS and Spec PASS (SHA-256
`c3f909740858bc9caf0ce240f1eaa18e692c2af0ed53e26a600b233aa3d25f6a`).
This package addresses the two public Engine/real-child
cap+1 and active-stream deadline companions, plus controlled DirectChild and
Managed same-step overflow/deadline precedence, under
`testing-environ,sys,net,metadata,serde` and
`testing-environ,sys,net,sync` on native Darwin and Linux. It does not close
whole X21, Ticket 03, A–F, Windows or release acceptance.

The [initial independent combined review](independent-review-initial.md) accepted
the four deadline companion rows by reuse but BLOCKed cap+1 transfer to current
main: its used child-fixture output branch had changed. The current-source
cap+1 and controlled same-step runs below address that exact gap. The initial
review's historical-source and assertion-sensitivity findings remain preserved.

## Source, dependency, host and commands

The immutable 515-file source archive was originally created from clean
fork-main `49cb2536f0c98a02a1a514ef14c1280e0eda1caf`, excluding `.scratch`.
Its SHA-256 is `53abc0f1fd96e4d37e2eee3dfb9300260f538755f1ef6206d8f55bf5feb7f030`.
Between that revision and current main
`c3b2bf6b8cd76b57089721e6cb86c5d35bc7ccc9`, the only tracked path
outside `.scratch` changed was `docs/sys-package-plan.md`; the archived
runtime inputs match current files byte for byte. The new runs checked
`Cargo.toml` SHA-256 `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`,
`tests/sys_process.rs` `8b25359356e8a8c7f27b580c3953b53bad1b3dadc789a61760b7d0c7f0afa198`,
`src/packages/sys/process/unix.rs`
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`,
and the copied `Cargo.sys-msrv.lock` as private `Cargo.lock`
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Both profiles' restored and final input hashes match these baseline hashes.

The saved `run.sh` under each original evidence directory defines the exact
commands. For each
feature list it ran a deliberate wrong-assertion control, restored the source,
then ran the same two selectors:

```sh
cargo +1.77.2 test --locked --features "$features" --lib \
  readable_output_overflow_wins_when_deadline_expires -- --nocapture --test-threads=1
cargo +1.77.2 test --locked --features "$features" --test sys_process \
  process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one \
  -- --exact --nocapture
```

Both native hosts used Rust/Cargo 1.77.2. Darwin was arm64/kernel 27.2.0;
LLLM Linux was x86_64/kernel 7.3.5-ogc3.1.fc45. Each host used one bounded
30-minute `run_scoped.py` invocation, with a unique absolute `TMPDIR`, private
`CARGO_HOME`/target under `AGENT_RUNTIME_DIR`, and three Cargo jobs. Before the
runs, measured available disk was about 277 GiB on Darwin and 135 GiB on
LLLM; available RAM was 32 GiB total and 98 GiB, respectively. The foreign
LLLM `cargo-nextest` process was observed and left untouched. The source
archive and runner were syntax/input checked before Cargo started.

## Actual RED/GREEN results and independent effects

The private library control replaced the expected primary `OutputLimit` with
`Timeout`. It returned Cargo 101 and a named top-level `0 passed; 2 failed`
result in every host/profile cell. Both DirectChild and Managed test bodies
reached the wrong-cause assertion after real child readiness, the expired
same supervision step with readable stdout, overflow observation, child
ESRCH and owner closure. The private cap control replaced the expected
4096-byte prefix with an empty prefix. It returned Cargo 101 and a named
`0 passed; 1 failed` result after the stdout child record/reaping check.
These are actual current-fixture controls, separate from earlier numeric
profile REDs.

After byte restoration, the controlled library selector passed 2/2 and the
public cap selector passed 1/1 in every cell. Library logs record actual
`deadline=expired poll=stdout-readable overflow_observed=true reap=ESRCH
owner=closed` for both DirectChild and Managed. Public Engine calls retain
exact 4096-byte stdout and stderr prefixes, with independent child-written
records and ESRCH checks on both iterations. The cap test uses the changed
current non-interleaved fixture branch that the first review identified.

| Native host | Feature suffix | Library RED / GREEN | Cap RED / GREEN | Prior deadline GREEN |
|---|---|---|---|---|
| Darwin arm64 | `metadata,serde` | 101 (0/2) / 0 (2/2) | 101 (0/1) / 0 (1/1) | 0 (1/1) |
| Darwin arm64 | `sync` | 101 (0/2) / 0 (2/2) | 101 (0/1) / 0 (1/1) | 0 (1/1) |
| LLLM Linux x86_64 | `metadata,serde` | 101 (0/2) / 0 (2/2) | 101 (0/1) / 0 (1/1) | 0 (1/1) |
| LLLM Linux x86_64 | `sync` | 101 (0/2) / 0 (2/2) | 101 (0/1) / 0 (1/1) | 0 (1/1) |

The active-stream deadline selector was not rerun. Its applicable
`e6437fe3bd7935f7ef318dbfb8f7f36ac797d597` full suites already passed
on the same hosts, features and lock; the exact selected test body, related
production source and its separate deadline fixture path remain unchanged at
current main. The initial review accepted all four deadline rows. The
[numeric overlap proof](../posix-x21-numeric-overlap-20261130/proof.md)
provides the unchanged selected assertion's wrong-`timed_out` RED101 on both
hosts; it is not a RED execution under metadata/serde or sync. The deadline
GREENs exercise both public `run_raw` and `run`, blocked 512-KiB stdin,
active stdout/stderr chunks, bounded partial output and child reaping. The
prior [current-profile suite proof](../posix-current-metadata-sync-20261130/proof.md)
also retains all four full target totals and separate file/TCP/metadata/Serde
readbacks; this package claims only X21 process behavior.

## Original evidence and exact cleanup

- New Darwin original: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-metadata-sync-current-darwin/`.
  All 42 files match `SHA256SUMS`; manifest SHA-256
  `732e6b67d534a6f2600e57dea2291b43fd07ea9c5e8bbf24d2afb2f984fd6dc5`.
- New LLLM Linux original: `/home/Daniel/projects/rhai-dev-infra/verification-20261130-x21-metadata-sync-current-linux-lllm/`,
  exported to the same-named local directory. All 43 local and remote files
  match `SHA256SUMS`; manifest SHA-256
  `89deff77611151d70a72241006adb04d27ab39731ff005ec5af78fa40217b263`.
- Reused deadline/numeric originals are identified and hash-verified in their
  linked prior proofs. The new source archives and saved `run.sh`/`launch.sh`
  are in the new manifests. Both runners returned 0, removed their private
  runtimes, then removed their exact empty outer sessions. Their absence was
  read back. No private Cargo build is retained or claimed reusable.

These process selectors do not exercise TCP merely because `net` is enabled.
The RED cap control stops on stdout and the restored GREEN covers both streams;
the earlier deadline control stops on `run_raw` and its restored GREEN covers
both APIs. Other feature/OS paths, unselected tests and the complete release
matrix remain open.
