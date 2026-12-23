# Access to the system for Rhai scripts

These crates give scripts access to the system as far as the host allows. Each contains one Rhai
package and can be used alone. Their names are not final.

| Crate | Gives scripts | Needs besides Rhai |
| ----- | ------------- | ------------------ |
| [`rhai-system-fs`](fs/README.md) | Files | core, `cap-std` |
| [`rhai-system-env`](env/README.md) | Environment variables | core |
| [`rhai-system-process`](process/README.md) | Programs | core, `rustix` or `windows-sys` |
| [`rhai-system-net`](net/README.md) | TCP connections | |
| [`rhai-system-core`](core/README.md) | Nothing. It holds the permissions and the error type. | |
| [`rhai-system`](system/README.md) | All of the above, each as a feature | what is enabled |

A host sets the permissions for files, environment variables and programs in one `SysConfig` and
passes it to every package it uses:

```rust
let config = SysConfig::default()
    .fs_root("./data", FsAccess::ReadWrite)
    .programs(ProgramPolicy::AllowList(vec!["git".into()]));

FsPackage::new(&config)?.register_into_engine(&mut engine);
ProcessPackage::new(&config)?.register_into_engine(&mut engine);
```

Network endpoints are granted separately in `NetConfig`.

## Features

If the host enables `metadata`, `no_index`, `no_float`, `no_object` or `unchecked` in Rhai, it must
enable the feature of the same name in these crates, where it exists. `no_object` works only with
`rhai-system-net`. `no_std` and WASM are not supported.
