//! What is known about a child process. It is not part of `process`, because [`SysError`][crate::SysError]
//! carries it.

use rhai::{Dynamic, Map, INT};

/// Final status of a process when one is available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessExit {
    /// The process exited with this numeric status.
    Code(i32),
    /// On Unix, the process was terminated by this signal number.
    #[cfg_attr(windows, allow(dead_code))]
    Signal(i32),
}

/// Owned snapshot of captured process output and completion state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessReport {
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: Vec<u8>,
    pub(crate) stdout_complete: bool,
    pub(crate) stderr_complete: bool,
    pub(crate) exit: Option<ProcessExit>,
    pub(crate) timed_out: bool,
    pub(crate) cleanup_complete: bool,
}

impl ProcessReport {
    /// Captured stdout bytes.
    pub fn stdout_bytes(&self) -> &[u8] {
        &self.stdout
    }
    /// Captured stderr bytes.
    pub fn stderr_bytes(&self) -> &[u8] {
        &self.stderr
    }
    /// Captured stdout decoded lossily as UTF-8.
    pub fn stdout(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }
    /// Captured stderr decoded lossily as UTF-8.
    pub fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.stderr).into_owned()
    }
    /// Whether stdout capture reached EOF.
    pub const fn stdout_complete(&self) -> bool {
        self.stdout_complete
    }
    /// Whether stderr capture reached EOF.
    pub const fn stderr_complete(&self) -> bool {
        self.stderr_complete
    }
    /// Exit code, if the process exited normally.
    pub fn exit_code(&self) -> Option<i32> {
        match self.exit {
            Some(ProcessExit::Code(c)) => Some(c),
            _ => None,
        }
    }
    /// Unix signal number, if the process was signaled.
    pub fn exit_signal(&self) -> Option<i32> {
        match self.exit {
            Some(ProcessExit::Signal(s)) => Some(s),
            _ => None,
        }
    }
    /// Whether the configured deadline expired.
    pub const fn timed_out(&self) -> bool {
        self.timed_out
    }
    /// `false` if stopped processes had not disappeared in time.
    pub const fn cleanup_complete(&self) -> bool {
        self.cleanup_complete
    }

    /// The map that scripts get. With `raw`, the output is in BLOBs.
    #[must_use]
    pub(crate) fn to_map(&self, raw: bool) -> Map {
        let number = |n: Option<i32>| n.map_or(Dynamic::UNIT, |n| Dynamic::from_int(n as INT));
        let output = |bytes: &[u8]| -> Dynamic {
            #[cfg(not(feature = "no_index"))]
            if raw {
                return Dynamic::from_blob(bytes.to_vec());
            }
            let _ = raw;
            String::from_utf8_lossy(bytes).into_owned().into()
        };
        let mut map = Map::new();
        map.insert("success".into(), (self.exit_code() == Some(0)).into());
        map.insert("code".into(), number(self.exit_code()));
        map.insert("signal".into(), number(self.exit_signal()));
        map.insert("timed_out".into(), self.timed_out.into());
        map.insert("stdout".into(), output(&self.stdout));
        map.insert("stderr".into(), output(&self.stderr));
        map.insert("stdout_complete".into(), self.stdout_complete.into());
        map.insert("stderr_complete".into(), self.stderr_complete.into());
        map.insert("cleanup_complete".into(), self.cleanup_complete.into());
        map
    }
}
