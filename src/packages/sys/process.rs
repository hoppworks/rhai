//! Child processes of the `sys` package. This file holds the report of a process; starting and
//! supervising it is in the submodules.

use crate::{Dynamic, Map, INT};
use std::io;

mod child;
mod options;
#[cfg(unix)]
#[path = "process/unix.rs"]
mod platform;
#[cfg(windows)]
#[path = "process/windows.rs"]
mod platform;
mod supervisor;

pub(super) use child::register;
pub use child::Child;
pub(super) use options::Programs;

/// Final status of a process when one is available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessExit {
    /// The process exited with this numeric status.
    Code(i32),
    /// On Unix, the process was terminated by this signal number.
    Signal(i32),
}

/// Owned snapshot of captured process output and completion state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessReport {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    stdout_complete: bool,
    stderr_complete: bool,
    exit: Option<ProcessExit>,
    timed_out: bool,
    cleanup_complete: bool,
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

    /// The map that scripts get.
    pub(super) fn to_map(&self, raw: bool) -> Map {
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

/// Primary failure cause for an operation that produced a process report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessCause {
    /// An operating-system I/O error.
    Io {
        /// Operation that failed.
        op: &'static str,
        /// Program or resource involved.
        target: String,
        /// Operating-system error category.
        kind: io::ErrorKind,
        /// Human-readable operating-system error detail.
        message: String,
    },
    /// A process exceeded its configured deadline.
    Timeout(String),
    /// A process exceeded its configured output limit.
    OutputLimit(String),
}

impl ProcessCause {
    pub(crate) const fn kind(&self) -> &'static str {
        match self {
            Self::Io { .. } => "Io",
            Self::Timeout(..) => "Timeout",
            Self::OutputLimit(..) => "OutputLimit",
        }
    }
    pub(crate) fn io_kind(&self) -> Option<io::ErrorKind> {
        if let Self::Io { kind, .. } = self {
            Some(*kind)
        } else {
            None
        }
    }
    pub(crate) fn op(&self) -> Option<&'static str> {
        if let Self::Io { op, .. } = self {
            Some(*op)
        } else {
            None
        }
    }
    pub(crate) fn target(&self) -> Option<&str> {
        if let Self::Io { target, .. } = self {
            Some(target)
        } else {
            None
        }
    }
    pub(crate) fn display(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io {
                op,
                target,
                kind,
                message,
            } => write!(f, "Io ({kind:?}): cannot {op} `{target}`: {message}"),
            Self::Timeout(msg) => write!(f, "Timeout: {msg}"),
            Self::OutputLimit(msg) => write!(f, "OutputLimit: {msg}"),
        }
    }
}
