//! Path functions of the `sys` package.
//!
//! These functions only take path strings apart and put them together with the rules of the
//! host platform. They never touch the filesystem, so they need no permission.

use super::error::SysError;
use crate::plugin::*;
use crate::{Dynamic, EvalAltResult, Module};
use std::ffi::OsStr;
use std::io;
use std::path::{is_separator, Path};

pub(super) fn register(module: &mut Module) {
    combine_with_exported_module!(module, "sys_path", path_functions);
}

/// Convert a part of a script path back into a script value, `()` when there is no such part.
fn part(value: Option<&OsStr>) -> Dynamic {
    value
        .and_then(OsStr::to_str)
        .map_or(Dynamic::UNIT, Into::into)
}

/// Convert a path built only from script strings back into a string.
fn text(path: &Path) -> Result<String, Box<EvalAltResult>> {
    path.to_str()
        .map(Into::into)
        .ok_or_else(|| SysError::NotUtf8(format!("path {path:?}")).into())
}

#[export_module]
mod path_functions {
    /// Append `path` to `base` with the separator of the host platform.
    ///
    /// An absolute `path` replaces `base`.
    ///
    /// # Example
    ///
    /// ```rhai
    /// let file = join_path("reports", "may.txt");
    ///
    /// print(file);        // prints "reports/may.txt", or "reports\may.txt" on Windows
    /// ```
    #[rhai_fn(return_raw)]
    pub fn join_path(base: &str, path: &str) -> Result<String, Box<EvalAltResult>> {
        text(&Path::new(base).join(path))
    }
    /// Return the path without its last component, or `()` for a root or an empty path.
    ///
    /// The parent of a single relative name is the empty string.
    ///
    /// # Example
    ///
    /// ```rhai
    /// print(parent_path("reports/may.txt"));      // prints "reports"
    /// ```
    pub fn parent_path(path: &str) -> Dynamic {
        part(Path::new(path).parent().map(Path::as_os_str))
    }
    /// Return the last component of the path, or `()` when the path is empty, a root or ends in `..`.
    ///
    /// # Example
    ///
    /// ```rhai
    /// print(file_name("reports/may.txt"));        // prints "may.txt"
    /// ```
    pub fn file_name(path: &str) -> Dynamic {
        part(Path::new(path).file_name())
    }
    /// Return the file name without its last extension, or `()` when the path has no file name.
    ///
    /// # Example
    ///
    /// ```rhai
    /// print(file_stem("reports/may.txt"));        // prints "may"
    /// ```
    pub fn file_stem(path: &str) -> Dynamic {
        part(Path::new(path).file_stem())
    }
    /// Return the last extension of the file name without the dot, or `()` when it has none.
    ///
    /// # Example
    ///
    /// ```rhai
    /// print(extension("reports/may.txt"));        // prints "txt"
    /// ```
    pub fn extension(path: &str) -> Dynamic {
        part(Path::new(path).extension())
    }
    /// Return the path with the last extension of its file name replaced, or added when it has none.
    ///
    /// The extension is given without the dot; an empty one removes the current extension.
    /// A path without a file name is returned unchanged. Throws an exception when the extension
    /// contains a path separator.
    ///
    /// # Example
    ///
    /// ```rhai
    /// print(with_extension("reports/may.txt", "csv"));    // prints "reports/may.csv"
    /// ```
    #[rhai_fn(return_raw)]
    pub fn with_extension(path: &str, extension: &str) -> Result<String, Box<EvalAltResult>> {
        // The standard library panics on a separator.
        if extension.contains(is_separator) {
            let error = io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("extension `{extension}` contains a path separator"),
            );
            return Err(SysError::io("change extension", path, &error).into());
        }
        text(&Path::new(path).with_extension(extension))
    }
    /// Return `true` if the path does not depend on the current directory.
    ///
    /// On Windows this needs a drive or a network share: `/data` is not absolute there.
    pub fn is_absolute(path: &str) -> bool {
        Path::new(path).is_absolute()
    }
}
