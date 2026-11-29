Tests
=====

Rhai engine tests.


How to Run
----------

```bash
cargo test --features bin-features
```

The library and the host packages use ordinary Cargo commands from the repository
root. No external runner, VM, or service is needed:

```bash
cargo build
cargo test --features testing-environ,sys,metadata --test sys_policy --test sys_env --test sys_fs
cargo test --features testing-environ,sys --test sys_process  # Unix process contracts
cargo test --features testing-environ,net --test net_connect --test net_listen
```

Run `cargo test --features testing-environ,sys` for the full `sys` test suite.
The `sys`/`net` fixtures use scoped temporary files, sockets, and child processes.
The repository's GitHub Actions build workflow runs Cargo on Linux, macOS, and
Windows. Native release and feature-matrix acceptance has additional gates;
these routine commands do not claim to complete that matrix. Windows process
coverage and platform-wide environment mutation checks remain open. Environment
fixtures check that their requested keys and the parent cwd are unchanged after
each successful child run; see the
[targeted proof](../.scratch/all-tickets/env-parent-isolation-20261130/proof.md).
