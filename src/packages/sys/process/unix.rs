//! Unix parts of process execution: program lookup, working directory and process groups.

use super::ProcessExit;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus};

/// Find the file an allowed program name stands for.
///
/// With `fixed`, a relative path is made absolute, so a later change of directory or a `cwd`
/// option cannot redirect it.
pub(super) fn locate_program(name: &str, fixed: bool) -> io::Result<PathBuf> {
    if name.contains('/') {
        let path = PathBuf::from(name);
        return if fixed && path.is_relative() {
            Ok(std::env::current_dir()?.join(path))
        } else {
            Ok(path)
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

/// Let the child start in an already opened directory, so that the checked directory is used
/// even if its path is replaced meanwhile.
pub(super) fn set_cwd(command: &mut Command, dir: cap_std::fs::Dir) {
    // SAFETY: `fchdir` is async-signal-safe and `dir` stays open as long as `command`.
    unsafe {
        command.pre_exec(move || {
            if libc::fchdir(dir.as_raw_fd()) == 0 {
                Ok(())
            } else {
                Err(io::Error::last_os_error())
            }
        });
    }
}

/// Keep the program's own name as `argv[0]`, although it was located elsewhere.
pub(super) fn set_name(command: &mut Command, program: &str) {
    command.arg0(program);
}

pub(super) fn exit_of(status: ExitStatus) -> ProcessExit {
    match status.code() {
        Some(code) => ProcessExit::Code(code),
        None => ProcessExit::Signal(status.signal().unwrap_or_default()),
    }
}

/// Collect the exit status of a stopped child that takes long to disappear.
pub(super) fn reap_later(child: &mut Child) {
    let pid = child.id() as libc::pid_t;
    let _ = std::thread::Builder::new()
        .name("rhai-sys-reap".into())
        .spawn(move || {
            // SAFETY: `pid` is a child of this process that nobody else waits for.
            while unsafe { libc::waitpid(pid, std::ptr::null_mut(), 0) } < 0
                && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted
            {}
        });
}

/// The processes that are stopped together: only the child, or its whole process group.
pub(super) struct Scope {
    group: Option<libc::pid_t>,
}

impl Scope {
    pub(super) fn spawn(command: &mut Command, managed: bool) -> io::Result<(Child, Self)> {
        if managed {
            command.process_group(0);
        }
        let child = command.spawn()?;
        let group = managed.then_some(child.id() as libc::pid_t);
        Ok((child, Self { group }))
    }

    /// Return the child's exit status once it has one. This also stops the other processes
    /// of a managed scope.
    pub(super) fn try_wait(&mut self, child: &mut Child) -> io::Result<Option<ExitStatus>> {
        if let Some(group) = self.group {
            // SAFETY: all-zero is a valid `siginfo_t`.
            let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
            let options = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
            // SAFETY: `info` is writable. `WNOWAIT` leaves the child as a zombie, which keeps
            // its process group id from being used for an unrelated group.
            if unsafe { libc::waitid(libc::P_PID, child.id(), &mut info, options) } < 0 {
                let error = io::Error::last_os_error();
                return match error.kind() {
                    io::ErrorKind::Interrupted => Ok(None),
                    _ => Err(error),
                };
            }
            // SAFETY: `waitid` succeeded; the process id is 0 when no child has exited.
            if unsafe { info.si_pid() } == 0 {
                return Ok(None);
            }
            stop_group(group);
        }
        child.try_wait()
    }

    /// Stop the scope. The child must not have been reaped yet.
    pub(super) fn kill(&mut self, child: &mut Child) -> io::Result<()> {
        if let Some(group) = self.group {
            stop_group(group);
        }
        // The child may have moved itself to another process group.
        child.kill()
    }

    /// Have all processes of a managed scope disappeared?
    pub(super) fn is_closed(&self) -> bool {
        self.group.map_or(true, |group| {
            // SAFETY: signal 0 only checks whether the group exists.
            let result = unsafe { libc::kill(-group, 0) };
            result < 0 && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
        })
    }
}

/// Failures show up later, because the group does not disappear.
fn stop_group(group: libc::pid_t) {
    // SAFETY: the unreaped child still reserves this process group id.
    unsafe { libc::kill(-group, libc::SIGKILL) };
}
