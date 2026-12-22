//! What a script can and cannot change about a child process and about the host's limits.
#![cfg(all(feature = "sys", any(unix, windows), not(feature = "no_index"), not(feature = "no_object")))]

mod sys_support;

use rhai::packages::sys::{EnvPolicy, FsAccess, ProgramPolicy, SysConfig, SysError, SysPackage};
use rhai::{Engine, EvalAltResult};
use sys_support::{engine, TempDir};

/// Cargo sets this variable for every test process, so it stands for a host secret.
const HOST_VAR: &str = "CARGO_PKG_NAME";

fn error(engine: &Engine, script: &str) -> SysError {
    match *engine.run(script).expect_err(script) {
        EvalAltResult::ErrorRuntime(value, _) => value.try_cast().expect("a SysError"),
        other => panic!("`{script}` raised {other:?}"),
    }
}

#[cfg(unix)]
fn allow(names: &[&str]) -> SysConfig {
    SysConfig::default().programs(ProgramPolicy::AllowList(names.iter().map(|n| (*n).into()).collect()))
}

fn names(names: &[&str]) -> EnvPolicy {
    EnvPolicy::AllowList(names.iter().map(|n| (*n).into()).collect())
}

#[cfg(unix)]
#[test]
fn child_sees_only_the_host_variables_the_host_passes_on() {
    assert!(std::env::var_os(HOST_VAR).is_some());
    let script = r#"run("env").stdout"#;

    // Being allowed to read a variable does not pass it on.
    let none = engine(allow(&["env"]).env(names(&[HOST_VAR])));
    assert_eq!(none.eval::<String>(script).unwrap(), "");

    let one = engine(allow(&["env"]).child_env(names(&[HOST_VAR])));
    assert_eq!(one.eval::<String>(script).unwrap(), format!("{HOST_VAR}=rhai\n"));
    for options in ["#{env_clear: true}", "#{env_remove: [\"CARGO_PKG_NAME\"]}"] {
        let script = format!(r#"run("env", {options}).stdout"#);
        assert_eq!(one.eval::<String>(&script).unwrap(), "");
    }

    // `spawn` follows the same rule.
    assert_eq!(none.eval::<String>(r#"spawn("env").wait().stdout"#).unwrap(), "");
}

#[cfg(unix)]
#[test]
fn script_sets_only_the_variables_the_host_allows() {
    let engine = engine(allow(&["env"]).script_child_env(names(&["LANG"])));
    assert_eq!(engine.eval::<String>(r#"run("env", #{env: #{LANG: "C"}}).stdout"#).unwrap(), "LANG=C\n");
    for name in ["PATH", "LD_PRELOAD", "lang"] {
        for call in ["run", "spawn"] {
            let script = format!(r#"{call}("env", #{{env: #{{{name}: "x"}}}})"#);
            let error = error(&engine, &script);
            assert!(matches!(&error, SysError::Denied(m) if m.contains(name)), "{error}");
        }
    }
}

#[cfg(unix)]
#[test]
fn script_cannot_replace_an_allowed_program() {
    use std::os::unix::fs::PermissionsExt;

    let root = TempDir::new();
    let planted = root.path().join("uname");
    std::fs::write(&planted, "#!/bin/sh\necho hijacked\n").unwrap();
    std::fs::set_permissions(&planted, std::fs::Permissions::from_mode(0o755)).unwrap();
    let expected = std::process::Command::new("uname").output().unwrap().stdout;

    // Even a host that lets scripts set `PATH` keeps its own choice of program.
    let engine = engine(allow(&["uname"]).fs_root(root.path(), FsAccess::ReadWrite).script_child_env(EnvPolicy::All));
    let mut scope = rhai::Scope::new();
    scope.push("root", root.path().to_str().unwrap().to_string());
    for call in ["run", "spawn"] {
        let tail = if call == "spawn" { ".wait()" } else { "" };
        for path in ["root", "\".\"", "\"\""] {
            let script = format!(r#"{call}("uname", #{{cwd: root, env: #{{PATH: {path}}}}}){tail}.stdout"#);
            let output = engine.eval_with_scope::<String>(&mut scope, &script).unwrap();
            assert_eq!(output.as_bytes(), expected, "{script}");
        }
    }
}

#[cfg(unix)]
#[test]
fn allowed_program_that_does_not_exist_is_an_io_error() {
    let engine = engine(allow(&["rhai-no-such-program"]));
    let error = error(&engine, r#"run("rhai-no-such-program")"#);
    assert!(matches!(&error, SysError::Io { kind, .. } if *kind == std::io::ErrorKind::NotFound), "{error}");
}

#[cfg(all(unix, not(feature = "no_float")))]
#[test]
fn script_cannot_exceed_the_time_ceiling() {
    use std::time::{Duration, Instant};

    let engine = engine(allow(&["sleep"]).default_timeout(Some(0.2)).max_timeout(Some(0.4)));
    for (script, at_least) in [
        (r#"run("sleep", ["20"]).timed_out"#, 0.2),
        (r#"run("sleep", ["20"], #{timeout: ()}).timed_out"#, 0.4),
        (r#"run("sleep", ["20"], #{timeout: 60}).timed_out"#, 0.4),
        (r#"let out = false; try { spawn("sleep", ["20"]).wait(); } catch (e) { out = e.kind == "Timeout"; } out"#, 0.4),
    ] {
        let started = Instant::now();
        assert!(engine.eval::<bool>(script).unwrap(), "{script}");
        let elapsed = started.elapsed();
        assert!(elapsed >= Duration::from_secs_f64(at_least) && elapsed < Duration::from_secs(10), "{script} took {elapsed:?}");
    }

    // A bounded wait keeps its contract: unit means "still running".
    assert!(engine.eval::<bool>(r#"spawn("sleep", ["20"]).wait(60.0) == ()"#).unwrap());
}

#[test]
fn invalid_time_limits_are_rejected_by_the_package() {
    for config in [
        SysConfig::default().default_timeout(Some(f64::NAN)),
        SysConfig::default().max_timeout(Some(-1.0)),
        SysConfig::default().max_timeout(Some(f64::INFINITY)),
        SysConfig::default().default_timeout(Some(2.0)).max_timeout(Some(1.0)),
    ] {
        let error = SysPackage::new(config).err().expect("invalid limit");
        assert!(matches!(error, SysError::InvalidInput(_)), "{error}");
    }
}

#[test]
fn whole_file_reads_obey_the_read_limit() {
    let root = TempDir::new();
    std::fs::write(root.path().join("exact"), "0123456789").unwrap();
    std::fs::write(root.path().join("larger"), "0123456789x").unwrap();
    let mut dir = root.path().to_str().unwrap().replace('\\', "/");
    dir.push('/');

    for (config, prefix) in [(SysConfig::default().fs_root(root.path(), FsAccess::Read), ""), (SysConfig::default().fs_unrestricted(FsAccess::Read), dir.as_str())] {
        let engine = engine(config.max_file_read(10));
        for call in ["read_file", "read_file_blob"] {
            let length = engine.eval::<rhai::INT>(&format!(r#"{call}("{prefix}exact").len()"#));
            assert_eq!(length.unwrap(), 10);
            let error = error(&engine, &format!(r#"{call}("{prefix}larger")"#));
            assert!(matches!(error, SysError::OutputLimit(_)), "{error}");
        }
    }
}

#[test]
fn mistakes_in_options_are_not_reported_as_denied() {
    let engine = engine(SysConfig::default().programs(ProgramPolicy::Any));
    let program = std::env::current_exe().unwrap();
    let mut scope = rhai::Scope::new();
    scope.push("p", program.to_str().unwrap().to_string());
    for call in [
        r#"run(p, #{tiemout: 1})"#,
        r#"run(p, #{timeout: "1"})"#,
        r#"run(p, #{timeout: -1})"#,
        r#"run(p, #{max_output: -1})"#,
        r#"run(p, #{env: 1})"#,
        r#"run(p, #{env: #{A: 1}})"#,
        r#"run(p, #{env: #{"A=B": "1"}})"#,
        r#"run(p, #{env_clear: 1})"#,
        r#"run(p, #{env_remove: "A"})"#,
        r#"run(p, #{stdin: 1})"#,
        r#"run(p, [1])"#,
        r#"spawn(p, #{timeout: 1})"#,
    ] {
        let script = format!(r#"let kind = "ran"; try {{ {call}; }} catch (e) {{ kind = e.kind; }} kind"#);
        let kind = engine.eval_with_scope::<String>(&mut scope, &script).unwrap();
        assert_eq!(kind, "InvalidInput", "{call}");
    }
    // A refusal by the host stays a refusal.
    let denied = sys_support::engine(SysConfig::default());
    assert_eq!(error(&denied, r#"run("env", #{tiemout: 1})"#).kind(), "Denied");
}
