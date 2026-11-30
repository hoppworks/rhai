# Native Linux X21 sync+unchecked overlap — 2026-11-30

Status: accepted for this named native Linux feature row. The combined
independent [review](independent-review.md), SHA-256
`0201369c0691d9c94173869fe9a82edad70483893cf16bdac2e069d74c2f62af`,
found one capacity-wording mismatch. The focused
[follow-up](followup-review.md), SHA-256
`f4a322320396ff9d04527614bbab3671198ea9a51ae73a4d1391188bf0cfac8f`,
confirmed the corrected recorded value without a new build or test.
This packet checks the named Linux DirectChild/Managed same-step
overflow-versus-deadline criterion with public cap and deadline companions
under `testing-environ,sys,net,sync,unchecked`. It does not close whole X21,
Ticket 03, A–F or release.

## Inputs and execution

The current fork-main base is `171a22dbae34bc781b1c97b7f21e814cb6aa06b0`.
The private source reused the verified E4 tracked archive from
`d34858c2c84a65cb7950cb9f3719d58c4cd77ad8`, SHA-256
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`,
plus committed E4 test overlay SHA-256
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`.
The saved `current-executable-diff.patch` verifies that overlay is the only
`src`/`tests`/Cargo/build-script input difference through current HEAD.
The six green-input hashes bind `Cargo.toml`, optional 1.77.2 lock, Unix
process source, `tests/sys_process.rs` and the Linux child fixture; the
restored hashes are byte-identical. The private `Cargo.lock` remained SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Native LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45 ran genuine Rust/Cargo
1.77.2. One saved scoped script applied only private expected-assertion
mutations, then restored the original two files in the same build. The six
locked commands were three RED selectors followed by the same three GREENs:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,net,sync,unchecked \
  --lib readable_output_overflow_wins_when_deadline_expires \
  -- --nocapture --test-threads=1
cargo +1.77.2 test --locked --features testing-environ,sys,net,sync,unchecked \
  --test sys_process process_output_limit_is_primary_and_retains_each_stream_prefix_at_n_plus_one \
  -- --exact --nocapture
cargo +1.77.2 test --locked --features testing-environ,sys,net,sync,unchecked \
  --test sys_process run_deadline_with_blocked_stdin_and_active_stdout_stderr \
  -- --exact --nocapture
```

## Observed contract

The controlled library test runs a real Rhai Engine and registered
`SysPackage` against real `/bin/sh` children. Its adapter synchronizes an
expired deadline and readable stdout in one poll step. Both private wrong
cause assertions returned Cargo 101, 0/2, after independent child PID/start,
readiness and `ESRCH` reaping checks. DirectChild and Managed both recorded
expired deadline, readable stdout, overflow observed and owner closure; the
actual cause was `OutputLimit`, not the deliberately expected `Timeout`.
The restored selectors passed 2/2, retained the one-byte prefix and reported
`timed_out=false`. The Linux selector does not separately assert Managed
process-group absence.

The public cap selector's private wrong empty-prefix assertion returned
Cargo 101, 0/1, after a valid stdout child record and reaping. Its GREEN
passed 1/1 across stdout and stderr, retaining each exact 4096-byte prefix.
The public deadline selector's private inverted `timed_out` assertion
returned Cargo 101, 0/1, after its independent child record/reap assertion.
Its GREEN passed 1/1 across `run_raw` and text `run`, with bounded partial
active streams and child reaping. These public companions do not themselves
force the same-step interleaving or a hard wall-clock deadline.

The [prior current-source full suite](../posix-current-sync-unchecked-20261130/proof.md)
on this same native host, features, lock and executable inputs passed all ten
affected integration targets, **171/0/3**, including both named public
companions. Its original green log and 37-file manifest are hash-referenced
by this packet. That applicable GREEN is reused rather than rebuilt. The
new targeted GREENs above bind the restored controlled test directly.

## Evidence and resource boundary

Original 40-file records are at
`/home/Daniel/projects/rhai-dev-infra/verification-20261130-x21-linux-sync-unchecked-lllm/`,
exported to the same-named local directory. All files verify remotely and
locally against `SHA256SUMS`, manifest SHA-256
`cb128b59456be3d261d1fb45b69e1f8af149e6f94004ad1c10d39b32059c6204`.
The script's six statuses are 101/101/101 then 0/0/0. The external scoped
runner returned 0 with a saved 1,800-second bound, unique absolute own
`TMPDIR` under `~/.local/share/agent-builds/rhai/`, and private Cargo home
and target under `AGENT_RUNTIME_DIR`. Preflight `df -h` displayed `233G` available
on the output filesystem and 97 GiB available RAM against the project
16 GiB disk reserve and provisional 8 GiB additional-peak estimate. The
runner deleted its private runtime, and the exact empty outer session was
removed and read back absent. Foreign processes, checkouts and VMs were
untouched by this run.

Native Windows, other OS/profile/MSRV paths and entire Ticket 03/release
acceptance remain open.
