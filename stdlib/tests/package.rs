//! All packages together.
#![cfg(any(feature = "fs", feature = "env", feature = "process"))]
#![allow(unused_imports)]

mod support;

use rhai::Engine;
use rhai_stdlib::{FsAccess, SysConfig, SysPackage};
use support::{engine, TempDir};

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
        try { sys::read_file("missing"); } catch (e) { if `${e}` == e.message { kind = e.kind; } }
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
    let failing = [r#"read_file("/missing")"#, "()", r#"run("/missing")"#];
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
        // Scripts can also look at the errors of the package.
        let script = format!(
            r#"let kind = "Io"; try {{ {}; }} catch (e) {{ kind = e.kind; }} kind"#,
            failing[n]
        );
        assert_eq!(engine.eval::<String>(&script).unwrap(), "Io", "package {n}");
    }
}

#[cfg(all(feature = "fs", feature = "net"))]
#[test]
fn files_and_connections_work_in_one_engine() {
    use rhai::packages::Package;
    use rhai_stdlib::{NetConfig, NetPackage};

    let t = TempDir::new();
    let mut engine = engine(SysConfig::default().fs_root(t.path(), FsAccess::ReadWrite));
    NetPackage::new(&NetConfig::default())
        .unwrap()
        .register_into_engine(&mut engine);
    let kinds = engine.eval::<String>(
        r#"
            write_file("a.txt", "hello");
            let kinds = read_file("a.txt");
            try { read_file("missing"); } catch (e) { kinds += " " + e.kind + " " + e.io_kind; }
            try { connect("127.0.0.1", 9); } catch (e) { kinds += " " + e.kind + " " + e.op; }
            kinds
        "#,
    );
    assert_eq!(kinds.unwrap(), "hello Io NotFound Denied connect");
}
