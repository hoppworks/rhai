//! A granted directory inside another one keeps its own, narrower access.
#![cfg(feature = "fs")]

use rhai::Engine;
use rhai_stdlib::{FsAccess, SysConfig};

mod support;
use support::{engine, err_kind, TempDir};

/// `data` can be changed freely, `data/a/secret` only read.
fn fixture() -> (TempDir, Engine) {
    let t = TempDir::new();
    t.write("a/secret/s.txt", "original");
    t.write("a/secret/sub/deep.txt", "deep");
    t.write("a/free.txt", "free");
    t.write("b/other.txt", "other");
    let config = SysConfig::default()
        .fs_root(t.path(), FsAccess::ReadWriteDelete)
        .fs_root(t.path().join("a/secret"), FsAccess::Read);
    let e = engine(config);
    (t, e)
}

fn assert_untouched(t: &TempDir, script: &str) {
    assert_eq!(t.read("a/secret/s.txt"), b"original", "{script}");
    assert_eq!(t.read("a/secret/sub/deep.txt"), b"deep", "{script}");
    assert_eq!(
        std::fs::read_dir(t.path().join("a/secret"))
            .unwrap()
            .count(),
        2,
        "{script}"
    );
}

fn assert_denied(t: &TempDir, e: &Engine, script: &str) {
    assert_eq!(err_kind(e, script), "Denied", "{script}");
    assert_untouched(t, script);
}

