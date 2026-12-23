# rhai-system

All [`rhai-system` packages](../README.md) in one crate. `SysPackage` contains files, environment
variables and programs. `NetPackage` adds TCP connections.

```rust
use rhai::packages::Package;
use rhai_system::{EnvPolicy, FsAccess, SysConfig, SysPackage};

let config = SysConfig::default()
    .fs_root("./data", FsAccess::ReadWrite)
    .env(EnvPolicy::AllowList(vec!["HOME".into()]));

let mut engine = rhai::Engine::new();
SysPackage::new(&config)?.register_into_engine(&mut engine);

engine.run(r#"write_file("hello.txt", "hi from " + env_var("HOME"))"#)?;
```

The features `fs`, `env`, `process` and `net` are enabled by default. To pick only some:

```toml
rhai-system = { version = "0.1", default-features = false, features = ["fs", "env"] }
```

Names such as `run` and `rename` are short. To keep them out of the global namespace, register the
package as a static module. Scripts then call `sys::run(...)`, while methods such as `child.wait()`
stay as they are:

```rust
engine.register_static_module("sys", SysPackage::new(&config)?.as_shared_module());
```
