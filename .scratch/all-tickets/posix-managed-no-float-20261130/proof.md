# Native POSIX Managed fault under no_float profiles — 2026-11-30

## Named acceptance candidate

The two already reviewed public `Engine`/registered `SysPackage` tests for a
Managed single-leader cleanup-wait fault and a missing identity ACK now run
with integer `timeout: 3` when `no_float` is enabled. The ordinary float
build retains `timeout: 3.0`. In both modes the real `/bin/sh` child leads a
separate process group verified before the trigger. The fault case returns
typed primary `OutputLimit`, its exact 1,024-byte prefix, secondary cleanup
diagnostic and frozen incomplete report; retained custody later reaps the
child and closes its group. The no-ACK control exits with code 92, no timeout,
and the same exact group closure. An independent host process read back all
ten recorded child PIDs and ten managed groups as `ESRCH` on each host after
the run. No product runtime path changed in this package.

Only `#[cfg(test)]` code in `src/packages/sys/process/unix.rs` changed from
private-fork HEAD `f7acf746a4925fe1ea2a6a9fed8435ab765e148e`:
SHA-256 `218ca5c690027e0c830ae83ec2943c676ca340ae91a4b6ecab10d4ddd5d367b0`.
The same 516-file current-source archive SHA-256
`8183899011e104f654b5ed5a5b3625ad6cf23fb92803791e0377247afd458eeb`
was run on native Darwin arm64/kernel 27.2.0 and Workhorse Linux
x86_64/kernel 7.3.5 with Rust/Cargo 1.77.2. `Cargo.sys-msrv.lock` was copied
to `Cargo.lock` and stayed at SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Each host has two deliberately wrong post-cleanup assertion controls under
`testing-environ,sys,no_float`, both Cargo 101 with final one-test FAILED:
wrong primary kind `Timeout` and wrong fallback exit code 93. Restored tests
returned Cargo 0 with one selected test each under four profiles:

1. `testing-environ,sys` (affected float-source revalidation);
2. `testing-environ,sys,no_float`;
3. `testing-environ,sys,only_i32,no_float`;
4. `testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float`.

Thus each host has eight selected GREENs. The base no-float RED controls
calibrate unchanged assertions across its three no-float profiles; a RED for
each profile is not claimed. The two DirectChild tests from the preceding
package remain cfg-excluded under `no_float` and their prior float proof is
unchanged. This does not claim whole X34, descendant behavior under injected
fault, Windows Jobs, or other feature/toolchain rows.

Original Darwin scripts, full commands, logs, statuses and readback are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-managed-no-float-darwin/`;
its 45-entry manifest SHA-256 is
`42584aaa7c1f861923b8cfe0db089b4635745a933d5860440bbb6f519078747c`.
Linux originals are in
`/root/projects/rhai-dev-infra/verification-20261130-managed-no-float-linux-workhorse/`;
its 45-entry manifest SHA-256 is
`a98a9cef78d821757d0b1a0eea952bee3f2ed6e41fdacf27562bf5721817c63c`.
The Linux originals have a byte-identical local mirror under the corresponding
path in `/Users/hoppworks/projects/rhai-dev-infra/`; both manifests validate.
The existing scoped runner SHA-256 matched on both hosts at
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

Each host ran one bounded 1,200-second scoped invocation with an absolute
unique `TMPDIR` under `~/.local/share/agent-builds/rhai/`, private Cargo home
and target under `AGENT_RUNTIME_DIR`, two build jobs, two REDs and eight
GREENs. Both outer runners exited zero after exporting evidence and removed
their private runtimes and empty session directories. No reusable build
remains. Independent combined Standards/Spec review **passed** with no
actionable finding. It confirmed the integer timeout, exact profile/selector
binding, prior DirectChild float-path applicability, post-cleanup controls,
native readbacks and scope cleanup; it performed no new run.
