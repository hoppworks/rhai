#![cfg(all(unix, feature = "sys"))]
//! Real OS child-custody loss while an isolated Engine host ignores SIGCHLD.

mod sys_support;

use rhai::packages::sys::{EnvPolicy, ProcessCause, ProcessScope, ProgramPolicy, SysConfig, SysError};
use rhai::{EvalAltResult, Map};
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use sys_support::{engine, TempDir};

const ROLE: &str = "RHAI_NATURAL_ECHILD_ROLE";
const ROOT: &str = "RHAI_NATURAL_ECHILD_ROOT";
const SCOPE: &str = "RHAI_NATURAL_ECHILD_SCOPE";
const API: &str = "RHAI_NATURAL_ECHILD_API";
const MODE: &str = "RHAI_NATURAL_ECHILD_MODE";
const FIXTURE: &str = "natural_echild_fixture";

#[derive(Clone, Copy)]
enum NaturalCase {
    NoPrimary,
    OutputFirst,
    TimeoutFirst,
}

impl NaturalCase {
    fn name(self) -> &'static str {
        match self {
            Self::NoPrimary => "no-primary",
            Self::OutputFirst => "output",
            Self::TimeoutFirst => "timeout",
        }
    }
}

const OUTPUT_CHILD: &str = r#"#!/bin/sh
set -eu
root=$RHAI_NATURAL_ECHILD_ROOT
printf 'pid=%s\n' "$$" > "$root/child-ready.tmp"
/bin/mv "$root/child-ready.tmp" "$root/child-ready"
i=0
while [ ! -f "$root/release" ]; do
  i=$((i + 1))
  [ "$i" -lt 200 ] || exit 98
  /bin/sleep 0.05
done
printf 'pid=%s output=1\n' "$$" > "$root/child-output.tmp"
/bin/mv "$root/child-output.tmp" "$root/child-output"
printf x
i=0
while [ ! -f "$root/exit-release" ]; do
  i=$((i + 1))
  [ "$i" -lt 200 ] || exit 99
  /bin/sleep 0.05
done
printf 'pid=%s exit=0\n' "$$" > "$root/child-exit.tmp"
/bin/mv "$root/child-exit.tmp" "$root/child-exit"
"#;

fn record(root: &Path, name: &str, value: &str) {
    let target = root.join(name);
    let temporary = target.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temporary, value).unwrap();
    fs::rename(temporary, target).unwrap();
}

fn wait_for(path: &Path, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    while !path.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(path.exists(), "fixture record did not arrive: {}", path.display());
}

fn quote_rhai(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn quote_shell(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn field<'a>(record: &'a str, name: &str) -> &'a str {
    record
        .split_whitespace()
        .find_map(|part| part.strip_prefix(name).and_then(|value| value.strip_prefix('=')))
        .unwrap_or_else(|| panic!("missing {name} in {record:?}"))
}

