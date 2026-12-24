# rhai-stdlib

Lets [Rhai](https://rhai.rs) scripts use files, environment variables, programs and TCP connections,
as far as the host allows. Without a configuration, everything is denied.

```rust
use rhai::packages::Package;
use rhai_stdlib::{EnvPolicy, FsAccess, SysConfig, SysPackage};

let config = SysConfig::default()
    .fs_root("./data", FsAccess::ReadWrite)
    .env(EnvPolicy::AllowList(vec!["HOME".into()]));

let mut engine = rhai::Engine::new();
SysPackage::new(&config)?.register_into_engine(&mut engine);

engine.run(r#"write_file("hello.txt", "hi from " + env_var("HOME"))"#)?;
```

**`import` does not know these limits.** It is part of Rhai. With `Engine::new`, a script can import
every `.rhai` file that the host can read, also outside the granted directories. A base path of
`FileModuleResolver` does not prevent that. For scripts you do not trust, offer modules with a
`StaticModuleResolver`, or switch `import` off:

```rust
engine.set_module_resolver(rhai::module_resolvers::DummyModuleResolver::new());
```

## Pick what you need

| Feature | Package | Gives scripts | Set up with |
| ------- | ------- | ------------- | ----------- |
| `fs` | `FsPackage` | [Files](docs/files.md) | `SysConfig` |
| `env` | `EnvPackage` | [Environment variables](docs/env.md) | `SysConfig` |
| `process` | `ProcessPackage` | [Programs](docs/programs.md) | `SysConfig` |
| `net` | `NetPackage` | [TCP connections](docs/net.md) | `NetConfig` |

All four features are enabled by default. To leave out the code and dependencies of the others:

```toml
rhai-stdlib = { version = "0.1", default-features = false, features = ["fs", "env"] }
```

`SysPackage` contains files, environment variables and programs, as far as their features are
enabled. To give an engine only one of them, register its package instead.

Names such as `run` and `rename` are short. To keep them out of the global namespace, register the
package as a static module. Scripts then call `sys::run(...)`, while methods such as `child.wait()`
stay as they are:

```rust
engine.register_static_module("sys", SysPackage::new(&config)?.as_shared_module());
```

## Requirements

The crate works on Windows and Unix, except OpenBSD and DragonFly BSD, with the same Rust version as
Rhai itself. Only `fs` on Windows needs a newer one, 1.74. `no_std` and WASM are not supported.

If the host enables `metadata`, `no_index`, `no_float`, `no_object` or `unchecked` in Rhai, it must
enable the feature of the same name here. `no_object` works only with `net`.

## Errors

Scripts can catch every failure, except when a result is longer than the engine itself allows, such
as `read_file` with a file longer than `max_string_size`. Files and programs raise `SysError`, TCP
raises [`NetError`](docs/net.md#errors). Scripts can read `kind` and `message` of a `SysError`; I/O
failures also provide `io_kind`, `op` and `target`, while process failures may include `process`,
the map that `run` returns.

An uncaught error shows its reason to the host in this form. Rhai prints only the type name of a
value it does not know, so the reason follows as the module:

```text
Runtime error: rhai_stdlib::sys::error::SysError
in module 'sys: Denied: no filesystem root is configured' (line 1, position 1)
```

A script that catches the error keeps this text with `throw;`, while `throw err` leaves only the
type name. For the reason alone, take the value out of the error. It has no position of its own; the
line is in the `ErrorInModule` around it.

```rust
if let EvalAltResult::ErrorRuntime(value, _) = error.unwrap_inner() {
    if let Some(reason) = value.clone().try_cast::<SysError>() {
        eprintln!("{reason}");
    }
}
```
