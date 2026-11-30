# Native POSIX first committed process cause — 2026-11-30

The existing Linux-only first-cause regression now runs on native macOS as
well. It invokes public Rhai `Engine`/registered `SysPackage` `spawn`, then
`wait`, cloned `wait`, `try_wait` and post-completion `kill` against a real
`/bin/sh` child in both `DirectChild` and `Managed` modes. A test-only gate
observes the exact first committed stdout `OutputLimit` cause before releasing
a later ordinary stderr overflow. The public calls retain the same first
cause, capped raw stdout/stderr bytes, complete EOF flags, empty cleanup
diagnostics and reaped child. Managed mode also verifies group absence.

The new Darwin child fixture records its own PID/PGID and acknowledges both
writes. While it waits for an identity acknowledgment, the host uses native
`proc_pidinfo` twice to check PID, parent, group, live state and stable kernel
start identity; `/bin/ps -ww` confirms that the live command contains the
private fixture path. Linux retains its prior `/proc/<pid>/stat` start/PGID
and exact raw `cmdline` readback. The Darwin observation attests the fixture
path but does not claim Linux-style exact raw argv bytes. After the public
terminal result, both platforms independently observe PID `ESRCH`;
Darwin's Managed group also returns `ESRCH` to signal-zero.

Only the `#[cfg(test)]` portion of
`src/packages/sys/process/unix.rs` and a new
`tests/fixtures/sys_process_darwin_first_cause_child.sh` fixture changed.
The selected source SHA-256 values are Unix source
`ff0d30a2f78dbdc6a2e8c7f8e549386da53eb718e4c8753a202524a110bf1238`,
fixture `86400866ef47b0b5e519555a53adf4934d1946f0e1b27ac5a452144e9d3d577a`,
and unchanged integration test
`e0ee41daba58a1f20038edb1dbfb486c80d7ebe793ed83b576aefeff3a92b416`.
Both hosts used the same 515-file archive SHA-256
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
The [source comparison](source-archive-comparison.txt) finds only the plan,
Unix test source and integration test changed among archived files; the
current Unix source, integration test and new fixture were overlaid into each
private source. The optional `Cargo.sys-msrv.lock` copied as `Cargo.lock`
remained at SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Native Darwin arm64/kernel 27.2.0 and Workhorse Linux x86_64/kernel 7.3.5
each used Rust/Cargo 1.77.2. For the exact library selectors
`committed_stdout_cause_survives_stderr_overflow_direct_child` and
`committed_stdout_cause_survives_stderr_overflow_managed`, one deliberately
wrong post-readback first-cause assertion per mode returned Cargo 101 with
one failed test under `testing-environ,sys`. Restored base and combined
`testing-environ,sys,net,sync,unchecked` tests returned Cargo 0, one passed
each: four GREEN cases per host. The base RED controls calibrate the identical
assertion in the combined GREEN profile; they are not separate combined REDs.
The [saved validation](validation.txt) checks statuses, intended assertion,
terminal markers, mode-specific group observations, hashes and cleanup.

Each host used one `tools/run_scoped.py --timeout 1200` invocation with an
explicit source cwd, two Cargo jobs, unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/` and private Cargo home/target under
`AGENT_RUNTIME_DIR`. Both outer runners exited zero and removed their exact
owned runtime and empty session. The original Darwin logs and
[manifest](darwin-SHA256SUMS) are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-first-cause-posix/darwin/`;
Linux originals and [mirrored manifest](linux-SHA256SUMS) are at
`/root/projects/rhai-dev-infra/verification-20261130-first-cause-posix/workhorse/`.
The mirror's manifest SHA-256
`8c41af303845e6a82d4ea7ec02856976bbefa35bcfd51063585da7f1a6dedaef`
matches a fresh read of the remote original. Darwin's manifest SHA-256 is
`b460624b0acc31965e98056948238630af7ea01a96526571e90fbdb96cb688e4`.

The [independent combined review](independent-review.md) returned Standards
PASS and Spec PASS for the tested, gated sequence and named POSIX
modes/profiles only. It does not establish ungated race coverage. Windows,
other features, remaining Package B/C/F criteria, Ticket 03 and release stay
open.