/// Each role is selected in a fresh process, so SIGCHLD never changes the test runner.
#[test]
fn natural_echild_fixture() {
    let Ok(role) = std::env::var(ROLE) else { return };
    let root = PathBuf::from(std::env::var_os(ROOT).expect("owned fixture root"));
    match role.as_str() {
        "child" => {
            let pid = std::process::id() as i32;
            let parent = unsafe { libc::getppid() };
            let group = unsafe { libc::getpgid(0) };
            assert!(group > 0);
            record(&root, "child-ready", &format!("pid={pid} parent={parent} group={group}\n"));
            wait_for(&root.join("release"), Duration::from_secs(10));
            io::stdout().write_all(b"natural-echild-output\n").unwrap();
            io::stdout().flush().unwrap();
            record(&root, "child-exit", &format!("pid={pid} exit=0\n"));
            std::process::exit(0);
        }
        "host" => {
            // SAFETY: this isolated process owns its signal disposition and exits after one run.
            let previous = unsafe { libc::signal(libc::SIGCHLD, libc::SIG_IGN) };
            assert_ne!(previous, libc::SIG_ERR, "ignore child exits in isolated Engine host");
            let scope = std::env::var(SCOPE).expect("selected process scope");
            let api = std::env::var(API).expect("selected public process API");
            let mode = std::env::var(MODE).expect("selected custody-loss case");
            let output_first = mode == "output";
            let timeout_first = mode == "timeout";
            assert!(output_first || timeout_first || mode == "no-primary", "unknown case {mode}");
            assert!(!timeout_first || api == "run", "spawn wait does not cancel on a timeout");
            let scope_value = match scope.as_str() {
                "direct" => ProcessScope::DirectChild,
                "managed" => ProcessScope::Managed,
                other => panic!("unknown process scope {other}"),
            };
            let executable = std::env::current_exe().unwrap().to_string_lossy().to_string();
            let program = if output_first || timeout_first {
                let script = root.join("natural-echild-output");
                fs::write(&script, OUTPUT_CHILD).unwrap();
                let mut permissions = fs::metadata(&script).unwrap().permissions();
                permissions.set_mode(0o700);
                fs::set_permissions(&script, permissions).unwrap();
                script.to_string_lossy().to_string()
            } else if cfg!(feature = "no_index") {
                let wrapper = root.join("natural-echild-child");
                fs::write(&wrapper, format!("#!/bin/sh\nexec {} --exact {FIXTURE} --nocapture --quiet\n", quote_shell(&executable))).unwrap();
                let mut permissions = fs::metadata(&wrapper).unwrap().permissions();
                permissions.set_mode(0o700);
                fs::set_permissions(&wrapper, permissions).unwrap();
                wrapper.to_string_lossy().to_string()
            } else {
                executable
            };
            let engine = engine(
                SysConfig::default()
                    .child_env(EnvPolicy::All)
                    .script_child_env(EnvPolicy::All)
                    .programs(ProgramPolicy::AllowList(vec![program.clone()]))
                    .process_scope(scope_value)
                    .max_output(if output_first { 0 } else { 4096 }),
            );
            let timeout = if timeout_first {
                if cfg!(feature = "no_float") {
                    "2"
                } else {
                    "2.0"
                }
            } else if cfg!(feature = "no_float") {
                "5"
            } else {
                "5.0"
            };
            let program = quote_rhai(&program);
            let args = if output_first || timeout_first || cfg!(feature = "no_index") {
                String::new()
            } else {
                format!("[\"--exact\", \"{FIXTURE}\", \"--nocapture\", \"--quiet\"], ")
            };
            let root_literal = quote_rhai(root.to_str().unwrap());
            let limit = if output_first { 0 } else { 4096 };
            let options = format!("#{{ env_clear: true, env: #{{ \"{ROLE}\": \"child\", \"{ROOT}\": {root_literal} }}, max_output: {limit} }}");
            let script = match api.as_str() {
                "run" => format!("run({program}, {args}#{{ env_clear: true, env: #{{ \"{ROLE}\": \"child\", \"{ROOT}\": {root_literal} }}, timeout: {timeout}, max_output: {limit} }})"),
                "spawn_wait" => format!("let child = spawn({program}, {args}{options}); child.wait()"),
                other => panic!("unknown public process API {other}"),
            };
            let error = engine.eval::<Map>(&script).expect_err("auto-reaped child must not be reported as a successful run");
            let sys_error = match error.as_ref() {
                EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast::<SysError>().expect("typed SysError"),
                other => panic!("expected runtime SysError, got {other:?}"),
            };
            let (cause, report) = match &sys_error {
                SysError::Process { cause, report } => (cause, report),
                other => panic!("expected process report, got {other:?}"),
            };
            let echild = io::Error::from_raw_os_error(libc::ECHILD);
            let wait_operation = if api == "run" { "wait for process" } else { "wait for child" };
            if output_first {
                let expected_limit_message = if api == "run" { "exceeded 0 output bytes" } else { "exceeded max_output of 0 bytes" };
                assert!(matches!(cause, ProcessCause::OutputLimit(message) if message.contains(expected_limit_message)), "first OutputLimit must survive natural ECHILD: {cause:?}");
                assert!(report.stdout_bytes().is_empty(), "zero cap captured stdout bytes: {report:?}");
            } else if timeout_first {
                assert!(matches!(cause, ProcessCause::Timeout(message) if message.contains("exceeded deadline")), "first Timeout must survive natural ECHILD: {cause:?}");
                assert!(report.stdout_bytes().is_empty(), "held child produced unexpected stdout: {report:?}");
            } else {
                assert!(
                    matches!(cause, ProcessCause::Io { op, kind, message, .. }
                        if *op == wait_operation && *kind == echild.kind() && message == &echild.to_string()),
                    "natural ECHILD must retain the OS wait error: {cause:?}"
                );
            }
            assert!(report.exit_code().is_none(), "auto-reaped child has no observed exit status: {report:?}");
            assert!(report.exit_signal().is_none(), "auto-reaped child has no observed exit signal: {report:?}");
            assert!(!report.timed_out(), "lost custody cannot certify completed timeout cleanup: {report:?}");
            assert!(
                report.cleanup_diagnostics().iter().any(|d| d.operation() == "reap child" && d.message().contains("custody was lost")),
                "lost child custody needs an honest diagnostic: {report:?}"
            );
            if output_first {
                record(&root, "api-result", &format!("api={api} scope={scope} cause=OutputLimit custody=ECHILD exit=None timed_out=false custody_lost=true stdout_len=0\n"));
            } else if timeout_first {
                record(&root, "api-result", &format!("api={api} scope={scope} cause=Timeout custody=ECHILD exit=None timed_out=false custody_lost=true stdout_len=0\n"));
            } else {
                record(&root, "api-result", &format!("api={api} scope={scope} cause=Io errno=ECHILD wait_op={} exit=None timed_out=false custody_lost=true\n", wait_operation.replace(' ', "_")));
            }
        }
        other => panic!("unknown fixture role {other}"),
    }
}

