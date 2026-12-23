#![cfg(all(feature = "fs", target_os = "linux", not(feature = "no_index")))]
//! File descriptor leak check. It counts descriptors of the whole process, so it must stay the
//! only test in this binary: other tests opening files in parallel would change the count.

mod support;

use rhai_stdlib::{FsAccess, SysConfig};
use support::{engine, TempDir};

#[test]
fn test_no_handle_leak() {
    let t = TempDir::new();
    let e = engine(SysConfig::default().fs_root(t.path(), FsAccess::ReadWriteDelete));
    let count = || std::fs::read_dir("/proc/self/fd").unwrap().count();
    e.run(r#"for i in 0..10 { write_file("f" + i, "x"); read_file("f" + i); metadata("f" + i); open_dir("."); }"#).unwrap();
    let before = count();
    e.run(r#"for i in 0..200 { write_file("f" + i, "x"); read_file("f" + i); metadata("f" + i); open_dir("."); remove_file("f" + i); }"#)
        .unwrap();
    let after = count();
    assert!(
        after <= before + 2,
        "fd count grew from {before} to {after}"
    );
}
