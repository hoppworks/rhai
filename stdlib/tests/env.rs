//! Environment functions.
#![cfg(feature = "env")]

mod support;

use rhai_stdlib::{EnvPolicy, SysConfig};
use support::{engine, run_env_fixture};

// Set and unset variables under `All`.
#[test]
fn test_env_var_set_and_unset() {
    if !run_env_fixture(
        "test_env_var_set_and_unset",
        &[("RHAI_SYS_TEST_SET", "value".into())],
    ) {
        return;
    }
    let e = engine(SysConfig::default().env(EnvPolicy::All));
    assert_eq!(
        e.eval::<String>(r#"env_var("RHAI_SYS_TEST_SET")"#).unwrap(),
        "value"
    );
    assert_eq!(
        e.eval::<()>(r#"env_var("RHAI_SYS_TEST_DEFINITELY_UNSET")"#)
            .unwrap(),
        ()
    );
    assert!(e
        .eval::<bool>(r#"env_var("RHAI_SYS_TEST_DEFINITELY_UNSET") == ()"#)
        .unwrap());
}

// Default policy hides everything.
#[test]
fn test_env_default_policy_hides_all() {
    if !run_env_fixture(
        "test_env_default_policy_hides_all",
        &[("RHAI_SYS_TEST_HIDDEN", "value".into())],
    ) {
        return;
    }
    let e = engine(SysConfig::default());
    assert_eq!(
        e.eval::<()>(r#"env_var("RHAI_SYS_TEST_HIDDEN")"#).unwrap(),
        ()
    );
    assert!(e.eval::<rhai::Map>("env_vars()").unwrap().is_empty());
}

// `env_vars` under `All` contains a known variable.
#[test]
fn test_env_vars_all() {
    if !run_env_fixture(
        "test_env_vars_all",
        &[("RHAI_SYS_TEST_KNOWN", "three".into())],
    ) {
        return;
    }
    let e = engine(SysConfig::default().env(EnvPolicy::All));
    let value = e.eval::<String>("env_vars().RHAI_SYS_TEST_KNOWN").unwrap();
    assert_eq!(value, "three");
}

// An explicitly allowed value is visible through both public environment functions.
#[test]
fn test_env_allow_list_value() {
    if !run_env_fixture(
        "test_env_allow_list_value",
        &[("RHAI_SYS_TEST_ALLOW_LISTED", "allowed".into())],
    ) {
        return;
    }
    let e = engine(SysConfig::default().env(EnvPolicy::AllowList(vec![
        "RHAI_SYS_TEST_ALLOW_LISTED".into(),
    ])));
    assert_eq!(
        e.eval::<String>(r#"env_var("RHAI_SYS_TEST_ALLOW_LISTED")"#)
            .unwrap(),
        "allowed"
    );
    let vars = e.eval::<rhai::Map>("env_vars()").unwrap();
    assert_eq!(
        vars.get("RHAI_SYS_TEST_ALLOW_LISTED")
            .unwrap()
            .clone()
            .try_cast::<String>()
            .unwrap(),
        "allowed"
    );
    assert_eq!(vars.len(), 1);
}

// A listed but unset variable is `()` and absent from `env_vars`.
#[test]
fn test_env_allow_list_unset_variable() {
    if !run_env_fixture("test_env_allow_list_unset_variable", &[]) {
        return;
    }
    let e = engine(SysConfig::default().env(EnvPolicy::AllowList(vec![
        "RHAI_SYS_TEST_UNSET_LISTED".into(),
    ])));
    assert_eq!(
        e.eval::<()>(r#"env_var("RHAI_SYS_TEST_UNSET_LISTED")"#)
            .unwrap(),
        ()
    );
    assert!(e.eval::<rhai::Map>("env_vars()").unwrap().is_empty());
}

// A non-UTF-8 value reads as `()` and is skipped by `env_vars`.
#[cfg(unix)]
#[test]
fn test_env_var_non_utf8() {
    use std::os::unix::ffi::OsStringExt;
    if !run_env_fixture(
        "test_env_var_non_utf8",
        &[(
            "RHAI_SYS_TEST_NOT_UTF8",
            std::ffi::OsString::from_vec(vec![0x66, 0xFF, 0x6F]),
        )],
    ) {
        return;
    }
    let raw = std::env::var_os("RHAI_SYS_TEST_NOT_UTF8")
        .expect("isolated OS environment must contain the invalid UTF-8 value")
        .into_vec();
    assert_eq!(
        raw.as_slice(),
        b"f\xFFo",
        "independent OS environment readback"
    );
    let e = engine(SysConfig::default().env(EnvPolicy::All));
    assert_eq!(
        e.eval::<()>(r#"env_var("RHAI_SYS_TEST_NOT_UTF8")"#)
            .unwrap(),
        ()
    );
    let vars = e.eval::<rhai::Map>("env_vars()").unwrap();
    assert!(!vars.contains_key("RHAI_SYS_TEST_NOT_UTF8"));
    assert!(!vars.is_empty());
}

// Allow-list for environment variables.
#[test]
fn test_env_allow_list() {
    if !run_env_fixture(
        "test_env_allow_list",
        &[
            ("RHAI_SYS_TEST_ALLOWED", "yes".into()),
            ("RHAI_SYS_TEST_HIDDEN", "no".into()),
        ],
    ) {
        return;
    }
    let e = engine(
        SysConfig::default().env(EnvPolicy::AllowList(vec!["RHAI_SYS_TEST_ALLOWED".into()])),
    );
    assert_eq!(
        e.eval::<String>(r#"env_var("RHAI_SYS_TEST_ALLOWED")"#)
            .unwrap(),
        "yes"
    );
    assert_eq!(
        e.eval::<()>(r#"env_var("RHAI_SYS_TEST_HIDDEN")"#).unwrap(),
        ()
    );
    let vars = e.eval::<rhai::Map>("env_vars()").unwrap();
    assert!(vars.contains_key("RHAI_SYS_TEST_ALLOWED"));
    assert!(!vars.contains_key("RHAI_SYS_TEST_HIDDEN"));
}
