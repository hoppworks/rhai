# Current native POSIX sys/net Rust 1.77.2 compiler gate — 2026-11-30

Accepted the two native POSIX cells of the current `sys_net_msrv` CI
compiler gate: Darwin arm64 and Workhorse Linux x86_64, each with
Rust/Cargo 1.77.2. From the clean extracted source, each host ran the
exact command
`cargo +1.77.2 check --locked --features testing-environ,sys,net --lib`.
Both Cargo and the scoped runner returned 0. This is compile
compatibility for the combined optional packages; it does not add a new
Engine/OS behavior claim or certify the Windows/whole release matrix.

## Binding and custody

The shared 515-file source archive is fork commit
`49cb2536f0c98a02a1a514ef14c1280e0eda1caf`, SHA-256
`53abc0f1fd96e4d37e2eee3dfb9300260f538755f1ef6206d8f55bf5feb7f030`,
also used for the [current Core suite](../core-msrv-full-suite-20261130/proof.md).
Only documentation and proof changed between that source and the fork
HEAD at review; all relevant source, build, CI and lock inputs were
unchanged. The scripts verified that the extracted archive had no
`Cargo.lock`, copied `Cargo.sys-msrv.lock` into the private source, and
recorded the unchanged pre/post lock SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Each host used one bounded invocation of the existing
`tools/run_scoped.py --timeout 900`, with a unique absolute `TMPDIR`
under `~/.local/share/agent-builds/rhai/` and private Cargo home, target
and extracted source under `AGENT_RUNTIME_DIR`. The original scripts
exported host/toolchain/input, command log/status, lock and cleanup
receipts. Both exact private runtimes and empty outer sessions were
removed and subsequently read back absent. No shared build, VM or
foreign work was changed.

## Original receipts and review

- Darwin originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-sysnet-msrv-current/darwin/`;
  verified `SHA256SUMS` SHA-256
  `621120f5745aef2ff720c245f3bc3a6fea2f0e5bbcb666984d9971ceac778181`.
- Workhorse originals:
  `/root/projects/rhai-dev-infra/verification-20261130-sysnet-msrv-current/workhorse/`;
  hashed and verified there, then mirrored to the matching Mac
  `workhorse/` directory and verified again. Manifest SHA-256 is
  `8010a9030b8f761f3ffe3be27906d8b62b91df3f5d8ded21eea8dc36d0a1c076`.
- One independent read-only combined Standards/Spec review returned
  PASS/PASS for both cells. Its original
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-sysnet-msrv-current/review-final.md`
  has SHA-256
  `c95ae7138163b65d67c3111411b7fd957349c952ae3f5eda498f70a6b0ea5da2`.

Previously accepted public Engine, host-file, TCP-peer and child-process
proof remains applicable only at its own source/profile bindings; this
compiler gate does not broaden it. Native Windows, package-alone,
negative and other feature combinations, runtime rows and full release
remain open.
