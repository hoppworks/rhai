//! All packages together.
#![cfg(any(feature = "fs", feature = "env", feature = "process"))]
#![allow(unused_imports)]

mod support;

use rhai::Engine;
use rhai_stdlib::{FsAccess, SysConfig, SysPackage};
use support::{engine, TempDir};

// Function metadata includes the doc-comments.
#[cfg(all(feature = "metadata", feature = "fs", feature = "process"))]
#[test]
fn test_function_metadata() {
    let e = engine(SysConfig::default());
    let json = e.gen_fn_metadata_to_json(false).unwrap();
    assert!(json.contains("\"name\": \"read_file\""), "{json}");
    assert!(json.contains("# Example"), "{json}");
    assert!(json.contains("SysError"), "{json}");

    let metadata: serde_json::Value = serde_json::from_str(&json).unwrap();
    let functions = metadata["functions"]
        .as_array()
        .expect("public function metadata");
    let required_comments = vec![
        ("get$kind", "SysError", "primary process failure category"),
        ("get$message", "SysError", "Full error message"),
        ("get$io_kind", "SysError", "process errors caused by I/O"),
        (
            "get$op",
            "SysError",
            "process errors caused by I/O, the operation that failed",
        ),
        (
            "get$target",
            "SysError",
            "process errors caused by I/O, the resource involved",
        ),
        ("get$process", "SysError", "as the map that `run` returns"),
        (
            "to_string",
            "SysError",
            "Convert the error into its message",
        ),
        ("to_debug", "SysError", "debug representation"),
        ("get$id", "Child", "process identifier"),
        ("try_wait", "Child", "still running"),
        ("wait", "Child", "return its result"),
        ("kill", "Child", "stop the child"),
    ];

    for (name, receiver, expected_text) in required_comments {
        let overloads: Vec<_> = functions
            .iter()
            .filter(|function| function["name"] == name)
            .filter(|function| {
                function["params"]
                    .as_array()
                    .and_then(|params| params.first())
                    .is_some_and(|param| {
                        param["type"]
                            .as_str()
                            .is_some_and(|typ| typ.contains(receiver))
                    })
            })
            .collect();
        assert!(!overloads.is_empty(), "metadata omitted {name}: {json}");
        for function in &overloads {
            assert!(
                function["docComments"]
                    .as_array()
                    .is_some_and(|comments| comments
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .any(|comment| comment
                            .to_lowercase()
                            .contains(&expected_text.to_lowercase()))),
                "every {name} metadata entry should mention {expected_text:?}: {function}"
            );
        }
    }

    for (name, return_type) in [
        ("get$kind", "ImmutableString"),
        ("get$message", "ImmutableString"),
        ("get$io_kind", "Dynamic"),
        ("get$op", "Dynamic"),
        ("get$target", "Dynamic"),
        ("get$process", "Dynamic"),
    ] {
        require_metadata_signature(
            functions,
            name,
            "SysError",
            &[("err", "&mut SysError")],
            return_type,
        );
    }

    require_metadata_signature(
        functions,
        "get$id",
        "Child",
        &[("child", "&mut Child")],
        std::any::type_name::<rhai::INT>(),
    );
    require_metadata_signature(
        functions,
        "try_wait",
        "Child",
        &[("child", "&mut Child")],
        "Dynamic",
    );
    require_metadata_signature(
        functions,
        "wait",
        "Child",
        &[("child", "&mut Child")],
        "Map",
    );
    require_metadata_signature(
        functions,
        "wait",
        "Child",
        &[("child", "&mut Child"), ("seconds", "Dynamic")],
        "Dynamic",
    );
    require_metadata_signature(functions, "kill", "Child", &[("child", "&mut Child")], "");
}

#[cfg(feature = "metadata")]
#[test]
fn test_every_registered_sys_function_has_rendered_comments() {
    use rhai::packages::Package;

    let mut engine = Engine::new_raw();
    SysPackage::new(&SysConfig::default())
        .unwrap()
        .register_into_engine(&mut engine);
    let json = engine.gen_fn_metadata_to_json(false).unwrap();
    let metadata: serde_json::Value = serde_json::from_str(&json).unwrap();
    let functions = metadata["functions"]
        .as_array()
        .expect("public sys metadata functions");
    assert!(
        !functions.is_empty(),
        "registered sys package must export functions"
    );
    for function in functions {
        let name = function["name"].as_str().expect("function name");
        let comments = function["docComments"]
            .as_array()
            .unwrap_or_else(|| panic!("sys {name} has no rendered comments: {function}"));
        assert!(
            comments
                .iter()
                .filter_map(serde_json::Value::as_str)
                .any(|comment| !comment.trim().is_empty()),
            "sys {name} has empty rendered comments: {function}"
        );
    }
}

