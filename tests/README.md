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

To check `sys` and `net` at their Rust 1.77.2 minimum, start from a checkout
without an existing ignored `Cargo.lock` and copy the pinned optional lock:

```bash
if [ -e Cargo.lock ] || [ -L Cargo.lock ]; then
  printf '%s\n' 'Preserve the existing Cargo.lock or use a fresh checkout.' >&2
  false
else
  cp Cargo.sys-msrv.lock Cargo.lock &&
    cargo +1.77.2 test --locked --features testing-environ,sys,net --test sys_policy --test sys_env --test sys_fs --test combined_sys_net --test net_connect --test net_listen
fi
```

In PowerShell, use the equivalent guarded copy:

```powershell
if (Get-Item -LiteralPath Cargo.lock -Force -ErrorAction SilentlyContinue) { throw 'Preserve the existing Cargo.lock or use a fresh checkout.' }
Copy-Item -LiteralPath Cargo.sys-msrv.lock -Destination Cargo.lock -ErrorAction Stop
cargo +1.77.2 test --locked --features testing-environ,sys,net --test sys_policy --test sys_env --test sys_fs --test combined_sys_net --test net_connect --test net_listen
```

The separate, current `Cargo.msrv.lock` serves the core Rust 1.66.0 CI check
with `--locked`. The optional Rust 1.77.2 entry above uses its own verified
`Cargo.sys-msrv.lock`.

Run `cargo test --features testing-environ,sys` for the full `sys` test suite.
The `sys`/`net` fixtures use scoped temporary files, sockets, and child processes.
Linux process regressions use `/bin/sh` and `/proc`; the Unix pipe fixture also
uses `/bin/dd`. One Windows argument regression uses the platform's PowerShell
executable. Python, C# and a VM are
not required by the contributor test commands above.
The repository's GitHub Actions build workflow defines Cargo jobs for Linux,
macOS and Windows, including an optional Rust 1.77.2 `sys`/`net` compiler gate.
Native release and feature-matrix acceptance has additional gates; these
routine commands do not claim to complete that matrix. Windows process
coverage and platform-wide environment mutation checks remain open. Environment
fixtures check that their requested keys and the parent cwd are unchanged after
each successful child run; see the
[targeted proof](../.scratch/all-tickets/env-parent-isolation-20261130/proof.md).
