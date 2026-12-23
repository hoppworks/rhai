//! Shortcuts for registering functions that are not made with a plugin module.

use rhai::FuncRegistration;

/// Start a registration for a volatile function. `params` lists the parameters, such as
/// `name: &str`, and then the type of the result, unless there is none.
#[allow(unused_variables)]
#[must_use]
pub fn reg(name: &str, comments: &[&str], params: &[&str]) -> FuncRegistration {
    let r = FuncRegistration::new(name).with_volatility(true);
    #[cfg(feature = "metadata")]
    let r = r.with_comments(comments).with_params_info(params);
    r
}

/// Start a registration for a method that does not change its object, only what the object stands
/// for. Methods work without a namespace even if the package is registered as a static module.
#[cfg(any(feature = "fs", feature = "process", feature = "net"))]
#[must_use]
pub fn method(name: &str, comments: &[&str], params: &[&str]) -> FuncRegistration {
    reg(name, comments, params)
        .in_global_namespace()
        .with_purity(true)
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
