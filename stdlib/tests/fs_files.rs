//! Filesystem functions.
#![cfg(feature = "fs")]

mod support;

use rhai::{Engine, Map, INT};
use rhai_stdlib::{FsAccess, SysConfig, SysError};
#[cfg(unix)]
use support::run_env_fixture;
use support::{engine, err_kind, sys_err, TempDir};

fn rw() -> (TempDir, Engine) {
    let t = TempDir::new();
    let e = engine(SysConfig::default().fs_root(t.path(), FsAccess::ReadWriteDelete));
    (t, e)
}

#[test]
fn test_open_file_default_preserves_contents_and_shares_cursor() {
    let (t, e) = rw();
    t.write("existing.txt", "original payload");

    let result = e
        .eval::<Map>(
            r#"
                let file = open_file("existing.txt");
                let clone = file;
                file.seek(-1);
                let at_zero = clone.position();
                file.seek(9);
                let written = clone.write("XY");
                let final_position = file.position();
                #{ at_zero: at_zero, written: written, final_position: final_position }
            "#,
        )
        .unwrap();

    assert_eq!(result["at_zero"].as_int().unwrap(), 0);
    assert_eq!(result["written"].as_int().unwrap(), 2);
    assert_eq!(result["final_position"].as_int().unwrap(), 11);
    let actual = t.read("existing.txt");
    let expected = b"original XYyload".as_slice();
    assert_eq!(actual, expected);

    let reopened_count = e
        .eval::<INT>(r#"let file = open_file("existing.txt", "r+"); file.seek(0); file.write("O")"#)
        .unwrap();
    assert_eq!(reopened_count, 1);
    assert_eq!(t.read("existing.txt"), b"Original XYyload");

    e.run(r#"let file = open_file("created.txt"); file.write("created")"#)
        .unwrap();
    assert_eq!(t.read("created.txt"), b"created");
}

/// What each mode does with a file that contains `base`, and with one that does not exist: the
/// content after writing `+`, or `None` if that fails.
#[test]
fn file_modes() {
    let (t, e) = rw();
    for (mode, readable, existing, missing) in [
        ("r", true, None, None),
        ("r+", true, Some("+ase"), None),
        ("w", false, Some("+ase"), Some("+")),
        ("w+", true, Some("+ase"), Some("+")),
        ("a", false, Some("base+"), Some("+")),
        ("a+", true, Some("base+"), Some("+")),
        ("wx", false, None, Some("+")),
        ("ax", false, None, Some("+")),
        ("ax+", true, None, Some("+")),
    ] {
        let write = format!(r#"open_file("f", "{mode}").write("+")"#);
        for (before, after) in [(Some("base"), existing), (None, missing)] {
            let _ = std::fs::remove_file(t.path().join("f"));
            if let Some(text) = before {
                t.write("f", text);
            }
            assert_eq!(e.run(&write).is_ok(), after.is_some(), "{mode} {before:?}");
            let content = std::fs::read_to_string(t.path().join("f")).ok();
            assert_eq!(content.as_deref(), after.or(before), "{mode} {before:?}");
        }
        t.write("g", "base");
        if mode.contains('x') {
            std::fs::remove_file(t.path().join("g")).unwrap();
        }
        let read = format!(r#"open_file("g", "{mode}").read_string()"#);
        assert_eq!(e.run(&read).is_ok(), readable, "{mode}");
    }
    for mode in ["invalid", "rb", "rw", ""] {
        let error = sys_err(&e, &format!(r#"open_file("invalid.txt", "{mode}")"#));
        let expected = format!("InvalidInput: unknown file mode `{mode}`");
        assert_eq!(error.to_string(), expected);
    }
    assert!(!t.exists("invalid.txt"));
}

#[test]
fn test_open_file_checks_grants_before_mutation_and_stays_confined() {
    let (root, _) = rw();
    let outside = TempDir::new();
    root.write("protected.txt", "preserve me");
    outside.write("outside.txt", "outside");
    let engine = engine(SysConfig::default().fs_root(root.path(), FsAccess::Read));

    assert_eq!(
        engine
            .eval::<INT>(r#"open_file("protected.txt", "r").position()"#)
            .unwrap(),
        0
    );
    assert_eq!(
        sys_err(&engine, r#"open_file("protected.txt", "w")"#).kind(),
        "Denied"
    );
    assert_eq!(
        sys_err(&engine, r#"open_file("missing.txt")"#).kind(),
        "Denied"
    );
    assert_eq!(
        sys_err(
            &engine,
            &format!(
                r#"open_file("{}")"#,
                outside.as_script_path() + "/outside.txt"
            )
        )
        .kind(),
        "Denied"
    );
    assert_eq!(root.read("protected.txt"), b"preserve me");
    assert!(!root.exists("missing.txt"));
    assert_eq!(outside.read("outside.txt"), b"outside");
}

#[test]
fn test_file_handle_read_string_advances_the_shared_cursor() {
    let (t, e) = rw();
    t.write("stream.txt", "alpha beta");

    let result = e
        .eval::<Map>(
            r#"
                let file = open_file("stream.txt", "r");
                file.seek(2);
                let clone = file;
                let part = file.read_string(3);
                #{ part: part, position: clone.position() }
            "#,
        )
        .unwrap();

    assert_eq!(result["part"].clone().try_cast::<String>().unwrap(), "pha");
    assert_eq!(result["position"].as_int().unwrap(), 5);
    assert_eq!(t.read("stream.txt"), b"alpha beta");
}

#[test]
fn test_file_handle_reads_obey_host_cap_and_reject_negative_lengths_without_moving() {
    let t = TempDir::new();
    t.write("stream.txt", "abcdef");
    let e = engine(
        SysConfig::default()
            .fs_root(t.path(), FsAccess::ReadWriteDelete)
            .max_file_read(3),
    );

    let max_read_len = INT::MAX.to_string();
    let script = [
        r#"
                let file = open_file("stream.txt", "r");
                let first = file.read_string("#,
        max_read_len.as_str(),
        r#");
                let after_first = file.position();
                let second = file.read_string();
                let before_negative = file.position();
                let negative_rejected = false;
                try { file.read_string(-1); } catch (err) { negative_rejected = err.kind == "InvalidInput"; }
                #{ first: first, after_first: after_first, second: second,
                   before_negative: before_negative, after_negative: file.position(), negative_rejected: negative_rejected }
            "#,
    ]
    .concat();
    let result = e.eval::<Map>(&script).unwrap();
    assert_eq!(t.read("stream.txt"), b"abcdef");
    #[cfg(not(feature = "no_index"))]
    assert_eq!(
        e.eval::<INT>(r#"let b = blob(9); b.read_from_file(open_file("stream.txt", "r"))"#)
            .unwrap(),
        3
    );

    let expected_first = "abc";
    assert_eq!(
        result["first"].clone().try_cast::<String>().unwrap(),
        expected_first
    );
    assert_eq!(result["after_first"].as_int().unwrap(), 3);
    assert_eq!(
        result["second"].clone().try_cast::<String>().unwrap(),
        "def"
    );
    assert_eq!(result["before_negative"].as_int().unwrap(), 6);
    assert_eq!(result["after_negative"].as_int().unwrap(), 6);
    assert!(result["negative_rejected"].as_bool().unwrap());
    assert_eq!(
        e.eval::<String>(r#"open_file("stream.txt", "r").read_string(100)"#)
            .unwrap(),
        "abc"
    );
    // Without a length, the script would not notice that something is missing.
    for call in ["read_string()", "read_string(0)", "read_blob()"] {
        if cfg!(feature = "no_index") && call == "read_blob()" {
            continue;
        }
        let script = format!(r#"open_file("stream.txt", "r").{call}"#);
        assert_eq!(err_kind(&e, &script), "OutputLimit", "{call}");
    }
    assert_eq!(t.read("stream.txt"), b"abcdef");

    let zero = engine(
        SysConfig::default()
            .fs_root(t.path(), FsAccess::ReadWriteDelete)
            .max_file_read(0),
    );
    let zero_result = zero
        .eval::<Map>(r#"let file = open_file("stream.txt", "r"); let value = file.read_string(9); #{ value: value, position: file.position() }"#)
        .unwrap();
    assert_eq!(
        zero_result["value"].clone().try_cast::<String>().unwrap(),
        ""
    );
    assert_eq!(zero_result["position"].as_int().unwrap(), 0);
    assert_eq!(t.read("stream.txt"), b"abcdef");
}

#[test]
fn test_file_handle_string_read_requires_complete_utf8() {
    let (t, e) = rw();
    t.write("invalid-utf8.bin", [0xE2, 0x82, 0xAC, b'x']);

    let result = e
        .eval::<Map>(
            r#"
                let file = open_file("invalid-utf8.bin", "r");
                let kind = "";
                try { file.read_string(2); } catch (err) { kind = err.io_kind; }
                #{ kind: kind, position: file.position() }
            "#,
        )
        .unwrap();
    assert_eq!(
        result["kind"].clone().try_cast::<String>().unwrap(),
        "InvalidData"
    );
    assert_eq!(result["position"].as_int().unwrap(), 2);
    assert_eq!(t.read("invalid-utf8.bin"), [0xE2, 0x82, 0xAC, b'x']);

    t.write("malformed-utf8.bin", [0xFF, b'x']);
    let malformed = e
        .eval::<Map>(r#"let file = open_file("malformed-utf8.bin", "r"); let kind = ""; try { file.read_string(); } catch (err) { kind = err.io_kind; } #{ kind: kind, position: file.position() }"#)
        .unwrap();
    assert_eq!(
        malformed["kind"].clone().try_cast::<String>().unwrap(),
        "InvalidData"
    );
    assert_eq!(malformed["position"].as_int().unwrap(), 2);
    assert_eq!(t.read("malformed-utf8.bin"), [0xFF, b'x']);
}

#[cfg(not(feature = "unchecked"))]
#[test]
fn test_file_handle_read_respects_engine_limit_below_host_cap() {
    let t = TempDir::new();
    t.write("a", "abcdef");
    let mut e = engine(
        SysConfig::default()
            .fs_root(t.path(), FsAccess::ReadWriteDelete)
            .max_file_read(5),
    );
    e.set_max_string_size(2);

    let result = e
        .eval::<Map>(
            r#"
                let file = open_file("a", "r");
                let part = file.read_string(4);
                #{ part: part, position: file.position() }
            "#,
        )
        .unwrap();
    assert_eq!(result["part"].clone().try_cast::<String>().unwrap(), "ab");
    assert_eq!(result["position"].as_int().unwrap(), 2);
    assert_eq!(t.read("a"), b"abcdef");
}

#[cfg(not(feature = "no_index"))]
#[test]
fn test_file_handle_read_blob_preserves_bytes_and_obeys_host_cap() {
    let t = TempDir::new();
    t.write("blob.bin", [0xFF, 0x00, 0xFE, 0x01]);
    let e = engine(
        SysConfig::default()
            .fs_root(t.path(), FsAccess::ReadWriteDelete)
            .max_file_read(3),
    );
    let result = e
        .eval::<Map>(
            r#"
                let file = open_file("blob.bin", "r");
                let negative_rejected = false;
                try { file.read_blob(-1); } catch (err) { negative_rejected = err.kind == "InvalidInput"; }
                let after_negative = file.position();
                let first = file.read_blob(9);
                let second = file.read_blob(9);
                let eof = file.read_blob();
                #{ first: first, second: second, eof: eof, position: file.position(), after_negative: after_negative, negative_rejected: negative_rejected }
            "#,
        )
        .unwrap();
    assert_eq!(
        result["first"].clone().try_cast::<rhai::Blob>().unwrap(),
        [0xFF, 0x00, 0xFE]
    );
    assert_eq!(
        result["second"].clone().try_cast::<rhai::Blob>().unwrap(),
        [0x01]
    );
    assert_eq!(
        result["eof"].clone().try_cast::<rhai::Blob>().unwrap(),
        Vec::<u8>::new()
    );
    assert_eq!(result["position"].as_int().unwrap(), 4);
    assert_eq!(result["after_negative"].as_int().unwrap(), 0);
    assert!(result["negative_rejected"].as_bool().unwrap());
    assert_eq!(t.read("blob.bin"), [0xFF, 0x00, 0xFE, 0x01]);
    // A script may keep many short reads, and the engine's limits see only their length. The host
    // may also set no limit.
    let e = engine(
        SysConfig::default()
            .fs_root(t.path(), FsAccess::Read)
            .max_file_read(usize::MAX),
    );
    for script in [
        r#"open_file("blob.bin", "r").read_blob()"#,
        r#"read_file_blob("blob.bin")"#,
    ] {
        let blob = e.eval::<rhai::Blob>(script).unwrap();
        assert_eq!(blob.len(), 4);
        assert!(blob.capacity() < 1000, "{script}: {}", blob.capacity());
    }
}

#[test]
fn test_file_handle_reads_fail_at_eof_and_on_write_only_handle() {
    let (t, e) = rw();
    t.write("a", "x");
    let result = e
        .eval::<Map>(r#"let file = open_file("a", "r"); let first = file.read_string(); let eof = file.read_string(); #{ first: first, eof: eof, position: file.position() }"#)
        .unwrap();
    assert_eq!(result["first"].clone().try_cast::<String>().unwrap(), "x");
    assert_eq!(result["eof"].clone().try_cast::<String>().unwrap(), "");
    assert_eq!(result["position"].as_int().unwrap(), 1);

    let error = sys_err(&e, r#"open_file("write-only", "w").read_string()"#);
    assert!(matches!(error, SysError::Io { .. }), "{error}");
    assert_eq!(t.read("write-only"), b"");
}

#[cfg(not(feature = "unchecked"))]
#[cfg(not(feature = "no_index"))]
#[test]
fn test_file_handle_blob_read_respects_engine_array_limit() {
    let t = TempDir::new();
    t.write("blob.bin", [0xFF, 0x00, 0xFE, 0x01]);
    let mut e = engine(
        SysConfig::default()
            .fs_root(t.path(), FsAccess::ReadWriteDelete)
            .max_file_read(4),
    );
    e.set_max_array_size(2);
    let result = e
        .eval::<Map>(r#"let file = open_file("blob.bin", "r"); let blob = file.read_blob(4); #{ blob: blob, position: file.position() }"#)
        .unwrap();
    assert_eq!(
        result["blob"].clone().try_cast::<rhai::Blob>().unwrap(),
        [0xFF, 0x00]
    );
    assert_eq!(result["position"].as_int().unwrap(), 2);
    assert_eq!(t.read("blob.bin"), [0xFF, 0x00, 0xFE, 0x01]);
}

#[cfg(feature = "no_index")]
#[test]
fn test_file_handle_blob_read_is_omitted_under_no_index() {
    let (t, e) = rw();
    t.write("blob.bin", [0xFF, 0x00]);
    let error = e
        .run(r#"open_file("blob.bin", "r").read_blob()"#)
        .unwrap_err();
    assert!(error.to_string().contains("read_blob"), "{error}");
    assert_eq!(t.read("blob.bin"), [0xFF, 0x00]);
}

// Read existing, missing and empty files.
#[test]
fn test_read_file_cases() {
    let (t, e) = rw();
    t.write("text.txt", "hello\nworld");
    t.write("empty.txt", "");
    assert_eq!(
        e.eval::<String>(r#"read_file("text.txt")"#).unwrap(),
        "hello\nworld"
    );
    assert_eq!(e.eval::<String>(r#"read_file("empty.txt")"#).unwrap(), "");
    let err = sys_err(&e, r#"read_file("missing.txt")"#);
    match &err {
        SysError::Io { kind, .. } => assert_eq!(*kind, std::io::ErrorKind::NotFound),
        other => panic!("{other}"),
    }
    assert!(err.to_string().contains("missing.txt"), "{err}");
}

// Binary content, lossy as string and exact as blob.
#[cfg(not(feature = "no_index"))]
#[test]
fn test_read_binary() {
    let (t, e) = rw();
    t.write("bin.dat", [0x68, 0x69, 0xFF, 0xFE, 0x00]);
    assert_eq!(
        e.eval::<String>(r#"read_file("bin.dat")"#).unwrap(),
        "hi\u{FFFD}\u{FFFD}\0"
    );
    assert_eq!(
        e.eval::<rhai::Blob>(r#"read_file_blob("bin.dat")"#)
            .unwrap(),
        vec![0x68, 0x69, 0xFF, 0xFE, 0x00]
    );
}

// Large file round trip.
#[cfg(not(feature = "no_index"))]
#[test]
fn test_large_file_round_trip() {
    let (t, e) = rw();
    let data: Vec<u8> = (0..8 * 1024 * 1024)
        .map(|i: u32| u8::try_from(i % 251).unwrap())
        .collect();
    t.write("big.dat", &data);
    let back = e
        .eval::<rhai::Blob>(r#"read_file_blob("big.dat")"#)
        .unwrap();
    assert_eq!(back, data);
    e.run(r#"let b = read_file_blob("big.dat"); write_file("copy.dat", b)"#)
        .unwrap();
    assert_eq!(t.read("copy.dat"), data);
}

// Write truncates, append concatenates, blobs are exact.
#[cfg(not(feature = "no_index"))]
#[test]
fn test_write_append_blob() {
    let (t, e) = rw();
    e.run(r#"write_file("w.txt", "first version, longer")"#)
        .unwrap();
    e.run(r#"write_file("w.txt", "second")"#).unwrap();
    assert_eq!(t.read("w.txt"), b"second");

    e.run(r#"append_file("a.txt", "one"); append_file("a.txt", "two")"#)
        .unwrap();
    assert_eq!(t.read("a.txt"), b"onetwo");

    e.run(r#"write_file("b.bin", blob(3, 0xAA)); append_file("b.bin", blob(2, 0x01))"#)
        .unwrap();
    assert_eq!(t.read("b.bin"), [0xAA, 0xAA, 0xAA, 0x01, 0x01]);
}

// Writing into a missing parent fails without leaving a file.
#[test]
fn test_write_into_missing_parent() {
    let (t, e) = rw();
    assert_eq!(err_kind(&e, r#"write_file("nope/x.txt", "x")"#), "Io");
    assert!(!t.exists("nope"));
}

// Predicates and metadata.
#[test]
fn test_predicates_and_metadata() {
    let (t, e) = rw();
    t.write("f.txt", "12345");
    t.write("d/inner.txt", "");

    assert!(e.eval::<bool>(r#"path("f.txt").exists"#).unwrap());
    assert!(e.eval::<bool>(r#"path("d").exists"#).unwrap());
    assert!(!e.eval::<bool>(r#"path("missing").exists"#).unwrap());
    assert!(e.eval::<bool>(r#"path("f.txt").is_file"#).unwrap());
    assert!(!e.eval::<bool>(r#"path("d").is_file"#).unwrap());
    assert!(!e.eval::<bool>(r#"path("missing").is_file"#).unwrap());
    assert!(e.eval::<bool>(r#"path("d").is_dir"#).unwrap());
    assert!(!e.eval::<bool>(r#"path("f.txt").is_dir"#).unwrap());
    assert!(!e.eval::<bool>(r#"path("missing").is_dir"#).unwrap());

    let m = e.eval::<Map>(r#"metadata("f.txt")"#).unwrap();
    assert_eq!(m["size"].as_int().unwrap(), 5);
    assert!(m["is_file"].as_bool().unwrap());
    assert!(!m["is_dir"].as_bool().unwrap());
    assert!(!m["is_symlink"].as_bool().unwrap());
    assert!(!m["readonly"].as_bool().unwrap());
    let modified = m["modified"].as_int().unwrap();
    assert!(modified > 1_600_000_000, "modified = {modified}");

    let m = e.eval::<Map>(r#"metadata("d")"#).unwrap();
    assert!(m["is_dir"].as_bool().unwrap());

    assert_eq!(err_kind(&e, r#"metadata("missing")"#), "Io");
    assert_eq!(err_kind(&e, r#"metadata("f.txt/")"#), "Io");
}

// Directory listing.
#[cfg(not(feature = "no_index"))]
#[test]
fn test_read_dir_cases() {
    let (t, e) = rw();
    t.write("b.txt", "");
    t.write("a.txt", "");
    t.write("sub/c.txt", "");
    let names = e.eval::<rhai::Array>(r#"open_dir(".")"#).unwrap();
    let names: Vec<_> = names
        .into_iter()
        .map(|d| d.cast::<std::path::PathBuf>())
        .collect();
    assert_eq!(
        names,
        ["./a.txt", "./b.txt", "./sub"].map(std::path::PathBuf::from)
    );

    let names = e.eval::<rhai::Array>(r#"open_dir("")"#).unwrap();
    assert_eq!(names.len(), 3);

    let names = e.eval::<rhai::Array>(r#"open_dir("sub")"#).unwrap();
    assert_eq!(names.len(), 1);

    assert_eq!(err_kind(&e, r#"open_dir("a.txt")"#), "Io");
    assert_eq!(err_kind(&e, r#"open_dir("missing")"#), "Io");
}

// `create_dir` also creates missing parents and accepts an existing directory.
#[test]
fn test_create_dir_cases() {
    let (t, e) = rw();
    e.run(r#"create_dir("x/y/z"); create_dir("x"); create_dir("x/y/w")"#)
        .unwrap();
    assert!(t.path().join("x/y/z").is_dir());
    assert!(t.path().join("x/y/w").is_dir());
}

// `remove_dir` refuses a non-empty directory, `remove_dir_all` does not.
#[test]
fn test_remove_cases() {
    let (t, e) = rw();
    t.write("d/inner.txt", "");
    t.write("f.txt", "");
    assert_eq!(err_kind(&e, r#"remove_dir("d")"#), "Io");
    assert!(t.exists("d/inner.txt"));
    e.run(r#"remove_file("f.txt")"#).unwrap();
    assert!(!t.exists("f.txt"));
    assert_eq!(err_kind(&e, r#"remove_file("f.txt")"#), "Io");
    e.run(r#"remove_dir_all("d")"#).unwrap();
    assert!(!t.exists("d"));
    e.run(r#"create_dir("empty"); remove_dir("empty")"#)
        .unwrap();
    assert!(!t.exists("empty"));
}

/// `cap-std` would empty some of these directories and then fail to remove them.
#[test]
fn what_is_removed_does_not_depend_on_the_spelling() {
    let t = TempDir::new();
    let other = TempDir::new();
    let one = SysConfig::default().fs_root(t.path(), FsAccess::ReadWriteDelete);
    let two = one.clone().fs_root(other.path(), FsAccess::Read);
    let base = t.as_script_path();
    for e in [engine(one), engine(two)] {
        t.write("d/sub/f", "f");
        for dir in ["", ".", "./", "d/..", "d/sub/..", base.as_str()] {
            for script in [
                format!(r#"remove_dir_all("{dir}")"#),
                format!(r#"rename("{dir}", "moved")"#),
            ] {
                assert_eq!(err_kind(&e, &script), "Denied", "{script}");
                assert_eq!(t.read("d/sub/f"), b"f", "{script}");
            }
        }
        e.run(
            r#"
                remove_dir_all("d/sub/");
                rename("d/", "moved/");
                remove_dir("moved/");
                create_dir("d"); remove_dir_all("d/.");
                create_dir("d/sub"); remove_dir_all("d/sub/../../d");
            "#,
        )
        .unwrap();
        assert_eq!(std::fs::read_dir(t.path()).unwrap().count(), 0);
    }
    // Without confinement, an empty path is nothing at all, as everywhere else.
    let e = engine(SysConfig::permissive());
    assert_eq!(sys_err(&e, r#"remove_dir_all("")"#).kind(), "Io");
}

/// Removing a tree of any depth would overflow the stack, also for the host.
#[test]
fn moving_directories_cannot_nest_them_without_limit() {
    let (t, e) = rw();
    let script = r#"
        let chain = path("n");
        for i in 0..60 { chain.push("d"); }
        create_dir("top/a/b");
        let levels = 3;
        loop {
            create_dir(chain);
            rename("top", chain + "top");
            rename("n", "top");
            levels += 61;
        }
    "#;
    let error = sys_err(&e, script).to_string();
    assert!(error.contains("more than 100 levels deep"), "{error}");
    // Everything else can still be moved, also down to the limit.
    e.run(
        r#"
            create_dir("x/y"); create_dir("z"); write_file("x/y/f", "");
            rename("x", "z/x"); rename("z/x/y", "y"); rename("y/f", "z/x/f");
            let chain = path("m");
            for i in 0..97 { chain.push("d"); }
            create_dir(chain);
            create_dir("leaf/a");
            rename("leaf/a", chain + "leaf");
            create_dir("w"); rename("m", "w/m"); rename("w/m", "m");
        "#,
    )
    .unwrap();
    assert!(t.exists("z/x/f"));
    e.run(r#"remove_dir_all("m"); remove_dir_all("top"); remove_dir_all("n")"#)
        .unwrap();
}

// Rename inside one root.
#[test]
fn test_rename_and_copy() {
    let (t, e) = rw();
    t.write("src.txt", "payload");
    e.run(r#"copy_file("src.txt", "dst.txt")"#).unwrap();
    assert_eq!(t.read("dst.txt"), b"payload");
    assert_eq!(t.read("src.txt"), b"payload");

    e.run(r#"create_dir("sub"); rename("dst.txt", "sub/moved.txt")"#)
        .unwrap();
    assert!(!t.exists("dst.txt"));
    assert_eq!(t.read("sub/moved.txt"), b"payload");

    assert_eq!(err_kind(&e, r#"rename("missing.txt", "x.txt")"#), "Io");
    // The error names what it is about.
    for (script, message) in [
        (r#"copy_file("missing", "x")"#, "cannot copy `missing`"),
        (r#"copy_file("src.txt", "no/x")"#, "cannot copy to `no/x`"),
        (r#"rename("src.txt", "no/x")"#, "`src.txt -> no/x`"),
        (r#"open_file("src.txt", "r").write("x")"#, "`src.txt`"),
    ] {
        let error = sys_err(&e, script).to_string();
        assert!(error.contains(message), "{script}: {error}");
    }
}

/// Copying replaces the target, also a longer one, whether or not the host confines the script.
#[test]
fn copying_replaces_the_target() {
    let t = TempDir::new();
    let base = t.as_script_path();
    for config in [
        SysConfig::default().fs_root(t.path(), FsAccess::ReadWrite),
        SysConfig::default().fs_unrestricted(FsAccess::ReadWrite),
    ] {
        t.write("src", "new");
        t.write("dst", "much longer old content");
        engine(config)
            .run(&format!(r#"copy_file("{base}/src", "{base}/dst")"#))
            .unwrap();
        assert_eq!(t.read("dst"), b"new");
    }
}

/// `Dir::copy` of `cap-std` empties such a file and then never returns.
#[test]
fn copying_a_file_to_itself_is_an_error() {
    let t = TempDir::new();
    let base = t.as_script_path();
    t.write("file", "precious");
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut names = vec!["file", "./file", "dir/../file", "hard"];
    std::fs::create_dir(t.path().join("dir")).unwrap();
    std::fs::hard_link(t.path().join("file"), t.path().join("hard")).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("file", t.path().join("soft")).unwrap();
        names.push("soft");
    }
    for config in [
        SysConfig::default().fs_root(t.path(), FsAccess::ReadWrite),
        SysConfig::default().fs_unrestricted(FsAccess::ReadWrite),
    ] {
        let e = engine(config);
        for name in &names {
            for (from, to) in [("file", *name), (*name, "file")] {
                let script = format!(r#"copy_file("{base}/{from}", "{base}/{to}")"#);
                let error = sys_err(&e, &script);
                assert!(error.to_string().contains("same file"), "{script}: {error}");
                assert_eq!(t.read("file"), b"precious", "{script}");
            }
        }
    }
}

/// A copy can be read by nobody who cannot read the original.
#[cfg(unix)]
#[test]
fn copying_keeps_the_permissions() {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    let (t, e) = rw();
    t.write("src", "private");
    t.write("old", "");
    std::fs::set_permissions(t.path().join("src"), Permissions::from_mode(0o600)).unwrap();
    std::fs::set_permissions(t.path().join("old"), Permissions::from_mode(0o644)).unwrap();
    e.run(r#"copy_file("src", "new"); copy_file("src", "old")"#)
        .unwrap();
    for name in ["new", "old"] {
        let mode = std::fs::metadata(t.path().join(name))
            .unwrap()
            .permissions();
        assert_eq!(mode.mode() & 0o777, 0o600, "{name}");
    }

    // The copy belongs to the host, so it must not run with the rights of its owner.
    std::fs::set_permissions(t.path().join("src"), Permissions::from_mode(0o6755)).unwrap();
    e.run(r#"copy_file("src", "new")"#).unwrap();
    let mode = std::fs::metadata(t.path().join("new"))
        .unwrap()
        .permissions();
    assert_eq!(mode.mode() & 0o7777, 0o755);
    // They change before the content does. Reading this file fails after it was opened.
    if cfg!(target_os = "linux") {
        std::fs::set_permissions(t.path().join("old"), Permissions::from_mode(0o644)).unwrap();
        let script = format!(
            r#"copy_file("/proc/self/mem", "{}/old")"#,
            t.as_script_path()
        );
        assert_eq!(err_kind(&engine(SysConfig::permissive()), &script), "Io");
        let mode = std::fs::metadata(t.path().join("old"))
            .unwrap()
            .permissions();
        assert_eq!(mode.mode() & 0o777, 0o600);
    }
}

/// On Unix, a sparse file uses no space, but copying it writes every byte.
#[test]
fn copying_is_limited() {
    let t = TempDir::new();
    t.write("target", "old");
    let config = SysConfig::default().fs_root(t.path(), FsAccess::ReadWrite);
    // Windows reserves the space at once.
    if cfg!(unix) {
        let e = engine(config.clone());
        let script =
            r#"open_file("huge").set_file_len(1099511627776); copy_file("huge", "target")"#;
        assert_eq!(err_kind(&e, script), "OutputLimit");
    }
    let e = engine(config.max_file_copy(3));
    e.run(r#"write_file("a", "abc"); copy_file("a", "b"); write_file("a", "abcd")"#)
        .unwrap();
    assert_eq!(err_kind(&e, r#"copy_file("a", "b")"#), "OutputLimit");
    assert_eq!(t.read("b"), b"abc");
    assert_eq!(t.read("target"), b"old");
    // This file claims to be empty.
    if cfg!(target_os = "linux") {
        let e = engine(SysConfig::permissive().max_file_copy(3));
        let script = format!(r#"copy_file("/proc/version", "{}/c")"#, t.as_script_path());
        assert_eq!(err_kind(&e, &script), "OutputLimit");
        assert_eq!(t.read("c").len(), 3);
    }
}

#[test]
fn paths_have_a_limit() {
    let (_t, e) = rw();
    // Joining needs no grant, so this must hold for every host.
    for script in [
        r#"let p = path("aaaaaaaa"); loop { p += p; }"#,
        r#"let p = path("aaaaaaaa"); loop { p += "aaaaaaaa"; }"#,
        r#"let p = path("aaaaaaaa"); loop { p.push(p); }"#,
        r#"let p = path("aaaaaaaa"); loop { p = p + p; }"#,
        r#"let s = "aaaaaaaa"; loop { s += s; path(s); }"#,
        r#"let s = "x/"; loop { s += s; path(s); }"#,
        r#"let s = "x/"; for i in 0..14 { s += s; } create_dir("nope/" + s)"#,
        r#"let s = "x/"; for i in 0..14 { s += s; } path("a").exists; write_file(s, "")"#,
    ] {
        assert_eq!(err_kind(&e, script), "InvalidInput", "{script}");
    }
    // 100 names, and 4096 bytes. One more is too much.
    e.run(r#"let p = path("d"); for i in 0..99 { p.push("d"); } create_dir(p)"#)
        .unwrap();
    e.run(r#"let s = "x"; for i in 0..12 { s += s; } path(s)"#)
        .unwrap();
    for script in [
        r#"let p = path("d"); for i in 0..100 { p.push("d"); }"#,
        r#"let s = "x"; for i in 0..12 { s += s; } path(s + "x")"#,
    ] {
        assert_eq!(err_kind(&e, script), "InvalidInput", "{script}");
    }
}

// Unicode file names.
#[cfg(not(feature = "no_index"))]
#[test]
fn test_unicode_names() {
    let (t, e) = rw();
    e.run(r#"write_file("grüße-日本.txt", "ok")"#).unwrap();
    assert_eq!(t.read("grüße-日本.txt"), b"ok");
    let names = e.eval::<rhai::Array>(r#"open_dir("")"#).unwrap();
    assert_eq!(
        names[0].clone().cast::<std::path::PathBuf>(),
        std::path::Path::new("grüße-日本.txt")
    );
    assert_eq!(
        e.eval::<String>(r#"read_file("grüße-日本.txt")"#).unwrap(),
        "ok"
    );
}

// The unrestricted mode works with absolute paths anywhere.
#[cfg(not(feature = "no_index"))]
#[test]
fn test_unrestricted_round_trip() {
    let t = TempDir::new();
    let e = engine(SysConfig::permissive());
    let base = t.as_script_path();
    e.run(&format!(
        r#"
            create_dir("{base}/a/b");
            write_file("{base}/a/b/f.txt", "deep");
            rename("{base}/a/b/f.txt", "{base}/a/g.txt");
        "#
    ))
    .unwrap();
    assert_eq!(t.read("a/g.txt"), b"deep");
    let names = e
        .eval::<rhai::Array>(&format!(r#"open_dir("{base}/a")"#))
        .unwrap();
    assert_eq!(names.len(), 2);
    let size = e
        .eval::<INT>(&format!(r#"metadata("{base}/a/g.txt").size"#))
        .map_err(|err| match err.unwrap_inner() {
            rhai::EvalAltResult::ErrorRuntime(v, _) => {
                v.clone().try_cast::<SysError>().unwrap().to_string()
            }
            other => other.to_string(),
        })
        .unwrap();
    assert_eq!(size, 4);
    e.run(&format!(r#"remove_dir_all("{base}/a")"#)).unwrap();
    assert!(!t.exists("a"));
}

#[cfg(unix)]
#[test]
fn test_unrestricted_symlinks_follow_host_semantics() {
    let t = TempDir::new();
    t.write("actual/absolute.txt", "absolute target");
    t.write("actual/relative.txt", "relative target");
    std::fs::create_dir_all(t.path().join("links")).unwrap();
    std::os::unix::fs::symlink(
        t.path().join("actual/absolute.txt"),
        t.path().join("links/absolute"),
    )
    .unwrap();
    std::os::unix::fs::symlink("../actual/relative.txt", t.path().join("links/relative")).unwrap();
    let e = engine(SysConfig::permissive());
    let base = t.as_script_path();

    assert_eq!(
        e.eval::<String>(&format!(r#"read_file("{base}/links/absolute")"#))
            .unwrap(),
        "absolute target"
    );
    assert_eq!(
        e.eval::<String>(&format!(r#"read_file("{base}/links/relative")"#))
            .unwrap(),
        "relative target"
    );
    e.run(&format!(r#"write_file("{base}/links/absolute", "changed"); copy_file("{base}/links/relative", "{base}/copied.txt")"#))
        .unwrap();
    assert_eq!(
        std::fs::read(t.path().join("actual/absolute.txt")).unwrap(),
        b"changed"
    );
    assert_eq!(
        std::fs::read(t.path().join("copied.txt")).unwrap(),
        b"relative target"
    );

    e.run(&format!(r#"remove_file("{base}/links/absolute")"#))
        .unwrap();
    assert!(!t.path().join("links/absolute").exists());
    assert_eq!(
        std::fs::read(t.path().join("actual/absolute.txt")).unwrap(),
        b"changed"
    );
    assert_eq!(
        std::fs::read(t.path().join("actual/relative.txt")).unwrap(),
        b"relative target"
    );
}

#[cfg(unix)]
#[test]
fn test_unrestricted_symlink_then_parent_uses_host_resolution() {
    let t = TempDir::new();
    t.write("lexical/allowed/marker.txt", "lexical sentinel");
    t.write("actual/allowed/marker.txt", "OS-selected target");
    std::fs::create_dir_all(t.path().join("actual/child")).unwrap();
    std::os::unix::fs::symlink(t.path().join("actual/child"), t.path().join("lexical/link"))
        .unwrap();

    let e = engine(SysConfig::permissive());
    let path = format!("{}/lexical/link/../allowed", t.as_script_path());
    assert_eq!(
        e.eval::<String>(&format!(r#"read_file("{path}/marker.txt")"#))
            .unwrap(),
        "OS-selected target"
    );
    e.run(&format!(r#"write_file("{path}/created.txt", "host path")"#))
        .unwrap();
    assert_eq!(
        std::fs::read(t.path().join("actual/allowed/created.txt")).unwrap(),
        b"host path"
    );
    assert!(!t.path().join("lexical/allowed/created.txt").exists());
}

// Unrestricted relative paths should use std::fs directly, even when the process cwd no
// longer has a name. Resolving cwd first adds a precondition host operations do not have.
#[cfg(unix)]
#[test]
fn test_unrestricted_relative_paths_after_cwd_is_unlinked() {
    if !run_env_fixture(
        "test_unrestricted_relative_paths_after_cwd_is_unlinked",
        &[],
    ) {
        return;
    }
    // This process runs nothing else, so it may change its directory.
    let t = TempDir::new();
    std::env::set_current_dir(t.path()).unwrap();
    std::fs::remove_dir(t.path()).unwrap();
    let e = engine(SysConfig::permissive());
    assert!(e
        .eval::<bool>(r#"path(".").exists && path(".").is_dir"#)
        .unwrap());
}

// Operations on the wrong kind of entry fail with an I/O error, not a panic.
#[test]
fn test_wrong_entry_kind() {
    let (t, e) = rw();
    t.write("f.txt", "x");
    t.write("d/inner.txt", "x");
    assert_eq!(err_kind(&e, r#"read_file("d")"#), "Io");
    assert_eq!(err_kind(&e, r#"write_file("d", "x")"#), "Io");
    assert_eq!(err_kind(&e, r#"append_file("d", "x")"#), "Io");
    assert_eq!(err_kind(&e, r#"remove_file("d")"#), "Io");
    assert_eq!(err_kind(&e, r#"remove_dir("f.txt")"#), "Io");
    assert_eq!(err_kind(&e, r#"create_dir("f.txt")"#), "Io");
    assert_eq!(err_kind(&e, r#"copy_file("d", "f.txt")"#), "Io");
    assert!(t.exists("d/inner.txt"));
    assert_eq!(t.read("f.txt"), b"x");
}

// Symlink and read-only flags in `metadata`; `exists` on a dangling link.
#[cfg(unix)]
#[test]
fn test_metadata_symlink_and_readonly() {
    use std::os::unix::fs::PermissionsExt;
    let (t, e) = rw();
    t.write("target.txt", "12345");
    // Symlinks inside a confined root must be relative: cap-std treats an absolute link
    // target as an escape, even when it points back into the root.
    std::os::unix::fs::symlink("target.txt", t.path().join("link")).unwrap();
    std::os::unix::fs::symlink("gone", t.path().join("dangling")).unwrap();
    std::os::unix::fs::symlink(t.path().join("target.txt"), t.path().join("abs_link")).unwrap();
    std::fs::set_permissions(
        t.path().join("target.txt"),
        std::fs::Permissions::from_mode(0o444),
    )
    .unwrap();

    let base = t.as_script_path();
    for e in [&e, &engine(SysConfig::permissive())] {
        let m = e
            .eval::<Map>(&format!(r#"metadata("{base}/link")"#))
            .unwrap();
        assert!(m["is_symlink"].as_bool().unwrap());
        assert!(m["is_file"].as_bool().unwrap());
        assert_eq!(m["size"].as_int().unwrap(), 5);
        assert!(m["readonly"].as_bool().unwrap());
        let script = format!(
            r#"let p = path("{base}"); !metadata(p + "target.txt").is_symlink
                && (p + "link").is_symlink && (p + "dangling").is_symlink && !(p + "target.txt").is_symlink"#
        );
        assert!(e.eval::<bool>(&script).unwrap());
    }

    assert_eq!(err_kind(&e, r#"read_file("abs_link")"#), "Denied");

    assert!(!e.eval::<bool>(r#"path("dangling").exists"#).unwrap());
    assert!(!e.eval::<bool>(r#"path("dangling").is_file"#).unwrap());
    let err = sys_err(&e, r#"metadata("dangling")"#);
    assert!(
        matches!(
            err,
            SysError::Io {
                kind: std::io::ErrorKind::NotFound,
                ..
            }
        ),
        "{err}"
    );
    std::fs::set_permissions(
        t.path().join("target.txt"),
        std::fs::Permissions::from_mode(0o644),
    )
    .unwrap();
}

// A file whose name is not UTF-8 can still be used through its path value.
#[cfg(all(unix, not(feature = "no_index")))]
#[test]
fn test_non_utf8_file_name() {
    use std::os::unix::ffi::OsStrExt;
    #[cfg(target_os = "macos")]
    const EILSEQ: i32 = 92;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const EILSEQ: i32 = 84;
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "android")))]
    const EILSEQ: i32 = i32::MIN;

    let (t, e) = rw();
    t.write("ok.txt", "");
    match std::fs::write(
        t.path().join(std::ffi::OsStr::from_bytes(b"bad\xFF.txt")),
        "",
    ) {
        Ok(()) => {}
        Err(err) if err.raw_os_error() == Some(EILSEQ) => {
            // Some filesystems accept only UTF-8 names.
            return;
        }
        Err(err) => panic!("failed to create non-UTF-8 fixture: {err}"),
    }
    assert_eq!(
        e.eval::<INT>(r#"let n = 0; for p in open_dir(".") { if p.is_file { n += 1; } } n"#)
            .unwrap(),
        2
    );
}

// Rename overwrites an existing file and moves directories.
#[cfg(unix)]
#[test]
fn test_rename_overwrite_and_directory() {
    let (t, e) = rw();
    t.write("a.txt", "A");
    t.write("b.txt", "B");
    e.run(r#"rename("a.txt", "b.txt")"#).unwrap();
    assert!(!t.exists("a.txt"));
    assert_eq!(t.read("b.txt"), b"A");

    t.write("d/x.txt", "x");
    e.run(r#"rename("d", "moved")"#).unwrap();
    assert!(!t.exists("d"));
    assert_eq!(t.read("moved/x.txt"), b"x");
}

// Paths with `./`, `sub/./x` and a trailing slash.
#[test]
fn test_path_spellings() {
    let (t, e) = rw();
    t.write("a.txt", "a");
    t.write("sub/c.txt", "c");
    assert_eq!(e.eval::<String>(r#"read_file("./a.txt")"#).unwrap(), "a");
    assert_eq!(
        e.eval::<String>(r#"read_file("sub/./c.txt")"#).unwrap(),
        "c"
    );
    assert_eq!(
        e.eval::<String>(r#"read_file("./sub/../a.txt")"#).unwrap(),
        "a"
    );
    assert!(e.eval::<bool>(r#"path("sub/").is_dir"#).unwrap());
    assert!(e.eval::<bool>(r#"path(".").is_dir"#).unwrap());
    assert!(e.eval::<bool>(r#"path("").is_dir"#).unwrap());
    #[cfg(not(feature = "no_index"))]
    assert_eq!(
        e.eval::<rhai::Array>(r#"open_dir("sub/")"#).unwrap().len(),
        1
    );
}

// Deep trees and many entries.
#[cfg(not(feature = "no_index"))]
#[test]
fn test_deep_tree_and_many_entries() {
    let (t, e) = rw();
    e.run(r#"create_dir("l1/l2/l3/l4/l5"); write_file("l1/l2/l3/l4/l5/leaf.txt", "leaf")"#)
        .unwrap();
    assert_eq!(t.read("l1/l2/l3/l4/l5/leaf.txt"), b"leaf");

    e.run(r#"create_dir("many"); for i in 0..300 { write_file("many/f" + i, ""); }"#)
        .unwrap();
    let names = e.eval::<rhai::Array>(r#"open_dir("many")"#).unwrap();
    assert_eq!(names.len(), 300);
    let names: Vec<_> = names
        .into_iter()
        .map(|d| d.cast::<std::path::PathBuf>())
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);

    e.run(r#"remove_dir_all("l1"); remove_dir_all("many")"#)
        .unwrap();
    assert!(!t.exists("l1") && !t.exists("many"));
}

// Unrestricted mode resolves relative paths against the process directory.
#[test]
fn test_unrestricted_relative_paths() {
    let e = engine(SysConfig::default().fs_unrestricted(FsAccess::Read));
    assert!(e.eval::<bool>(r#"path("Cargo.toml").exists"#).unwrap());
    assert!(e.eval::<bool>(r#"path("Cargo.toml").is_file"#).unwrap());
    assert!(e.eval::<bool>(r#"path("src").is_dir"#).unwrap());
    assert!(e
        .eval::<String>(r#"read_file("Cargo.toml")"#)
        .unwrap()
        .contains("[package]"));
    assert!(e
        .eval::<bool>(r#"path("src/../Cargo.toml").is_file"#)
        .unwrap());
    #[cfg(not(feature = "no_index"))]
    assert!(e
        .eval::<rhai::Array>(r#"open_dir(".")"#)
        .unwrap()
        .iter()
        .any(|d| d
            .clone()
            .cast::<std::path::PathBuf>()
            .ends_with("Cargo.toml")));
}

// Unrestricted mode: a missing chain of parents is `NotFound`, not something else.
#[test]
fn test_unrestricted_missing_parents() {
    let t = TempDir::new();
    let e = engine(SysConfig::permissive());
    let p = format!("{}/no/such/dir/file.txt", t.as_script_path());
    let err = sys_err(&e, &format!(r#"read_file("{p}")"#));
    assert!(
        matches!(
            err,
            SysError::Io {
                kind: std::io::ErrorKind::NotFound,
                ..
            }
        ),
        "{err}"
    );
    assert_eq!(err_kind(&e, &format!(r#"write_file("{p}", "x")"#)), "Io");
    assert!(!t.exists("no"));
    e.run(&format!(
        r#"create_dir("{}/no/such/dir"); write_file("{p}", "x")"#,
        t.as_script_path()
    ))
    .unwrap();
    assert_eq!(t.read("no/such/dir/file.txt"), b"x");
}

// Empty writes and switching between string and blob content.
#[cfg(not(feature = "no_index"))]
#[test]
fn test_empty_and_mixed_writes() {
    let (t, e) = rw();
    e.run(r#"write_file("e.txt", "")"#).unwrap();
    assert_eq!(t.read("e.txt"), b"");
    assert_eq!(e.eval::<rhai::INT>(r#"metadata("e.txt").size"#).unwrap(), 0);
    e.run(r#"write_file("e.txt", "text"); write_file("e.txt", blob(2, 0x00))"#)
        .unwrap();
    assert_eq!(t.read("e.txt"), [0, 0]);
    assert_eq!(
        err_kind(&e, r#"append_file("nope/x.bin", blob(1, 1))"#),
        "Io"
    );
    assert!(!t.exists("nope"));
}

// Windows path spellings.
#[cfg(windows)]
#[test]
fn test_windows_paths() {
    let (t, e) = rw();
    t.write("sub/a.txt", "a");

    // Forward slashes, backslashes and a mix all address the same file.
    assert_eq!(e.eval::<String>(r#"read_file("sub/a.txt")"#).unwrap(), "a");
    assert_eq!(e.eval::<String>(r#"read_file("sub\\a.txt")"#).unwrap(), "a");
    assert_eq!(
        e.eval::<String>(r#"read_file(".\\sub/a.txt")"#).unwrap(),
        "a"
    );
    // Windows takes such names for something else than an entry with this name.
    for name in ["sub/a.txt:stream", "sub/a.txt.", "sub/a.txt "] {
        for script in [
            format!(r#"read_file("{name}")"#),
            format!(r#"write_file("{name}", "x")"#),
            format!(r#"create_dir("{name}")"#),
            format!(r#"remove_file("{name}")"#),
            format!(r#"rename("{name}", "stolen")"#),
            format!(r#"path("{name}").exists"#),
        ] {
            assert_eq!(err_kind(&e, &script), "Denied", "{script}");
        }
    }
    // Backslash traversal is refused like the forward-slash form.
    assert_eq!(err_kind(&e, r#"read_file("..\\x.txt")"#), "Denied");
    assert_eq!(err_kind(&e, r#"read_file("sub\\..\\..\\x.txt")"#), "Denied");

    // Absolute paths with a drive letter, in both spellings.
    let fwd = format!("{}/sub/a.txt", t.as_script_path());
    let back = fwd.replace('/', "\\\\");
    assert_eq!(
        e.eval::<String>(&format!(r#"read_file("{fwd}")"#)).unwrap(),
        "a"
    );
    assert_eq!(
        e.eval::<String>(&format!(r#"read_file("{back}")"#))
            .unwrap(),
        "a"
    );

    // Not in the form `\\?\C:\`, which many programs do not understand.
    let real = e.eval::<std::path::PathBuf>(r#"path("sub/a.txt").canonicalize()"#);
    assert!(!real.unwrap().to_string_lossy().starts_with(r"\\"));

    // A rooted path without a drive (`\foo`) is not absolute and cannot escape.
    assert_eq!(err_kind(&e, r#"read_file("\\Windows\\win.ini")"#), "Denied");

    // A reserved device name fails with an I/O error and does not hang.
    let start = std::time::Instant::now();
    let kind = err_kind(&e, r#"write_file("CON", "x")"#);
    assert_eq!(kind, "Io");
    assert!(start.elapsed().as_secs() < 5);
    assert!(!t.exists("CON"));
}
