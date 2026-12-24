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
#[cfg(feature = "fs")]
#[must_use]
pub fn method(name: &str, comments: &[&str], params: &[&str]) -> FuncRegistration {
    reg(name, comments, params)
        .in_global_namespace()
        .with_purity(true)
}

/// Start a registration for a property that is read from the object.
#[cfg(feature = "fs")]
#[must_use]
pub fn property(name: &str, comments: &[&str], params: &[&str]) -> FuncRegistration {
    method(&format!("get${name}"), comments, params)
}

/// Register functions that use the state of their package. They are written like ordinary functions,
/// and their names, parameters and comments become the metadata. `name[ctx](...)` also gives a
/// function the context of its call.
#[cfg(any(feature = "fs", feature = "env", feature = "net"))]
macro_rules! functions {
    ($register:ident, $module:ident, $state:ident; $(
        $(#[doc = $doc:literal])*
        fn $name:ident $([$ctx:ident])? ($($arg:ident: $ty:ty),*) -> $ret:ty $body:block
    )*) => {$({
        let shared = $state.clone();
        let comments = &[$(concat!("///", $doc)),*];
        let params = &[$(concat!(stringify!($arg), ": ", stringify!($ty)),)* stringify!($ret)];
        $register(stringify!($name), comments, params).set_into_module(
            $module,
            move |$($ctx: rhai::NativeCallContext,)? $($arg: $ty),*| -> $ret {
                let $state = &shared;
                $body
            },
        );
    })*};
}
#[cfg(any(feature = "fs", feature = "env", feature = "net"))]
pub(crate) use functions;
