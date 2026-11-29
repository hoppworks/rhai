//! Helpers shared by the `sys` package tests.
#![allow(dead_code)]

use rhai::packages::sys::{SysConfig, SysError, SysPackage};
use rhai::packages::Package;
use rhai::{Engine, EvalAltResult};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const ENV_FIXTURE_TEST: &str = "RHAI_SYS_ENV_FIXTURE_TEST";
const ENV_FIXTURE_MARKER: &str = "RHAI_SYS_ENV_FIXTURE_MARKER";
const ENV_FIXTURE_OUTPUT_LIMIT: usize = 16 * 1024;

struct FixtureOutput {
    prefix: Vec<u8>,
    truncated: bool,
}

fn drain_fixture_output(mut reader: impl Read) -> io::Result<FixtureOutput> {
    let mut prefix = Vec::new();
    let mut truncated = false;
    let mut chunk = [0_u8; 8192];
    loop {
        let count = reader.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        let retained = count.min(ENV_FIXTURE_OUTPUT_LIMIT - prefix.len());
        prefix.extend_from_slice(&chunk[..retained]);
        truncated |= retained < count;
    }
    Ok(FixtureOutput { prefix, truncated })
}

fn collected_fixture_output(
    reader: std::thread::JoinHandle<io::Result<FixtureOutput>>,
    stream: &str,
) -> Result<String, String> {
    let output = reader
        .join()
        .map_err(|_| format!("{stream} fixture reader panicked"))?
        .map_err(|error| format!("read fixture {stream}: {error}"))?;
    let mut text = String::from_utf8_lossy(&output.prefix).into_owned();
    if output.truncated {
        text.push_str("\n[fixture output truncated]\n");
    }
    Ok(text)
}

/// Run one environment assertion in a process whose environment was explicitly built
/// for that fixture. The child receives the exact test name so it cannot recurse.
pub fn run_env_fixture(test_name: &str, vars: &[(&str, std::ffi::OsString)]) -> bool {
    if std::env::var(ENV_FIXTURE_TEST).as_deref() == Ok(test_name) {
        let marker = std::env::var_os(ENV_FIXTURE_MARKER).expect("fixture selection marker");
        std::fs::write(marker, b"selected").expect("record selected environment fixture");
        return true;
    }

    let parent_cwd = std::env::current_dir().expect("read parent fixture cwd");
    let parent_env = vars
        .iter()
        .map(|(name, _)| (*name, std::env::var_os(name)))
        .chain([ENV_FIXTURE_TEST, ENV_FIXTURE_MARKER].into_iter().map(|name| (name, std::env::var_os(name))))
        .collect::<Vec<_>>();

    let marker_root = TempDir::new();
    let marker = marker_root.path().join("selected");
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    command
        .args(["--exact", test_name, "--nocapture"])
        .env_clear()
        .env(ENV_FIXTURE_TEST, test_name)
        .env(ENV_FIXTURE_MARKER, &marker)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in vars {
        command.env(name, value);
    }

    let mut child = command.spawn().expect("spawn isolated environment fixture");
    let stdout = child.stdout.take().expect("piped fixture stdout");
    let stderr = child.stderr.take().expect("piped fixture stderr");
    let stdout_reader = std::thread::Builder::new()
        .name("rhai-env-fixture-stdout".into())
        .spawn(move || drain_fixture_output(stdout))
        .unwrap_or_else(|error| {
            let _ = child.kill();
            let _ = child.wait();
            panic!("start fixture stdout reader: {error}");
        });
    let stderr_reader = match std::thread::Builder::new()
        .name("rhai-env-fixture-stderr".into())
        .spawn(move || drain_fixture_output(stderr))
    {
        Ok(reader) => reader,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout_reader.join();
            panic!("start fixture stderr reader: {error}");
        }
    };
    enum End {
        Exited(std::process::ExitStatus),
        TimedOut,
        PollError(io::Error),
    }
    let deadline = Instant::now() + Duration::from_secs(30);
    let end = loop {
        match child.try_wait() {
            Ok(Some(status)) => break End::Exited(status),
            Ok(None) if Instant::now() >= deadline => break End::TimedOut,
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(error) => break End::PollError(error),
        }
    };
    let termination = if matches!(&end, End::Exited(_)) {
        None
    } else {
        Some(child.kill())
    };
    let reaped = child.wait();
    let stdout = collected_fixture_output(stdout_reader, "stdout");
    let stderr = collected_fixture_output(stderr_reader, "stderr");
    match end {
        End::Exited(status) => {
            assert_eq!(reaped.expect("reap environment fixture"), status);
            let stdout = stdout.unwrap_or_else(|error| panic!("{error}"));
            let stderr = stderr.unwrap_or_else(|error| panic!("{error}"));
            assert!(
                status.success(),
                "environment fixture {test_name} failed ({status}):\nstdout:\n{}\nstderr:\n{}",
                stdout,
                stderr
            );
            let selected = std::fs::read(&marker).unwrap_or_else(|error| {
                panic!(
                    "environment fixture {test_name} did not run its exact selected test: {error}; stdout:\n{}\nstderr:\n{}",
                    stdout,
                    stderr
                )
            });
            assert_eq!(selected, b"selected", "environment fixture {test_name} selection marker");
            for (name, before) in parent_env {
                assert_eq!(std::env::var_os(name), before, "environment fixture {test_name} changed parent variable {name}");
            }
            assert_eq!(std::env::current_dir().expect("reread parent fixture cwd"), parent_cwd, "environment fixture {test_name} changed parent cwd");
            false
        }
        End::TimedOut => panic!(
            "environment fixture {test_name} timed out after 30 seconds: terminate={termination:?} reap={reaped:?} stdout={stdout:?} stderr={stderr:?}"
        ),
        End::PollError(error) => panic!(
            "poll environment fixture {test_name}: {error}; terminate={termination:?} reap={reaped:?} stdout={stdout:?} stderr={stderr:?}"
        ),
    }
}