struct OwnedHost {
    root: PathBuf,
    host: Option<Child>,
}

impl Drop for OwnedHost {
    fn drop(&mut self) {
        let _ = fs::write(self.root.join("release"), b"release fixture child\n");
        let _ = fs::write(self.root.join("exit-release"), b"retire any surviving fixture child\n");
        // Let the exact recorded child take its own bounded exit before retiring
        // the host and fixture root, including after a failed outer assertion.
        let child_pid = fs::read_to_string(self.root.join("child-ready"))
            .ok()
            .and_then(|ready| ready.split_whitespace().find_map(|part| part.strip_prefix("pid="))?.parse::<i32>().ok());
        if let Some(pid) = child_pid {
            let deadline = Instant::now() + Duration::from_secs(11);
            while unsafe { libc::kill(pid, 0) } == 0 && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(10));
            }
        }
        if let Some(mut host) = self.host.take() {
            if host.try_wait().ok().flatten().is_none() {
                let _ = host.kill();
            }
            let _ = host.wait();
        }
    }
}

fn ps_field(pid: i32, name: &str) -> String {
    let output = Command::new("/bin/ps")
        .args(["-o", &format!("{name}="), "-p", &pid.to_string()])
        .output()
        .expect("read exact fixture process from the OS");
    assert!(output.status.success(), "ps {name} failed for {pid}: {output:?}");
    String::from_utf8(output.stdout).expect("OS process field is UTF-8").trim().to_string()
}

