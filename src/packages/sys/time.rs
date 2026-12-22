//! Wall-clock date and time functions of the `sys` package.

use super::error::SysError;
use super::reg;
use crate::{EvalAltResult, Module, Position, INT};
use chrono::{DateTime, Local, Utc};
use std::fmt::Write;
use std::time::SystemTime;

type Res<T> = Result<T, Box<EvalAltResult>>;

/// Unix seconds of `0000-01-01T00:00:00Z` and `9999-12-31T23:59:59Z`.
///
/// Years outside this range do not fit the four digits that date formats assume.
const FORMATTABLE: std::ops::RangeInclusive<i64> = -62_167_219_200..=253_402_300_799;

fn to_date_time(seconds: INT) -> Result<DateTime<Utc>, SysError> {
    #[allow(clippy::useless_conversion)]
    let seconds = i64::from(seconds);

    if FORMATTABLE.contains(&seconds) {
        DateTime::from_timestamp(seconds, 0)
    } else {
        None
    }
    .ok_or_else(|| {
        SysError::InvalidInput(format!("time {seconds} is outside the years 0000 to 9999"))
    })
}

fn format<Tz: chrono::TimeZone>(time: &DateTime<Tz>, format: &str) -> Result<String, SysError>
where
    Tz::Offset: std::fmt::Display,
{
    let mut text = String::new();
    // `to_string` would panic on an invalid format; `write!` returns the error.
    write!(text, "{}", time.format(format))
        .map_err(|_| SysError::InvalidInput(format!("invalid time format `{format}`")))?;
    Ok(text)
}

pub(super) fn register(module: &mut Module) {
    reg(
        "unix_time",
        &[
            "/// Return the current wall-clock time in whole seconds since 1970-01-01 00:00:00 UTC.",
            "///",
            "/// The system clock can be adjusted while a script runs. Use `timestamp` to measure",
            "/// elapsed time.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// let yesterday = unix_time() - 24 * 60 * 60;",
            "/// ```",
        ],
    )
    .set_into_module(module, || -> Res<INT> {
        let seconds = DateTime::<Utc>::from(SystemTime::now()).timestamp();
        INT::try_from(seconds).map_err(|_| {
            EvalAltResult::ErrorArithmetic(
                format!("Integer overflow for unix_time: {seconds}"),
                Position::NONE,
            )
            .into()
        })
    });

    reg(
        "format_time",
        &[
            "/// Format a time, given in seconds since the Unix epoch, as a date and time in UTC.",
            "///",
            "/// The format uses the `strftime` specifiers of the Rust crate `chrono`, such as",
            "/// `%Y`, `%m`, `%d`, `%H`, `%M` and `%S`. An invalid format, or a time outside the",
            "/// years 0000 to 9999, raises an `InvalidInput` error.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// print(format_time(0, \"%Y-%m-%dT%H:%M:%SZ\"));    // prints 1970-01-01T00:00:00Z",
            "///",
            "/// print(format_time(metadata(\"data.bin\").modified, \"%d.%m.%Y\"));",
            "/// ```",
        ],
    )
    .set_into_module(module, |seconds: INT, pattern: &str| -> Res<String> {
        Ok(format(&to_date_time(seconds)?, pattern)?)
    });

    reg(
        "format_local_time",
        &[
            "/// Format a time like `format_time`, but in the time zone of the host system.",
            "///",
            "/// UTC is used when the time zone of the host cannot be determined.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// print(format_local_time(unix_time(), \"%Y-%m-%d %H:%M:%S %:z\"));",
            "/// ```",
        ],
    )
    .set_into_module(module, |seconds: INT, pattern: &str| -> Res<String> {
        let time = to_date_time(seconds)?.with_timezone(&Local);
        Ok(format(&time, pattern)?)
    });
}
