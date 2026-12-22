//! Process options shared by every platform: what a script may ask for, and what the host's
//! configuration turns that into.

use crate::packages::sys::{
    config::{EnvPolicy, ProgramPolicy, SysConfig},
    error::SysError,
};
#[cfg(not(feature = "no_index"))]
use crate::{Array, Blob};
use crate::{Dynamic, EvalAltResult, ImmutableString, Map, INT};
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::time::Duration;

type Res<T> = Result<T, Box<EvalAltResult>>;

/// The programs of a [`ProgramPolicy`], located once with the host's own search path.
///
/// Looking a name up when a script calls `run` would let the script influence the result,
/// for example by placing a file of the same name in a directory it may write to.
pub(in super::super) struct Programs(Vec<(String, Result<PathBuf, SysError>)>);

impl Programs {
    pub(in super::super) fn new(policy: &ProgramPolicy) -> Self {
        Self(match policy {
            ProgramPolicy::AllowList(list) => list
                .iter()
                .map(|name| (name.clone(), Self::locate(name, true)))
                .collect(),
            ProgramPolicy::None | ProgramPolicy::Any => Vec::new(),
        })
    }

    fn locate(name: &str, fixed: bool) -> Result<PathBuf, SysError> {
        super::platform::locate_program(name, fixed)
            .map_err(|e| SysError::io("find program", name, &e))
    }

    /// Return the file to execute, or refuse a program the policy does not allow.
    pub(super) fn find(&self, policy: &ProgramPolicy, name: &str) -> Result<PathBuf, SysError> {
        if !policy.allows(name) {
            return Err(SysError::Denied(format!("program `{name}` is not allowed")));
        }
        match self.0.iter().find(|(entry, _)| entry == name) {
            Some((_, path)) => path.clone(),
            None => Self::locate(name, false),
        }
    }
}

/// Validated options of one `run` or `spawn` call.
pub(super) struct Options {
    #[cfg(unix)]
    pub(super) cwd: Option<String>,
    /// The complete environment of the child. Nothing else is inherited.
    pub(super) env: Vec<(OsString, OsString)>,
    pub(super) stdin: Option<Vec<u8>>,
    pub(super) timeout: Option<Duration>,
    pub(super) limit: usize,
}

/// The host's ceiling for one blocking call.
pub(super) fn max_timeout(config: &SysConfig) -> Option<Duration> {
    config.max_timeout.map(Duration::from_secs_f64)
}

/// Limit a requested time to the ceiling. No request means the ceiling itself.
pub(super) fn capped(requested: Option<Duration>, ceiling: Option<Duration>) -> Option<Duration> {
    match (requested, ceiling) {
        (Some(requested), Some(ceiling)) => Some(requested.min(ceiling)),
        (requested, ceiling) => requested.or(ceiling),
    }
}

/// The error of a `wait()` that reached the ceiling. The child keeps running.
pub(super) fn wait_ceiling_error() -> SysError {
    SysError::Timeout("the child is still running after the longest wait the host allows".into())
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
            name.escape_debug()
        )));
    }
    Ok(())
}

fn parse_environment(config: &SysConfig, options: &mut Map) -> Res<Vec<(OsString, OsString)>> {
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
                return Err(invalid(format!("the value of `{name}` contains a NUL")).into());
            }
            if !config.script_child_env.allows(&name) {
                return Err(SysError::Denied(format!(
                    "setting the environment variable `{name}` for a child is not allowed"
                ))
                .into());
            }
            env.retain(|(key, _)| !same_variable(key, &name));
            env.push((name.as_str().into(), value.as_str().into()));
        }
    }
    Ok(env)
}

fn parse_seconds(value: Dynamic) -> Result<Duration, SysError> {
    let seconds = if let Ok(n) = value.as_int() {
        n as f64
    } else {
        #[cfg(not(feature = "no_float"))]
        {
            value
                .as_float()
                .map_err(|_| invalid("process option `timeout` must be numeric"))?
                as f64
        }
        #[cfg(feature = "no_float")]
        return Err(invalid("process option `timeout` must be numeric"));
    };
    Duration::try_from_secs_f64(seconds).map_err(|_| {
        invalid("process option `timeout` must be a finite, non-negative number in range")
    })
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

pub(super) fn parse_options(
    config: &SysConfig,
    mut options: Map,
    engine_limit: usize,
) -> Res<Options> {
    const KNOWN: &[&str] = &[
        #[cfg(unix)]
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
        return Err(invalid(format!("unknown process option `{key}`")).into());
    }

    #[cfg(unix)]
    let cwd = options
        .remove("cwd")
        .map(|value| {
            value
                .try_cast::<ImmutableString>()
                .map(|path| path.to_string())
                .ok_or_else(|| invalid("process option `cwd` must be a string"))
        })
        .transpose()?;
    let env = parse_environment(config, &mut options)?;
    let stdin = match options.remove("stdin") {
        None => None,
        Some(value) if value.is_unit() => None,
        Some(value) => Some(parse_stdin(value)?),
    };
    let requested = match options.remove("timeout") {
        None => config.default_timeout.map(Duration::from_secs_f64),
        Some(value) if value.is_unit() => None,
        Some(value) => Some(parse_seconds(value)?),
    };
    let timeout = capped(requested, max_timeout(config));
    let requested = match options.remove("max_output") {
        None => config.max_output,
        Some(value) => value
            .as_int()
            .ok()
            .and_then(|n: INT| usize::try_from(n).ok())
            .ok_or_else(|| invalid("process option `max_output` must be a non-negative integer"))?,
    };
    let mut limit = requested.min(config.max_output);
    if engine_limit > 0 {
        limit = limit.min(engine_limit);
    }
    Ok(Options {
        #[cfg(unix)]
        cwd,
        env,
        stdin,
        timeout,
        limit,
    })
}
