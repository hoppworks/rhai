//! What tools such as editors can learn about the functions.
#![cfg(feature = "metadata")]

use rhai::packages::Package;
use rhai::{Engine, Module, Shared};

/// Every function that a package adds has a description and shows the names of its parameters.
fn check(package: Shared<Module>, expected: &[&str]) {
    let mut engine = Engine::new_raw();
    engine.register_global_module(package);
    let json = engine.gen_fn_metadata_to_json(false).unwrap();
    let metadata: serde_json::Value = serde_json::from_str(&json).unwrap();
    let functions = metadata["functions"].as_array().unwrap();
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
        signatures.push(signature);
    }
    for signature in expected {
        assert!(
            signatures.contains(signature),
            "`{signature}` is not in {signatures:#?}"
        );
    }
}

#[cfg(all(feature = "fs", feature = "env", feature = "process"))]
#[test]
fn files_environment_variables_and_programs() {
    let package = rhai_stdlib::SysPackage::new(&rhai_stdlib::SysConfig::default()).unwrap();
    check(
        package.as_shared_module(),
        &[
            "get$exists(path: &mut PathBuf) -> Result<bool, Box<EvalAltResult>>",
            "env_var(name: &str) -> Dynamic",
            "read_file(path: Dynamic) -> Result<String, Box<EvalAltResult>>",
            "run(program: &str, options: Map) -> Result<Map, Box<EvalAltResult>>",
            "get$id(child: &mut Child) -> i64",
            "get$process(err: &mut SysError) -> Dynamic",
            "kill(child: &mut Child)",
            "try_wait(child: &mut Child) -> Result<Dynamic, Box<EvalAltResult>>",
            "wait(child: &mut Child) -> Result<Map, Box<EvalAltResult>>",
            "wait(child: &mut Child, seconds: Dynamic) -> Result<Dynamic, Box<EvalAltResult>>",
        ],
    );
}

#[cfg(feature = "net")]
#[test]
fn tcp_connections() {
    let package = rhai_stdlib::NetPackage::new(&rhai_stdlib::NetConfig::default()).unwrap();
    check(
        package.as_shared_module(),
        &[
            "accept(listener: &mut NetListener, seconds: Dynamic) -> Result<NetStream, Box<EvalAltResult>>",
            "close(listener: &mut NetListener)",
            "close(stream: &mut NetStream)",
            "closed(listener: &mut NetListener) -> bool",
            "closed(stream: &mut NetStream) -> bool",
            "local_addr(listener: &mut NetListener) -> String",
            "peer_addr(stream: &mut NetStream) -> String",
            "shutdown_read(stream: &mut NetStream) -> Result<(), Box<EvalAltResult>>",
            "shutdown_write(stream: &mut NetStream) -> Result<(), Box<EvalAltResult>>",
            "get$partial_bytes(err: &mut NetError) -> i64",
            "connect(address: &str, port: i64) -> Result<NetStream, Box<EvalAltResult>>",
        ],
    );
}
