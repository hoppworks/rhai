# Current Rhai implementation state

## Decision and next action — 2026-11-30

- Next: B/C/F; Windows password pending; macOS F19 open.
- Fork `https://github.com/hoppworks/rhai.git` has only remote `main`; verify HEAD before atomic push.
  Use lowercase `hoppworks <daniel@hoppworks.de>`; never write upstream or touch dirty project-main/foreign worktrees.
- Infrastructure split `5b8a8bb74` and Agent Skills `d602442`+retirement checked; contributor entry Cargo.
  Workhorse runner: `/var/home/workhorse/projects/agent-skills/`; same revision/hash.
  `Cargo.msrv.lock` serves core1.66, `Cargo.sys-msrv.lock` optional1.77.2.
  Current POSIX Core1.66 check/lib/Engine and default 379/0/1 suite PASS; optional1.77.2 sys+net check PASS: `core-msrv-*-20261130/`, `core-msrv-full-suite-20261130/`, `sysnet-msrv-current-20261130/`.

## Accepted named evidence and remaining scope

- Darwin1.77.2 X21 cap+1, overlap/deadline and zero-cap base/sync/sync+unchecked accepted; see `darwin-x21-*-20261130/`, `darwin-x21-sync-unchecked-20261129/`, `darwin-sync-process-pair-20261130/`.
- Native Darwin/LLLM1.77.2 X21 accepts same-step plus cap/deadline companions
  under four no_float profiles, net+f32_float and net+only_i32/no_float;
  `posix-x21-*-overlap-20261130/` binds RED/GREEN/review/cleanup. First Darwin launcher exit unrecorded.
- Current Darwin/LLLM1.77.2 X21 metadata/serde+sync accepts four same-step/cap and four reused deadline rows:
  16 RED101/GREEN0 Cargo results, child/owner readbacks and follow-up PASS after fixture-transfer BLOCK; see `posix-x21-metadata-sync-reuse-20261130/`.
- Darwin/Workhorse1.77.2 X21 zero cap accepts `no_index` scalar in three profiles (24 RED, six 8/0/0 targets) and `run_raw` Direct+Managed in six profiles (32 RED, twelve full GREENs). PID/PGID/ESRCH and reviews PASS; see `posix-x21-noindex-*-20261130/`, `posix-x21-raw-zero-20261130/`. First Darwin raw runner exit unrecorded.
- Linux 1.77.2 pending-stdin BrokenPipe `unchecked` accepts the named public
  process row by reused assertion RED, GREEN and combined review. Historical
  Cargo-home isolation and live fd-0 absence are unproven; see
  `linux-spawn-stdin-unchecked-20261113/proof.md`. Native LLLM 1.77.2
  `sync,unchecked` also accepts the narrow behavioral row with private Cargo
  home and exact cleanup, but live fd-0 absence remains unobserved; see
  `linux-spawn-stdin-sync-unchecked-20261130/`. The earlier Linux X21
  zero-cap nine-profile evidence and reviews remain applicable at their exact
  source, lock, toolchain and host bindings.
- The LLLM1.77.2 Linux fixture's `linux-stdin-live-fd0-20261130/` binds
  reviewed RED, release, live fd-0, four GREENs and cleanup in base/`sync`/`unchecked`/`sync,unchecked`; historical proofs keep narrower scopes.
- LLLM Linux/Rust 1.77.2 `testing-environ,sys,net` accepts a deliberate
  host-file RED101 and restored 171/0/3 GREEN at its source; current-source
  Darwin accepts the same default targets with RED101 and 164/0/2 GREEN.
  Both bind Engine file/peer/child readbacks, optional lock, scoped cleanup
  and combined review. See `linux-current-sys-net-20261130/` and
  `darwin-current-sys-net-20261130/`. Dedicated measurements remain separate.
- Current Darwin/Linux `no_index+sync+metadata` accepts three REDs and
  110/0/0 versus 108/0/0 suites; `unchecked` accepts five REDs and 159/0/2
  versus 166/0/3. `no_index` alone adds three REDs/host and 106/0/0 versus
  104/0/0 suites after custody BLOCK and focused PASS; three `posix-current-*-20261130/` proofs bind scope/review.
- Current numeric integration at `5fbc738f1` accepts four REDs per host:
  `f32_float` Darwin 166/0/2, Linux 173/0/3; `only_i32,no_float` Darwin
  142/0/2, Linux 141/0/2; `posix-current-numeric-20261130/` binds review.
- Current `metadata,serde` Darwin/Linux passes 192/0/2 and 199/0/3;
  `sync` passes 169/0/2 and 176/0/3, three REDs/host, exact cleanup and
  combined review; see `posix-current-metadata-sync-20261130/`.
  Current combined sync+unchecked passes 164/171; no_index/sync/metadata/unchecked
  passes 105/103 with four REDs and review; see `posix-current-sync-unchecked-20261130/`.
- POSIX E4 raw OS bytes and `env_var`/`env_vars` omission pass Darwin/Linux
  base+three profiles with RED101/review/cleanup; see `posix-e4-raw-env-20261130/proof.md`.
- POSIX P11/X7 cwd base/sync+unchecked PASS (`posix-p11-x7-cwd-20261130/`); absolute/parent-escape `run` 18 native rows, `spawn` plus symlink 18 (`posix-p11-absolute-cwd-20261130/`, `posix-p11-run-cwd-20261130/`, `posix-p11-spawn-cwd-20261130/`, `posix-p11-spawn-symlink-20261130/`, `posix-r5-p11-feature-expansion-20261130/`; BLOCK/compile history retained);
  P14/F23 current f32+metadata/serde add eight RED/GREEN rows (`posix-p14-f23-current-20261130/`).
