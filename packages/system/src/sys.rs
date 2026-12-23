use rhai::packages::Package;
use rhai::{Module, Shared};
use rhai_system_core::{SysConfig, SysError};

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
        rhai_system_process::register(&mut module, config)?;
        #[cfg(feature = "env")]
        rhai_system_env::register(&mut module, config)?;
        #[cfg(feature = "fs")]
        rhai_system_fs::register(&mut module, config)?;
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
