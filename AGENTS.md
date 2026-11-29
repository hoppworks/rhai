# Rhai project work

Rhai's library, public APIs, regression tests, necessary OS fixtures, Cargo
manifests and CI entries belong in this repository. Contributor build and test
entry points use Cargo and ordinary platform tools; see [tests/README.md](tests/README.md).

## `sys` and `net` contract verification

- Run real Rhai scripts through `Engine` and the registered host package against
  real files, sockets and child processes. Independently read back effects:
  fresh host file reads, an independent TCP peer, or child-written records plus
  exit and reaping. Denials leave protected state unchanged.
- A new behavior starts with a meaningful failing contract test. Show that a
  wrong expectation or known-broken state fails, then restore the expectation
  and show it passes. Preserve bug reproductions as regression tests.
- Fixtures own unique temporary roots, OS-selected ports and child processes.
  Use explicit readiness, bounded waits with timeout diagnostics, and exact
  cleanup, join or reap. Isolate environment fixtures in child processes. Do
  not reset shared services or mutate the parent test environment or current
  directory. Investigate interrupted leftovers by exact recorded path/PID.
- Record commands, features, OS/Rust versions, observed results, independent
  readback, the failing control, cleanup and unverified paths. Test counts and
  coverage percentages alone do not prove the contract. Existing `sys`
  regressions and global environment mutation outside verified fixture paths
  remain open work.

The approved acceptance detail is in
[the contract record](.scratch/stdlib-wayfinder/issues/01-acceptance-contract.md).
The accepted TCP connect/listen authority, lifecycle and limits are in
[the TCP proposal](.scratch/all-tickets/tcp-proposal.md), and the release gates
are in [the release proposal](.scratch/all-tickets/release-proposal.md). Reject
negative file reads and preserve resource bounds under `unchecked`. For Unix
managed processes, stopped zombies under foreign parents receive an honest
incomplete-cleanup error; retain conservative closure checks, direct-child
reaping, bounded output and diagnostics. See [the process contract](docs/sys-process.md).
The core MSRV is Rust 1.66.0; optional `sys`/`net` targets use Rust 1.77.2.
Native Linux, macOS and Windows acceptance plus feature gates remain separate
from a routine contributor test run. Compilation or Wine does not prove native
platform behavior. Preserve historical evidence under `.scratch`; its recorded
source, commands, platform and limits determine what it proves.