#[test]
fn every_operation_respects_the_inner_directory() {
    let (t, e) = fixture();
    let absolute = t.as_script_path();
    for dir in [
        "a/secret".to_string(),
        "b/../a/secret".into(),
        "./a/./secret/sub/..".into(),
        format!("{absolute}/a/secret"),
        format!("{absolute}/b/../a/secret"),
    ] {
        for script in [
            format!(r#"write_file("{dir}/s.txt", "x")"#),
            format!(r#"write_file("{dir}/new.txt", "x")"#),
            format!(r#"append_file("{dir}/s.txt", "x")"#),
            format!(r#"open_file("{dir}/s.txt")"#),
            format!(r#"open_file("{dir}/s.txt", "w")"#),
            format!(r#"open_file("{dir}/new.txt", "wx")"#),
            format!(r#"copy_file("a/free.txt", "{dir}/s.txt")"#),
            format!(r#"rename("a/free.txt", "{dir}/s.txt")"#),
            format!(r#"rename("{dir}/s.txt", "stolen.txt")"#),
            format!(r#"rename("{dir}", "moved")"#),
            format!(r#"create_dir("{dir}/new")"#),
            format!(r#"create_dir("{dir}/new/dir")"#),
            format!(r#"remove_file("{dir}/s.txt")"#),
            format!(r#"remove_dir("{dir}/sub")"#),
            format!(r#"remove_dir_all("{dir}/sub")"#),
            format!(r#"remove_dir_all("{dir}")"#),
        ] {
            assert_denied(&t, &e, &script);
        }
        assert_eq!(
            e.eval::<String>(&format!(r#"read_file("{dir}/s.txt")"#))
                .unwrap(),
            "original"
        );
    }
}

#[test]
fn a_directory_above_the_inner_one_cannot_be_moved_or_removed() {
    let (t, e) = fixture();
    for script in [
        r#"rename("a", "z")"#,
        r#"rename("b", "a")"#,
        r#"remove_dir_all("a")"#,
        r#"remove_dir_all(".")"#,
    ] {
        assert_denied(&t, &e, script);
    }
}

#[test]
fn the_rest_of_the_outer_directory_stays_usable() {
    let (t, e) = fixture();
    e.run(
        r#"
            write_file("a/free.txt", "changed");
            copy_file("a/secret/s.txt", "copy.txt");
            create_dir("c/d");
            write_file("c/d/../e.txt", "e");
            rename("c", "a/c");
            rename("a/c/e.txt", "e.txt");
            remove_dir_all("a/c");
            remove_file("b/other.txt");
            remove_dir("b");
        "#,
    )
    .unwrap();
    assert_eq!(t.read("a/free.txt"), b"changed");
    assert_eq!(t.read("copy.txt"), b"original");
    assert_eq!(t.read("e.txt"), b"e");
    assert!(!t.exists("b") && !t.exists("a/c"));
    assert_eq!(std::fs::read_dir(t.path().join("a")).unwrap().count(), 2);
    assert_eq!(err_kind(&e, r#"write_file("missing/../x.txt", "x")"#), "Io");
    assert_eq!(
        err_kind(&e, r#"write_file("a/../../x.txt", "x")"#),
        "Denied"
    );
}

#[test]
fn deeper_grants_alternate() {
    let t = TempDir::new();
    t.write("ro/rw/f.txt", "f");
    let config = SysConfig::default()
        .fs_root(t.path(), FsAccess::ReadWrite)
        .fs_root(t.path().join("ro"), FsAccess::Read)
        .fs_root(t.path().join("ro/rw"), FsAccess::ReadWrite);
    let e = engine(config);
    e.run(r#"write_file("ro/rw/f.txt", "changed")"#).unwrap();
    assert_eq!(t.read("ro/rw/f.txt"), b"changed");
    assert_eq!(
        err_kind(&e, r#"write_file("ro/rw/../g.txt", "x")"#),
        "Denied"
    );
}

// Windows and usually macOS ignore case, so another spelling leads to the same directory.
#[test]
fn another_spelling_of_the_name_makes_no_difference() {
    let (t, e) = fixture();
    if t.exists("A/SECRET/s.txt") {
        assert_denied(&t, &e, r#"write_file("A/SECRET/s.txt", "x")"#);
        assert_denied(&t, &e, r#"rename("A", "z")"#);
        assert_denied(&t, &e, r#"remove_dir_all("a/Secret")"#);
    }
}

#[cfg(unix)]
#[test]
fn symbolic_links_do_not_lead_around_the_inner_grant() {
    use std::os::unix::fs::symlink;
    let (t, e) = fixture();
    symlink("a/secret", t.path().join("dir")).unwrap();
    symlink("dir", t.path().join("chain")).unwrap();
    symlink("../a/secret/s.txt", t.path().join("b/file")).unwrap();
    symlink("a/secret/new.txt", t.path().join("dangling")).unwrap();
    symlink("a", t.path().join("parent")).unwrap();
    symlink("loop", t.path().join("loop")).unwrap();
    for script in [
        r#"write_file("dir/s.txt", "x")"#,
        r#"write_file("chain/s.txt", "x")"#,
        r#"write_file("b/file", "x")"#,
        r#"append_file("b/file", "x")"#,
        r#"copy_file("a/free.txt", "b/file")"#,
        r#"write_file("dangling", "x")"#,
        r#"write_file("dir/sub/../s.txt", "x")"#,
        r#"remove_dir_all("chain/sub")"#,
        r#"rename("dir/s.txt", "stolen")"#,
        r#"rename("parent/secret", "stolen")"#,
        r#"create_dir("chain/x/y")"#,
    ] {
        assert_denied(&t, &e, script);
    }
    assert_eq!(err_kind(&e, r#"write_file("loop", "x")"#), "Io");
    // The links themselves belong to the outer directory.
    e.run(r#"rename("dir", "renamed"); remove_file("renamed"); remove_file("b/file");"#)
        .unwrap();
    assert_untouched(&t, "links");
}

/// Two scripts at once: one writes to a path, the other one keeps exchanging what it leads to.
#[cfg(all(unix, feature = "sync"))]
#[test]
fn another_script_cannot_exchange_a_checked_path() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let (t, e) = fixture();
    std::os::unix::fs::symlink("a/secret", t.path().join("link")).unwrap();
    let done = AtomicBool::new(false);
    std::thread::scope(|threads| {
        threads.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                e.run(
                    r#"
                        rename("b", "aside"); rename("link", "b");
                        rename("b", "link"); rename("aside", "b");
                    "#,
                )
                .unwrap();
            }
        });
        let started = std::time::Instant::now();
        while started.elapsed() < std::time::Duration::from_secs(1) {
            let _ = e.run(r#"write_file("b/s.txt", "x")"#);
            let _ = e.run(r#"copy_file("a/free.txt", "b/s.txt")"#);
            let _ = e.run(r#"open_file("b/s.txt", "w").write("x")"#);
            let _ = e.run(r#"remove_dir_all("b/sub")"#);
        }
        done.store(true, Ordering::Relaxed);
    });
    assert_untouched(&t, "exchanged");
}
