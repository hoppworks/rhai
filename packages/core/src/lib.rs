//! What the packages of [`rhai-system`](https://github.com/hoppworks/rhai/tree/main/packages)
//! share: the host's permissions, [`SysConfig`], and the error type, [`SysError`].
//!
//! This crate gives scripts nothing by itself. It lets a host write its permissions once and pass
//! them to each package it uses.

#[cfg(not(any(unix, windows)))]
compile_error!("only Unix and Windows are supported");

mod config;
mod error;
mod limit;
mod report;

pub use config::{EnvPolicy, FsAccess, FsPolicy, FsRoot, ProcessScope, ProgramPolicy, SysConfig};
pub use error::SysError;
pub use report::{ProcessCause, ProcessExit, ProcessReport};

/// Helpers for the packages, not for hosts. They may change at any time.
#[doc(hidden)]
pub mod internal {
    pub use crate::limit::{Slot, Slots};
    use rhai::FuncRegistration;

    /// Start a registration for a volatile, non-mutating function with doc-comments.
    #[allow(unused_variables)]
    #[must_use]
    pub fn reg(name: &str, comments: &[&str]) -> FuncRegistration {
        let r = FuncRegistration::new(name).with_volatility(true);
        #[cfg(feature = "metadata")]
        let r = r.with_comments(comments);
        r
    }

    /// Start a registration for a method of a type from a package. Methods work without a
    /// namespace even if the package is registered as a static module such as `sys`.
    #[must_use]
    pub fn method(name: &str, comments: &[&str]) -> FuncRegistration {
        reg(name, comments).in_global_namespace()
    }
}
