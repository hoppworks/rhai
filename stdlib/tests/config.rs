#![cfg(any(feature = "fs", feature = "env", feature = "process"))]

use rhai_stdlib::{EnvPolicy, FsAccess, FsPolicy, ProgramPolicy, SysConfig};

#[test]
fn policies() {
    // `permissive` grants everything.
    let p = SysConfig::permissive();
    assert_eq!(p.clone().fs_unrestricted(FsAccess::ReadWriteDelete), p);
    assert!(EnvPolicy::All.allows("ANYTHING"));
    assert!(!EnvPolicy::None.allows("ANYTHING"));
    assert!(EnvPolicy::AllowList(vec!["A".into()]).allows("A"));
    assert!(!EnvPolicy::AllowList(vec!["A".into()]).allows("AB"));
    assert!(ProgramPolicy::Any.allows("rm"));
    assert!(!ProgramPolicy::None.allows("rm"));
    assert!(ProgramPolicy::AllowList(vec!["git".into()]).allows("git"));
    assert!(!ProgramPolicy::AllowList(vec!["git".into()]).allows("/usr/bin/git"));
    assert_eq!(FsPolicy::default(), FsPolicy::Roots(Vec::new()));
    assert!(
        FsAccess::Read < FsAccess::ReadWrite && FsAccess::ReadWrite < FsAccess::ReadWriteDelete
    );
}
