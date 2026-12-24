//! What is known about a child process. It is not part of `process`, because `SysError` carries it.

use crate::into_text;
#[cfg(feature = "process")]
use crate::SysError;
use rhai::{Dynamic, Map, INT};
use std::process::ExitStatus;

/// What is known about a child process.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ProcessReport {
    /// What the program has written to its standard output.
    pub stdout: Vec<u8>,
    /// What the program has written to its standard error output.
    pub stderr: Vec<u8>,
    /// `false` if the output was still open when the call ended, so there may be more.
    pub stdout_complete: bool,
    /// `false` if the output was still open when the call ended, so there may be more.
    pub stderr_complete: bool,
    /// How the program ended, if that is known.
    pub status: Option<ExitStatus>,
    /// Whether the time limit was reached.
    pub timed_out: bool,
    /// `false` if stopped processes had not disappeared in time.
    pub cleanup_complete: bool,
}

impl ProcessReport {
    /// Make an error of it, with only the beginning of the output. Rhai does not see how much memory
    /// an error takes, so a script could otherwise collect errors until the host runs out of it.
    #[cfg(feature = "process")]
    pub(crate) fn into_error(mut self, cause: SysError) -> SysError {
        for bytes in [&mut self.stdout, &mut self.stderr] {
            bytes.truncate(4096);
            bytes.shrink_to_fit();
        }
        SysError::Process {
            cause: cause.into(),
            report: self.into(),
        }
    }

    /// The map that scripts get. With `raw`, the output is in BLOBs.
    #[must_use]
    pub(crate) fn into_map(self, raw: bool) -> Map {
        let code = self.status.and_then(|status| status.code());
        #[cfg(unix)]
        let signal = self
            .status
            .and_then(|status| std::os::unix::process::ExitStatusExt::signal(&status));
        #[cfg(not(unix))]
        let signal = None;

        let number = |n: Option<i32>| n.map_or(Dynamic::UNIT, |n| Dynamic::from_int(n as INT));
        let output = |mut bytes: Vec<u8>| -> Dynamic {
            // A script may keep many results, and the engine counts only their length.
            bytes.shrink_to_fit();
            #[cfg(not(feature = "no_index"))]
            if raw {
                return Dynamic::from_blob(bytes);
            }
            let _ = raw;
            into_text(bytes).into()
        };
        let mut map = Map::new();
        map.insert("success".into(), (code == Some(0)).into());
        map.insert("code".into(), number(code));
        map.insert("signal".into(), number(signal));
        map.insert("timed_out".into(), self.timed_out.into());
        map.insert("stdout".into(), output(self.stdout));
        map.insert("stderr".into(), output(self.stderr));
        map.insert("stdout_complete".into(), self.stdout_complete.into());
        map.insert("stderr_complete".into(), self.stderr_complete.into());
        map.insert("cleanup_complete".into(), self.cleanup_complete.into());
        map
    }
}
