# Linux pending-stdin live fd-0 custody

Status: combined independent Standards/Spec follow-up review PASS. This strengthens
the public `spawn` pending-stdin BrokenPipe regression's **fixture and
readback**, not the production Unix process implementation. Package B/F,
Ticket 03 and native release acceptance remain open.

## Cause and changed seam

The accepted Linux behavioral rows returned the typed `BrokenPipe` but logged
`fd0_absent_while_live=false`. The test observed `/proc/<pid>/fd/0` only after
`Child.wait` returned Unit; a correct `BrokenPipe` path skipped that readback.
The Unix supervisor also requests termination when its pending-stdin write
gets `BrokenPipe`, so observing after the error is too late to prove the same
child was still alive.

The existing public `Engine` + `SysPackage` + real-child test now requests a
post-close receipt and release path. The fixture duplicates its actual stdin
pipe reader before closing fd 0, writes its exact PID/start/group close
receipt, and holds the duplicate until the test independently reads
`/proc/<pid>/fd/0` as absent with the **same live non-zombie child identity**
before and after. The test then releases the held reader so the real pending
write produces `BrokenPipe`. The duplicate is only an observation gate; the
previously accepted ungated BrokenPipe behavior remains in its historical
proof. Fixture waits, public waits and failure cleanup are bounded. The
existing `run` fixture path omits the new gate and was retested.

## Bound RED and GREEN

- Base fork-main source `111d51545b6442fd9491ffc5c2b8632ca57d4ed2`.
  Its tracked-source archive, excluding `.scratch`, is SHA-256
  `242f1b6623ec440ada4055409afaa796ee792c52e2fb92fe297fbf59bcbdfd7a`.
  Both LLLM attempts hash-checked the archive before extraction; the RED and
  GREEN overlays are retained as `red-test.patch` and `green-test.patch`.
- Native LLLM Linux x86_64/kernel 7.3.5, Rust/Cargo 1.77.2. `Cargo.toml`
  SHA-256 `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`;
  production Unix process source SHA-256
  `f167f6514ee1e4c83d211e9449c84b26c6a82031d23687bb3388dd36b47a8f6a`.
  The tracked `Cargo.sys-msrv.lock` was copied to private `Cargo.lock` and
  stayed SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- The RED changed only the existing test to require
  `LIVE_FD0_READBACK_REQUIRED`; private test SHA-256
  `2245d6e785ed156f412f0e4a27a5f511c67462736f789250253cbde38df528f7`.
  On the old fixture at `testing-environ,sys,sync,unchecked`, Cargo exited
  101 at that assertion after child/group/host/sentinel cleanup. Its log
  recorded `fd0_absent_while_live=false`, one named test failed and the
  expected-RED runner exited 0.
- The GREEN candidate changes only `tests/sys_process.rs` to add the bounded
  held-reader/receipt/release handshake and independent live fd readback.
  Attempt 02 test SHA-256 was
  `8dd24ec55e00f0a4f73dc4eab925180a9a4502bd658635b3a82531d70966967b`.
  The first combined review found that its release file could be visible
  before fully written. Attempt 03 publishes a completed temporary file by
  atomic rename; final test SHA-256 is
  `647d91f2de01bb7e9cda67696218229018e2db5897f4d781a1fbb548a43cbb26`.
  The exact delta is retained at `attempt03-green-atomic/relative-delta.patch`.
  The same `LIVE_FD0_READBACK_REQUIRED` assertion remains. Each exact Cargo
  selector used `--locked --test sys_process -- --exact --nocapture`.

At the final source, one GREEN scoped build ran
`spawn_retains_error_when_child_closes_stdin_with_unsent_input` 1/1 at each of
`testing-environ,sys`, `sys,sync`, `sys,unchecked` and `sys,sync,unchecked`.
Each log printed the
post-close child receipt/readback marker, `fd0_absent_while_live=true`, 4 MiB
supplied against a measured 65,536-byte pipe, captured stream markers,
direct-child reaping, group absence, live host and unrelated sentinel, and
exact sentinel reaping. The passing test source asserts typed `write child
stdin` BrokenPipe and unchanged cached errors. The related
`run_retains_error_when_child_closes_stdin_with_unsent_input`
selector passed 1/1 under base and `sync,unchecked` in attempt 02 through the
ungated fixture path. The only later source delta is the `spawn` parent
release publication, so those two `run` observations remain applicable.
All four final `spawn` Cargo statuses, both reusable `run` statuses and both
GREEN scoped runners were 0.

All three attempts used source, private `CARGO_HOME` and target under their own
`AGENT_RUNTIME_DIR`, three Cargo jobs and requested 600/1200-second outer
limits. The exact outer invocations were not separately archived; raw runner
statuses and cleanup receipts were. Their private runtimes and exact empty
outer sessions were removed. Remote `SHA256SUMS` inventories were verified on
LLLM and after transfer. A later independent remote readback found the RED
and first GREEN scopes absent and their source archives unchanged; attempt
03's cleanup receipt finds its exact scope absent. Original logs, overlays,
hashes, host/toolchain records and cleanup are retained at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-linux-fd0-live-lllm/`
and in the owned LLLM evidence directory. No foreign process or build was
interrupted. This proves the named Linux readback and behavior, not Windows,
Darwin, other feature combinations or whole-ticket closure.

The initial combined review found the release-file publication race in
attempt 02; the final atomic-rename candidate was rerun only on the affected
four `spawn` profiles. The focused read-only follow-up
(`independent-followup-review.md` in the local evidence root) found no
remaining material Standards or Spec issue. It confirmed reuse of the two
unchanged `run` results and the original RED. Neither review ran builds.
