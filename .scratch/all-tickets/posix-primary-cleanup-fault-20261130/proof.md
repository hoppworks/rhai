# Native POSIX primary OutputLimit after secondary cleanup failure — 2026-11-30

The public Rhai `Engine` with registered `SysPackage` runs a real `/bin/sh`
child whose private host record identifies its PID before it writes 1,025
stdout bytes against a 1,024-byte output cap. A test-only fault makes the
first cleanup wait fail without consuming the child. The returned typed
`SysError::Process` retains `ProcessCause::OutputLimit`, the exact 1,024-byte
prefix and a `reap child` diagnostic for the injected failure. The report's
unavailable exit and incomplete capture flags remain frozen after the owned
cleanup service is released and reaps the recorded PID (`ESRCH`). An outer
test process provides an eight-second watchdog and independently checks the
child record/reaping; it did not need to release its fallback gate. The
existing primary-Timeout counterpart was rerun on the changed test helper.
This verifies cause precedence under one injected secondary cleanup failure,
not an independently occurring kernel wait fault.

Only `#[cfg(test)]` code in `src/packages/sys/process/unix.rs` changed.
The source SHA-256 is
`760081fdd6085412e760cb96ca27a2c776a07504ce6618d2d756118e915260fd`;
the unchanged integration test and Darwin fixture SHA-256 values are
`e0ee41daba58a1f20038edb1dbfb486c80d7ebe793ed83b576aefeff3a92b416`
and `86400866ef47b0b5e519555a53adf4934d1946f0e1b27ac5a452144e9d3d577a`.
Both hosts used the same 515-file archive SHA-256
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
The [source comparison](source-archive-comparison.txt) finds only the plan,
Unix test source and integration test changed among archived files; the
current Unix source, integration test and Darwin fixture were overlaid into
private source copies. `Cargo.sys-msrv.lock` was copied as `Cargo.lock` and
remained at SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

On native Darwin arm64/kernel 27.2.0 and Workhorse Linux x86_64/kernel
7.3.5, Rust/Cargo 1.77.2, the exact library selectors are
`non_consuming_cleanup_wait_failure_publishes_frozen_snapshot` and
`output_limit_cause_survives_secondary_cleanup_wait_failure`. Each host
returned two intended post-reaping wrong-cause RED 101 results under base
`testing-environ,sys`. Restored base and combined
`testing-environ,sys,net,no_index,sync,metadata,unchecked` tests returned
Cargo 0, one passed each: four GREEN cases per host. The base RED controls
calibrate identical assertions in the combined profile; they are not
separate combined-profile REDs. [Saved validation](validation.txt) checks
statuses, assertion and reaping markers, hashes and cleanup. The inner and
outer libtest processes both report the selected outcome; the outer status
is the accepted result.

Each host used one bounded `tools/run_scoped.py --timeout 1200` invocation
with an explicit source cwd, two Cargo jobs, a unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/` and private Cargo home/target under
`AGENT_RUNTIME_DIR`. Both outer runners exited zero and removed their exact
owned runtime and empty session. Original Darwin logs and
[manifest](darwin-SHA256SUMS) are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-primary-cleanup-fault/darwin/`;
Linux originals and [mirrored manifest](linux-SHA256SUMS) are at
`/root/projects/rhai-dev-infra/verification-20261130-primary-cleanup-fault/workhorse/`.
The mirrored manifest SHA-256
`e7e7718dd9ca4c281ad62485776928920bbf1913d6293814283328759bf0cff6`
matches a fresh read of the remote original. Darwin's manifest SHA-256 is
`1ce6a4b171138668aba02cb163479e30d2c345da00b7a9246e3d36629ce08e1c`.

The first independent combined Standards/Spec review blocked acceptance on
missing command and runner provenance, while finding no concrete code defect.
The [execution custody](execution-custody.md) now retains byte-exact launcher
and test scripts, their pre-run timestamps and hashes, the scoped-runner hash,
and the reconstructed exact Cargo commands and features. A focused read-only
reassessment returned **Standards PASS / Spec PASS** for this narrow injected
failure scope. It verified the copied script hashes, Darwin originals and
timestamps, the local runner and both manifests. The reviewer could not
independently access Workhorse originals from its local context; the
coordinator separately read their original script hashes, timestamps and
runner hash over SSH, matching the custody record. No rerun was needed.
The commands were reconstructed from retained pre-run scripts and runner
terminal output, not a contemporaneous shell trace. This limitation remains
disclosed. These results do not close other cleanup faults, Windows, whole
Package B/C/F, Ticket 03 or release acceptance.
