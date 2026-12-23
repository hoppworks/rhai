//! Files, environment variables and programs. They share one configuration and one error type.

mod config;
#[cfg(feature = "env")]
mod env;
// `env` alone never raises an error.
#[cfg_attr(not(any(feature = "fs", feature = "process")), allow(dead_code))]
mod error;
#[cfg(feature = "fs")]
mod fs;
#[cfg(any(feature = "fs", feature = "process"))]
mod limit;
#[cfg(feature = "process")]
mod process;
#[cfg_attr(not(any(feature = "fs", feature = "process")), allow(dead_code))]
mod report;

pub use config::{EnvPolicy, FsAccess, FsPolicy, FsRoot, ProcessScope, ProgramPolicy, SysConfig};
#[cfg(feature = "env")]
pub use env::EnvPackage;
pub use error::SysError;
#[cfg(feature = "fs")]
pub use fs::FsPackage;
#[cfg(feature = "process")]
pub use process::{Child, ProcessPackage};
pub use report::{ProcessCause, ProcessExit, ProcessReport};

use rhai::packages::Package;
use rhai::{Module, Shared};

/// Files, environment variables and programs in one package, as far as their features are enabled.
///
/// It is created from a [`SysConfig`], so there is no `Default`. For TCP connections, register
/// `NetPackage` as well.
#[derive(Clone)]
pub struct SysPackage(Shared<Module>);

impl SysPackage {
    /// Create the package with what `config` allows.
    ///
    /// Fails when a granted directory cannot be opened or a time limit is invalid.
    pub fn new(config: &SysConfig) -> Result<Self, SysError> {
        config.validate()?;
        let mut module = Module::new();
        #[cfg(feature = "process")]
        process::register(&mut module, config)?;
        #[cfg(feature = "env")]
        env::register(&mut module, config)?;
        #[cfg(feature = "fs")]
        fs::register(&mut module, config)?;
        module.build_index();
        Ok(Self(module.into()))
    }
}

impl Package for SysPackage {
    /// Does nothing, because the functions need the configuration. [`SysPackage::new`] adds them.
    fn init(_module: &mut Module) {}

    #[inline(always)]
    fn as_shared_module(&self) -> Shared<Module> {
        self.0.clone()
    }
}