fn check_natural_echild(api: &str, scope: &str, case: NaturalCase) {
    let output_first = matches!(case, NaturalCase::OutputFirst);
    let timeout_first = matches!(case, NaturalCase::TimeoutFirst);
    let fixture = TempDir::new();
    let root = fixture.path();
    let host = Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", FIXTURE, "--nocapture", "--quiet"])
        .env_clear()
        .env(ROLE, "host")
        .env(ROOT, root)
        .env(SCOPE, scope)
        .env(API, api)
        .env(MODE, case.name())
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("start isolated Engine host");
    let mut owned = OwnedHost { root: root.to_path_buf(), host: Some(host) };
    let host_pid = owned.host.as_ref().unwrap().id() as i32;
    wait_for(&root.join("child-ready"), Duration::from_secs(4));
    let ready = fs::read_to_string(root.join("child-ready")).unwrap();
    let child_pid: i32 = field(&ready, "pid").parse().unwrap();
    let parent: i32 = if output_first || timeout_first { ps_field(child_pid, "ppid").parse().unwrap() } else { field(&ready, "parent").parse().unwrap() };
    let group: i32 = if output_first || timeout_first { ps_field(child_pid, "pgid").parse().unwrap() } else { field(&ready, "group").parse().unwrap() };
    if output_first || timeout_first {
        let script = root.join("natural-echild-output");
        assert_eq!(fs::read_to_string(&script).unwrap(), OUTPUT_CHILD, "output child script changed");
        assert_eq!(fs::metadata(&script).unwrap().permissions().mode() & 0o777, 0o700);
    } else if cfg!(feature = "no_index") {
        let wrapper = root.join("natural-echild-child");
        let executable = std::env::current_exe().unwrap().to_string_lossy().to_string();
        let expected = format!("#!/bin/sh\nexec {} --exact {FIXTURE} --nocapture --quiet\n", quote_shell(&executable));
        assert_eq!(fs::read_to_string(&wrapper).unwrap(), expected, "scalar API wrapper must select only the owned child fixture");
        assert_eq!(fs::metadata(&wrapper).unwrap().permissions().mode() & 0o777, 0o700);
    }
    assert_eq!(parent, host_pid, "fixture child has a different parent: {ready}");
    assert_eq!(unsafe { libc::getpgid(child_pid) }, group, "live fixture group changed");
    assert_eq!(unsafe { libc::kill(child_pid, 0) }, 0, "fixture child not live before release");
    if scope == "managed" {
        assert_eq!(group, child_pid, "Managed child needs its own process group");
    }
    if !timeout_first {
        fs::write(root.join("release"), b"observed live child; continue fixture\n").unwrap();
    }
    if output_first {
        wait_for(&root.join("child-output"), Duration::from_secs(5));
        assert_eq!(fs::read_to_string(root.join("child-output")).unwrap(), format!("pid={child_pid} output=1\n"));
        eprintln!("natural_echild_output_started api={api} scope={scope} host={host_pid} child={child_pid}");
    }
    let deadline = Instant::now() + Duration::from_secs(9);
    let status = loop {
        match owned.host.as_mut().unwrap().try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            other => panic!("isolated Engine host did not finish: {other:?}"),
        }
    };
    owned.host = None;
    if output_first || timeout_first {
        assert!(!root.join("child-exit").exists(), "child exited on its own before Engine cancellation");
    } else {
        let exited = fs::read_to_string(root.join("child-exit")).expect("child exit record");
        assert_eq!(exited, format!("pid={child_pid} exit=0\n"));
    }
    assert_eq!(unsafe { libc::kill(child_pid, 0) }, -1, "auto-reaped child still exists");
    assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    if (output_first || timeout_first) && scope == "managed" {
        assert_eq!(unsafe { libc::kill(-group, 0) }, -1, "managed child group remains present");
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }
    eprintln!("natural_echild_cleanup api={api} scope={scope} host={host_pid} child={child_pid} group={group} child=ESRCH");
    assert!(status.success(), "isolated Engine host failed after exact child cleanup: {status}");
    let api_record = fs::read_to_string(root.join("api-result")).expect("public Engine result");
    let wait_operation = if api == "run" { "wait for process" } else { "wait for child" };
    let actual = if output_first {
        format!("api={api} scope={scope} cause=OutputLimit custody=ECHILD exit=None timed_out=false custody_lost=true stdout_len=0")
    } else if timeout_first {
        format!("api={api} scope={scope} cause=Timeout custody=ECHILD exit=None timed_out=false custody_lost=true stdout_len=0")
    } else {
        format!("api={api} scope={scope} cause=Io errno=ECHILD wait_op={} exit=None timed_out=false custody_lost=true", wait_operation.replace(' ', "_"))
    };
    assert!(api_record.contains(&actual), "unexpected Engine result: {api_record}");
    eprintln!(
        "natural_echild api={api} scope={scope} host={host_pid} child={child_pid} group={group} cause={} custody_lost=true child=ESRCH",
        if output_first {
            "OutputLimit"
        } else if timeout_first {
            "Timeout"
        } else {
            "Io"
        }
    );
    let expected = if std::env::var_os("RHAI_NATURAL_ECHILD_WRONG_EXPECTATION").is_some() {
        if timeout_first {
            "cause=OutputLimit"
        } else {
            "cause=Timeout"
        }
    } else if output_first {
        "cause=OutputLimit"
    } else if timeout_first {
        "cause=Timeout"
    } else {
        "cause=Io"
    };
    assert!(api_record.contains(expected), "deliberately wrong cause expectation after exact cleanup: expected {expected}, observed {api_record}");
}

#[test]
fn direct_run_reports_natural_echild_without_success() {
    check_natural_echild("run", "direct", NaturalCase::NoPrimary);
}

#[test]
fn managed_run_reports_natural_echild_without_success() {
    check_natural_echild("run", "managed", NaturalCase::NoPrimary);
}

#[test]
fn direct_spawn_wait_reports_natural_echild_without_success() {
    check_natural_echild("spawn_wait", "direct", NaturalCase::NoPrimary);
}

#[test]
fn managed_spawn_wait_reports_natural_echild_without_success() {
    check_natural_echild("spawn_wait", "managed", NaturalCase::NoPrimary);
}

#[test]
fn direct_run_keeps_output_limit_before_natural_echild() {
    check_natural_echild("run", "direct", NaturalCase::OutputFirst);
}

#[test]
fn managed_run_keeps_output_limit_before_natural_echild() {
    check_natural_echild("run", "managed", NaturalCase::OutputFirst);
}

#[test]
fn direct_spawn_wait_keeps_output_limit_before_natural_echild() {
    check_natural_echild("spawn_wait", "direct", NaturalCase::OutputFirst);
}

#[test]
fn managed_spawn_wait_keeps_output_limit_before_natural_echild() {
    check_natural_echild("spawn_wait", "managed", NaturalCase::OutputFirst);
}

#[test]
fn direct_run_keeps_timeout_before_natural_echild() {
    check_natural_echild("run", "direct", NaturalCase::TimeoutFirst);
}

#[test]
fn managed_run_keeps_timeout_before_natural_echild() {
    check_natural_echild("run", "managed", NaturalCase::TimeoutFirst);
}
