# POSIX committed OutputLimit followed by cleanup ECHILD — 2026-11-30

## Named acceptance

A public Rhai `Engine` with registered `SysPackage` runs a real `/bin/sh`
child under `DirectChild`. The child records its PID, writes 1,025 stdout
bytes against `max_output: 1024`, then waits on an owned FIFO. The production
supervisor commits `OutputLimit`; the existing test-only cleanup-wait seam
injects one `ECHILD`. The public result must retain `OutputLimit` as primary,
the 1,024-byte prefix, no observed exit code or signal, `timed_out == false`, a lost-custody
diagnostic and a quarantined owner. A later cleanup-service traversal must
make no additional numeric child operation. The changed helper also reruns
its earlier Timeout-primary ECHILD contract without changing that behavior.

This is a deterministic injected **cleanup-wait** fault after a real child and
public Engine call. It does not claim that the OS naturally produced ECHILD,
or cover the separate `spawn` pump, Managed scope, `no_float`, Windows or
whole Package B/Ticket 03. Natural OS ECHILD without a prior cause has its
separate reviewed [run](../posix-natural-echild-20261130/proof.md) and
[Child.wait](../posix-natural-childwait-20261130/proof.md) proofs.

## Source and execution binding

The private fork main before this test-only change is
`463b274cd8585b5f193db934397567c8644ce89e`. The test source overlay
`src/packages/sys/process/unix.rs` is SHA-256
`6426c1ed589fdbe6cddb2819cd4458f05b1f7250c8cf83f3052f4430b081fc33`.
Only its `#[cfg(test)]` module changed. All other compiled source was taken
from the 516-file archive of `af209d129139a5456e647a6779e92d30dc6518a5`,
SHA-256 `f2a3f0b5e2879365f4212c8d5a919c0aa5826b7e11ccb5b1469b6632ee79598b`;
`git diff af209d129..463b274cd -- src Cargo.toml Cargo.sys-msrv.lock`
names only `unix.rs`. `Cargo.sys-msrv.lock` was copied to the private
source as `Cargo.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Both hosts ran Rust/Cargo 1.77.2 through `run_scoped.py` SHA-256
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

The corrected original command script, checker, source snapshot and logs are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-echild-primary-overlap/attempt02/`;
the Linux originals are under the same path prefix at
`/root/projects/rhai-dev-infra/` on Workhorse and a verified mirror is under
`attempt02/evidence/linux-workhorse/` on Mac. `run-posix.sh` sets the extracted source
cwd explicitly and uses private `CARGO_HOME`/`CARGO_TARGET_DIR` in
`AGENT_RUNTIME_DIR`. Each host used one bounded owned scope with its absolute
`TMPDIR`; both outer runners returned zero and both empty session directories
were removed after export.

| Host | Base `testing-environ,sys` | Combined `testing-environ,sys,net,no_index,sync,metadata,unchecked` | Fresh host readback |
|---|---|---|---|
| Darwin arm64/macOS 27.2 | OutputLimit wrong-cause RED 101; OutputLimit and Timeout GREEN 0 | both GREEN 0 | five child PIDs `ESRCH` |
| Workhorse Linux x86_64/kernel 7.3.5 | same | same | five child PIDs `ESRCH` |

The RED is an intentionally wrong **post-cleanup** primary-cause assertion;
it ran after the nested Engine host succeeded and the exact child reached
`ESRCH`. The checker requires the selected test, Cargo status, intended
assertion and libtest result separately. Each GREEN checks the public typed
cause/report, output prefix where applicable, diagnostic, owner retention
and a later worker traversal without new numeric child operations. The
earlier Timeout selector passed again because its shared fixture changed.
The separate host readback script checked all ten distinct child PIDs after
the scoped runners exited. No process group closure is claimed.

The 21-file corrected Darwin [manifest](darwin-SHA256SUMS) has SHA-256
`ed66af1601ce605a9efd7f72f734bb1a4dac28fbf4579958fd50c7ce7be51e97`;
the 21-file Workhorse [manifest](linux-SHA256SUMS) has SHA-256
`80c28cefe57e0eba00e395b4d93303ca7a7567abda5c6fff83a567621a816a67`.
Both originals and the Linux mirror validated against those manifests.

The first source snapshot, SHA-256
`59372c81dd57eeddf6f0c1148eae2b28ea723b2270ed1dadf1d5ea0b4f9ec250`,
also produced the named RED/GREEN/readback results. Its independent combined
review found a Spec **BLOCK**: the proof claimed unavailable exit status while
the test did not assert `exit_code()` and `exit_signal()`. Those original logs
and [Darwin](attempt01-darwin-SHA256SUMS)/[Linux](attempt01-linux-SHA256SUMS)
manifests remain under the parent verification directory. The corrected
snapshot added both assertions before the same cause/report markers and
reran all five affected cases per host; no product source or oracle was
weakened. The [focused combined-review recheck](combined-review.md) returned
Standards **PASS** and Spec **PASS**, with no new issue.
