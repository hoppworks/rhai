#![cfg(all(target_os = "macos", feature = "sys", not(feature = "no_index")))]
//! Native Managed scope boundary while a separate parent holds a group member as a zombie.

mod sys_support;

use rhai::packages::sys::{EnvPolicy, ProcessCause, ProcessScope, ProgramPolicy, SysConfig, SysError};
use rhai::{Engine, EvalAltResult, Map};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use sys_support::{engine, TempDir};

const ROLE: &str = "RHAI_DARWIN_HELD_ZOMBIE_ROLE";
const ROOT: &str = "RHAI_DARWIN_HELD_ZOMBIE_ROOT";
const GROUP: &str = "RHAI_DARWIN_HELD_ZOMBIE_GROUP";
const FIXTURE: &str = "foreign_zombie_fixture";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Identity {
    pid: i32,
    parent: i32,
    group: i32,
    start_seconds: u64,
    start_micros: u64,
    state: u32,
}

impl Identity {
    fn same_process(self, other: Self) -> bool {
        (self.pid, self.parent, self.group, self.start_seconds, self.start_micros) == (other.pid, other.parent, other.group, other.start_seconds, other.start_micros)
    }
}

fn identity(pid: i32) -> Option<Identity> {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: libproc receives exactly one writable proc_bsdinfo and only complete
    // successful results are read.
    let received = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, info.as_mut_ptr().cast(), size) };
    if received == 0 && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
        return None;
    }
    assert_eq!(received, size, "native process identity read failed for {pid}");
    // SAFETY: the successful call initialized the complete structure.
    let info = unsafe { info.assume_init() };
    assert_eq!(info.pbi_pid, pid as u32);
    Some(Identity {
        pid,
        parent: info.pbi_ppid as i32,
        group: info.pbi_pgid as i32,
        start_seconds: info.pbi_start_tvsec,
        start_micros: info.pbi_start_tvusec,
        state: info.pbi_status,
    })
}