/// A fresh, empty directory under the system temp directory, removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let temporary = std::env::temp_dir();
        for _ in 0..100 {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = temporary.join(format!("rhai-sys-test-{}-{}-{n}", std::process::id(), std::thread::current().name().unwrap_or("t").replace("::", "_")));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create exact sys fixture root {}: {error}", path.display()),
            }
        }
        panic!("cannot create a unique sys fixture in {}", temporary.display())
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
    /// The path as a string with forward slashes, for use inside scripts.
    pub fn as_script_path(&self) -> String {
        self.0.to_str().unwrap().replace('\\', "/")
    }
    pub fn write(&self, rel: &str, data: impl AsRef<[u8]>) {
        let p = self.0.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(p, data).unwrap();
    }
    pub fn read(&self, rel: &str) -> Vec<u8> {
        std::fs::read(self.0.join(rel)).unwrap()
    }
    pub fn exists(&self, rel: &str) -> bool {
        self.0.join(rel).exists()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// An engine with the `sys` package registered under `config`.
pub fn engine(config: SysConfig) -> Engine {
    let mut engine = Engine::new();
    SysPackage::new(config).expect("SysPackage::new").register_into_engine(&mut engine);
    engine
}

/// Run `script`, expecting it to fail with a `SysError`, and return that error.
pub fn sys_err(engine: &Engine, script: &str) -> SysError {
    let err = engine.run(script).expect_err("script should fail with a SysError");
    match *err {
        EvalAltResult::ErrorRuntime(value, _) => value.try_cast::<SysError>().expect("ErrorRuntime should carry a SysError"),
        other => panic!("expected ErrorRuntime, got {other:?}"),
    }
}

/// Run `script`, expecting a `SysError`, and return its variant name.
pub fn err_kind(engine: &Engine, script: &str) -> &'static str {
    sys_err(engine, script).kind()
}

#[cfg(test)]
mod tests {
    use super::{run_env_fixture, TempDir};
    use std::path::PathBuf;

    #[test]
    fn temp_dir_does_not_adopt_an_existing_candidate() {
        const TEST: &str = "sys_support::tests::temp_dir_does_not_adopt_an_existing_candidate";
        if !run_env_fixture(TEST, &[]) {
            return;
        }

        // The exact child test starts with a fresh counter. This path is owned by
        // the test, but TempDir must treat it as foreign and choose another one.
        let candidate = std::env::temp_dir().join(format!(
            "rhai-sys-test-{}-{}-0",
            std::process::id(),
            std::thread::current().name().unwrap_or("t").replace("::", "_")
        ));
        std::fs::create_dir(&candidate).expect("create pre-existing candidate");
        struct CandidateGuard(PathBuf);
        impl Drop for CandidateGuard {
            fn drop(&mut self) {
                std::fs::remove_dir_all(&self.0).expect("remove test-owned candidate");
            }
        }
        let _candidate_guard = CandidateGuard(candidate.clone());
        let marker = candidate.join("foreign-marker");
        std::fs::write(&marker, b"preserve").expect("write candidate marker");

        let root = TempDir::new();
        let adopted = root.path() == candidate;
        let new_root = root.path().to_path_buf();
        if adopted {
            std::mem::forget(root); // Keep the existing marker for diagnostic readback.
        }
        assert!(!adopted, "TempDir adopted an existing root");
        assert_eq!(std::fs::read(&marker).unwrap(), b"preserve");
        eprintln!("temp-dir ownership candidate={} new_root={} marker=preserved", candidate.display(), new_root.display());
    }
}
