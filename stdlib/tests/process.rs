//! Child processes of the `sys` package, tested with real scripts and real processes.
//!
//! The program that scripts run is this test binary itself: `child` turns it into whatever the
//! arguments after `--` ask for.
#![cfg(all(
    feature = "process",
    not(feature = "no_index"),
    not(feature = "no_float")
))]

mod support;

use rhai::{Blob, Dynamic, Engine, EvalAltResult, Map, Scope, INT};
use rhai_stdlib::{EnvPolicy, FsAccess, ProcessScope, ProgramPolicy, SysConfig, SysError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use support::{engine, TempDir};

const SCOPES: [ProcessScope; 2] = [ProcessScope::DirectChild, ProcessScope::Managed];

/// Separates the child's own output from what the test harness prints before it.
const START: &str = "<<start>>";

/// Not a test: the program run by the scripts below.
#[test]
fn child() {
    let args: Vec<String> = std::env::args()
        .skip_while(|arg| arg != "--")
        .skip(1)
        .collect();
    let Some((mode, args)) = args.split_first() else {
        return;
    };
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    stdout.write_all(START.as_bytes()).unwrap();
    stdout.flush().unwrap();
    match mode.as_str() {
        "argv" => print!("{args:?}"),
        "cwd" => print!("{}", std::env::current_dir().unwrap().display()),
        "env" => print!(
            "{:?}",
            args.iter()
                .map(|name| std::env::var(name).ok())
                .collect::<Vec<_>>()
        ),
        "exit" => std::process::exit(args[0].parse().unwrap()),
        "bytes" => {
            stdout.write_all(b"a\xff\0b").unwrap();
            stderr.write_all(b"\xfe").unwrap();
        }
        // Copies its input while it is still arriving.
        "cat" => {
            std::io::copy(&mut std::io::stdin(), &mut stdout).unwrap();
        }
        "fill" => {
            let chunk = [b'x'; 1024];
            for _ in 0..args[0].parse::<usize>().unwrap() {
                stdout.write_all(&chunk).unwrap();
                stderr.write_all(&chunk).unwrap();
            }
        }
        "stderr" => write!(stderr, "{}", args[0]).unwrap(),
        "beat" => beat(Path::new(&args[0])),
        // Starts a grandchild that keeps running, and possibly keeps the pipes open.
        "parent" => {
            let mut grandchild = Command::new(std::env::current_exe().unwrap());
            grandchild.args(["--exact", "child", "--nocapture", "--", "beat", &args[1]]);
            #[cfg(unix)]
            if args[0] == "escaped" {
                std::os::unix::process::CommandExt::process_group(&mut grandchild, 0);
            }
            if args[0] == "closed" {
                grandchild
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
            }
            grandchild.spawn().unwrap();
            wait_for(|| Path::new(&args[1]).exists());
            if args[2] == "stay" {
                std::thread::sleep(Duration::from_secs(30));
            }
        }
        other => panic!("unknown mode {other}"),
    }
    stdout.flush().unwrap();
    // Skip the harness's own summary.
    std::process::exit(0);
}

/// Show in a file that this process is alive, for at most half a minute.
fn beat(file: &Path) {
    // Replacing the file instead of adding to it can block for long while the disk is busy.
    let mut file = std::fs::File::create(file).unwrap();
    for _ in 0..3000 {
        file.write_all(b".").unwrap();
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn wait_for(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !condition() {
        assert!(Instant::now() < deadline, "waited too long");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn beats(file: &Path) -> u64 {
    std::fs::metadata(file).unwrap().len()
}

fn is_beating(file: &Path) -> bool {
    let before = beats(file);
    std::thread::sleep(Duration::from_millis(500));
    before != beats(file)
}

/// Fail if the process does not show that it is alive. A busy machine may delay it.
fn assert_beating(file: &Path) {
    let before = beats(file);
    wait_for(|| beats(file) != before);
}

/// Everything a script needs to run `child`: `exec("mode", ...)` becomes a call with the
/// program and the arguments of the harness.
struct Fixture {
    engine: Engine,
    dir: TempDir,
}

impl Fixture {
    fn new(config: SysConfig) -> Self {
        let dir = TempDir::new();
        let program = std::env::current_exe()
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let config = config
            .fs_root(dir.path(), FsAccess::Read)
            .programs(ProgramPolicy::AllowList(vec![program]));
        Self {
            engine: engine(config),
            dir,
        }
    }

    fn scoped(scope: ProcessScope) -> Self {
        Self::new(SysConfig::default().process_scope(scope))
    }

    fn file(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn eval<T: Clone + 'static>(&self, script: &str) -> Result<T, Box<EvalAltResult>> {
        let mut scope = Scope::new();
        scope.push(
            "program",
            std::env::current_exe()
                .unwrap()
                .to_str()
                .unwrap()
                .to_string(),
        );
        scope.push("dir", self.dir.path().to_str().unwrap().to_string());
        scope.push("beat", self.file("beat").to_str().unwrap().to_string());
        scope.push(
            "args",
            ["--exact", "child", "--nocapture", "--"]
                .into_iter()
                .map(Dynamic::from)
                .collect::<rhai::Array>(),
        );
        self.engine
            .eval_with_scope::<Dynamic>(&mut scope, script)
            .map(|value| value.cast())
    }

    fn map(&self, script: &str) -> Map {
        self.eval(script)
            .unwrap_or_else(|error| panic!("{script}: {error}"))
    }

    fn error(&self, script: &str) -> SysError {
        match self
            .eval::<Dynamic>(script)
            .expect_err(script)
            .unwrap_inner()
        {
            EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast().expect("a SysError"),
            other => panic!("`{script}` raised {other:?}"),
        }
    }
}

fn text(result: &Map, key: &str) -> String {
    let text = result[key].clone().into_string().unwrap();
    text.split_once(START)
        .map_or(text.clone(), |(_, output)| output.to_string())
}

#[test]
fn results_describe_how_the_program_ended() {
    let f = Fixture::new(SysConfig::default());
    let ok = f.map(r#"run(program, args + ["exit", "0"])"#);
    assert!(ok["success"].as_bool().unwrap());
    assert_eq!(ok["code"].as_int().unwrap(), 0);
    assert!(ok["signal"].is_unit());
    assert!(!ok["timed_out"].as_bool().unwrap());
    for key in ["stdout_complete", "stderr_complete", "cleanup_complete"] {
        assert!(ok[key].as_bool().unwrap(), "{key}");
    }
    assert_eq!(text(&ok, "stdout"), "");

    let failed = f.map(r#"run(program, args + ["exit", "7"])"#);
    assert!(!failed["success"].as_bool().unwrap());
    assert_eq!(failed["code"].as_int().unwrap(), 7);
}

#[test]
fn arguments_arrive_unchanged_and_without_a_shell() {
    let f = Fixture::new(SysConfig::default());
    let result = f.map(r#"run(program, args + ["argv", "a b", "", "$HOME", "x|y;z&&w", "say \"hi\"", "back\\slash\\", "*", "ü"])"#);
    let expected = [
        "a b",
        "",
        "$HOME",
        "x|y;z&&w",
        "say \"hi\"",
        "back\\slash\\",
        "*",
        "ü",
    ];
    assert_eq!(text(&result, "stdout"), format!("{expected:?}"));
}

#[test]
fn environment_options_change_what_the_host_passes_on() {
    let config = SysConfig::default()
        .child_env(EnvPolicy::AllowList(vec![
            "CARGO_PKG_NAME".into(),
            "CARGO_PKG_VERSION".into(),
        ]))
        .script_child_env(EnvPolicy::AllowList(vec![
            "CARGO_PKG_NAME".into(),
            "NEW".into(),
        ]));
    let f = Fixture::new(config);
    let version = env!("CARGO_PKG_VERSION");
    for (options, expected) in [
        ("#{}", [Some("rhai-stdlib"), Some(version), None]),
        (
            r#"#{env: #{CARGO_PKG_NAME: "x", NEW: "y"}}"#,
            [Some("x"), Some(version), Some("y")],
        ),
        (
            r#"#{env_remove: ["CARGO_PKG_NAME"]}"#,
            [None, Some(version), None],
        ),
        (
            r#"#{env_clear: true, env: #{NEW: "y"}}"#,
            [None, None, Some("y")],
        ),
    ] {
        let result = f.map(&format!(r#"run(program, args + ["env", "CARGO_PKG_NAME", "CARGO_PKG_VERSION", "NEW"], {options})"#));
        assert_eq!(
            text(&result, "stdout"),
            format!("{expected:?}"),
            "{options}"
        );
    }
}

#[test]
fn output_is_captured_per_stream_and_byte_for_byte() {
    let f = Fixture::new(SysConfig::default());
    let raw = f.map(r#"run_raw(program, args + ["bytes"])"#);
    assert!(raw["stdout"].clone().cast::<Blob>().ends_with(b"a\xff\0b"));
    assert_eq!(raw["stderr"].clone().cast::<Blob>(), b"\xfe");
    let lossy = f.map(r#"run(program, args + ["bytes"])"#);
    assert_eq!(text(&lossy, "stdout"), "a\u{fffd}\0b");
    assert_eq!(text(&lossy, "stderr"), "\u{fffd}");
}

#[test]
fn large_output_on_both_streams_does_not_block() {
    for scope in SCOPES {
        let f = Fixture::scoped(scope);
        let result = f.map(r#"run_raw(program, args + ["fill", "4096"])"#);
        assert_eq!(
            result["stderr"].clone().cast::<Blob>().len(),
            4 * 1024 * 1024
        );
        assert!(result["success"].as_bool().unwrap());
    }
}

#[test]
fn input_reaches_the_program() {
    let f = Fixture::new(SysConfig::default());
    let result = f.map(r#"run(program, args + ["cat"], #{stdin: "héllo\n"})"#);
    assert_eq!(text(&result, "stdout"), "héllo\n");
    // More than the pipes hold, so reading and writing must happen at the same time.
    let result = f.map(r#"run_raw(program, args + ["cat"], #{stdin: blob(1_000_000, 0xfe)})"#);
    let output = result["stdout"].clone().cast::<Blob>();
    assert_eq!(
        output.iter().filter(|byte| **byte == 0xfe).count(),
        1_000_000
    );
    // Without input the program sees the end of its input at once.
    for options in ["#{}", "#{stdin: ()}", r#"#{stdin: ""}"#] {
        let result = f.map(&format!(r#"run(program, args + ["cat"], {options})"#));
        assert_eq!(text(&result, "stdout"), "", "{options}");
    }
    // A program need not read its input.
    let result = f.map(r#"run(program, args + ["exit", "3"], #{stdin: blob(1_000_000, 1)})"#);
    assert_eq!(result["code"].as_int().unwrap(), 3);
}

#[test]
fn too_much_output_stops_the_program_and_keeps_the_beginning() {
    for scope in SCOPES {
        let f = Fixture::new(SysConfig::default().process_scope(scope).max_output(2000));
        for script in [
            r#"run(program, args + ["fill", "1000000"])"#,
            r#"start(program, args + ["fill", "1000000"]).wait()"#,
            // A script cannot raise the host's limit.
            r#"run(program, args + ["fill", "1000000"], #{max_output: 1_000_000})"#,
        ] {
            let error = f.error(script);
            assert_eq!(error.kind(), "OutputLimit", "{script}: {error}");
            let SysError::Process { report, .. } = error else {
                panic!("no report")
            };
            assert!(
                report.stdout_bytes().len().max(report.stderr_bytes().len()) == 2000,
                "{script}"
            );
        }
        let caught = f.map(r#"let p = (); try { run(program, args + ["fill", "1000000"]); } catch (e) { p = e.process; } p"#);
        assert!(!caught["success"].as_bool().unwrap());
        assert_eq!(caught["stdout"].clone().into_string().unwrap().len(), 2000);
        // Exactly the limit is fine, one byte more is not.
        let output = r#"let text = ""; text.pad(100, "x"); run(program, args + ["stderr", text], #{max_output: LIMIT}).stderr.bytes"#;
        assert_eq!(f.eval::<INT>(&output.replace("LIMIT", "100")).unwrap(), 100);
        assert_eq!(
            f.error(&output.replace("LIMIT", "99")).kind(),
            "OutputLimit"
        );
    }
}

#[test]
fn deadline_stops_the_program_and_returns_what_it_printed() {
    for scope in SCOPES {
        let f = Fixture::scoped(scope);
        let started = Instant::now();
        let result = f.map(r#"run(program, args + ["beat", beat], #{timeout: 1.0})"#);
        assert!(result["timed_out"].as_bool().unwrap());
        assert!(!result["success"].as_bool().unwrap());
        assert!(result["stdout"]
            .clone()
            .into_string()
            .unwrap()
            .contains(START));
        assert!(started.elapsed() < Duration::from_secs(8));
        assert!(!is_beating(&f.file("beat")));
        let result = f.map(r#"run(program, args + ["exit", "0"], #{timeout: 20})"#);
        assert!(!result["timed_out"].as_bool().unwrap());
    }
}

#[test]
fn started_child_can_be_polled_waited_for_and_shared() {
    for scope in SCOPES {
        let f = Fixture::scoped(scope);
        let result = f.map(
            r#"
                let child = start(program, args + ["cat"], #{stdin: "hi"});
                let other = child;
                let first = child.wait();
                #{ id: child.id, first: first, again: other.wait(), polled: other.try_wait() }
            "#,
        );
        assert!(result["id"].as_int().unwrap() > 0);
        for key in ["first", "again", "polled"] {
            let result = result[key].clone().cast::<Map>();
            assert_eq!(text(&result, "stdout"), "hi");
            assert!(result["success"].as_bool().unwrap());
        }
    }
}

#[cfg(feature = "fs")]
#[test]
fn killed_child_ends_and_can_be_killed_again() {
    for scope in SCOPES {
        let f = Fixture::scoped(scope);
        let result = f.map(
            r#"
                let child = start(program, args + ["beat", beat]);
                while !path(beat).exists { sleep(0.01); }
                let running = child.try_wait() == () && child.wait(0.05) == ();
                child.kill();
                child.kill();
                let result = child.wait();
                child.kill();
                #{ running: running, result: result }
            "#,
        );
        assert!(result["running"].as_bool().unwrap());
        let result = result["result"].clone().cast::<Map>();
        assert!(!result["success"].as_bool().unwrap());
        assert!(!result["timed_out"].as_bool().unwrap());
        #[cfg(unix)]
        assert_eq!(result["signal"].as_int().unwrap(), 9);
        assert!(!is_beating(&f.file("beat")));
    }
}

#[cfg(feature = "fs")]
#[test]
fn dropped_child_is_stopped_only_if_the_host_wants_it() {
    for scope in SCOPES {
        for kill in [true, false] {
            let f = Fixture::new(SysConfig::default().process_scope(scope).kill_on_drop(kill));
            // The script ends with an error, which drops the handle as well.
            let _ = f
                .eval::<Dynamic>(r#"let child = start(program, args + ["beat", beat]); while !path(beat).exists { sleep(0.01); } throw 1;"#)
                .unwrap_err();
            if kill {
                wait_for(|| !is_beating(&f.file("beat")));
            } else {
                assert_beating(&f.file("beat"));
            }
        }
    }
}

#[cfg(feature = "fs")]
#[test]
fn managed_scope_stops_descendants_together_with_the_program() {
    for script in [
        r#"run(program, args + ["parent", "closed", beat, "leave"])"#,
        r#"run(program, args + ["parent", "open", beat, "leave"])"#,
        r#"run(program, args + ["parent", "open", beat, "stay"], #{timeout: 3})"#,
        r#"let c = start(program, args + ["parent", "open", beat, "stay"]); while !path(beat).exists { sleep(0.01); } c.kill(); c.wait()"#,
    ] {
        let f = Fixture::scoped(ProcessScope::Managed);
        let result = f.map(script);
        assert_eq!(
            result["success"].as_bool().unwrap(),
            script.contains("leave"),
            "{script}"
        );
        assert!(!is_beating(&f.file("beat")), "{script}");
    }
}

#[test]
fn direct_child_leaves_descendants_alone_but_does_not_wait_for_them_forever() {
    let f = Fixture::scoped(ProcessScope::DirectChild);
    // On Windows the descendant inherits the output pipes even if it does not use them.
    let result =
        f.map(r#"run(program, args + ["parent", "closed", beat, "leave"], #{timeout: 3})"#);
    assert!(result["success"].as_bool().unwrap());
    assert_beating(&f.file("beat"));

    // This descendant still holds the output pipes when the program has long ended.
    let f = Fixture::scoped(ProcessScope::DirectChild);
    let started = Instant::now();
    let result = f.map(r#"run(program, args + ["parent", "open", beat, "leave"], #{timeout: 3})"#);
    assert!(result["timed_out"].as_bool().unwrap());
    assert!(!result["stdout_complete"].as_bool().unwrap());
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn failing_to_start_is_an_error_and_leaves_nothing_behind() {
    let f = Fixture::new(SysConfig::default());
    for script in [r#"run("no-such-program")"#, r#"start("no-such-program")"#] {
        assert!(matches!(f.error(script), SysError::Denied(_)));
    }
    let any = engine(SysConfig::default().programs(ProgramPolicy::Any));
    for program in ["rhai-no-such-program", "/rhai/no/such/program"] {
        let kind = any.eval::<String>(&format!(
            r#"let k = (); try {{ run("{program}"); }} catch (e) {{ k = e.io_kind; }} k"#
        ));
        assert_eq!(kind.unwrap(), "NotFound");
    }
}

#[test]
fn number_of_running_children_is_limited() {
    let f = Fixture::new(SysConfig::default());
    let count = f.eval::<INT>(
        r#"
            let children = [];
            try {
                for i in 0..100 { children += start(program, args + ["beat", beat]); }
            } catch (e) {
                if e.kind != "ResourceLimit" { throw e; }
            }
            children.len()
        "#,
    );
    assert_eq!(count.unwrap(), 64);
}

/// The output of a child that has ended takes memory as long as the script keeps the child.
#[test]
fn children_that_have_ended_count_until_they_are_dropped() {
    let f = Fixture::new(SysConfig::default());
    let kept = f.eval::<INT>(
        r#"
            let children = [];
            let child = ();
            for i in 0..64 {
                child = start(program, args + ["cwd"]);
                child.wait();
                children += child;
            }
            let kind = "";
            try { start(program, args + ["cwd"]); } catch (e) { kind = e.kind; }
            if kind != "ResourceLimit" { throw kind; }
            children.clear();
            child = ();
            for i in 0..70 { start(program, args + ["cwd"]).wait(); }
            children.len()
        "#,
    );
    assert_eq!(kept.unwrap(), 0);
}

#[cfg(feature = "sync")]
#[test]
fn child_can_be_shared_between_threads() {
    let f = Fixture::new(SysConfig::default());
    let child: Dynamic = f
        .eval(r#"start(program, args + ["cat"], #{stdin: "hi"})"#)
        .unwrap();
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| {
                let mut scope = Scope::new();
                scope.push_dynamic("child", child.clone());
                let result = f
                    .engine
                    .eval_with_scope::<Map>(&mut scope, "child.wait()")
                    .unwrap();
                assert_eq!(text(&result, "stdout"), "hi");
            });
        }
    });
}

#[cfg(unix)]
mod unix {
    use super::*;

    #[cfg(feature = "fs")]
    #[test]
    fn working_directory_stays_inside_the_roots() {
        let f = Fixture::new(SysConfig::default());
        std::fs::create_dir(f.file("inside")).unwrap();
        std::os::unix::fs::symlink("/", f.file("outside")).unwrap();
        for call in [
            "run(program, args + [\"cwd\"], options)",
            "start(program, args + [\"cwd\"], options).wait()",
        ] {
            let result = f.map(&format!(r#"let options = #{{cwd: "inside"}}; {call}"#));
            assert_eq!(
                Path::new(&text(&result, "stdout")),
                f.file("inside").canonicalize().unwrap()
            );
            for (cwd, kind) in [
                ("missing", "Io"),
                ("outside", "Denied"),
                ("..", "Denied"),
                ("/", "Denied"),
            ] {
                let error = f.error(&format!(r#"let options = #{{cwd: "{cwd}"}}; {call}"#));
                assert_eq!(error.kind(), kind, "{cwd}: {error}");
            }
        }
    }

    #[test]
    fn signal_is_reported_instead_of_a_code() {
        let engine = engine(SysConfig::default().programs(ProgramPolicy::Any));
        let result = engine
            .eval::<Map>(r#"run("/bin/sh", ["-c", "kill -TERM $$"])"#)
            .unwrap();
        assert!(result["code"].is_unit());
        assert_eq!(result["signal"].as_int().unwrap(), 15);
    }

    /// A process that leaves the group escapes a managed scope, but cannot block the script.
    #[test]
    fn escaped_descendant_does_not_block_the_result() {
        let f = Fixture::scoped(ProcessScope::Managed);
        let started = Instant::now();
        let result =
            f.map(r#"run(program, args + ["parent", "escaped", beat, "leave"], #{timeout: 3})"#);
        assert!(started.elapsed() < Duration::from_secs(10));
        assert!(result["timed_out"].as_bool().unwrap());
        assert_beating(&f.file("beat"));
    }

    /// A host that ignores `SIGCHLD` never gets exit statuses. That must not look like success.
    #[test]
    fn lost_exit_status_is_an_error() {
        const ROLE: &str = "RHAI_TEST_IGNORES_SIGCHLD";
        if std::env::var_os(ROLE).is_none() {
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "unix::lost_exit_status_is_an_error"])
                .env(ROLE, "1")
                .status();
            assert!(status.unwrap().success());
            return;
        }
        // SAFETY: this process runs only this test.
        unsafe { libc::signal(libc::SIGCHLD, libc::SIG_IGN) };
        for scope in SCOPES {
            let engine = engine(
                SysConfig::default()
                    .process_scope(scope)
                    .programs(ProgramPolicy::Any),
            );
            for script in [
                r#"run("/bin/echo", ["hi"])"#,
                r#"start("/bin/echo", ["hi"]).wait()"#,
            ] {
                let error = support::sys_err(&engine, script);
                let SysError::Process { cause, report, .. } = &error else {
                    panic!("{error}")
                };
                assert!(matches!(**cause, SysError::Io { .. }));
                assert_eq!(report.stdout(), "hi\n");
                assert_eq!(report.exit_code(), None);
            }
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::*;

    #[test]
    fn batch_files_are_refused() {
        let dir = TempDir::new();
        for name in ["echo.cmd", "echo.BAT"] {
            let batch = dir.path().join(name);
            std::fs::write(&batch, "@echo off\r\n").unwrap();
            let mut scope = Scope::new();
            scope.push("batch", batch.to_str().unwrap().to_string());
            for call in ["run(batch)", "run(batch + \" .\")", "start(batch)"] {
                let error = engine(SysConfig::permissive())
                    .eval_with_scope::<Dynamic>(&mut scope, call)
                    .unwrap_err();
                let EvalAltResult::ErrorRuntime(error, _) = error.unwrap_inner() else {
                    panic!("expected a SysError")
                };
                assert!(
                    matches!(error.clone_cast::<SysError>(), SysError::Denied(_)),
                    "{call}"
                );
            }
        }
    }

    #[test]
    fn program_is_found_without_its_extension() {
        let engine = engine(
            SysConfig::default().programs(ProgramPolicy::AllowList(vec!["hostname".into()])),
        );
        assert!(engine.eval::<bool>(r#"run("hostname").success"#).unwrap());
    }

    /// Runs itself again, so that only that process has the planted file in its directory.
    #[test]
    fn script_path_and_cwd_do_not_select_the_program() {
        const ROOT: &str = "RHAI_TEST_PLANTED_ROOT";
        let Some(root) = std::env::var_os(ROOT) else {
            let dir = TempDir::new();
            std::fs::copy(
                std::env::current_exe().unwrap(),
                dir.path().join("rhai-planted.exe"),
            )
            .unwrap();
            let status = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "windows::script_path_and_cwd_do_not_select_the_program",
                ])
                .current_dir(dir.path())
                .env(ROOT, dir.path())
                .status();
            assert!(status.unwrap().success());
            return;
        };
        let mut scope = Scope::new();
        scope.push("root", root.to_str().unwrap().to_string());
        for policy in [
            ProgramPolicy::Any,
            ProgramPolicy::AllowList(vec!["rhai-planted".into()]),
        ] {
            let engine = engine(
                SysConfig::default()
                    .script_child_env(EnvPolicy::All)
                    .programs(policy),
            );
            let error = engine
                .eval_with_scope::<Map>(&mut scope, r#"run("rhai-planted", #{env: #{PATH: root}})"#)
                .unwrap_err();
            let EvalAltResult::ErrorRuntime(value, _) = error.unwrap_inner() else {
                panic!("expected a SysError")
            };
            assert!(matches!(
                value.clone_cast::<SysError>(),
                SysError::Io {
                    kind: std::io::ErrorKind::NotFound,
                    ..
                }
            ));
        }
    }
}