fn atomic_record(root: &Path, name: &str, value: &str) {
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

/// Each role is a fresh OS process selected by this exact libtest entry.
#[test]
fn foreign_zombie_fixture() {
    let Ok(role) = std::env::var(ROLE) else { return };
    let root = PathBuf::from(std::env::var_os(ROOT).expect("owned fixture root"));
    match role.as_str() {
        "leader" => {
            let own = identity(std::process::id() as i32).expect("live managed leader identity");
            atomic_record(&root, "leader-record", &format!("pid={} parent={} group={} start={}:{}\n", own.pid, own.parent, own.group, own.start_seconds, own.start_micros));
            wait_for(&root.join("identity-ack"), Duration::from_secs(5));
            io::stdout().write_all(b"T").unwrap();
            io::stdout().flush().unwrap();
            wait_for(&root.join("leader-release"), Duration::from_secs(12));
        }
        "worker" => {
            let group: i32 = std::env::var(GROUP).unwrap().parse().unwrap();
            // SAFETY: this test-owned child joins the live leader's group in the
            // inherited session; its separate parent deliberately holds its exit.
            assert_eq!(unsafe { libc::setpgid(0, group) }, 0);
            let own = identity(std::process::id() as i32).expect("live foreign worker identity");
            atomic_record(&root, "worker-record", &format!("pid={} parent={} group={} start={}:{}\n", own.pid, own.parent, own.group, own.start_seconds, own.start_micros));
            std::process::exit(0);
        }
        "host" => {
            let executable = std::env::current_exe().unwrap().to_string_lossy().to_string();
            let config = SysConfig::default()
                .child_env(EnvPolicy::All)
                .script_child_env(EnvPolicy::All)
                .programs(ProgramPolicy::AllowList(vec![executable.clone()]))
                .process_scope(ProcessScope::Managed)
                .max_output(4096);
            let engine: Engine = engine(config);
            let root_literal = quote_rhai(root.to_str().unwrap());
            let timeout = if cfg!(feature = "no_float") { "2" } else { "2.0" };
            atomic_record(&root, "host-record", &format!("pid={}\n", std::process::id()));
            let script = format!(
                "run({}, [\"--exact\", \"{FIXTURE}\", \"--nocapture\", \"--quiet\"], #{{ env_clear: true, env: #{{ \"{ROLE}\": \"leader\", \"{ROOT}\": {root_literal} }}, timeout: {timeout}, max_output: 4096 }})",
                quote_rhai(&executable)
            );
            let error = engine.eval::<Map>(&script).expect_err("held foreign zombie must prevent complete Managed return");
            let sys_error = match error.as_ref() {
                EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast::<SysError>().expect("typed SysError"),
                other => panic!("expected runtime SysError, got {other:?}"),
            };
            let (cause, report) = match &sys_error {
                SysError::Process { cause, report } => (cause, report),
                other => panic!("expected process report, got {other:?}"),
            };
            assert!(matches!(cause, ProcessCause::Timeout(_)), "primary deadline cause changed: {cause:?}");
            assert_eq!(report.stdout_bytes(), b"\nrunning 1 test\nT");
            assert!(report.cleanup_diagnostics().iter().any(|d| d.operation() == "observe process group closure"), "held group needs a cleanup diagnostic: {report:?}");
            atomic_record(&root, "api-result", &format!("host={} cause=Timeout group_incomplete=true captured_T=true diagnostics={}\n", std::process::id(), report.cleanup_diagnostics().len()));
            wait_for(&root.join("host-release"), Duration::from_secs(8));
        }
        other => panic!("unknown fixture role {other}"),
    }
}

struct OwnedFixture {
    root: PathBuf,
    host: Option<Child>,
    worker: Option<Child>,
    leader: Option<Identity>,
}

impl Drop for OwnedFixture {
    fn drop(&mut self) {
        for marker in ["identity-ack", "leader-release", "host-release"] {
            let _ = fs::write(self.root.join(marker), b"fixture cleanup\n");
        }
        if let Some(leader) = self.leader {
            if identity(leader.pid).is_some_and(|now| now.same_process(leader)) {
                // SAFETY: the exact PID/start/group identity still belongs to this fixture.
                unsafe { libc::kill(leader.pid, libc::SIGKILL) };
            }
        }
        for child in [&mut self.worker, &mut self.host] {
            if let Some(mut child) = child.take() {
                if child.try_wait().ok().flatten().is_none() {
                    let _ = child.kill();
                }
                let _ = child.wait();
            }
        }
    }
}

fn record_pid(path: &Path) -> i32 {
    fs::read_to_string(path)
        .unwrap()
        .split_whitespace()
        .find_map(|field| field.strip_prefix("pid="))
        .unwrap()
        .parse()
        .unwrap()
}

#[derive(Debug)]
struct ZombieObservation {
    state: String,
    parent: i32,
    group: i32,
}

fn zombie_observation(pid: i32) -> Option<ZombieObservation> {
    let output = Command::new("/bin/ps")
        .args(["-o", "stat=", "-o", "ppid=", "-o", "pgid=", "-p"])
        .arg(pid.to_string())
        .output()
        .expect("read held child through native ps");
    if !output.status.success() {
        assert_eq!(output.status.code(), Some(1), "native ps did not return its observed no-match status for {pid}: {output:?}");
        assert!(output.stdout.is_empty() && output.stderr.is_empty(), "native ps failed while checking process {pid}: {output:?}");
        return None;
    }
    let text = String::from_utf8(output.stdout).expect("native ps text");
    let mut fields = text.split_whitespace();
    let observation = ZombieObservation {
        state: fields.next().expect("native process state").to_owned(),
        parent: fields.next().expect("native parent PID").parse().unwrap(),
        group: fields.next().expect("native process group").parse().unwrap(),
    };
    assert!(fields.next().is_none(), "unexpected native process fields");
    Some(observation)
}

#[test]
fn managed_timeout_reports_incomplete_cleanup_while_foreign_zombie_is_held() {
    let fixture = TempDir::new();
    let root = fixture.path();
    let executable = std::env::current_exe().unwrap();
    let host = Command::new(&executable)
        .args(["--exact", FIXTURE, "--nocapture", "--quiet"])
        .env_clear()
        .env(ROLE, "host")
        .env(ROOT, root)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("start separate Engine host");
    let mut owned = OwnedFixture {
        root: root.to_path_buf(),
        host: Some(host),
        worker: None,
        leader: None,
    };
    wait_for(&root.join("host-record"), Duration::from_secs(3));
    wait_for(&root.join("leader-record"), Duration::from_secs(3));
    let host_pid = record_pid(&root.join("host-record"));
    let leader_pid = record_pid(&root.join("leader-record"));
    assert_eq!(host_pid, owned.host.as_ref().unwrap().id() as i32);
    let host_before = identity(host_pid).expect("Engine host remains live");
    let leader_before = identity(leader_pid).expect("managed leader remains live");
    owned.leader = Some(leader_before);
    assert_eq!(host_before.parent, std::process::id() as i32);
    assert_eq!(leader_before.parent, host_pid);
    assert_eq!(leader_before.group, leader_pid);
    assert_ne!(leader_pid, host_before.group);

    let worker = Command::new(&executable)
        .args(["--exact", FIXTURE, "--nocapture", "--quiet"])
        .env_clear()
        .env(ROLE, "worker")
        .env(ROOT, root)
        .env(GROUP, leader_pid.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("start separately parented group worker");
    let worker_pid = worker.id() as i32;
    owned.worker = Some(worker);
    wait_for(&root.join("worker-record"), Duration::from_secs(3));
    assert_eq!(record_pid(&root.join("worker-record")), worker_pid);
    let worker_record = fs::read_to_string(root.join("worker-record")).unwrap();
    assert!(worker_record.contains(&format!("parent={} group={leader_pid} start=", std::process::id())), "foreign worker did not record its native parent/group/start: {worker_record}");
    let zombie_deadline = Instant::now() + Duration::from_secs(2);
    let worker_zombie = loop {
        let current = zombie_observation(worker_pid).expect("unreaped foreign worker remains visible");
        if current.state.starts_with('Z') {
            break current;
        }
        assert!(Instant::now() < zombie_deadline, "foreign worker did not become a held zombie: {current:?}");
        thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(worker_zombie.parent, std::process::id() as i32);
    assert_eq!(worker_zombie.group, leader_pid);
    // SAFETY: signal zero queries only this fixture's still-live group.
    assert_eq!(unsafe { libc::kill(-leader_pid, 0) }, 0);
    fs::write(root.join("identity-ack"), b"live leader and held zombie verified\n").unwrap();

    wait_for(&root.join("api-result"), Duration::from_secs(7));
    let api = fs::read_to_string(root.join("api-result")).unwrap();
    assert!(api.contains("cause=Timeout group_incomplete=true captured_T=true"), "public API result: {api}");
    let worker_at_return = zombie_observation(worker_pid).expect("held zombie survives API return");
    assert!(worker_at_return.state.starts_with('Z'));
    assert_eq!((worker_at_return.parent, worker_at_return.group), (worker_zombie.parent, worker_zombie.group));
    assert!(identity(leader_pid).is_none(), "direct managed leader remains visible to libproc");
    assert!(zombie_observation(leader_pid).is_none(), "direct managed leader remains visible to ps");
    let host_at_return = identity(host_pid).expect("Engine host survives API return");
    assert!(host_at_return.same_process(host_before));
    // SAFETY: this queries only the original child-led group while its foreign
    // zombie is held; Darwin reports EPERM rather than closure.
    assert_eq!(unsafe { libc::kill(-leader_pid, 0) }, -1);
    assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::EPERM));
    eprintln!("darwin_held_zombie_boundary host={host_pid} leader={leader_pid} worker={worker_pid} group={leader_pid} worker_state=Z group_errno=EPERM cause=Timeout incomplete=true");

    let worker_status = owned.worker.as_mut().unwrap().wait().expect("reap exact foreign zombie");
    owned.worker = None;
    assert!(worker_status.success());
    assert!(identity(worker_pid).is_none(), "worker remains after exact reap");
    // SAFETY: after exact foreign reap the fixture group must be gone.
    assert_eq!(unsafe { libc::kill(-leader_pid, 0) }, -1);
    assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    fs::write(root.join("host-release"), b"foreign worker reaped\n").unwrap();
    let host_status = owned.host.as_mut().unwrap().wait().expect("reap Engine host");
    owned.host = None;
    assert!(host_status.success());
    assert!(identity(host_pid).is_none(), "Engine host remains after exact reap");
    eprintln!("darwin_held_zombie_cleanup host={host_pid} leader={leader_pid} worker={worker_pid} group={leader_pid} all=ESRCH");
    if std::env::var_os("RHAI_DARWIN_HELD_WRONG_EXPECTATION").is_some() {
        assert!(!worker_at_return.state.starts_with('Z'), "deliberately wrong held-zombie expectation after exact cleanup");
    }
}
