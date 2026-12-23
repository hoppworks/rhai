//! Shortcuts for registering functions that are not made with a plugin module.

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
#[cfg(feature = "fs")]
#[must_use]
pub fn method(name: &str, comments: &[&str]) -> FuncRegistration {
    reg(name, comments).in_global_namespace()
}
