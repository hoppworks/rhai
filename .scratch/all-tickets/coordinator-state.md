# Current Rhai implementation state

## Decision and next action — 2026-11-30

- Continue the authorized all-tickets implementation. Next strengthen the
  Linux pending-stdin fixture's live fd-0 readback before final Ticket 03
  custody claims: the accepted Workhorse and LLLM behavioral rows both report
  `fd0_absent_while_live=false`. Inspect the existing child fixture/observer
  handshake, then make one focused public-Engine test/fixture change with a
  bounded RED/GREEN and combined review. Preserve accepted behavior and avoid
  rerunning unchanged profiles merely because the session or plan changed.
- The fork `https://github.com/hoppworks/rhai.git` has only remote `main`.
  Its latest readback was `585782c7dc72d46228dc0b3512b8cef5bb4274ea`
  before the current evidence-only change. Commit and push atomically to that
  fork only, with author/committer exactly lowercase `hoppworks
  <daniel@hoppworks.de>`; never write to the public original or touch the dirty
  project-main checkout and foreign worktrees.
- Remote infrastructure separation at `5b8a8bb74` and the optional 1.77.2
  lock/CI entries were read. Use `Cargo.sys-msrv.lock` in a fresh private source
  for optional `sys`/`net` commands; `Cargo.msrv.lock` stays the core 1.66
  lock. Normal contributor entry is Cargo. Hosted Actions has no observed run.

## Accepted named evidence and remaining scope

- Native Darwin arm64/Rust 1.77.2 X21 accepts cap+1 `unchecked`, deterministic
  same-step overflow/deadline plus public integration companions under base,
  `sync` and `sync,unchecked`, and zero-cap `sync` and `sync,unchecked`. Each named slice
  has assertion-sensitive RED/GREEN, child readback, exact scoped cleanup and
  combined independent review. See `darwin-x21-cap1-unchecked-20261130/`,
  `darwin-x21-overlap-20261130/`, `darwin-x21-overlap-sync-20261130/`,
  `darwin-x21-overlap-sync-unchecked-20261130/`, and
  `darwin-x21-sync-unchecked-20261129/` and
  `darwin-sync-process-pair-20261130/`.
- Linux 1.77.2 pending-stdin BrokenPipe `unchecked` accepts the named public
  process row by reused assertion RED, GREEN and combined review. Historical
  Cargo-home isolation and live fd-0 absence are unproven; see
  `linux-spawn-stdin-unchecked-20261113/proof.md`. Native LLLM 1.77.2
  `sync,unchecked` also accepts the narrow behavioral row with private Cargo
  home and exact cleanup, but live fd-0 absence remains unobserved; see
  `linux-spawn-stdin-sync-unchecked-20261130/`. The earlier Linux X21
  zero-cap nine-profile evidence and reviews remain applicable at their exact
  source, lock, toolchain and host bindings.
- Native Darwin 1.77.2 pending-stdin BrokenPipe accepts base, `sync`,
  `unchecked` and `sync,unchecked` named rows with real live fd-0 readback, typed error,
  bounded cleanup and combined review; see `darwin-stdin-unchecked-20261130/`
  `darwin-stdin-sync-unchecked-20261130/` and `darwin-sync-process-pair-20261130/`.
- Package A's committed-cause slice and Package E's API metadata/docs slice
  are marked accepted in `docs/sys-package-plan.md`. Packages B/C/D/F and
  whole X21, Ticket 03 and A–F/release closure remain open. Other accepted
  platform/profile slices are indexed in that plan; no blanket ticket closure
  follows from a named row. Native Windows process/CWD and full feature/MSRV
  matrix remain open. Production release approval is separate.

## Custody, causes and boundaries

- Use public Rhai Engine + registered host package + real OS effect with
  independent file/peer/child readback; bind source, lock, features, toolchain
  and environment. For expected RED, require Cargo status plus the intended
  assertion and test result, even when `--nocapture` splits output lines.
- One heavy build per machine at a time. New owned builds use a unique session
  under `~/.local/share/agent-builds/rhai/` as absolute `TMPDIR` for
  `tools/run_scoped.py`, with private `CARGO_HOME`/target under
  `AGENT_RUNTIME_DIR`. Export and checksum evidence before exact own cleanup.
  Preserve foreign sessions and builds.
- Workhorse Windows quality and CWD guests were shut off at last readback.
  The separate CWD candidate is in foreign work; the earlier RhaiTest login
  had an expired-password gate. User directed independent tickets while the
  native guest is unavailable. Do not touch a shared VM or foreign session.
- Workhorse is currently running a foreign Tauron `cargo mutants` build. The
  pending Linux `sync,unchecked` process row must wait for a free heavy-build
  slot; work on independent criteria without competing for that machine.
- Prior consumed attempts, root causes, accepted evidence and human limits
  remain in `.scratch/all-tickets/`, `docs/sys-package-plan.md`, and the
  historical state at commit `ebff5c3` (`git show
  ebff5c3:.scratch/all-tickets/coordinator-state.md`). No budget or approval
  resets are inferred from this compact state.
