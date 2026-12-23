# rhai-system-core

What the [`rhai-system` packages](../README.md) share: `SysConfig`, in which a host sets what its
scripts may do, and `SysError`. Hosts do not need to depend on this crate, because every package
exports the types it uses.

`SysConfig::default()` denies everything. Every package reads only the settings it needs, so one
configuration can be passed to all of them.

## Errors

Script-visible failures are catchable `ErrorRuntime` values carrying `SysError`. Scripts can read
`kind` and `message`; I/O failures also provide `io_kind`, `op` and `target`, while process failures
may include `process`, the map that `run` returns. Rust callers can recover the value from the runtime error payload.
`SysError` is `Clone`, `Eq` and `Error`, and is marked `#[non_exhaustive]`: external Rust matches
must account for future variants. Its `Io` variant stores the `ErrorKind` and message rather than
the original `std::io::Error`.

An uncaught error shows its reason to the host in this form. Rhai prints only the type name of a
value it does not know, so the reason follows as the module:

```text
Runtime error: rhai_system_core::error::SysError
in module 'sys: Denied: no filesystem root is configured' (line 1, position 1)
```

For the reason alone, take the value out of the error:

```rust
if let EvalAltResult::ErrorRuntime(value, _) = error.unwrap_inner() {
    if value.is::<SysError>() {
        eprintln!("{}", value.clone_cast::<SysError>());
    }
}
```
