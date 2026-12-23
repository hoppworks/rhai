//! Lets [Rhai](https://rhai.rs) scripts read the environment variables that the host allows.
//!
//! ```
//! use rhai::packages::Package;
//! use rhai_system_env::{EnvPackage, EnvPolicy, SysConfig};
//!
//! let config = SysConfig::default().env(EnvPolicy::AllowList(vec!["PATH".into()]));
//!
//! let mut engine = rhai::Engine::new();
//! EnvPackage::new(&config)?.register_into_engine(&mut engine);
//!
//! engine.run(r#"print(env_var("PATH"))"#)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use rhai::packages::Package;
use rhai::{Dynamic, Map, Module, Shared};
use rhai_system_core::internal::reg;
pub use rhai_system_core::{EnvPolicy, SysConfig, SysError};

/// Gives scripts `env_var` and `env_vars`.
///
/// It is created from a [`SysConfig`], so there is no `Default`.
#[derive(Clone)]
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
pub fn register(module: &mut Module, config: &SysConfig) -> Result<(), SysError> {
    let policy = config.env.clone();
    reg(
        "env_var",
        &[
            "/// Return the value of an environment variable, or `()` when it is unset or not",
            "/// visible under the host policy.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// let home = env_var(\"HOME\");",
            "///",
            "/// if home == () { print(\"HOME is not set or not allowed\"); }",
            "/// ```",
        ],
    )
    .set_into_module(module, move |name: &str| -> Dynamic {
        if !policy.allows(name) {
            return Dynamic::UNIT;
        }
        match std::env::var(name) {
            Ok(value) => value.into(),
            Err(..) => Dynamic::UNIT,
        }
    });

    let policy = config.env.clone();
    reg(
        "env_vars",
        &[
            "/// Return every environment variable visible under the host policy as an object map.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// for name in env_vars().keys() { print(name); }",
            "/// ```",
        ],
    )
    .set_into_module(module, move || -> Map {
        let mut map = Map::new();
        for (name, value) in std::env::vars_os() {
            let Ok(name) = name.into_string() else {
                continue;
            };
            if !policy.allows(&name) {
                continue;
            }
            let Ok(value) = value.into_string() else {
                continue;
            };
            map.insert(name.into(), value.into());
        }
        map
    });
    Ok(())
}
