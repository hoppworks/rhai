//! Lets [Rhai](https://rhai.rs) scripts use files, environment variables, programs and TCP
//! connections, as far as the host allows. Without a configuration, everything is denied.
//!
//! This crate only puts the separate crates together. Each has a feature here, `fs`, `env`,
//! `process` and `net`, and all are enabled by default.
//!
//! ```no_run
//! # #[cfg(all(feature = "fs", feature = "env"))]
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use rhai::packages::Package;
//! use rhai_system::{EnvPolicy, FsAccess, SysConfig, SysPackage};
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

#[cfg(any(feature = "fs", feature = "env", feature = "process"))]
mod sys;

#[cfg(any(feature = "fs", feature = "env", feature = "process"))]
pub use rhai_system_core::{
    EnvPolicy, FsAccess, FsPolicy, FsRoot, ProcessCause, ProcessExit, ProcessReport, ProcessScope,
    ProgramPolicy, SysConfig, SysError,
};
#[cfg(feature = "env")]
pub use rhai_system_env::EnvPackage;
#[cfg(feature = "fs")]
pub use rhai_system_fs::FsPackage;
#[cfg(feature = "net")]
pub use rhai_system_net::{NetConfig, NetError, NetListener, NetPackage, NetStream};
#[cfg(feature = "process")]
pub use rhai_system_process::{Child, ProcessPackage};
#[cfg(any(feature = "fs", feature = "env", feature = "process"))]
pub use sys::SysPackage;
