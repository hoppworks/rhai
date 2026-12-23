# rhai-system-env

Lets [Rhai](https://rhai.rs) scripts read the environment variables that the host allows.

```rust
use rhai::packages::Package;
use rhai_system_env::{EnvPackage, EnvPolicy, SysConfig};

let config = SysConfig::default().env(EnvPolicy::AllowList(vec!["HOME".into()]));

let mut engine = rhai::Engine::new();
EnvPackage::new(&config)?.register_into_engine(&mut engine);

engine.run(r#"print(env_var("HOME"))"#)?;
```

`env_var(name)` returns `()` for a variable that is not set, not allowed by `SysConfig::env` or not
valid UTF-8. `env_vars()` returns a map of all others. Scripts cannot change the host's environment.
