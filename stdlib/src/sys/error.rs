//! The error that scripts and the host get.

use crate::limit::{max_string, shorten};
use crate::ProcessReport;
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
/// the value with `value.clone().try_cast::<SysError>()`, where `value` is its payload.
///
/// A [`SysError::Io`] stores the [`io::ErrorKind`] and message rather than the
/// [`io::Error`] itself so that the value is `Clone` and can live inside a [`Dynamic`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SysError {
    /// The host configuration does not allow the operation.
    Denied(String),
    /// The script passed an unknown option or a value of the wrong type or range.
    InvalidInput(String),
    /// The operating system reported an error.
    #[non_exhaustive]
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
    /// Waiting for a child took longer than the host allows. The child goes on running.
    Timeout(String),
    /// Too many files are open or too many children are kept.
    ResourceLimit(String),
    /// A child process produced more output, or a file is larger, than the configured limit.
    OutputLimit(String),
    /// A process operation failed; the report preserves the observed partial result.
    #[non_exhaustive]
    Process {
        /// Primary process failure.
        cause: Box<SysError>,
        /// Captured output and state of the process.
        report: Box<ProcessReport>,
    },
}

impl SysError {
    /// Name of the variant, e.g. `Denied`.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Denied(..) => "Denied",
            Self::InvalidInput(..) => "InvalidInput",
            Self::Io { .. } => "Io",
            Self::Timeout(..) => "Timeout",
            Self::ResourceLimit(..) => "ResourceLimit",
            Self::OutputLimit(..) => "OutputLimit",
            Self::Process { cause, .. } => cause.kind(),
        }
    }

    /// Build an [`SysError::Io`] from an [`io::Error`].
    #[must_use]
    pub(crate) fn io(op: &'static str, target: impl Into<String>, source: &io::Error) -> Self {
        Self::Io {
            op,
            target: shorten(&target.into()).into_owned(),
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
    /// The category: `Denied`, `InvalidInput`, `Io`, `Timeout`, `ResourceLimit` or `OutputLimit`.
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
    /// For `Io` errors and process errors caused by I/O, the name of the underlying
    /// `std::io::ErrorKind` such as `NotFound` or `PermissionDenied`. `()` when no I/O error kind is
    /// available.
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
            SysError::Process { cause, .. } => io_kind(cause),
            _ => Dynamic::UNIT,
        }
    }
    /// For `Io` errors and process errors caused by I/O, the operation that failed, e.g.
    /// `read file`. `()` when no operation is available.
    #[rhai_fn(get = "op", pure)]
    pub fn op(err: &mut SysError) -> Dynamic {
        match err {
            SysError::Io { op, .. } => (*op).into(),
            SysError::Process { cause, .. } => op(cause),
            _ => Dynamic::UNIT,
        }
    }
    /// For `Io` errors and process errors caused by I/O, the resource involved, such as a path or
    /// program. `()` when no resource target is available.
    #[rhai_fn(get = "target", pure)]
    pub fn target(err: &mut SysError) -> Dynamic {
        match err {
            SysError::Io { target, .. } => target.clone().into(),
            SysError::Process { cause, .. } => target(cause),
            _ => Dynamic::UNIT,
        }
    }
    /// Convert the error into its message.
    #[rhai_fn(global, name = "to_string", pure)]
    pub fn to_string(err: &mut SysError) -> ImmutableString {
        err.to_string().into()
    }
    /// Convert the error into its debug representation.
    #[rhai_fn(global, name = "to_debug", pure)]
    pub fn to_debug(err: &mut SysError) -> ImmutableString {
        format!("{err:?}").into()
    }
    /// What is known about a program that was already running, as the map that `run` returns. `()`
    /// for other errors.
    #[rhai_fn(get = "process", pure)]
    pub fn process(ctx: NativeCallContext, err: &mut SysError) -> Dynamic {
        let SysError::Process { report, .. } = err else {
            return Dynamic::UNIT;
        };
        let mut report = report.clone();
        // Rhai counts both strings of the map together, U+FFFD takes three bytes for one, and a
        // script cannot catch the error for too much.
        let limit = max_string(&ctx) / 6;
        report.stdout.truncate(limit);
        report.stderr.truncate(limit);
        report.into_map(false).into()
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
            Self::ResourceLimit(msg) => write!(f, "ResourceLimit: {msg}"),
            Self::OutputLimit(msg) => write!(f, "OutputLimit: {msg}"),
            Self::Process { cause, .. } => cause.fmt(f),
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
