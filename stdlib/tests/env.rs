//! Environment functions.
#![cfg(feature = "env")]

mod support;

use rhai::Map;
use rhai_stdlib::{EnvPolicy, SysConfig};
use support::{engine, run_env_fixture};

/// What a script sees of the variables `SET`, `HIDDEN` and `UNSET`, first one by one and then together.
fn seen(policy: EnvPolicy) -> (String, Map) {
    let engine = engine(SysConfig::default().env(policy));
    let single = r#"`${env_var("SET")},${env_var("HIDDEN")},${env_var("UNSET")}`"#;
    (
        engine.eval(single).unwrap(),
        engine.eval("env_vars()").unwrap(),
    )
}

fn names(map: &Map) -> Vec<&str> {
    map.keys().map(|name| name.as_str()).collect()
}

#[test]
fn scripts_see_the_variables_that_the_host_allows() {
    let vars = [("SET", "value".into()), ("HIDDEN", "secret".into())];
    if !run_env_fixture("scripts_see_the_variables_that_the_host_allows", &vars) {
        return;
    }
    let (single, all) = seen(EnvPolicy::None);
    assert_eq!((single.as_str(), all.len()), (",,", 0));

    let (single, all) = seen(EnvPolicy::AllowList(vec!["SET".into(), "UNSET".into()]));
    assert_eq!((single.as_str(), names(&all)), ("value,,", vec!["SET"]));
    assert_eq!(all["SET"].clone().into_string().unwrap(), "value");

    let (single, all) = seen(EnvPolicy::All);
    assert_eq!(single, "value,secret,");
    assert!(all.contains_key("SET") && all.contains_key("HIDDEN"));
    assert_eq!(all.len(), std::env::vars().count());

    // Not set is `()`, not an empty string.
    let engine = engine(SysConfig::default().env(EnvPolicy::All));
    assert!(engine.eval::<bool>(r#"env_var("UNSET") == ()"#).unwrap());
}

/// Such a value reads as `()` and is left out of `env_vars`.
#[cfg(unix)]
#[test]
fn values_that_are_not_utf8_are_not_seen() {
    use std::os::unix::ffi::OsStringExt;
    let vars = [("SET", std::ffi::OsString::from_vec(b"f\xffo".to_vec()))];
    if !run_env_fixture("values_that_are_not_utf8_are_not_seen", &vars) {
        return;
    }
    let (single, all) = seen(EnvPolicy::All);
    assert_eq!(single, ",,");
    assert!(!all.contains_key("SET") && !all.is_empty());
}
