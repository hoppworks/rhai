//! Process options shared by every platform: what a script may ask for, and what the host's
//! configuration turns that into.

use crate::limit::{seconds, shorten};
use crate::{EnvPolicy, ProgramPolicy, RhaiResultOf, SysConfig, SysError};
#[cfg(not(feature = "no_index"))]
use rhai::{Array, Blob};
use rhai::{Dynamic, ImmutableString, Map, INT};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::time::Duration;

/// The programs that a script may run.
pub(crate) enum Programs {
    /// The files of an allow-list by name, located once with the host's own search path.
    ///
    /// Looking a name up when a script calls `run` would let the script influence the result,
    /// for example by placing a file of the same name in a directory it may write to.
    Listed(HashMap<String, Result<PathBuf, SysError>>),
    Any,
}

impl Programs {
    pub(crate) fn new(policy: &ProgramPolicy) -> Self {
        match policy {
            ProgramPolicy::None => Self::Listed(HashMap::new()),
            ProgramPolicy::AllowList(list) => Self::Listed(
                list.iter()
                    .map(|name| (name.clone(), locate(name)))
                    .collect(),
            ),
            ProgramPolicy::Any => Self::Any,
        }
    }

    /// Return the file to execute, or refuse a program the policy does not allow.
    pub(crate) fn find(&self, name: &str) -> Result<PathBuf, SysError> {
        match self {
            Self::Listed(files) => files.get(name).cloned().unwrap_or_else(|| {
                let name = shorten(name);
                Err(SysError::Denied(format!("program `{name}` is not allowed")))
            }),
            Self::Any => locate(name),
        }
    }
}

fn locate(name: &str) -> Result<PathBuf, SysError> {
    super::platform::locate_program(name).map_err(|e| SysError::io("find program", name, &e))
}

/// Validated options of one `run` or `start` call.
pub(crate) struct Options {
    #[cfg(all(unix, feature = "fs"))]
    pub(crate) cwd: Option<PathBuf>,
    /// The complete environment of the child. Nothing else is inherited.
    pub(crate) env: Vec<(OsString, OsString)>,
    pub(crate) stdin: Option<Vec<u8>>,
    pub(crate) timeout: Option<Duration>,
    pub(crate) limit: usize,
}

/// Limit a requested time to the ceiling. No request means the ceiling itself.
pub(crate) fn capped(requested: Option<Duration>, ceiling: Option<Duration>) -> Option<Duration> {
    match (requested, ceiling) {
        (Some(requested), Some(ceiling)) => Some(requested.min(ceiling)),
        (requested, ceiling) => requested.or(ceiling),
    }
}

fn invalid(message: impl Into<String>) -> SysError {
    SysError::InvalidInput(message.into())
}

fn same_variable(a: &OsStr, b: &str) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

/// Is this host variable passed on to children?
fn inherited(policy: &EnvPolicy, name: &OsStr) -> bool {
    // Windows programs cannot load system libraries reliably without `SystemRoot`.
    if cfg!(windows) && same_variable(name, "SystemRoot") {
        return true;
    }
    match name.to_str() {
        Some(name) => policy.allows(name),
        None => matches!(policy, EnvPolicy::All),
    }
}

fn check_variable_name(name: &str) -> Result<(), SysError> {
    if name.is_empty() || name.contains(['\0', '=']) {
        return Err(invalid(format!(
            "`{}` is not a valid environment variable name",
            shorten(name).escape_debug()
        )));
    }
    Ok(())
}

