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

/// The engine's limit for strings, where 0 means none.
#[cfg(any(feature = "fs", feature = "process", feature = "net"))]
#[allow(unused_variables)]
pub fn max_string(ctx: &rhai::NativeCallContext) -> usize {
    #[cfg(not(feature = "unchecked"))]
    return ctx.engine().max_string_size();
    #[cfg(feature = "unchecked")]
    0
}

/// The engine's limit for arrays and BLOBs, where 0 means none.
#[cfg(all(
    any(feature = "fs", feature = "process", feature = "net"),
    not(feature = "no_index")
))]
#[allow(unused_variables)]
pub fn max_array(ctx: &rhai::NativeCallContext) -> usize {
    #[cfg(not(feature = "unchecked"))]
    return ctx.engine().max_array_size();
    #[cfg(feature = "unchecked")]
    0
}
