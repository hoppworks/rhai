//! The error that scripts and the host get.

use rhai::plugin::*;
use rhai::{Dynamic, EvalAltResult, Module, Position, INT};
use std::error::Error;
use std::fmt;
use std::io;

/// Error raised by the functions for TCP connections.
///
/// Scripts catch it with `try`/`catch` and read its properties. Hosts get the
/// [`EvalAltResult::ErrorRuntime`] with [`EvalAltResult::unwrap_inner`] and recover the value with
/// `value.clone().try_cast::<NetError>()`, where `value` is its payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetError {
    kind: &'static str,
    message: String,
    io_kind: Option<io::ErrorKind>,
    op: &'static str,
    target: String,
    partial_bytes: usize,
}

impl NetError {
    fn new(
        kind: &'static str,
        op: &'static str,
        target: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            message: message.into(),
            io_kind: None,
            op,
            target: target.into(),
            partial_bytes: 0,
        }
    }

    pub(crate) fn invalid(
        op: &'static str,
        target: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self::new("InvalidInput", op, target, message)
    }

    pub(crate) fn resource_limit(
        op: &'static str,
        target: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self::new("ResourceLimit", op, target, message)
    }

    pub(crate) fn denied(
        op: &'static str,
        target: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self::new("Denied", op, target, message)
    }

    pub(crate) fn io(op: &'static str, target: impl Into<String>, source: &io::Error) -> Self {
        let kind = match source.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => "Timeout",
            _ => "Io",
        };
        Self {
            io_kind: Some(source.kind()),
            ..Self::new(kind, op, target, source.to_string())
        }
    }

    pub(crate) fn with_partial_bytes(mut self, partial_bytes: usize) -> Self {
        self.partial_bytes = partial_bytes;
        self
    }

    /// The category: `Denied`, `InvalidInput`, `ResourceLimit`, `Timeout` or `Io`.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        self.kind
    }

    /// Kind of the underlying [`io::Error`], if there is one.
    #[must_use]
    pub const fn io_kind(&self) -> Option<io::ErrorKind> {
        self.io_kind
    }

    /// What was attempted, e.g. `connect`.
    #[must_use]
    pub const fn op(&self) -> &'static str {
        self.op
    }

    /// The endpoint involved, or the name of an invalid setting.
    #[must_use]
    pub fn target(&self) -> &str {
        &self.target
    }

    /// How many bytes the failed call had already received or handed to the socket.
    #[must_use]
    pub const fn partial_bytes(&self) -> usize {
        self.partial_bytes
    }

    pub(super) fn register(module: &mut Module) {
        module.set_custom_type::<Self>("NetError");
        combine_with_exported_module!(module, "net_error", net_error_functions);
    }
}

// The properties are functions as well, because `no_object` has no properties.
#[export_module]
mod net_error_functions {
    /// The category: `Denied`, `InvalidInput`, `ResourceLimit`, `Timeout` or `Io`.
    #[rhai_fn(global, name = "kind", get = "kind", pure)]
    pub fn kind(err: &mut NetError) -> ImmutableString {
        err.kind().into()
    }

    /// Full error message, the same text that `to_string` and `print` produce.
    #[rhai_fn(global, name = "message", get = "message", pure)]
    pub fn message(err: &mut NetError) -> ImmutableString {
        err.to_string().into()
    }

    /// The name of the underlying `std::io::ErrorKind` such as `ConnectionRefused`, or `()`.
    #[rhai_fn(global, name = "io_kind", get = "io_kind", pure)]
    pub fn io_kind(err: &mut NetError) -> Dynamic {
        err.io_kind()
            .map_or(Dynamic::UNIT, |kind| format!("{kind:?}").into())
    }

    /// The operation that failed, e.g. `connect`.
    #[rhai_fn(global, name = "op", get = "op", pure)]
    pub fn op(err: &mut NetError) -> ImmutableString {
        err.op().into()
    }

    /// The endpoint involved.
    #[rhai_fn(global, name = "target", get = "target", pure)]
    pub fn target(err: &mut NetError) -> ImmutableString {
        err.target().into()
    }

    /// How many bytes the failed call had already received or handed to the socket.
    #[rhai_fn(global, name = "partial_bytes", get = "partial_bytes", pure)]
    pub fn partial_bytes(err: &mut NetError) -> INT {
        INT::try_from(err.partial_bytes()).unwrap_or(INT::MAX)
    }

    /// Convert the error into its message.
    #[rhai_fn(global, name = "to_string", pure)]
    pub fn to_string(err: &mut NetError) -> ImmutableString {
        err.to_string().into()
    }

    /// Convert the error into its debug representation.
    #[rhai_fn(global, name = "to_debug", pure)]
    pub fn to_debug(err: &mut NetError) -> ImmutableString {
        format!("{err:?}").into()
    }
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kind)?;
        if let Some(kind) = self.io_kind {
            write!(f, " ({kind:?})")?;
        }
        write!(
            f,
            ": cannot {} `{}`: {}",
            self.op, self.target, self.message
        )
    }
}

impl Error for NetError {}

/// Rhai prints only the type name of a value it does not know. The reason is therefore added as the
/// module of the error, where it reaches a host that shows an uncaught error. Scripts still catch
/// the value itself.
impl From<NetError> for Box<EvalAltResult> {
    fn from(error: NetError) -> Self {
        let source = format!("net: {error}");
        let value = EvalAltResult::ErrorRuntime(Dynamic::from(error), Position::NONE);
        EvalAltResult::ErrorInModule(source, value.into(), Position::NONE).into()
    }
}
