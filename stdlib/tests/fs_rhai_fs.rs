//! Functions shared with `rhai-fs` behave the same, and the limits that `sys` adds.
#![cfg(feature = "fs")]

mod support;

use rhai::{Engine, INT};
use rhai_stdlib::{FsAccess, SysConfig};
#[cfg(unix)]
use support::sys_err;
use support::{engine, err_kind, TempDir};

fn rw() -> (TempDir, Engine) {
    let t = TempDir::new();
    let e = engine(SysConfig::default().fs_root(t.path(), FsAccess::ReadWrite));
    (t, e)
}

#[test]
fn path_values() {
    let (t, e) = rw();
    t.write("sub/a.txt", "a");
    for script in [
        r#"path("sub/a.txt").exists && path("sub/a.txt").is_file && !path("sub/a.txt").is_dir"#,
        r#"path("sub").is_dir && !path("missing").exists && !path("missing").is_symlink"#,
        r#"path("sub").is_relative && !path("sub").is_absolute && cwd().is_absolute"#,
        r#"(path("sub") + "a.txt").is_file && (path("sub") + path("a.txt")).is_file && (cwd() + "sub").is_dir"#,
        r#"let p = path("sub"); p += path("a.txt"); let q = path("sub"); q.push(path("a.txt")); p.is_file && q.is_file"#,
        r#"path("sub/../sub/a.txt").canonicalize().to_string() == (cwd().canonicalize() + "sub" + "a.txt").to_string()"#,
        r#"const P = path("sub"); P.is_dir && P.to_string() == "sub" && `${P}` == "sub""#,
        r#"read_file(path("sub") + "a.txt") == "a" && open_file(path("sub") + "a.txt", "r").read_string() == "a""#,
    ] {
        assert!(e.eval::<bool>(script).unwrap(), "{script}");
    }
    assert_eq!(err_kind(&e, r#"path("missing").canonicalize()"#), "Io");
    assert_eq!(err_kind(&e, r#"path("..").exists"#), "Denied");
    assert_eq!(err_kind(&e, r#"path("..").canonicalize()"#), "Denied");
    assert_eq!(err_kind(&e, "read_file(42)"), "InvalidInput");
}

#[test]
fn current_directory_needs_a_grant() {
    assert_eq!(err_kind(&engine(SysConfig::default()), "cwd()"), "Denied");
    let e = engine(SysConfig::default().fs_unrestricted(FsAccess::Read));
    assert_eq!(
        e.eval::<std::path::PathBuf>("cwd()").unwrap(),
        std::env::current_dir().unwrap()
    );
}

#[test]
fn file_size_and_position() {
    let (t, e) = rw();
    t.write("f", "123456");
    // Writing keeps what follows, also in mode `w`.
    assert_eq!(
        e.eval::<INT>(r#"let f = open_file("f", "w"); f.write("ab"); f.seek(4)"#)
            .unwrap(),
        4
    );
    assert_eq!(t.read("f"), b"ab3456");
    assert_eq!(e.eval::<INT>(r#"open_file("f").bytes()"#).unwrap(), 6);
    assert_eq!(
        e.eval::<INT>(r#"open_file("f").set_file_len(3)"#).unwrap(),
        3
    );
    assert_eq!(t.read("f"), b"ab3");
    assert_eq!(
        e.eval::<INT>(r#"open_file("f").truncate_file()"#).unwrap(),
        0
    );
    assert_eq!(t.read("f"), b"");
    t.write("f", "keep");
    assert_eq!(err_kind(&e, r#"open_file("f", "r").truncate_file()"#), "Io");
    assert_eq!(t.read("f"), b"keep");
}

#[cfg(not(feature = "no_index"))]
#[test]
fn blobs_and_directories() {
    let (t, e) = rw();
    t.write("d/b", "bbbb");
    t.write("d/a", "a");
    assert_eq!(
        e.eval::<INT>(r#"let b = blob(3); b.read_from_file(open_file("d/b", "r")) + b[2]"#)
            .unwrap(),
        3 + INT::from(b'b')
    );
    assert_eq!(
        e.eval::<INT>(r#"let b = blob(2, 0x41); b.write_to_file(open_file("new"))"#)
            .unwrap(),
        2
    );
    assert_eq!(t.read("new"), b"AA");
    assert_eq!(
        e.eval::<String>(r#"let s = ""; for p in open_dir("d") { s += read_file(p); } s"#)
            .unwrap(),
        "abbbb"
    );
}

#[test]
fn open_files_are_limited() {
    let t = TempDir::new();
    t.write("f", "x");
    let e = engine(
        SysConfig::default()
            .fs_root(t.path(), FsAccess::Read)
            .max_open_files(2),
    );
    assert_eq!(
        err_kind(
            &e,
            r#"let a = open_file("f", "r"); let b = open_file("f", "r"); open_file("f", "r")"#
        ),
        "ResourceLimit"
    );
    // Copies share one file, a dropped or failed one frees its place, and whole-file reads take none.
    e.run(
        r#"
            for i in 0..10 { open_file("f", "r"); }
            for i in 0..10 { try { open_file("missing", "r"); } catch {} }
            let a = open_file("f", "r");
            let copy = a;
            let b = open_file("f", "r");
            read_file("f");
        "#,
    )
    .unwrap();
}

#[cfg(unix)]
#[test]
fn named_pipes_are_refused_instead_of_waiting() {
    let t = TempDir::new();
    t.write("f", "x");
    assert!(std::process::Command::new("mkfifo")
        .arg(t.path().join("pipe"))
        .status()
        .unwrap()
        .success());
    std::os::unix::fs::symlink("pipe", t.path().join("link")).unwrap();
    let base = t.as_script_path();
    let confined = engine(SysConfig::default().fs_root(t.path(), FsAccess::ReadWrite));
    for e in [confined, engine(SysConfig::permissive())] {
        for name in ["pipe", "link"] {
            for script in [
                format!(r#"read_file("{base}/{name}")"#),
                format!(r#"write_file("{base}/{name}", "x")"#),
                format!(r#"append_file("{base}/{name}", "x")"#),
                format!(r#"open_file("{base}/{name}", "r")"#),
                format!(r#"open_file("{base}/{name}", "w")"#),
                format!(r#"copy_file("{base}/{name}", "{base}/copy")"#),
                format!(r#"copy_file("{base}/f", "{base}/{name}")"#),
            ] {
                let error = sys_err(&e, &script).to_string();
                assert!(
                    error.contains("it is a pipe, device or socket"),
                    "{script}: {error}"
                );
            }
        }
    }
}
