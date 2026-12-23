//! Lets scripts run the programs that the host allows.

mod child;
mod options;
#[cfg(unix)]
#[path = "unix.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;
mod supervisor;

use crate::sys::limit::Slots;
use crate::{SysConfig, SysError};
pub use child::Child;
use rhai::packages::Package;
use rhai::{Module, Shared};

/// State shared by every function of one package instance.
struct State {
    config: SysConfig,
    /// Where a script may let a program start.
    #[cfg(all(unix, feature = "fs"))]
    folders: crate::sys::fs::FsState,
    programs: options::Programs,
    children: Slots,
}

/// Lets scripts run programs.
///
/// It is created from a [`SysConfig`], so there is no `Default`.
///
/// ```no_run
/// use rhai::packages::Package;
/// use rhai_stdlib::{ProcessPackage, ProgramPolicy, SysConfig};
///
/// let config = SysConfig::default().programs(ProgramPolicy::AllowList(vec!["git".into()]));
///
/// let mut engine = rhai::Engine::new();
/// ProcessPackage::new(&config)?.register_into_engine(&mut engine);
///
/// engine.run(r#"print(run("git", ["--version"]).stdout)"#)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone)]
pub struct ProcessPackage(Shared<Module>);

impl ProcessPackage {
    /// Create the package with what `config` allows.
    ///
    /// Fails when a time limit is invalid or, with the `fs` feature on Unix, when a granted
    /// directory cannot be opened.
    pub fn new(config: &SysConfig) -> Result<Self, SysError> {
        let mut module = Module::new();
        register(&mut module, config)?;
        module.build_index();
        Ok(Self(module.into()))
    }
}

impl Package for ProcessPackage {
    /// Does nothing, because the functions need the configuration. [`ProcessPackage::new`] adds them.
    fn init(_module: &mut Module) {}

    #[inline(always)]
    fn as_shared_module(&self) -> Shared<Module> {
        self.0.clone()
    }
}

/// Add the functions to a module, for a package that combines several.
///
/// Fails in the same cases as [`ProcessPackage::new`].
pub(crate) fn register(module: &mut Module, config: &SysConfig) -> Result<(), SysError> {
    config.validate()?;
    let state = Shared::new(State {
        config: config.clone(),
        #[cfg(all(unix, feature = "fs"))]
        folders: crate::sys::fs::FsState::open(&config.fs)?,
        programs: options::Programs::new(&config.programs),
        children: Slots::default(),
    });
    SysError::register(module);
    child::register(module, &state);
    Ok(())
}
