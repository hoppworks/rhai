#![cfg(any(feature = "fs", feature = "env", feature = "process"))]

use rhai_stdlib::{EnvPolicy, FsAccess, ProcessScope, ProgramPolicy, SysConfig};
use std::time::Duration;

#[test]
fn policies() {
    assert!(EnvPolicy::All.allows("ANYTHING"));
    assert!(!EnvPolicy::None.allows("ANYTHING"));
    assert!(EnvPolicy::AllowList(vec!["A".into()]).allows("A"));
    assert!(!EnvPolicy::AllowList(vec!["A".into()]).allows("AB"));
    let other_case = EnvPolicy::AllowList(vec!["A".into()]).allows("a");
    assert_eq!(other_case, cfg!(windows));
    assert!(
        FsAccess::Read < FsAccess::ReadWrite && FsAccess::ReadWrite < FsAccess::ReadWriteDelete
    );
}

/// The values that the documentation promises.
#[test]
fn defaults() {
    let default = SysConfig::default()
        .env(EnvPolicy::None)
        .child_env(EnvPolicy::None)
        .script_child_env(EnvPolicy::None)
        .programs(ProgramPolicy::None)
        .default_timeout(Some(Duration::from_secs(30)))
        .max_timeout(Some(Duration::from_secs(300)))
        .max_output(8 << 20)
        .max_file_copy(1 << 30)
        .max_file_read(8 << 20)
        .max_open_files(64)
        .process_scope(ProcessScope::DirectChild)
        .kill_on_drop(true);
    assert_eq!(default, SysConfig::default());

    let permissive = SysConfig::default()
        .fs_unrestricted(FsAccess::ReadWriteDelete)
        .env(EnvPolicy::All)
        .child_env(EnvPolicy::All)
        .script_child_env(EnvPolicy::All)
        .programs(ProgramPolicy::Any)
        .default_timeout(None)
        .max_timeout(None);
    assert_eq!(permissive, SysConfig::permissive());
}
