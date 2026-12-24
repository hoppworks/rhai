//! Lets scripts read the environment variables that the host allows.

use crate::register::{functions, reg};
use crate::{SysConfig, SysError};
use rhai::packages::Package;
use rhai::{Dynamic, Map, Module, Shared};

/// Gives scripts `env_var` and `env_vars`.
///
/// It is created from a [`SysConfig`], so there is no `Default`.
///
/// ```
/// use rhai::packages::Package;
/// use rhai_stdlib::{EnvPackage, EnvPolicy, SysConfig};
///
/// let config = SysConfig::default().env(EnvPolicy::AllowList(vec!["PATH".into()]));
///
/// let mut engine = rhai::Engine::new();
/// EnvPackage::new(&config)?.register_into_engine(&mut engine);
///
/// engine.run(r#"print(env_var("PATH"))"#)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct EnvPackage(Shared<Module>);

impl EnvPackage {
    /// Create the package with what `config` allows.
    ///
    /// This cannot fail at present. It returns a `Result` like the other packages.
    pub fn new(config: &SysConfig) -> Result<Self, SysError> {
        let mut module = Module::new();
        register(&mut module, config)?;
        module.build_index();
        Ok(Self(module.into()))
    }
}

impl Package for EnvPackage {
    /// Does nothing, because the functions need the configuration. [`EnvPackage::new`] adds them.
    fn init(_module: &mut Module) {}

    #[inline(always)]
    fn as_shared_module(&self) -> Shared<Module> {
        self.0.clone()
    }
}

/// Add the functions to a module, for a package that combines several.
pub(crate) fn register(module: &mut Module, config: &SysConfig) -> Result<(), SysError> {
    let policy = &Shared::new(config.env.clone());
    functions! { reg, module, policy;
        /// Return the value of an environment variable, or `()` when it is unset or not
        /// visible under the host policy.
        ///
        /// # Example
        ///
        /// ```rhai
        /// let home = env_var("HOME");
        ///
        /// if home == () { print("HOME is not set or not allowed"); }
        /// ```
        fn env_var(name: &str) -> Dynamic {
            let visible = policy.allows(name);
            let value = visible.then(|| std::env::var(name).ok()).flatten();
            value.map_or(Dynamic::UNIT, Into::into)
        }
        /// Return every environment variable visible under the host policy as an object map.
        ///
        /// # Example
        ///
        /// ```rhai
        /// for name in env_vars().keys() { print(name); }
        /// ```
        fn env_vars() -> Map {
            std::env::vars_os()
                .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
                // Windows keeps the current directory of each drive in variables such as `=C:`.
                .filter(|(name, _)| !name.starts_with('=') && policy.allows(name))
                .map(|(name, value)| (name.into(), value.into()))
                .collect()
        }
    }
    Ok(())
}
