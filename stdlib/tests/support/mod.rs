//! Helpers for the tests of files, environment variables and programs.
#![allow(dead_code)]

use rhai::packages::Package;
use rhai::{Engine, EvalAltResult};
use rhai_stdlib::{SysConfig, SysError, SysPackage};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// An engine with files, environment variables and programs, as far as their features are enabled.
pub fn engine(config: SysConfig) -> Engine {
    let mut engine = Engine::new();
    SysPackage::new(&config)
        .unwrap()
        .register_into_engine(&mut engine);
    engine
}

/// Run one test again in a process that sees only `vars` and has something to read as its input.
/// Returns `true` in that process, which then does the actual checks, and `false` in the original
/// one once they have passed.
pub fn run_env_fixture(test_name: &str, vars: &[(&str, OsString)]) -> bool {
    const MARKER: &str = "RHAI_SYS_ENV_FIXTURE";
    if std::env::var_os(MARKER).is_some() {
        return true;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env_clear()
        .env(MARKER, "1")
        .envs(vars.iter().map(|(name, value)| (name, value)))
        .stdin(std::fs::File::open("Cargo.toml").unwrap())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{test_name}: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    false
}

/// A fresh, empty directory under the system temp directory, removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let temporary = std::env::temp_dir();
        for _ in 0..100 {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = temporary.join(format!(
                "rhai-sys-test-{}-{}-{n}",
                std::process::id(),
                std::thread::current()
                    .name()
                    .unwrap_or("t")
                    .replace("::", "_")
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create exact sys fixture root {}: {error}", path.display()),
            }
        }
        panic!(
            "cannot create a unique sys fixture in {}",
            temporary.display()
        )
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

/// Run `script`, expecting it to fail with a `SysError`, and return that error.
pub fn sys_err(engine: &Engine, script: &str) -> SysError {
    let err = engine
        .run(script)
        .expect_err("script should fail with a SysError");
    match err.unwrap_inner() {
        EvalAltResult::ErrorRuntime(value, _) => value
            .clone()
            .try_cast::<SysError>()
            .expect("ErrorRuntime should carry a SysError"),
        other => panic!("expected ErrorRuntime, got {other:?}"),
    }
}

/// Run `script`, expecting a `SysError`, and return its variant name.
pub fn err_kind(engine: &Engine, script: &str) -> &'static str {
    sys_err(engine, script).kind()
}
