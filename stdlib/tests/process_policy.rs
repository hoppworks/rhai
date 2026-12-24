//! What a script can and cannot change about a child process and about the host's limits.
#![cfg(all(feature = "process", not(feature = "no_index")))]

mod support;

#[cfg(all(unix, feature = "fs"))]
use {rhai_stdlib::FsAccess, support::TempDir};

#[cfg(unix)]
use rhai_stdlib::EnvPolicy;
#[cfg(unix)]
use rhai_stdlib::SysError;
use rhai_stdlib::{ProgramPolicy, SysConfig};
use support::{engine, sys_err as error};

/// Cargo sets this variable for every test process, so it stands for a host secret.
#[cfg(unix)]
const HOST_VAR: &str = "CARGO_PKG_NAME";

#[cfg(unix)]
fn allow(names: &[&str]) -> SysConfig {
    SysConfig::default().programs(ProgramPolicy::AllowList(
        names.iter().map(|n| (*n).into()).collect(),
    ))
}

#[cfg(unix)]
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
    assert_eq!(
        one.eval::<String>(script).unwrap(),
        format!("{HOST_VAR}=rhai-stdlib\n")
    );
    for options in ["#{env_clear: true}", "#{env_remove: [\"CARGO_PKG_NAME\"]}"] {
        let script = format!(r#"run("env", {options}).stdout"#);
        assert_eq!(one.eval::<String>(&script).unwrap(), "");
    }

    // `start` follows the same rule.
    assert_eq!(
        none.eval::<String>(r#"start("env").wait().stdout"#)
            .unwrap(),
        ""
    );
}

#[cfg(unix)]
#[test]
fn script_sets_only_the_variables_the_host_allows() {
    let engine = engine(allow(&["env"]).script_child_env(names(&["LANG"])));
    assert_eq!(
        engine
            .eval::<String>(r#"run("env", #{env: #{LANG: "C"}}).stdout"#)
            .unwrap(),
        "LANG=C\n"
    );
    for name in ["PATH", "LD_PRELOAD", "lang"] {
        for call in ["run", "start"] {
            let script = format!(r#"{call}("env", #{{env: #{{{name}: "x"}}}})"#);
            let error = error(&engine, &script);
            assert!(
                matches!(&error, SysError::Denied(m) if m.contains(name)),
                "{error}"
            );
        }
    }
}

#[cfg(all(unix, feature = "fs"))]
#[test]
fn script_cannot_replace_an_allowed_program() {
    use std::os::unix::fs::PermissionsExt;

    let root = TempDir::new();
    let planted = root.path().join("uname");
    std::fs::write(&planted, "#!/bin/sh\necho hijacked\n").unwrap();
    std::fs::set_permissions(&planted, std::fs::Permissions::from_mode(0o755)).unwrap();
    let expected = std::process::Command::new("uname").output().unwrap().stdout;

    // Even a host that lets scripts set `PATH` keeps its own choice of program.
    let engine = engine(
        allow(&["uname"])
            .fs_root(root.path(), FsAccess::ReadWrite)
            .script_child_env(EnvPolicy::All),
    );
    let mut scope = rhai::Scope::new();
    scope.push("root", root.path().to_str().unwrap().to_string());
    for call in ["run", "start"] {
        let tail = if call == "start" { ".wait()" } else { "" };
        for path in ["root", "\".\"", "\"\""] {
            let script =
                format!(r#"{call}("uname", #{{cwd: root, env: #{{PATH: {path}}}}}){tail}.stdout"#);
            let output = engine
                .eval_with_scope::<String>(&mut scope, &script)
                .unwrap();
            assert_eq!(output.as_bytes(), expected, "{script}");
        }
    }
}

/// The host's `PATH` and directory count when the package is created, and nothing after that.
#[cfg(all(unix, feature = "fs"))]
#[test]
fn programs_are_located_once_and_only_by_the_host() {
    use std::os::unix::fs::PermissionsExt;

    if !support::run_env_fixture("programs_are_located_once_and_only_by_the_host", &[]) {
        return;
    }
    let root = TempDir::new();
    root.write("echo", "#!/bin/sh\necho hijacked\n");
    root.write("bin/echo", "#!/bin/sh\necho hijacked\n");
    root.write("cat/file", "");
    // From here, `echo` is the real one. From the directory `deep` in `root`, it is `bin/echo`.
    let depth = std::env::current_dir().unwrap().components().count();
    let echo = "../".repeat(depth) + "bin/echo";
    let deep = "deep/".repeat(depth);
    std::fs::create_dir_all(root.path().join(&deep)).unwrap();
    // `PATH` has no program for `cat` and `echo`: only a directory, a file that is not executable,
    // and a relative entry. This process runs nothing else, so it may change its environment.
    let relative = "../".repeat(depth) + "bin";
    std::env::set_var("PATH", format!("{}:{relative}", root.as_script_path()));
    let engine = engine(allow(&["cat", "echo", &echo]).fs_root(root.path(), FsAccess::ReadWrite));

    for planted in ["echo", "bin/echo"] {
        let mode = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(root.path().join(planted), mode).unwrap();
    }
    let script = format!(r#"run("{echo}", ["ok"], #{{cwd: "{deep}"}}).stdout"#);
    assert_eq!(engine.eval::<String>(&script).unwrap(), "ok\n");
    for script in [r#"run("cat")"#, r#"run("echo")"#] {
        let message = error(&engine, script).to_string();
        assert!(message.contains("no such program"), "{message}");
    }
}

#[cfg(unix)]
#[test]
fn child_does_not_get_the_input_of_the_host() {
    if support::run_env_fixture("child_does_not_get_the_input_of_the_host", &[]) {
        let output = engine(allow(&["cat"])).eval::<String>(r#"run("cat").stdout"#);
        assert_eq!(output.unwrap(), "");
    }
}

/// Some programs look for their files next to it, and `cwd` can change where they start.
#[cfg(unix)]
#[test]
fn child_has_an_absolute_path_and_the_expected_id() {
    let script = r#"
        let child = start("sh", ["-c", "echo $0 $$"]);
        let output = child.wait().stdout;
        output.starts_with("/") && output.ends_with("/sh " + child.id + "\n")
    "#;
    assert!(engine(allow(&["sh"])).eval::<bool>(script).unwrap());
}

/// Text can get longer when it is decoded, because U+FFFD takes three bytes.
#[cfg(all(unix, not(feature = "unchecked")))]
#[test]
fn limits_of_the_engine_apply_to_the_output() {
    let mut engine = engine(allow(&["sh"]));
    engine.set_max_string_size(12);
    engine.set_max_array_size(20);
    for (call, command, kind) in [
        ("run", "seq 6", ""), // 12 bytes
        ("run", "seq 7", "OutputLimit"),
        ("run", "cat", "OutputLimit"), // 5 bytes, 15 as text
        ("run", "cat >&2", "OutputLimit"),
        ("start", "cat", "OutputLimit"),
        ("run_raw", "cat", ""),
        ("run_raw", "seq 9", ""),             // 18 bytes
        ("run_raw", "seq 10", "OutputLimit"), // 21 bytes
    ] {
        let wait = if call == "start" { ".wait()" } else { "" };
        let script = format!(
            r#"
                let kind = "";
                let input = blob(5, 255);
                try {{ {call}("sh", ["-c", "{command}"], #{{stdin: input}}){wait}; }} catch (e) {{ kind = e.kind; }}
                kind
            "#
        );
        assert_eq!(
            engine.eval::<String>(&script).unwrap(),
            kind,
            "{call} {command}"
        );
    }
}

#[cfg(unix)]
#[test]
fn allowed_program_that_does_not_exist_is_an_io_error() {
    let engine = engine(allow(&["rhai-no-such-program"]));
    let error = error(&engine, r#"run("rhai-no-such-program")"#);
    assert!(
        matches!(&error, SysError::Io { kind, .. } if *kind == std::io::ErrorKind::NotFound),
        "{error}"
    );
}

#[cfg(all(unix, not(feature = "no_float")))]
#[test]
fn script_cannot_exceed_the_time_ceiling() {
    use std::time::{Duration, Instant};

    let engine = engine(
        allow(&["sleep"])
            .default_timeout(Some(Duration::from_millis(200)))
            .max_timeout(Some(Duration::from_millis(400))),
    );
    for (script, at_least) in [
        (r#"run("sleep", ["20"]).timed_out"#, 0.2),
        (r#"run("sleep", ["20"], #{timeout: ()}).timed_out"#, 0.4),
        // It does not read its input.
        (
            r#"run("sleep", ["20"], #{stdin: blob(1_000_000, 1)}).timed_out"#,
            0.2,
        ),
        (r#"run("sleep", ["20"], #{timeout: 60}).timed_out"#, 0.4),
        (
            r#"let out = false; try { start("sleep", ["20"]).wait(); } catch (e) { out = e.kind == "Timeout"; } out"#,
            0.4,
        ),
    ] {
        let started = Instant::now();
        assert!(engine.eval::<bool>(script).unwrap(), "{script}");
        let elapsed = started.elapsed();
        assert!(
            elapsed >= Duration::from_secs_f64(at_least) && elapsed < Duration::from_secs(10),
            "{script} took {elapsed:?}"
        );
    }

    // A bounded wait keeps its contract: unit means "still running".
    assert!(engine
        .eval::<bool>(r#"start("sleep", ["20"]).wait(60.0) == ()"#)
        .unwrap());
}

#[cfg(unix)]
#[test]
fn the_longest_time_also_bounds_the_default() {
    let engine = engine(allow(&["sleep"]).max_timeout(Some(std::time::Duration::from_millis(200))));
    assert!(engine
        .eval::<bool>(r#"run("sleep", ["20"]).timed_out"#)
        .unwrap());
}

#[cfg(unix)]
#[test]
fn a_time_limit_beyond_the_clock_means_no_limit() {
    let engine = engine(allow(&["true"]).max_timeout(Some(std::time::Duration::MAX)));
    for script in [
        r#"run("true", [], #{timeout: ()}).success"#,
        r#"start("true").wait().success"#,
    ] {
        assert!(engine.eval::<bool>(script).unwrap(), "{script}");
    }
}

#[test]
fn mistakes_in_options_are_not_reported_as_denied() {
    let engine = engine(SysConfig::default().programs(ProgramPolicy::Any));
    let mut scope = rhai::Scope::new();
    scope.push("p", "hostname");
    for call in [
        r#"run(p, #{tiemout: 1})"#,
        r#"run(p, #{timeout: "1"})"#,
        r#"run(p, #{timeout: -1})"#,
        r#"run(p, #{max_output: -1})"#,
        r#"run(p, #{env: 1})"#,
        r#"run(p, #{env: #{A: 1}})"#,
        r#"run(p, #{env: #{"A=B": "1"}})"#,
        r#"run(p, #{env: #{"": "1"}})"#,
        r#"run(p, #{env: #{"A\x00": "1"}})"#,
        r#"run(p, #{env: #{A: "1\x00"}})"#,
        r#"run(p, #{env_remove: ["A=B"]})"#,
        r#"run(p, #{env_clear: 1})"#,
        r#"run(p, #{env_remove: "A"})"#,
        r#"run(p, #{stdin: 1})"#,
        r#"run(p, [1])"#,
        r#"start(p, #{timeout: 1})"#,
    ] {
        let script =
            format!(r#"let kind = "ran"; try {{ {call}; }} catch (e) {{ kind = e.kind; }} kind"#);
        let kind = engine
            .eval_with_scope::<String>(&mut scope, &script)
            .unwrap();
        assert_eq!(kind, "InvalidInput", "{call}");
    }
    // A refusal by the host stays a refusal.
    let denied = support::engine(SysConfig::default());
    assert_eq!(
        error(&denied, r#"run("env", #{tiemout: 1})"#).kind(),
        "Denied"
    );
}

/// Rhai does not see how much memory an error takes, so it must not repeat endless input.
#[test]
fn errors_are_short() {
    let any = engine(SysConfig::default().programs(ProgramPolicy::Any));
    let none = engine(SysConfig::default());
    for (engine, call) in [
        (&none, r#"run(long)"#),
        (&any, r#"run(long)"#),
        (
            &any,
            r#"let options = #{}; options[long] = 1; run("x", options)"#,
        ),
        (
            &any,
            r#"let env = #{}; env[long] = "1"; run("x", #{env: env})"#,
        ),
    ] {
        let script = format!(r#"let long = "€"; for i in 0..16 {{ long += long; }} {call}"#);
        let length = error(engine, &script).to_string().len();
        assert!(length < 5000, "{call}: {length}");
    }
}
