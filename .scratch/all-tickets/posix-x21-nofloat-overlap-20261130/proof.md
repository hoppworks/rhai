# POSIX X21 integer-timeout overlap — 2026-11-30

Status: candidate for one combined independent Standards/Spec review. This
package extends the existing controlled DirectChild/Managed same-step
output-overflow versus deadline test to native `no_float` and
`sync,no_float` on Darwin and Linux, with public Engine process-cap and
active-stream deadline companions. It does not close all of X21, Ticket 03,
Package B/C/F or release.

## Changed source and binding

The fork-main base is `a6d986d726897a973ca6d03dff2d9291619f14c6`.
The only candidate repository change is in the Unix process **test module**:
the existing deterministic overlap selectors are enabled under `no_float`,
and their Rhai script uses integer timeout `1` second in that feature profile
instead of its existing fractional `0.1` second. On Linux, the already
existing child-record start-ticks parser also needs its `no_float` cfg
restriction lifted; its body is unchanged. No production path, public API,
fixture or `tests/sys_process.rs` source changed. The final candidate
`src/packages/sys/process/unix.rs` SHA-256 is
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`;
the public companion test SHA-256 is
`647d91f2de01bb7e9cda67696218229018e2db5897f4d781a1fbb548a43cbb26`.
`Cargo.toml` stayed
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
Both machines used the contributor optional package lock copied privately
from `Cargo.sys-msrv.lock` to `Cargo.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`
before and after, Rust/Cargo 1.77.2 and `--locked`.

The Darwin run used the same candidate except for one **Linux-only cfg line**
at the start-ticks parser: its tested Unix-file SHA-256 was
`5a4c431640ae056c77cd233f49625a1e4e6ddf191a60abe1259bf6e2796e33d8`.
The saved candidate files show that the final file changes only
`#[cfg(all(target_os = "linux", not(feature = "no_float")))]` to
`#[cfg(target_os = "linux")]` at that parser. This cannot select that parser
on Darwin; no Darwin product behavior or tested selector changed. Linux
attempt 02 tested the final candidate hash above.

## Public contract and controlled RED/GREEN

Each profile ran these exact selectors under a single private build scope:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,no_float --lib readable_output_overflow_wins_when_deadline_expires -- --nocapture --test-threads=1
cargo +1.77.2 test --locked --features testing-environ,sys,no_float --test sys_process process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one -- --exact --nocapture
cargo +1.77.2 test --locked --features testing-environ,sys,no_float --test sys_process run_deadline_with_blocked_stdin_and_active_stdout_stderr -- --exact --nocapture
```

The other profile replaced the feature list with
`testing-environ,sys,sync,no_float`. The library selectors themselves create
a public Rhai `Engine`, register `SysPackage`, launch real `/bin/sh` children,
read their child-written PID/PGID/readiness records, and verify reaping.
A test-only synchronization adapter waits for the child record and one-second
deadline, then observes the ordinary poll step. Its recorded bits show an
expired deadline, readable stdout, the overflow and owner closure in that
same step. DirectChild and Managed each must report the primary
`OutputLimit`, retain a one-byte prefix, have `timed_out=false` and finish
cleanup. Darwin Managed additionally asserts independent process-group
absence via `kill(-pgid, 0)`/`ESRCH`; the Linux selector records PGID and
checks PID reaping and owner closure, without that separate group-absence
assertion. This is a controlled one-step
interleaving, not a scheduler-wide latency promise.

For RED, a private overlay changed only the library expected primary cause
to `Timeout`, the public cap companion's expected prefix to an empty value,
and the public deadline companion's expected `timed_out` value to false.
Each profile returned Cargo 101 for library (0/2), cap (0/1) and deadline
(0/1). The library REDs occurred after child record/ESRCH and overlap-bit
readbacks, with observed cause `OutputLimit`. The cap RED occurred after its
stdout child record/ESRCH; the deadline RED occurred after its child
record/ESRCH. The cap and deadline controls stop at their first iterations.

After restoring both source files to their original input hashes, each
profile returned Cargo 0 for library (2/2), cap (1/1) and deadline (1/1).
The cap companion verifies both stdout and stderr 4096-byte prefixes with
real child records and reaping. The deadline companion verifies `run_raw`
and text `run` with active stdout/stderr, bounded partial output, `timed_out`
and child reaping. These integration tests prove public cap/deadline behavior
at the named profiles; they do not independently force the same poll-step
interleaving supplied by the library test.

## Original evidence, preparation failure and resource lifecycle

- Native Darwin arm64, kernel 27.2.0: original logs, 12 individual Cargo
  status files, input hashes, script and `SHA256SUMS` for 53 files are under
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-darwin-nofloat/`.
  All 12 statuses and their assertion/test summaries match the RED/GREEN
  pattern above. The scoped command emitted its terminal success marker and
  removed its private runtime. The **outer zsh launcher exited 1** at its
  subsequent `status=$?` assignment because `status` is read-only there;
  consequently the exact `run_scoped.py` exit code was **not captured**.
  `launcher-observation.txt` preserves this; the empty owned outer session
  was separately removed and read back absent. No Cargo run was repeated
  solely to repair that launcher bookkeeping result.
- Native LLLM Linux x86_64, kernel 7.3.5-ogc3.1.fc45: the first attempt's
  new library selector failed to compile before its assertion because
  `record_field_ticks` had a `not(feature = "no_float")` cfg. That Cargo
  101 is **not** a valid library RED. The script continued: its cap and
  deadline companions reached their expected wrong assertions, then the
  combined attempt was rejected. Its original 24-file export, runner 20 and exact
  cleanup are preserved in
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-linux-nofloat-lllm/`.
  The narrow cfg correction above allowed attempt 02 to reach all six
  intended REDs and six GREENs. Its archive of 515 tracked source files
  excludes `.scratch`; source archive, candidate overlay and scripts are
  hash-bound. Its runner exited 0, the private runtime and empty owned
  outer session were removed and read back absent. The 56-file original
  export passed `shasum -a 256 -c SHA256SUMS` locally at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-overlap-linux-nofloat-lllm/attempt02/`.

Mac and Linux builds used the existing external `tools/run_scoped.py` with
absolute unique outer `TMPDIR`s under each machine's
`~/.local/share/agent-builds/rhai/`, private Cargo home/target under
`AGENT_RUNTIME_DIR`, three Cargo jobs and a 30-minute outer bound. The two
machine runs were sequential. Foreign processes and builds were untouched.
Previously accepted base, `sync`, `unchecked` and other profile results
retain their original source/lock/platform scope; no blanket repeat or
release completion is inferred.
