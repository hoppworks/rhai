#![cfg(all(unix, feature = "sys", not(feature = "no_index")))]
//! Real OS child-custody loss while an isolated Engine host ignores SIGCHLD.

mod sys_support;

use rhai::packages::sys::{ProcessCause, ProcessScope, ProgramPolicy, SysConfig, SysError};
use rhai::{EvalAltResult, Map};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use sys_support::{engine, TempDir};

const ROLE: &str = "RHAI_NATURAL_ECHILD_ROLE";
const ROOT: &str = "RHAI_NATURAL_ECHILD_ROOT";
const SCOPE: &str = "RHAI_NATURAL_ECHILD_SCOPE";
const FIXTURE: &str = "natural_echild_fixture";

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
            let scope_value = match scope.as_str() {
                "direct" => ProcessScope::DirectChild,
                "managed" => ProcessScope::Managed,
                other => panic!("unknown process scope {other}"),
            };
            let executable = std::env::current_exe().unwrap().to_string_lossy().to_string();
            let engine = engine(
                SysConfig::default()
                    .programs(ProgramPolicy::AllowList(vec![executable.clone()]))
                    .process_scope(scope_value)
                    .max_output(4096),
            );
            let timeout = if cfg!(feature = "no_float") { "5" } else { "5.0" };
            let script = format!(
                "run({}, [\"--exact\", \"{FIXTURE}\", \"--nocapture\", \"--quiet\"], #{{ env_clear: true, env: #{{ \"{ROLE}\": \"child\", \"{ROOT}\": {} }}, timeout: {timeout}, max_output: 4096 }})",
                quote_rhai(&executable),
                quote_rhai(root.to_str().unwrap()),
            );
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
            assert!(
                matches!(cause, ProcessCause::Io { op: "wait for process", kind, message, .. }
                    if *kind == echild.kind() && message == &echild.to_string()),
                "natural ECHILD must retain the OS wait error: {cause:?}"
            );
            assert!(report.exit_code().is_none(), "auto-reaped child has no observed exit status: {report:?}");
            assert!(report.exit_signal().is_none(), "auto-reaped child has no observed exit signal: {report:?}");
            assert!(!report.timed_out(), "lost custody is not a completed timeout: {report:?}");
            assert!(
                report.cleanup_diagnostics().iter().any(|d| d.operation() == "reap child" && d.message().contains("custody was lost")),
                "lost child custody needs an honest diagnostic: {report:?}"
            );
            record(&root, "api-result", &format!("scope={scope} cause=Io errno=ECHILD wait_op=wait_for_process exit=None timed_out=false custody_lost=true\n"));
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

fn check_natural_echild(scope: &str) {
    let fixture = TempDir::new();
    let root = fixture.path();
    let host = Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", FIXTURE, "--nocapture", "--quiet"])
        .env_clear()
        .env(ROLE, "host")
        .env(ROOT, root)
        .env(SCOPE, scope)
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
    let parent: i32 = field(&ready, "parent").parse().unwrap();
    let group: i32 = field(&ready, "group").parse().unwrap();
    assert_eq!(parent, host_pid, "fixture child has a different parent: {ready}");
    assert_eq!(unsafe { libc::getpgid(child_pid) }, group, "live fixture group changed");
    assert_eq!(unsafe { libc::kill(child_pid, 0) }, 0, "fixture child not live before release");
    if scope == "managed" {
        assert_eq!(group, child_pid, "Managed child needs its own process group");
    }
    fs::write(root.join("release"), b"observed live child; exit now\n").unwrap();
    let deadline = Instant::now() + Duration::from_secs(9);
    let status = loop {
        match owned.host.as_mut().unwrap().try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            other => panic!("isolated Engine host did not finish: {other:?}"),
        }
    };
    assert!(status.success(), "isolated Engine host failed: {status}");
    owned.host = None;
    let exited = fs::read_to_string(root.join("child-exit")).expect("child exit record");
    assert_eq!(exited, format!("pid={child_pid} exit=0\n"));
    let api = fs::read_to_string(root.join("api-result")).expect("public Engine result");
    assert!(api.contains(&format!("scope={scope} cause=Io errno=ECHILD wait_op=wait_for_process exit=None timed_out=false custody_lost=true")), "unexpected Engine result: {api}");
    assert_eq!(unsafe { libc::kill(child_pid, 0) }, -1, "auto-reaped child still exists");
    assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    eprintln!("natural_echild scope={scope} host={host_pid} child={child_pid} group={group} cause=Io errno=ECHILD custody_lost=true child=ESRCH");
    let expected = if std::env::var_os("RHAI_NATURAL_ECHILD_WRONG_EXPECTATION").is_some() { "cause=Timeout" } else { "cause=Io" };
    assert!(api.contains(expected), "deliberately wrong cause expectation after exact cleanup: expected {expected}, observed {api}");
}

#[test]
fn direct_run_reports_natural_echild_without_success() {
    check_natural_echild("direct");
}

#[test]
fn managed_run_reports_natural_echild_without_success() {
    check_natural_echild("managed");
}
