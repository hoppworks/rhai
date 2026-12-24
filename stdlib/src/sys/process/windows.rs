//! Windows parts of process execution: program lookup and Job objects.

use std::ffi::OsString;
use std::io;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::Console::GetConsoleWindow;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
    JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
    TerminateJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::SystemInformation::{GetSystemDirectoryW, GetWindowsDirectoryW};
use windows_sys::Win32::System::Threading::{
    OpenThread, ResumeThread, CREATE_NO_WINDOW, CREATE_SUSPENDED, THREAD_SUSPEND_RESUME,
};

fn system_directory(query: unsafe extern "system" fn(*mut u16, u32) -> u32) -> Option<PathBuf> {
    let mut buffer = [0; 1024];
    // SAFETY: `buffer` is writable for the given length.
    let length = unsafe { query(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    let path = buffer.get(..length).filter(|path| !path.is_empty())?;
    Some(OsString::from_wide(path).into())
}

/// Find the file an allowed program name stands for: next to the host's program, in the
/// system directories, then in the host's `PATH`.
///
/// Neither the script's environment nor the current directory takes part in the search,
/// because a script may be able to influence both.
pub(crate) fn locate_program(name: &str) -> io::Result<PathBuf> {
    let invalid = |message| io::Error::new(io::ErrorKind::InvalidInput, message);
    let has_name = Path::new(name).file_name().is_some() && !name.ends_with(['\\', '/']);
    if !has_name || name.contains('\0') {
        return Err(invalid("the program has no valid file name"));
    }
    let has_extension = Path::new(name).extension().is_some();
    let candidates = |path: PathBuf| {
        let mut with_exe = path.clone().into_os_string();
        with_exe.push(".exe");
        // `tool` stands for `tool.exe`, and `tool.v2` may stand for `tool.v2.exe`.
        [has_extension.then_some(path), Some(PathBuf::from(with_exe))]
    };
    if name.contains(['\\', '/', ':']) {
        let path = std::env::current_dir()?.join(name);
        let found = candidates(path.clone())
            .into_iter()
            .flatten()
            .find(|p| p.is_file());
        return Ok(found.unwrap_or(path));
    }
    let mut directories = Vec::new();
    if let Some(dir) = std::env::current_exe()?.parent() {
        directories.push(dir.to_path_buf());
    }
    directories.extend(system_directory(GetSystemDirectoryW));
    directories.extend(system_directory(GetWindowsDirectoryW));
    if let Some(search) = std::env::var_os("PATH") {
        // An empty or relative entry means "wherever the process happens to be".
        directories.extend(std::env::split_paths(&search).filter(|dir| dir.is_absolute()));
    }
    directories
        .into_iter()
        .flat_map(|dir| candidates(dir.join(name)))
        .flatten()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no such program in the host's `PATH`",
            )
        })
}

/// Windows keeps nothing of a process once its handles are closed.
pub(crate) fn reap_later(_child: &mut Child) {}

/// The processes that are stopped together: only the child, or everything in its Job object.
pub(crate) struct Scope {
    job: Option<OwnedHandle>,
}

impl Scope {
    pub(crate) fn spawn(command: &mut Command, managed: bool) -> io::Result<(Child, Self)> {
        // For a host without a console, Windows would open one for every program.
        // SAFETY: the function has no requirements.
        let has_console = !unsafe { GetConsoleWindow() }.is_null();
        let flags = if has_console { 0 } else { CREATE_NO_WINDOW };
        if !managed {
            let child = command.creation_flags(flags).spawn()?;
            return Ok((child, Self { job: None }));
        }
        let job = create_job()?;
        // The child must not start other processes before it belongs to the job.
        let mut child = command.creation_flags(flags | CREATE_SUSPENDED).spawn()?;
        // SAFETY: both handles are open.
        let assigned =
            check(unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) });
        if let Err(error) = assigned.and_then(|()| resume(child.id())) {
            let _ = child.kill();
            return Err(error);
        }
        Ok((child, Self { job: Some(job) }))
    }

    /// Return the child's exit status once it has one. This also stops the other processes
    /// of a managed scope.
    pub(crate) fn try_wait(&mut self, child: &mut Child) -> io::Result<Option<ExitStatus>> {
        let status = child.try_wait()?;
        if status.is_some() {
            self.stop_job();
        }
        Ok(status)
    }

    pub(crate) fn kill(&mut self, child: &mut Child) -> io::Result<()> {
        self.stop_job();
        match child.kill() {
            // Windows refuses to stop a process that is already ending.
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && self.job.is_some() => Ok(()),
            result => result,
        }
    }

    /// Failures show up later, because the job does not become empty.
    fn stop_job(&self) {
        if let Some(job) = &self.job {
            // SAFETY: the job handle is open.
            unsafe { TerminateJobObject(job.as_raw_handle(), 1) };
        }
    }

    /// Have all processes of a managed scope disappeared?
    pub(crate) fn is_closed(&self) -> bool {
        self.job.as_ref().map_or(true, |job| {
            // SAFETY: all-zero is valid for this plain structure.
            let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { zeroed() };
            // SAFETY: `info` is writable for the given size.
            let result = unsafe {
                QueryInformationJobObject(
                    job.as_raw_handle(),
                    JobObjectBasicAccountingInformation,
                    (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                    size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    null_mut(),
                )
            };
            result != 0 && info.ActiveProcesses == 0
        })
    }
}

fn check(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Create a job whose processes end with it, even if the host crashes.
fn create_job() -> io::Result<OwnedHandle> {
    // SAFETY: null pointers select default security and no name.
    let handle = unsafe { CreateJobObjectW(null(), null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `handle` is a new handle that nothing else owns.
    let job = unsafe { OwnedHandle::from_raw_handle(handle) };
    // SAFETY: all-zero is valid for this plain structure.
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: `limits` is readable for the given size.
    check(unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    })?;
    Ok(job)
}

/// Resume the only thread of a process that was created suspended. The standard library does
/// not hand out that thread's handle.
fn resume(pid: u32) -> io::Result<()> {
    // SAFETY: no pointers are passed.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `snapshot` is a new handle that nothing else owns.
    let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot) };
    // SAFETY: all-zero is valid for this plain structure.
    let mut entry: THREADENTRY32 = unsafe { zeroed() };
    entry.dwSize = size_of::<THREADENTRY32>() as u32;
    // SAFETY: `entry` is writable and carries its size.
    let mut found = unsafe { Thread32First(snapshot.as_raw_handle(), &mut entry) } != 0;
    while found {
        if entry.th32OwnerProcessID == pid {
            // SAFETY: no pointers are passed.
            let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) };
            if thread.is_null() {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: `thread` is a new handle that nothing else owns.
            let thread = unsafe { OwnedHandle::from_raw_handle(thread) };
            // SAFETY: the thread handle is open.
            return if unsafe { ResumeThread(thread.as_raw_handle()) } == u32::MAX {
                Err(io::Error::last_os_error())
            } else {
                Ok(())
            };
        }
        // SAFETY: as above.
        found = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut entry) } != 0;
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "the new process has no thread",
    ))
}
