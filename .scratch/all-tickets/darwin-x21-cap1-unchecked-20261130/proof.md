# Native Darwin X21 cap+1 under unchecked — 2026-11-30

Status: independent combined Standards/Spec review PASS for the named row. This
packet concerns only `process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one`
under `testing-environ,sys,unchecked`; X21, Ticket 03 and release acceptance remain open.

## Inputs and execution

- Fork-main base: `5b8a8bb74e309064cd75859bddf122b53171b819`. The only candidate
  source change moves the existing independent child-record/reap check before
  the prefix assertion and prints a bounded readback marker per stream.
- Native host: Darwin arm64, kernel 27.2.0. Rust and Cargo: 1.77.2.
- `Cargo.toml` SHA-256: `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
  The new optional-package `Cargo.sys-msrv.lock` was copied to the private
  source's ignored `Cargo.lock`; its SHA-256 stayed
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
  Current `src/packages/sys/process/unix.rs` SHA-256:
  `8acdbb1809683b76dba016e648edda098a8e3582f170137188db5831bba42358`.
- Restored `tests/sys_process.rs` SHA-256:
  `9ad494250fe2ad7b827b3148f05c38f3de70796462a683f1c261965bff5b0b3e`.
  The private wrong-prefix control's test SHA-256 was
  `9afa5a65a6018c1e369db4f42b6d1301599dd81605273071afea720d1d9a3dae`.
- The run copied the checkout excluding `.git`, `.scratch`, `target` and any
  ignored `Cargo.lock`. Source, Cargo home and target stayed under the runner's
  `AGENT_RUNTIME_DIR`. `TMPDIR` was the unique owned
  `~/.local/share/agent-builds/rhai/x21-cap1-darwin-20261130-gPPHqf` session.
  The existing external `tools/run_scoped.py` bounded both phases together
  to 900 seconds and used three Cargo jobs.

Both phases used this exact Cargo command from the private source root:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,unchecked \
  --test sys_process process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one \
  -- --exact --nocapture
```

## Observed contract

The earlier combined POSIX unchecked suite in
`.scratch/all-tickets/release-matrix-20261028/posix-unchecked-proof.md`
already recorded a passing macOS process target that included this selector.
That proof used a different source and lock and its four explicit controls
targeted other assertions. This packet supplies a selector-specific current
source/control binding; it does not erase or repeat the earlier suite claim.

The public Engine and registered sys package ran a real self-exec child for
stdout and stderr separately, each requesting 4097 bytes against a 4096-byte
limit. The test read the child's independent record and checked `kill(pid, 0)`
returned ESRCH before comparing the captured prefix.

The private control changed only this test's expected prefix to empty. It
printed the child-reaped marker and the control marker for stdout, then failed
at `assert_output_limit_error`'s exact byte equality with 4096 actual bytes
versus an empty expectation. Cargo exited 101 with one named test failed. The
restored candidate ran both streams, checked the 4096-byte stdout and stderr
prefixes and incomplete-stream flags, printed both readback markers, and passed
1/1 with Cargo and scoped runner exit 0. The RED and GREEN used the same
source, lock, feature set, host and toolchain except for the intentional
test-only expectation change.

Original logs, statuses, source delta, input hashes and run script are retained
locally under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-cap1-darwin/`
with `SHA256SUMS`. The runner removed its private runtime; the owned outer
session was verified empty and removed. No foreign build or process was touched.
This row says nothing about Windows, other X21 branches or the full feature
matrix.

The independent review is retained in `independent-review.md` in the same local
evidence directory. It found no standards or contract issue for this row.
The wrong-prefix RED covers stdout only; GREEN checks both streams. ESRCH proves
the recorded child absent at readback, without identifying its exit cause.
The source binding uses the base revision and test delta plus named input
hashes, not a file-by-file inventory of the entire copied source tree.
