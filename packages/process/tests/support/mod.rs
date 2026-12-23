#![allow(dead_code, unused_imports)]

#[path = "../../../test_support.rs"]
mod shared;

use rhai::packages::Package;
use rhai_system_process::{ProcessPackage, SysConfig};
pub use shared::*;

/// An engine with the package registered under `config`.
pub fn engine(config: SysConfig) -> rhai::Engine {
    let mut engine = rhai::Engine::new();
    ProcessPackage::new(&config)
        .unwrap()
        .register_into_engine(&mut engine);
    engine
}
