use rhai::plugin::*;
use rhai::{Dynamic, EvalAltResult, ImmutableString, Module, Position};
use std::error::Error;
use std::fmt;

/// Error raised by the functions of [`HttpPackage`][crate::HttpPackage].
///
/// Scripts catch it with `try`/`catch` and read `kind`, `message` and `target`. An HTTP error
/// status such as 404 is a normal response, not an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpError {
    kind: &'static str,
    message: String,
    target: String,
}

impl HttpError {
    pub(crate) fn new(
        kind: &'static str,
        target: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            message: message.into(),
            target: target.into(),
        }
    }

    pub(crate) fn invalid(target: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new("InvalidInput", target, message)
    }

    pub(crate) fn denied(target: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new("Denied", target, message)
    }

    /// Translate a transport error.
    pub(crate) fn transport(target: String, error: ureq::Error) -> Self {
        // Errors of the I/O layer can wrap an `ureq::Error`; this conversion unwraps them.
        let error = match error {
            ureq::Error::Io(e) => ureq::Error::from(e),
            other => other,
        };
        let kind = match error {
            // The resolver reports policy violations this way.
            ureq::Error::Other(inner) => {
                return match inner.downcast::<Self>() {
                    Ok(error) => *error,
                    Err(inner) => Self::new("Io", target, inner.to_string()),
                }
            }
            ureq::Error::Timeout(_) => "Timeout",
            ureq::Error::BodyExceedsLimit(limit) => {
                return Self::new(
                    "ResourceLimit",
                    target,
                    format!("the response body is larger than {limit} bytes"),
                )
            }
            ureq::Error::LargeResponseHeader(..) => "ResourceLimit",
            ureq::Error::Rustls(_) | ureq::Error::Tls(_) => "Tls",
            // A failed handshake arrives as an I/O error.
            ureq::Error::Io(ref e) if e.get_ref().is_some_and(|e| e.is::<rustls::Error>()) => "Tls",
            ureq::Error::Http(_) | ureq::Error::BadUri(_) => "InvalidInput",
            _ => "Io",
        };
        Self::new(kind, target, error.to_string())
    }

    /// `Denied`, `InvalidInput`, `Timeout`, `ResourceLimit`, `Tls` or `Io`.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        self.kind
    }

    /// Explanation of the error.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The URL involved, without its query because that may hold secrets. Can be empty.
    #[must_use]
    pub fn target(&self) -> &str {
        &self.target
    }

    pub(crate) fn register(module: &mut Module) {
        module.set_custom_type::<Self>("HttpError");
        combine_with_exported_module!(module, "http_error", http_error_functions);
    }
}

// `global` keeps the properties usable when the host registers the package under a namespace.
#[export_module]
mod http_error_functions {
    #[rhai_fn(global, get = "kind", pure)]
    pub fn kind(err: &mut HttpError) -> ImmutableString {
        err.kind().into()
    }
    #[rhai_fn(global, get = "message", pure)]
    pub fn message(err: &mut HttpError) -> ImmutableString {
        err.message().into()
    }
    #[rhai_fn(global, get = "target", pure)]
    pub fn target(err: &mut HttpError) -> ImmutableString {
        err.target().into()
    }
    #[rhai_fn(global, name = "to_string", name = "to_debug", pure)]
    pub fn to_string(err: &mut HttpError) -> ImmutableString {
        err.to_string().into()
    }
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)?;
        if !self.target.is_empty() {
            write!(f, " (`{}`)", self.target)?;
        }
        Ok(())
    }
}

impl Error for HttpError {}

impl From<HttpError> for Box<EvalAltResult> {
    fn from(error: HttpError) -> Self {
        EvalAltResult::ErrorRuntime(Dynamic::from(error), Position::NONE).into()
    }
}
