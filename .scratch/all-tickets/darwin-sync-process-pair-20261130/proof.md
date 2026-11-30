# Darwin `sync` process pair: pending stdin and zero output cap

Status: combined independent Standards/Spec follow-up review PASS. This packet covers
two adjacent native `testing-environ,sys,sync` public-Engine behavior rows:
the pending-stdin BrokenPipe `spawn` selector and X21 zero-cap `run` selector.
It does not close Package B/C/F, X21, Ticket 03 or release acceptance.

## Inputs and one shared build

- Clean fork-main source `64d6ed6e0658f607e2c86a1ffac0bf7ae5f8d8d0`,
  native Darwin arm64/kernel 27.2.0, Rust/Cargo 1.77.2, Cargo defaults and
  exact features `testing-environ,sys,sync`. No product/test repository edit.
- `Cargo.toml` SHA-256 `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
  `tests/sys_process.rs` SHA-256 `9ad494250fe2ad7b827b3148f05c38f3de70796462a683f1c261965bff5b0b3e`;
  Unix process source SHA-256 `f167f6514ee1e4c83d211e9449c84b26c6a82031d23687bb3388dd36b47a8f6a`.
  The tracked `Cargo.sys-msrv.lock` was copied to private `Cargo.lock`, which
  remained SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- One private source copy excluded `.git`, `.scratch`, `target` and an ignored
  lock. One external `tools/run_scoped.py` invocation was launched with a
  requested 900-second outer limit, three Cargo jobs and private
  `CARGO_HOME`/target under `AGENT_RUNTIME_DIR`. The original outer invocation
  is not independently archived in the evidence directory; runner result and
  exact scope cleanup are archived. Two RED selectors and two restored GREEN
  selectors shared this build scope.

The exact command for each phase and selector was:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,sync \
  --test sys_process SELECTOR -- --exact --nocapture
```

`SELECTOR` was each of
`spawn_retains_error_when_child_closes_stdin_with_unsent_input_darwin` and
`zero_output_cap_reports_output_limit_with_an_empty_retained_prefix`.

## RED and GREEN observations

For pending stdin, one private test-only control inverted the final sentinel
absence assertion. RED exited 101 with 0/1 after observing a child still
alive with fd 0 absent through independent `lsof` and a post-close child
record. The test checked unread input at or above the active SDK's 16,384-byte
minimum against 4 MiB supplied input. The RED log does not print the exact
unread count; restored GREEN logged 65,536 bytes. The wrong sentinel
assertion was reached after the public `spawn`/`Child.wait` retained typed
`BrokenPipe`, complete stream captures, cached terminal error, direct-child
and group absence, host and unrelated sentinel survival, and sentinel reap.
Restored GREEN exited 0 with 1/1 and recorded the same live fd-0 observation,
typed cause, captured streams, child/group cleanup and host/sentinel checks.

For zero cap, a separate private test-only control recorded the silent
stdout length and deliberately required it to be nonzero **after** reading
the child PID record and checking `ESRCH`. RED exited 101 with 0/1 at that
wrong expectation: actual `Some(0)` equalled the correct empty result.
Restored GREEN exited 0 with 1/1; it logged independent child absence for
the `none`, `stdout` and `stderr` branches. The silent branch returned a
complete empty result, while the first byte on either output stream produced
`OutputLimit` with an empty retained prefix as asserted by the test.

The original test file was restored to its starting SHA-256 before both GREEN
commands. The scoped runner exited 0, the lock stayed unchanged and the exact
owned outer session was empty and removed. Foreign processes and VMs were
untouched. Original script, hashes, statuses, logs, host/toolchain record,
cleanup receipt and verified `SHA256SUMS` are retained locally and unpublished
at `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-sync-process-pair/`.
The initial independent review identified an overclaim about the RED unread
count; the proof was corrected without rerunning. The focused independent
follow-up found no remaining material Standards or Spec issue. Both review
records are retained in that directory.
The REDs stop at the first iteration of each selector; GREEN checks all
branches. This packet does not establish other OS or feature rows.