#[cfg(all(feature = "metadata", feature = "fs", feature = "process"))]
fn require_metadata_signature(
    functions: &[serde_json::Value],
    name: &str,
    receiver: &str,
    expected_params: &[(&str, &str)],
    expected_return: &str,
) {
    let matching = functions
        .iter()
        .filter(|function| function["name"] == name)
        .collect::<Vec<_>>();
    let matching = matching
        .into_iter()
        .filter(|function| {
            function["numParams"].as_u64() == Some(expected_params.len() as u64)
                && function["params"]
                    .as_array()
                    .and_then(|params| params.first())
                    .is_some_and(|param| {
                        param["type"]
                            .as_str()
                            .is_some_and(|typ| typ.contains(receiver))
                    })
        })
        .collect::<Vec<_>>();
    assert_eq!(matching.len(), 1, "expected one {receiver} {name} signature matching {expected_params:?} -> {expected_return}: {matching:?}");
    let function = matching[0];
    let params = function["params"]
        .as_array()
        .unwrap_or_else(|| panic!("{name} metadata omitted parameters: {function}"));
    let actual = params
        .iter()
        .map(|param| {
            (
                param["name"].as_str().unwrap_or_default(),
                param["type"].as_str().unwrap_or_default(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        actual, expected_params,
        "{name} metadata parameter names/types differ: {function}"
    );
    assert_eq!(
        function["numParams"].as_u64(),
        Some(expected_params.len() as u64),
        "{name} numParams disagrees with its metadata parameters: {function}"
    );
    assert_eq!(
        function["returnType"].as_str().unwrap_or_default(),
        expected_return,
        "{name} metadata return type is wrong: {function}"
    );
}

/// Short names such as `run` and `rename` can live in a namespace instead of the global one.
#[cfg(all(feature = "fs", feature = "process", not(feature = "no_index")))]
#[test]
fn package_works_as_a_namespace() {
    use rhai::packages::Package;

    let t = TempDir::new();
    let config = SysConfig::default()
        .fs_root(t.path(), FsAccess::ReadWrite)
        .programs(rhai_stdlib::ProgramPolicy::AllowList(vec![
            "hostname".into()
        ]));
    let mut engine = rhai::Engine::new();
    engine.register_static_module("sys", SysPackage::new(&config).unwrap().as_shared_module());
    let script = r#"
        sys::write_file("a.txt", "hello");
        let file = sys::open_file("a.txt", "r");
        let text = file.read_string();
        let usable = path("a.txt").exists && (sys::cwd() + "a.txt").is_file;
        let kind = "";
        try { sys::read_file("missing"); } catch (e) { kind = e.kind; }
        let child = sys::start("hostname");
        let ok = child.id > 0 && child.wait().success && sys::run("hostname").success;
        text == "hello" && kind == "Io" && usable && ok
    "#;
    assert!(engine.eval::<bool>(script).unwrap());
    assert!(engine
        .compile(r#"read_file("a.txt")"#)
        .and_then(|ast| Ok(engine.run_ast(&ast).is_err()))
        .unwrap());
}

/// Every part is also a package of its own and brings nothing else.
#[cfg(all(feature = "fs", feature = "env", feature = "process"))]
#[test]
fn each_package_works_alone() {
    use rhai::packages::Package;
    use rhai_stdlib::{EnvPackage, FsPackage, ProcessPackage};

    let config = SysConfig::permissive();
    let calls = [r#"cwd()"#, r#"env_vars()"#, r#"run("hostname")"#];
    let packages = [
        FsPackage::new(&config).unwrap().as_shared_module(),
        EnvPackage::new(&config).unwrap().as_shared_module(),
        ProcessPackage::new(&config).unwrap().as_shared_module(),
    ];
    for (n, package) in packages.into_iter().enumerate() {
        let mut engine = Engine::new();
        engine.register_global_module(package);
        for (m, call) in calls.into_iter().enumerate() {
            assert_eq!(engine.run(call).is_ok(), n == m, "package {n}: {call}");
        }
    }
}
