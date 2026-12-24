//! Unix parts of process execution: program lookup, working directory and process groups.

use rustix::io::Errno;
use rustix::process::{
    kill_process_group, test_kill_process_group, waitid, waitpgid, waitpid, Pid, Signal, WaitId,
    WaitIdOptions, WaitOptions,
};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus};
use std::time::Duration;

/// Find the file an allowed program name stands for. The path is absolute, so a later change of
/// directory or the `cwd` option cannot redirect it.
pub(crate) fn locate_program(name: &str) -> io::Result<PathBuf> {
    if name.contains('/') {
        let path = PathBuf::from(name);
        return if path.is_absolute() {
            Ok(path)
        } else {
            Ok(std::env::current_dir()?.join(path))
        };
    }
    let search = std::env::var_os("PATH").unwrap_or_else(|| "/bin:/usr/bin".into());
    std::env::split_paths(&search)
        // An empty or relative entry means "wherever the process happens to be".
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|path| {
            path.metadata().map_or(false, |m| {
                m.is_file() && m.permissions().mode() & 0o111 != 0
            })
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no such program in the host's `PATH`",
            )
        })
}

#[cfg(feature = "fs")]
/// Let the child start in an already opened directory, so that the checked directory is used
/// even if its path is replaced meanwhile.
pub(crate) fn set_cwd(command: &mut Command, dir: std::fs::File) {
    // SAFETY: `fchdir` is async-signal-safe and `dir` stays open as long as `command`.
    unsafe {
        command.pre_exec(move || {
            rustix::process::fchdir(&dir)?;
            Ok(())
        });
    }
}

/// Collect the exit status of a stopped child that takes long to disappear.
pub(crate) fn reap_later(child: &mut Child) {
    let pid = Pid::from_child(child);
    let reap =
        move || while matches!(waitpid(Some(pid), WaitOptions::empty()), Err(Errno::INTR)) {};
    let thread = std::thread::Builder::new().name("rhai-sys-reap".into());
    if thread.spawn(reap).is_err() {
        // Wait here, but not for long, because the host may not be allowed to stop the child.
        for _ in 0..100 {
            if !matches!(child.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// The processes that are stopped together: only the child, or its whole process group.
pub(crate) struct Scope {
    group: Option<Pid>,
}

impl Scope {
    pub(crate) fn spawn(command: &mut Command, managed: bool) -> io::Result<(Child, Self)> {
        if managed {
            command.process_group(0);
        }
        let child = command.spawn()?;
        let group = managed.then(|| Pid::from_child(&child));
        Ok((child, Self { group }))
    }

    /// Return the child's exit status once it has one. This also stops the other processes
    /// of a managed scope.
    pub(crate) fn try_wait(&mut self, child: &mut Child) -> io::Result<Option<ExitStatus>> {
        if let Some(group) = self.group {
            // `NOWAIT` leaves the child as a zombie, which keeps its process group id from being
            // used for an unrelated group.
            let options = WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT;
            match waitid(WaitId::Pid(group), options) {
                Ok(Some(_)) => {}
                Ok(None) | Err(Errno::INTR) => return Ok(None),
                Err(error) => return Err(error.into()),
            }
            stop_group(group);
        }
        child.try_wait()
    }

    /// Stop the scope. The child must not have been reaped yet.
    pub(crate) fn kill(&mut self, child: &mut Child) -> io::Result<()> {
        if let Some(group) = self.group {
            stop_group(group);
        }
        // The child may have moved itself to another process group.
        child.kill()
    }

    /// Have all processes of a managed scope disappeared?
    pub(crate) fn is_closed(&self) -> bool {
        self.group.map_or(true, |group| {
            // A host that is process 1 of a container inherits the other processes of the group.
            while let Ok(Some(_)) = waitpgid(group, WaitOptions::NOHANG) {}
            test_kill_process_group(group) == Err(Errno::SRCH)
        })
    }
}

/// Failures show up later, because the group does not disappear.
fn stop_group(group: Pid) {
    // The unreaped child still reserves this process group id.
    let _ = kill_process_group(group, Signal::KILL);
}
