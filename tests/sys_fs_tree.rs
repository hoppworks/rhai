#![cfg(feature = "sys")]
//! Temporary files and directories, and recursive listing.

mod sys_support;

use rhai::packages::sys::{FsAccess, SysConfig};
use rhai::{Engine, Scope};
use sys_support::{engine, err_kind, TempDir};

fn with_access(access: FsAccess) -> (TempDir, Engine) {
    let t = TempDir::new();
    let e = engine(SysConfig::default().fs_root(t.path(), access));
    (t, e)
}

fn entries(t: &TempDir) -> usize {
    std::fs::read_dir(t.path()).unwrap().count()
}

#[test]
fn test_temp_entries_live_as_long_as_their_handle() {
    let (t, e) = with_access(FsAccess::ReadWriteDelete);
    let mut scope = Scope::new();
    e.run_with_scope(
        &mut scope,
        r#"
            let file = temp_file();
            write_file(file.path, "draft");
            let copy = file;
            file = ();
            let dir = temp_dir();
            create_dir(dir.path + "/sub");
            write_file(dir.path + "/sub/part.txt", "data");
        "#,
    )
    .unwrap();
    assert_eq!(entries(&t), 2);
    let file = e.eval_with_scope::<String>(&mut scope, "copy.path").unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"draft");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = e.eval_with_scope::<String>(&mut scope, "dir.path").unwrap();
        let mode = |path: &str| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&file), mode(&dir)), (0o600, 0o700));
    }

    drop(scope);
    assert_eq!(entries(&t), 0);

    // An error also drops the handle.
    let _ = e.run(r#"let dir = temp_dir(); throw "stop";"#).unwrap_err();
    assert_eq!(entries(&t), 0);
}