- POSIX X1/X3/X12/X15 capture and X14/X16/X17 I/O accept Darwin/Linux1.77.2 base/sync+unchecked
  with RED/GREEN/readback/review; see `posix-process-capture-20261130/`, `posix-process-io-20261130/`.
- Current Darwin/Workhorse f32+metadata/serde full process targets accept 48 named rows after focused controls;
  first review 36 PASS/12 BLOCK, then all PASS; see `posix-current-process-delta-20261130/`.
- POSIX X18: 14 recorded-source Darwin/Linux rows reused; six native `no_index` scalar EOF rows RED/GREEN/reap PASS (`posix-x18-reuse-20261130/`, `posix-x18-noindex-stdin-20261130/`; first outer checker failures retained).
- POSIX X19/X20 accepts Darwin/Linux1.77.2 base/sync+unchecked with RED/GREEN,
  child ESRCH and bounded X19 watchdog; see `posix-process-deadline-20261130/` (first review BLOCK retained).
- POSIX X22–X24 accepts six Darwin/Linux1.77.2 base/sync+unchecked/i32+no_float
  rows with RED/GREEN, child readback/ESRCH and focused PASS; X23 adds four f32+metadata/serde example cells with combined PASS; see `posix-process-terminal-20261130/` and `posix-x23-example-feature-expansion-20261130/`.
- Direct X25/X26 accepts those six rows: 6 RED101, 6 GREEN0, 2 early cleanup
  controls, immediate ESRCH and focused PASS after BLOCK; see `posix-direct-kill-20261130/`.
- POSIX X27/shared X28/X29 reuse accepts 13 native rows, direct X28 11; see `posix-lifecycle-reuse-20261130/`.
- Darwin/Linux f32+metadata/serde suites accept 16 X27/X34/X37/X38, eight X35 and 14 more X34 rows;
  see `posix-managed-scope-reuse-20261130/`, `posix-x35-current-reuse-20261130/`, `posix-x34-current-reuse-20261130/`.
- Darwin/Workhorse Linux1.77.2 f32 and metadata+serde accept 16 X36 rows, 32 PID/group readbacks and PASS;
  see `posix-x36-current-matrix-20261130/`; initial archives lacked build.template and stopped before tests.
- POSIX X9/X10 exact override and explicit-key `env_clear` accept Darwin/Linux1.77.2 base/sync+unchecked with two REDs/host, child census/reap and focused PASS; see `posix-process-env-20261130/`.
- Darwin1.77.2 base/sync+unchecked P2/P10/X2/X8 and X4–X6/X11 accept eight REDs/eight GREENs,
  child readbacks/ESRCH and two reviews; see `darwin-process-no-start-20261130/`, `darwin-process-argv-env-20261130/`.
- Darwin/Linux1.77.2 X30 accepts 200-call stable-FD base/unchecked and six sync/no_float rows; `posix-x30-*-20261130/proof.md` binds RED/GREEN/census/review/cleanup (no reaping/Windows claim).
- Darwin/Workhorse Linux1.77.2 X31 adds four sync+unchecked/no_float RED/GREEN
  rows with actual Condvar entry, wakeup and ESRCH; see `posix-x31-sync-combined-20261130/`.
- Darwin1.77.2 pending-stdin BrokenPipe accepts base/`sync`/`unchecked`/`sync,unchecked`
  with live fd-0, typed error, cleanup and review; see `darwin-stdin-unchecked-20261130/`,
  `darwin-stdin-sync-unchecked-20261130/`, `darwin-sync-process-pair-20261130/`.
- Package A/E, B Child.wait (six rows), and 32 POSIX fault rows accepted (`posix-process-faults-20261130/`; base/unchecked/sync+unchecked, ECHILD/no_index, numeric and repaired no-index pipe RED/GREEN/review PASS; checker/patch failures retained). R6 baseline plus five profiles/host, R5, 16 compiler and six package-alone cells accepted (`posix-r6-all-metadata-20261130/`, `posix-r5-*-20261130/`, `package-negative-current-20261130/`, `package-alone-runtime-current-20261130/`). B/C/D/F, Ticket 03/release, Windows and remaining matrix open; production separate.

## Custody, causes and boundaries

- Use public Rhai Engine + registered host package + real OS effect with
  independent file/peer/child readback; bind source, lock, features, toolchain
  and environment. For expected RED, require Cargo status plus the intended
  assertion and test result, even when `--nocapture` splits output lines.
- Inspect CPU/RAM/disk and foreign work before heavy runs; no fixed slot.
  Own builds use unique absolute `TMPDIR` under `~/.local/share/agent-builds/rhai/`
  for `tools/run_scoped.py`, with `CARGO_HOME`/target under `AGENT_RUNTIME_DIR`.
  Export/checksum proof, then exact cleanup; preserve foreign resources.
- Own Workhorse VM `rhai-codex-20261130-7fdd1744` runs with disk/NVRAM at
  `/var/lib/libvirt/images/rhai-codex-20261130-7fdd1744/`; owner scope is
  `/root/.local/share/agent-builds/rhai/rhai-windows-fresh-20261130-7fdd1744/`.
  Retire by 2026-12-01T12:00+01. Authorized ACPI reboot restored the login screen;
  RhaiTest requires an expired-password change by the user. No guest test began; foreign VMs untouched.
- Current Linux F19 (7) and POSIX F22 (36) rows PASS by saved suites and review (`posix-f19-f22-current-reuse-20261130/`); macOS F19 remains APFS `EILSEQ`/HFS+ `%FF`, own probe retired.
- Prior causes, budgets, approvals and proofs remain in `.scratch/all-tickets/`, `docs/sys-package-plan.md`, and `git show ebff5c3:.scratch/all-tickets/coordinator-state.md`; no reset.
