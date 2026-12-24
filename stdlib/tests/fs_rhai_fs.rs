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
        r#"path("sub").is_relative && !path("sub").is_absolute && cwd().is_absolute && !cwd().is_relative"#,
        r#"(path("sub") + "a.txt").is_file && (path("sub") + path("a.txt")).is_file && (cwd() + "sub").is_dir"#,
        r#"let p = path("sub"); p += path("a.txt"); let q = path("sub"); q.push(path("a.txt")); p.is_file && q.is_file"#,
        r#"path("sub/../sub/a.txt").canonicalize().to_string() == (cwd().canonicalize() + "sub" + "a.txt").to_string()"#,
        r#"const P = path("sub"); P.is_dir && P.to_string() == "sub" && `${P}` == "sub""#,
        r#"read_file(path("sub") + "a.txt") == "a" && open_file(path("sub") + "a.txt", "r").read_string() == "a""#,
    ] {
        assert!(e.eval::<bool>(script).unwrap(), "{script}");
    }
    // Paths compare like the text they print as.
    for script in [
        r#"let p = path("a/b"); p == path("a/b") && p == "a/b" && "a/b" == p && p == path("a") + "b""#,
        r#"let p = path("a/b"); !(p != path("a/b")) && !(p != "a/b") && !("a/b" != p)"#,
        r#"let p = path("a/b"); p != path("a") && p != "a" && "a" != p && !(p == path("a")) && !(p == "a") && !("a" == p)"#,
        r#"path("a/b.txt").file_name == "b.txt" && path("a/..").file_name.len == 0"#,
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
    // Only the file changes, not the handle.
    let constant = r#"const F = open_file("f"); F.write("abc"); F.seek(1); F.set_file_len(2); F.position() + F.bytes()"#;
    assert_eq!(e.eval::<INT>(constant).unwrap(), 3);
    t.write("f", "keep");
    assert_eq!(
        err_kind(&e, r#"open_file("f").set_file_len(-1)"#),
        "InvalidInput"
    );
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
    // Entries can be told apart by name.
    e.run(r#"for p in open_dir("d") { if p != "d/a" { rename(p, path("") + p.file_name); } }"#)
        .unwrap();
    assert_eq!(
        (t.read("d/a"), t.read("b")),
        (b"a".to_vec(), b"bbbb".to_vec())
    );
}

#[cfg(not(any(feature = "no_index", feature = "unchecked")))]
#[test]
fn listing_a_directory_respects_the_limit_of_the_engine() {
    let (t, mut e) = rw();
    for name in ["a", "b", "c"] {
        t.write(name, "");
    }
    e.set_max_array_size(3);
    assert_eq!(e.eval::<INT>(r#"open_dir("").len()"#).unwrap(), 3);
    t.write("d", "");
    let error = e.run(r#"open_dir("")"#).unwrap_err();
    assert!(error.to_string().contains("too large"), "{error}");
}

/// Otherwise the optimizer would write to the file while it compiles the script.
#[test]
fn compiling_a_script_does_not_use_its_files() {
    let (t, mut e) = rw();
    t.write("f", "keep");
    let mut scope = rhai::Scope::new();
    let file = e.eval::<rhai::Dynamic>(r#"open_file("f")"#).unwrap();
    scope.push_constant_dynamic("F", file);
    e.set_optimization_level(rhai::OptimizationLevel::Full);
    let script = r#"if false { truncate_file(F); } write(F, "x"); truncate_file(F); bytes(F)"#;
    let ast = e.compile_with_scope(&scope, script).unwrap();
    assert_eq!(t.read("f"), b"keep");
    assert_eq!(e.eval_ast_with_scope::<INT>(&mut scope, &ast).unwrap(), 0);
}

#[test]
fn open_files_are_limited() {
    let t = TempDir::new();
    t.write("f", "x");
    let e = engine(
        SysConfig::default()
            .fs_root(t.path(), FsAccess::ReadWrite)
            .max_open_files(2),
    );
    assert_eq!(
        err_kind(
            &e,
            r#"let a = open_file("f", "r"); let b = open_file("f", "r"); open_file("new")"#
        ),
        "ResourceLimit"
    );
    assert!(!t.exists("new"));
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
            // Nothing needs to be opened to find out where it is.
            let script = format!(r#"path("{base}/{name}").canonicalize().to_string()"#);
            assert!(
                e.eval::<String>(&script).unwrap().ends_with("pipe"),
                "{script}"
            );
        }
    }
    // A device has no end, so reading it takes as long as the limits allow.
    let devices = engine(SysConfig::default().fs_root("/dev", FsAccess::Read));
    let error = sys_err(&devices, r#"read_file("zero")"#).to_string();
    assert!(error.contains("it is a pipe, device or socket"), "{error}");
}

/// Another program, such as a file server, may have a lease on a file. It gives the lease back when
/// somebody else opens the file, and the script waits for that.
#[cfg(target_os = "linux")]
#[test]
fn a_file_with_a_lease_can_be_opened() {
    use std::os::unix::io::AsRawFd;

    let (t, e) = rw();
    t.write("f", "x");
    let holder = std::fs::File::open(t.path().join("f")).unwrap();
    // SAFETY: these calls touch no memory. The signal tells that somebody opens the file.
    let lease = |kind: libc::c_int| unsafe {
        libc::signal(libc::SIGIO, libc::SIG_IGN);
        libc::fcntl(holder.as_raw_fd(), libc::F_SETLEASE, kind)
    };
    // A program that another test is starting may still have the file open for a moment.
    let started = std::time::Instant::now();
    while lease(libc::F_RDLCK) != 0 {
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
    }
    std::thread::scope(|threads| {
        threads.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            assert_eq!(lease(libc::F_UNLCK), 0);
        });
        e.run(r#"write_file("f", "y")"#).unwrap();
    });
    assert_eq!(t.read("f"), b"y");
}

/// One script opens a file while another one keeps putting a pipe in its place.
#[cfg(all(unix, feature = "sync"))]
#[test]
fn a_pipe_that_replaces_a_file_does_not_block() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    let (t, e) = rw();
    t.write("f", "x");
    let pipe = t.path().join("pipe");
    let made = std::process::Command::new("mkfifo").arg(pipe).status();
    assert!(made.unwrap().success());
    let e = Arc::new(e);
    let done = Arc::new(AtomicBool::new(false));
    let opening = std::thread::spawn({
        let (e, done) = (e.clone(), done.clone());
        move || {
            while !done.load(Ordering::Relaxed) {
                let _ = e.run(r#"read_file("f")"#);
                let _ = e.run(r#"open_file("f", "a")"#);
            }
        }
    });
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(1) {
        e.run(r#"rename("f", "g"); rename("pipe", "f"); rename("f", "pipe"); rename("g", "f")"#)
            .unwrap();
    }
    done.store(true, Ordering::Relaxed);
    while !opening.is_finished() {
        assert!(started.elapsed() < Duration::from_secs(20), "it waits");
        std::thread::sleep(Duration::from_millis(10));
    }
}