fn parse_environment(
    config: &SysConfig,
    options: &mut Map,
) -> RhaiResultOf<Vec<(OsString, OsString)>> {
    let clear = match options.remove("env_clear") {
        None => false,
        Some(value) => value
            .as_bool()
            .map_err(|_| invalid("process option `env_clear` must be a bool"))?,
    };
    let mut env: Vec<(OsString, OsString)> = if clear {
        Vec::new()
    } else {
        std::env::vars_os()
            .filter(|(name, _)| inherited(&config.child_env, name))
            .collect()
    };

    #[cfg(not(feature = "no_index"))]
    if let Some(value) = options.remove("env_remove") {
        let names = value
            .try_cast::<Array>()
            .ok_or_else(|| invalid("process option `env_remove` must be an array"))?;
        for name in names {
            let name = name
                .try_cast::<ImmutableString>()
                .ok_or_else(|| invalid("`env_remove` entries must be strings"))?;
            check_variable_name(&name)?;
            env.retain(|(key, _)| !same_variable(key, &name));
        }
    }

    if let Some(value) = options.remove("env") {
        let entries = value
            .try_cast::<Map>()
            .ok_or_else(|| invalid("process option `env` must be a map"))?;
        for (name, value) in entries {
            let value = value
                .try_cast::<ImmutableString>()
                .ok_or_else(|| invalid("environment values must be strings"))?;
            check_variable_name(&name)?;
            if value.contains('\0') {
                return Err(
                    invalid(format!("the value of `{}` contains a NUL", shorten(&name))).into(),
                );
            }
            if !config.script_child_env.allows(&name) {
                return Err(SysError::Denied(format!(
                    "setting the environment variable `{}` for a child is not allowed",
                    shorten(&name)
                ))
                .into());
            }
            // `Command` takes the last value of a variable.
            env.push((name.as_str().into(), value.as_str().into()));
        }
    }
    Ok(env)
}

pub(crate) fn parse_seconds(value: &Dynamic, what: &str) -> Result<Duration, SysError> {
    seconds(value)
        .ok_or_else(|| invalid(format!("{what} must be a non-negative number of seconds")))
}

fn parse_stdin(value: Dynamic) -> Result<Vec<u8>, SysError> {
    #[cfg(not(feature = "no_index"))]
    let value = match value.try_cast_result::<Blob>() {
        Ok(bytes) => return Ok(bytes),
        Err(value) => value,
    };
    value
        .try_cast::<ImmutableString>()
        .map(|text| text.as_bytes().to_vec())
        .ok_or_else(|| {
            invalid(if cfg!(feature = "no_index") {
                "process option `stdin` must be a string"
            } else {
                "process option `stdin` must be a string or blob"
            })
        })
}

pub(crate) fn parse_options(
    config: &SysConfig,
    mut options: Map,
    engine_limit: usize,
) -> RhaiResultOf<Options> {
    const KNOWN: &[&str] = &[
        #[cfg(all(unix, feature = "fs"))]
        "cwd",
        "env",
        "env_clear",
        #[cfg(not(feature = "no_index"))]
        "env_remove",
        "stdin",
        "timeout",
        "max_output",
    ];
    if let Some(key) = options.keys().find(|key| !KNOWN.contains(&key.as_str())) {
        return Err(invalid(format!("unknown process option `{}`", shorten(key))).into());
    }

    #[cfg(all(unix, feature = "fs"))]
    let cwd = options
        .remove("cwd")
        .map(crate::sys::fs::to_path)
        .transpose()?;
    let env = parse_environment(config, &mut options)?;
    let stdin = match options.remove("stdin") {
        None => None,
        Some(value) if value.is_unit() => None,
        Some(value) => Some(parse_stdin(value)?),
    };
    let requested = match options.remove("timeout") {
        None => config.default_timeout,
        Some(value) if value.is_unit() => None,
        Some(value) => Some(parse_seconds(&value, "process option `timeout`")?),
    };
    let timeout = capped(requested, config.max_timeout);
    let requested = match options.remove("max_output") {
        None => config.max_output,
        Some(value) => value
            .as_int()
            .ok()
            .and_then(|n: INT| usize::try_from(n).ok())
            .ok_or_else(|| invalid("process option `max_output` must be a non-negative integer"))?,
    };
    Ok(Options {
        #[cfg(all(unix, feature = "fs"))]
        cwd,
        env,
        stdin,
        timeout,
        limit: requested.min(config.max_output).min(engine_limit),
    })
}
