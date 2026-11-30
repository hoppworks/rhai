# Current native POSIX package-alone runtime profiles — 2026-11-30

Accepted six exact host/profile cells at Rust/Cargo 1.77.2: native
Darwin arm64 and Workhorse Linux x86_64 each ran
`testing-environ,sys`, `testing-environ,net`, and
`testing-environ,net,no_object` through real Cargo integration targets.
All profiles use public Rhai `Engine` calls with registered host packages
and real filesystem, TCP peers or child processes. Each profile first
ran one intended wrong-expectation control (Cargo 101,
`0 passed; 1 failed`) after independent host observation, then its
restored selected target suite returned Cargo 0.

| Profile | Control and host observation | Restored selected targets |
|---|---|---|
| `testing-environ,sys` | `sys_fs::test_file_handle_reads_obey_host_cap_and_reject_negative_lengths_without_moving` changed only the expected read text after fresh host-file readback. | `sys_policy`, `sys_env`, `sys_fs`, `sys_process`, `sys_process_report`: Darwin 139/0/2 and Linux 146/0/3 passed/failed/ignored in their top-level target summaries. Real child records/reaping and file assertions executed. |
| `testing-environ,net` | `net_connect::authorized_connect_is_observed_and_clone_close_is_shared` deliberately expected non-EOF after an independent peer observed EOF. | `net_connect`, `net_listen`, `net_reads`, `net_writes`: 30/0/0 on each host with real OS-selected TCP peers. |
| `testing-environ,net,no_object` | `net_no_object::registered_stream_functions_work_without_dot_syntax` deliberately expected `pang` after the peer received `ping`. | Dedicated `net_no_object`: 3/0/0 on each host with explicit-handle script registration and peer readback. |

The `sys_process` GREEN logs contain deliberate nested failing child
panic controls. Their passing parent targets reported 60/0/2 on Darwin
and 68/0/3 on Linux; outer Cargo exited 0. The macOS F19 invalid-UTF8
filename fixture reported `EILSEQ` and skipped its assertion internally;
F19 is not accepted here. Ignored process measurements and isolated
selectors are not credited.

## Source, execution and custody

Both hosts used the clean 515-file fork archive from
`49cb2536f0c98a02a1a514ef14c1280e0eda1caf`, SHA-256
`53abc0f1fd96e4d37e2eee3dfb9300260f538755f1ef6206d8f55bf5feb7f030`.
Only documentation/proof changed through the fork HEAD at review; the
relevant source, test, Cargo, build and lock inputs remained identical.
The private `Cargo.lock` was copied from `Cargo.sys-msrv.lock`; pre/post
SHA-256 was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Each host ran all six RED/GREEN commands inside one unique absolute
`TMPDIR` under `~/.local/share/agent-builds/rhai/` via the existing
`tools/run_scoped.py --timeout 1200`. Source, private Cargo home and
target were under `AGENT_RUNTIME_DIR`; each case had a 300-second
watchdog, not exercised. Original host/toolchain/input, command,
status and cleanup receipts were exported. Both runners returned 0 and
removed their exact private runtimes and empty outer sessions, whose
absence was read back. No foreign work changed.

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-package-alone-runtime-current/darwin/`;
  verified `SHA256SUMS` SHA-256
  `ca628c2a49c87e282397783c57a815362ff896ffe3592b79c086fa8641eef5bb`.
- Workhorse originals:
  `/root/projects/rhai-dev-infra/verification-20261130-package-alone-runtime-current/workhorse/`;
  verified remotely, mirrored to the matching Mac `workhorse/` directory
  and verified again. Manifest SHA-256 is
  `116c869536b34194d46934e80740d7d510229b91accb26219bf90ec6b3c325a8`.
- One independent read-only combined Standards/Spec review returned
  PASS/PASS for all six cells. Its original
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-package-alone-runtime-current/review-final.md`
  has SHA-256
  `8518a92015922f089428fc0f5d2ceb02c8b4e723d50211497c74cbb34161a279`.

This accepts only the named source/host/feature/runtime cells. Native
Windows, macOS F19, other feature/ignored paths, full Tickets 02/03,
A–F and release remain open.
