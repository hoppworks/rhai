//! What tools such as editors can learn about the functions.
#![cfg(feature = "metadata")]

use rhai::packages::Package;
use rhai::{Engine, Module, Shared};

/// Every function that a package adds has a description and shows the names of its parameters.
/// `expected` lists them all, so no change to what scripts can call goes unnoticed.
fn check(package: Shared<Module>, expected: &str) {
    let mut engine = Engine::new_raw();
    engine.register_static_module("module", package);
    let json = engine.gen_fn_metadata_to_json(false).unwrap();
    let metadata: serde_json::Value = serde_json::from_str(&json).unwrap();
    let functions = metadata["modules"]["module"]["functions"]
        .as_array()
        .unwrap();
    let mut signatures = Vec::new();
    for function in functions {
        let signature = function["signature"].as_str().unwrap();
        let described = function["docComments"].as_array().map_or(false, |lines| {
            lines
                .iter()
                .any(|line| line.as_str().unwrap().trim().len() > 3)
        });
        assert!(described, "`{signature}` has no description");
        let parameters = function["params"].as_array().cloned().unwrap_or_default();
        assert_eq!(
            parameters.len() as u64,
            function["numParams"].as_u64().unwrap(),
            "{signature}"
        );
        for parameter in parameters {
            assert!(parameter["name"].is_string(), "{signature}");
            assert!(parameter["type"].is_string(), "{signature}");
        }
        // A method works without the name of the module.
        let is_method = signature.contains(": &mut ");
        assert!(
            !is_method || function["namespace"] == "global",
            "{signature}"
        );
        signatures.push(signature);
    }
    let mut expected: Vec<_> = expected.lines().collect();
    if cfg!(feature = "no_index") {
        expected.retain(|line| !line.contains("Blob") && !line.contains("Array"));
        expected.retain(|line| !line.starts_with("run_raw"));
    }
    signatures.sort_unstable();
    expected.sort_unstable();
    assert_eq!(signatures, expected);
}

#[cfg(all(feature = "fs", feature = "env", feature = "process"))]
#[test]
fn files_environment_variables_and_programs() {
    let package = rhai_stdlib::SysPackage::new(&rhai_stdlib::SysConfig::default()).unwrap();
    check(
        package.as_shared_module(),
        include_str!("signatures/sys.txt"),
    );
}

#[cfg(feature = "net")]
#[test]
fn tcp_connections() {
    let package = rhai_stdlib::NetPackage::new(&rhai_stdlib::NetConfig::default()).unwrap();
    check(
        package.as_shared_module(),
        include_str!("signatures/net.txt"),
    );
}
