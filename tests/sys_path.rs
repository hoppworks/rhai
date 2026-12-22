#![cfg(feature = "sys")]
//! Path functions. They work on strings only, so the default policy, which denies everything, is enough.

mod sys_support;

use rhai::packages::sys::{FsAccess, SysConfig, SysError};
use sys_support::{engine, sys_err, TempDir};

#[test]
fn test_path_parts() {
    let e = engine(SysConfig::default());
    // path, parent_path, file_name, file_stem, extension
    for (path, parent, name, stem, extension) in [
        ("a/b.tar.gz", Some("a"), Some("b.tar.gz"), Some("b.tar"), Some("gz")),
        ("a/b/", Some("a"), Some("b"), Some("b"), None),
        ("name", Some(""), Some("name"), Some("name"), None),
        (".profile", Some(""), Some(".profile"), Some(".profile"), None),
        ("ä/ü.é", Some("ä"), Some("ü.é"), Some("ü"), Some("é")),
        ("a/..", Some("a"), None, None, None),
        ("/", None, None, None, None),
        ("", None, None, None, None),
    ] {
        for (function, expected) in [("parent_path", parent), ("file_name", name), ("file_stem", stem), ("extension", extension)] {
            let value = e.eval::<rhai::Dynamic>(&format!("{function}({path:?})")).unwrap();
            let actual = if value.is_unit() { None } else { Some(value.into_string().unwrap()) };
            assert_eq!(actual.as_deref(), expected, "{function}({path:?})");
        }
    }
}

#[test]
fn test_path_join() {
    let e = engine(SysConfig::default());
    let sep = std::path::MAIN_SEPARATOR;
    for (script, expected) in [
        (r#"join_path("a", "b.txt")"#, format!("a{sep}b.txt")),
        (r#"join_path("a/", "b.txt")"#, "a/b.txt".to_string()),
        (r#"join_path("", "b.txt")"#, "b.txt".to_string()),
        (r#"join_path("a", "/b")"#, "/b".to_string()),
        // `..` stays: removing it could name another file when `a` is a symbolic link.
        (r#""a".join_path("../b")"#, format!("a{sep}../b")),
    ] {
        assert_eq!(e.eval::<String>(script).unwrap(), expected, "{script}");
    }
}

#[test]
fn test_path_with_extension() {
    let e = engine(SysConfig::default());
    for (script, expected) in [
        (r#"with_extension("b.tar.gz", "zip")"#, "b.tar.zip"),
        (r#"with_extension("b", "txt")"#, "b.txt"),
        (r#"with_extension("b.txt", "")"#, "b"),
        (r#"with_extension("..", "txt")"#, ".."),
    ] {
        assert_eq!(e.eval::<String>(script).unwrap(), expected, "{script}");
    }
    let error = sys_err(&e, r#"with_extension("b.txt", "x/y")"#);
    assert!(matches!(error, SysError::Io { kind: std::io::ErrorKind::InvalidInput, .. }), "{error:?}");
}

#[test]
fn test_path_is_absolute() {
    let e = engine(SysConfig::default());
    assert!(!e.eval::<bool>(r#"is_absolute("a/b")"#).unwrap());
    assert_eq!(e.eval::<bool>(r#"is_absolute("/a")"#).unwrap(), cfg!(unix));
    assert_eq!(e.eval::<bool>(r#"is_absolute("C:/a")"#).unwrap(), cfg!(windows));
}

#[cfg(windows)]
#[test]
fn test_path_windows_separators_and_prefixes() {
    let e = engine(SysConfig::default());
    for (script, expected) in [(r"file_name(`C:\a\b.txt`)", "b.txt"), (r"parent_path(`C:\a`)", r"C:\"), (r"join_path(`C:\a`, `D:\b`)", r"D:\b"), (r"join_path(`C:\a`, `\b`)", r"C:\b")] {
        assert_eq!(e.eval::<String>(script).unwrap(), expected, "{script}");
    }
    assert!(e.eval::<bool>(r"parent_path(`C:\`) == ()").unwrap());
}

// Results are accepted by the filesystem functions, including the empty parent of a bare name.
#[test]
fn test_path_results_work_with_files() {
    let root = TempDir::new();
    let e = engine(SysConfig::default().fs_root(root.path(), FsAccess::ReadWrite));
    e.run(
        r#"
            let file = join_path("out", "a.txt");
            create_dir_all(parent_path(file));
            write_file(file, "x");
            create_dir_all(parent_path("b.txt"));
            if !exists(parent_path("b.txt")) { throw "empty parent"; }
        "#,
    )
    .unwrap();
    assert_eq!(root.read("out/a.txt"), b"x");
}
