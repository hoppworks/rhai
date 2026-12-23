//! The error that scripts and the host get.

use crate::{ProcessCause, ProcessReport};
use rhai::plugin::*;
use rhai::{Dynamic, EvalAltResult, Module, Position};
use std::error::Error;
use std::fmt;
use std::io;

/// Error raised by the functions for files and programs.
///
/// Every variant surfaces to scripts as [`EvalAltResult::ErrorRuntime`] carrying the
/// `SysError` value itself, so scripts can catch it with `try`/`catch` and inspect it:
///
/// ```rhai
/// try {
///     read_file("missing.txt");
/// } catch (err) {
///     print(err.kind);       // "Io"
///     print(err.io_kind);    // "NotFound"
///     print(err.message);    // "Io (NotFound): cannot read file `missing.txt`: ..."
/// }
/// ```
///
/// Hosts get the [`EvalAltResult::ErrorRuntime`] with [`EvalAltResult::unwrap_inner`] and recover
/// the value with `Dynamic::try_cast::<SysError>()` on its payload.
///
/// A [`SysError::Io`] stores the [`io::ErrorKind`] and message rather than the
/// [`io::Error`] itself so that the value is `Clone` and can live inside a [`Dynamic`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SysError {
    /// The host configuration does not allow the operation.
    Denied(String),
    /// The script passed an unknown option or a value of the wrong type or range, or the
    /// host configuration contains an invalid value.
    InvalidInput(String),
    /// The operating system reported an error.
    Io {
        /// What was attempted, e.g. `read file`.
        op: &'static str,
        /// The path or program involved.
        target: String,
        /// Kind of the underlying [`io::Error`].
        kind: io::ErrorKind,
        /// Message of the underlying [`io::Error`].
        message: String,
    },
    /// A child process did not finish within the configured timeout.
    Timeout(String),
    /// A child process produced more output, or a file is larger, than the configured limit.
    OutputLimit(String),
    /// A process operation failed; the report preserves the observed partial result.
    Process {
        /// Primary process failure.
        cause: ProcessCause,
        /// Captured output and state of the process.
        report: Box<ProcessReport>,
    },
}

impl SysError {
    /// Name of the variant, e.g. `Denied`.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Denied(..) => "Denied",
            Self::InvalidInput(..) => "InvalidInput",
            Self::Io { .. } => "Io",
            Self::Timeout(..) => "Timeout",
            Self::OutputLimit(..) => "OutputLimit",
            Self::Process { cause, .. } => cause.kind(),
        }
    }

    /// Build an [`SysError::Io`] from an [`io::Error`].
    #[must_use]
    pub fn io(op: &'static str, target: impl Into<String>, source: &io::Error) -> Self {
        Self::Io {
            op,
            target: target.into(),
            kind: source.kind(),
            message: source.to_string(),
        }
    }

    /// Register the type and its getters into a module. Several packages may do this in one engine.
    pub(crate) fn register(module: &mut Module) {
        module.set_custom_type::<Self>("SysError");
        combine_with_exported_module!(module, "sys_error", sys_error_functions);
    }
}

#[export_module]
mod sys_error_functions {
    /// Name of the error variant and primary process failure category, such as `Denied`, `InvalidInput`, `Io`, `Timeout` or `OutputLimit`.
    ///
    /// # Example
    ///
    /// ```rhai
    /// try {
    ///     read_file("missing.txt");
    /// } catch (err) {
    ///     print(err.kind);        // prints "Io"
    /// }
    /// ```
    #[rhai_fn(get = "kind", pure)]
    pub fn kind(err: &mut SysError) -> ImmutableString {
        err.kind().into()
    }
    /// Full error message, the same text that `to_string` and `print` produce.
    #[rhai_fn(get = "message", pure)]
    pub fn message(err: &mut SysError) -> ImmutableString {
        err.to_string().into()
    }
    /// For `Io` errors and process errors caused by I/O, the name of the underlying `std::io::ErrorKind` such as `NotFound`
    /// or `PermissionDenied`. `()` when no I/O error kind is available.
    ///
    /// # Example
    ///
    /// ```rhai
    /// try {
    ///     read_file("missing.txt");
    /// } catch (err) {
    ///     if err.io_kind == "NotFound" { print("no such file"); }
    /// }
    /// ```
    #[rhai_fn(get = "io_kind", pure)]
    pub fn io_kind(err: &mut SysError) -> Dynamic {
        match err {
            SysError::Io { kind, .. } => format!("{kind:?}").into(),
            SysError::Process { cause, .. } => cause
                .io_kind()
                .map(|kind| format!("{kind:?}").into())
                .unwrap_or(Dynamic::UNIT),
            _ => Dynamic::UNIT,
        }
    }
    /// For `Io` errors and process I/O errors, the operation that failed for process I/O errors, e.g. `read file`.
    /// `()` when no operation is available.
    #[rhai_fn(get = "op", pure)]
    pub fn op(err: &mut SysError) -> Dynamic {
        match err {
            SysError::Io { op, .. } => (*op).into(),
            SysError::Process { cause, .. } => cause.op().map(Into::into).unwrap_or(Dynamic::UNIT),
            _ => Dynamic::UNIT,
        }
    }
    /// For `Io` errors, or process errors caused by I/O, the resource involved in process I/O failures, such as a path or program.
    /// `()` when no resource target is available.
    #[rhai_fn(get = "target", pure)]
    pub fn target(err: &mut SysError) -> Dynamic {
        match err {
            SysError::Io { target, .. } => target.clone().into(),
            SysError::Process { cause, .. } => cause
                .target()
                .map(|s| s.to_owned().into())
                .unwrap_or(Dynamic::UNIT),
            _ => Dynamic::UNIT,
        }
    }
    /// Convert the error into its message.
    #[rhai_fn(name = "to_string", pure)]
    pub fn to_string(err: &mut SysError) -> ImmutableString {
        err.to_string().into()
    }
    /// Convert the error into its debug representation.
    #[rhai_fn(name = "to_debug", pure)]
    pub fn to_debug(err: &mut SysError) -> ImmutableString {
        format!("{err:?}").into()
    }
    /// What is known about a program that was already running, as the map that `run` returns; `()` for other errors.
    #[rhai_fn(get = "process", pure)]
    pub fn process(err: &mut SysError) -> Dynamic {
        match err {
            SysError::Process { report, .. } => report.to_map(false).into(),
            _ => Dynamic::UNIT,
        }
    }
}

impl fmt::Display for SysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Denied(msg) => write!(f, "Denied: {msg}"),
            Self::InvalidInput(msg) => write!(f, "InvalidInput: {msg}"),
            Self::Io {
                op,
                target,
                kind,
                message,
            } => write!(f, "Io ({kind:?}): cannot {op} `{target}`: {message}"),
            Self::Timeout(msg) => write!(f, "Timeout: {msg}"),
            Self::OutputLimit(msg) => write!(f, "OutputLimit: {msg}"),
            Self::Process { cause, .. } => cause.display(f),
        }
    }
}

impl Error for SysError {}

/// Rhai prints only the type name of a value it does not know. The reason is therefore added as the
/// module of the error, where it reaches a host that shows an uncaught error. Scripts still catch
/// the value itself.
impl From<SysError> for Box<EvalAltResult> {
    fn from(err: SysError) -> Self {
        let source = format!("sys: {err}");
        let value = EvalAltResult::ErrorRuntime(Dynamic::from(err), Position::NONE);
        EvalAltResult::ErrorInModule(source, value.into(), Position::NONE).into()
    }
}