#[test]
fn test_temp_keep_and_remove() {
    let (t, e) = with_access(FsAccess::ReadWriteDelete);
    t.write("sub/other.txt", "");
    let kept = e.eval::<String>(r#"let f = temp_file("sub"); write_file(f.path, "result"); f.keep()"#).unwrap();
    assert_eq!(std::fs::read(&kept).unwrap(), b"result");
    assert_eq!(std::path::Path::new(&kept).parent().unwrap().file_name().unwrap(), "sub");

    assert!(!e.eval::<bool>(r#"let d = temp_dir(); d.remove(); d.remove(); exists(d.path)"#).unwrap());
    assert_eq!(err_kind(&e, r#"temp_file("missing")"#), "Io");
}

#[test]
fn test_temp_entries_need_the_matching_grant() {
    let e = engine(SysConfig::default());
    assert_eq!(err_kind(&e, "temp_file()"), "Denied");
    assert_eq!(err_kind(&e, "temp_dir()"), "Denied");

    let (t, e) = with_access(FsAccess::Read);
    assert_eq!(err_kind(&e, "temp_file()"), "Denied");
    assert_eq!(entries(&t), 0);

    // Cleanup deletes recursively, which `ReadWrite` does not include.
    let (t, e) = with_access(FsAccess::ReadWrite);
    e.run("temp_file()").unwrap();
    assert_eq!(err_kind(&e, "temp_dir()"), "Denied");
    assert_eq!(err_kind(&e, r#"temp_file("..")"#), "Denied");
    assert_eq!(entries(&t), 0);
}

#[test]
fn test_temp_entries_in_unrestricted_mode() {
    let e = engine(SysConfig::permissive());
    let mut scope = Scope::new();
    let path = e.eval_with_scope::<String>(&mut scope, "let d = temp_dir(); d.path").unwrap();
    assert!(std::path::Path::new(&path).starts_with(std::env::temp_dir()));
    assert!(std::path::Path::new(&path).is_dir());
    drop(scope);
    assert!(!std::path::Path::new(&path).exists());
}

#[cfg(unix)]
#[test]
fn test_temp_cleanup_and_creation_do_not_follow_links_out() {
    use std::os::unix::fs::symlink;
    let outside = TempDir::new();
    outside.write("precious.txt", "keep");
    let (t, e) = with_access(FsAccess::ReadWriteDelete);
    symlink(outside.path(), t.path().join("out")).unwrap();
    assert_eq!(err_kind(&e, r#"temp_file("out")"#), "Denied");

    // One link inside the temporary directory, and one in its place.
    let mut scope = Scope::new();
    let inner = e.eval_with_scope::<String>(&mut scope, "let a = temp_dir(); a.path").unwrap();
    symlink(outside.path(), format!("{inner}/link")).unwrap();
    let replaced = e.eval_with_scope::<String>(&mut scope, "let b = temp_dir(); b.path").unwrap();
    std::fs::remove_dir(&replaced).unwrap();
    symlink(outside.path(), &replaced).unwrap();
    drop(scope);

    assert!(!std::path::Path::new(&inner).exists());
    assert_eq!(outside.read("precious.txt"), b"keep");
    assert_eq!(entries(&outside), 1);
}

#[cfg(not(feature = "no_index"))]
mod walk {
    use super::*;

    fn walk(e: &Engine, script: &str) -> Vec<String> {
        e.eval::<rhai::Array>(script).unwrap().into_iter().map(|d| d.into_string().unwrap()).collect()
    }

    fn sample(t: &TempDir) {
        t.write("b/c/deep.txt", "");
        t.write("b/x.txt", "");
        t.write("a.txt", "");
        t.write("b.txt", "");
    }

    #[test]
    fn test_walk_dir_order_and_depth() {
        let (t, e) = with_access(FsAccess::Read);
        sample(&t);
        let all = ["a.txt", "b", "b/c", "b/c/deep.txt", "b/x.txt", "b.txt"];
        assert_eq!(walk(&e, r#"walk_dir(".")"#), all);
        assert_eq!(walk(&e, r#"walk_dir("b")"#), ["c", "c/deep.txt", "x.txt"]);
        assert_eq!(walk(&e, r#"walk_dir(".", 1)"#), ["a.txt", "b", "b.txt"]);
        assert_eq!(walk(&e, r#"walk_dir(".", 2)"#), ["a.txt", "b", "b/c", "b/x.txt", "b.txt"]);
        assert_eq!(err_kind(&e, r#"walk_dir(".", 0)"#), "InvalidInput");
        assert_eq!(err_kind(&e, r#"walk_dir("a.txt")"#), "Io");

        let e = engine(SysConfig::permissive());
        assert_eq!(walk(&e, &format!(r#"walk_dir("{}")"#, t.as_script_path())), all);
    }

    #[test]
    fn test_walk_dir_is_denied_outside_the_grants() {
        assert_eq!(err_kind(&engine(SysConfig::default()), r#"walk_dir(".")"#), "Denied");
        let (_t, e) = with_access(FsAccess::Read);
        assert_eq!(err_kind(&e, r#"walk_dir("..")"#), "Denied");
    }

    #[test]
    fn test_walk_dir_limit_counts_the_whole_tree() {
        let t = TempDir::new();
        sample(&t);
        let with_limit = |limit| engine(SysConfig::default().fs_root(t.path(), FsAccess::Read).max_walk_entries(limit));
        assert_eq!(walk(&with_limit(6), r#"walk_dir(".")"#).len(), 6);
        assert_eq!(err_kind(&with_limit(5), r#"walk_dir(".")"#), "OutputLimit");

        #[cfg(not(feature = "unchecked"))]
        {
            let mut e = with_limit(6);
            e.set_max_array_size(5);
            assert_eq!(err_kind(&e, r#"walk_dir(".")"#), "OutputLimit");
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_walk_dir_lists_links_without_following() {
        use std::os::unix::fs::symlink;
        let outside = TempDir::new();
        outside.write("secret.txt", "");
        let (t, e) = with_access(FsAccess::Read);
        t.write("d/f.txt", "");
        symlink("..", t.path().join("d/loop")).unwrap();
        symlink(outside.path(), t.path().join("out")).unwrap();

        assert_eq!(walk(&e, r#"walk_dir(".")"#), ["d", "d/f.txt", "d/loop", "out"]);
        assert_eq!(err_kind(&e, r#"walk_dir("out")"#), "Denied");

        let e = engine(SysConfig::permissive());
        assert_eq!(walk(&e, &format!(r#"walk_dir("{}")"#, t.as_script_path())).len(), 4);
    }
}
