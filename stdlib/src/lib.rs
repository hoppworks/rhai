//! Lets [Rhai](https://rhai.rs) scripts use files, environment variables, programs and TCP
//! connections, as far as the host allows. Without a configuration, everything is denied.
//!
//! Each part has a feature, `fs`, `env`, `process` and `net`, and all are enabled by default. Each is
//! also a package of its own, and `SysPackage` combines the first three.
//!
//! ```no_run
//! # #[cfg(all(feature = "fs", feature = "env"))]
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use rhai::packages::Package;
//! use rhai_stdlib::{EnvPolicy, FsAccess, SysConfig, SysPackage};
//!
//! let config = SysConfig::default()
//!     .fs_root("./data", FsAccess::ReadWrite)
//!     .env(EnvPolicy::AllowList(vec!["HOME".into()]));
//!
//! let mut engine = rhai::Engine::new();
//! SysPackage::new(&config)?.register_into_engine(&mut engine);
//!
//! engine.run(r#"write_file("hello.txt", "hi from " + env_var("HOME"))"#)?;
//! # Ok(())
//! # }
//! # #[cfg(not(all(feature = "fs", feature = "env")))]
//! # fn main() {}
//! ```

#[cfg(any(target_family = "wasm", not(any(unix, windows))))]
compile_error!("only Unix and Windows are supported");

#[cfg(all(
    feature = "no_object",
    any(feature = "fs", feature = "env", feature = "process")
))]
compile_error!("`fs`, `env` and `process` need object maps, so only `net` works with `no_object`");

#[cfg(any(feature = "fs", feature = "env", feature = "process", feature = "net"))]
#[cfg_attr(
    not(any(feature = "fs", feature = "process", feature = "net")),
    allow(dead_code)
)]
mod limit;
#[cfg(feature = "net")]
mod net;
#[cfg(any(feature = "fs", feature = "env", feature = "process", feature = "net"))]
mod register;
#[cfg(any(feature = "fs", feature = "env", feature = "process"))]
mod sys;

/// Functions declared with this name show their result correctly in the metadata of Rhai.
#[cfg(any(feature = "fs", feature = "process", feature = "net"))]
type RhaiResultOf<T> = Result<T, Box<rhai::EvalAltResult>>;

#[cfg(feature = "net")]
pub use net::{NetConfig, NetError, NetListener, NetPackage, NetStream};
#[cfg(any(feature = "fs", feature = "env", feature = "process"))]
pub use sys::*;
