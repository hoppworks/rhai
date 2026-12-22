#![cfg(feature = "sys")]
//! Wall-clock time functions.

mod sys_support;

use rhai::packages::sys::SysConfig;
use rhai::INT;
use std::time::{SystemTime, UNIX_EPOCH};
use sys_support::{engine, err_kind};

#[test]
fn test_unix_time_matches_system_clock() {
    let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as INT;
    let before = now();
    let time = engine(SysConfig::default()).eval::<INT>("unix_time()").unwrap();
    assert!((before..=now()).contains(&time));
}

#[test]
fn test_format_time_is_utc() {
    let e = engine(SysConfig::default());
    let format = |seconds: INT| e.eval::<String>(&format!(r#"format_time({seconds}, "%Y-%m-%dT%H:%M:%SZ")"#)).unwrap();
    assert_eq!(format(0), "1970-01-01T00:00:00Z");
    assert_eq!(format(-1), "1969-12-31T23:59:59Z");
    assert_eq!(format(951_782_400), "2000-02-29T00:00:00Z");
}

#[test]
fn test_format_time_rejects_invalid_input() {
    let e = engine(SysConfig::default());
    for function in ["format_time", "format_local_time"] {
        assert_eq!(err_kind(&e, &format!(r#"{function}(0, "%Q")"#)), "InvalidInput");
        assert_eq!(err_kind(&e, &format!(r#"{function}(0, "100%")"#)), "InvalidInput");
    }
}

#[cfg(not(feature = "only_i32"))]
#[test]
fn test_format_time_range() {
    let e = engine(SysConfig::default());
    assert_eq!(e.eval::<String>(r#"format_time(-62167219200, "%F %T")"#).unwrap(), "0000-01-01 00:00:00");
    assert_eq!(e.eval::<String>(r#"format_time(253402300799, "%F %T")"#).unwrap(), "9999-12-31 23:59:59");
    for function in ["format_time", "format_local_time"] {
        for seconds in [-62_167_219_201, 253_402_300_800, INT::MIN + 1, INT::MAX] {
            assert_eq!(err_kind(&e, &format!(r#"{function}({seconds}, "%F")"#)), "InvalidInput");
        }
    }
}

#[test]
fn test_format_local_time_keeps_the_instant() {
    let e = engine(SysConfig::default());
    assert_eq!(e.eval::<String>(r#"format_local_time(951782400, "%s")"#).unwrap(), "951782400");
}

// Windows takes the zone from the system settings instead of `TZ`.
#[cfg(unix)]
#[test]
fn test_format_local_time_follows_daylight_saving() {
    if !sys_support::run_env_fixture("test_format_local_time_follows_daylight_saving", &[("TZ", "CET-1CEST,M3.5.0,M10.5.0/3".into())]) {
        return;
    }
    let e = engine(SysConfig::default());
    let format = |seconds: INT| e.eval::<String>(&format!(r#"format_local_time({seconds}, "%F %T %:z")"#)).unwrap();
    assert_eq!(format(1_767_225_600), "2026-01-01 01:00:00 +01:00");
    assert_eq!(format(1_782_864_000), "2026-07-01 02:00:00 +02:00");
}
