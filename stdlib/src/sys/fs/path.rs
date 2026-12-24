//! The type `Path` of scripts, with the functions that do not touch the filesystem.

use crate::{RhaiResultOf, SysError};
use rhai::plugin::*;
use rhai::Dynamic;
use std::path::{Path, PathBuf};

/// Longest path in bytes. Rhai does not limit values of other types than its own, so a script could
/// otherwise double a path until the host runs out of memory.
const MAX_PATH_LENGTH: usize = 4096;

/// Most names in a path. Except on Linux, `cap-std` opens a file for each of them, and by default a
/// process on macOS can have 256 open files.
pub(super) const MAX_PATH_DEPTH: usize = 100;

/// Refuse a path that no script needs, but that costs the host much memory, stack or time.
pub(super) fn check_size(path: &Path) -> Result<(), SysError> {
    if path.as_os_str().len() > MAX_PATH_LENGTH {
        return Err(SysError::InvalidInput(format!(
            "a path can have at most {MAX_PATH_LENGTH} bytes"
        )));
    }
    if path.components().count() > MAX_PATH_DEPTH {
        return Err(SysError::InvalidInput(format!(
            "a path can have at most {MAX_PATH_DEPTH} names"
        )));
    }
    Ok(())
}

/// Take a path given as a string or as a path value.
pub(crate) fn to_path(value: Dynamic) -> Result<PathBuf, SysError> {
    let type_name = value.type_name();
    value.try_cast_result::<PathBuf>().or_else(|value| {
        value
            .into_immutable_string()
            .map(|text| PathBuf::from(text.as_str()))
            .map_err(|_| {
                SysError::InvalidInput(format!("a path must be a string or path, not {type_name}"))
            })
    })
}

/// Join two paths, unless the result is too long.
fn join(path1: &Path, path2: impl AsRef<Path>) -> RhaiResultOf<PathBuf> {
    let path = path1.join(path2);
    check_size(&path)?;
    Ok(path)
}

/// The functions of a path value that do not touch the filesystem.
#[export_module]
pub(super) mod path_functions {
    /// Make a path from a string.
    #[rhai_fn(global, return_raw)]
    pub fn path(path: &str) -> RhaiResultOf<PathBuf> {
        join(Path::new(""), path)
    }
    /// Is the path independent of the current directory?
    #[rhai_fn(global, pure, get = "is_absolute")]
    pub fn is_absolute(path: &mut PathBuf) -> bool {
        path.is_absolute()
    }
    /// Does the path depend on the current directory?
    #[rhai_fn(global, pure, get = "is_relative")]
    pub fn is_relative(path: &mut PathBuf) -> bool {
        path.is_relative()
    }
    /// Are the paths equal? Compares name by name, without the filesystem.
    #[rhai_fn(global, name = "==", pure)]
    pub fn equal(path1: &mut PathBuf, path2: PathBuf) -> bool {
        *path1 == path2
    }
    /// Is the path equal to a string? Compares name by name, without the filesystem.
    #[rhai_fn(global, name = "==", pure)]
    pub fn equal_to_string(path1: &mut PathBuf, path2: &str) -> bool {
        *path1 == Path::new(path2)
    }
    /// Is the string equal to a path? Compares name by name, without the filesystem.
    #[rhai_fn(global, name = "==")]
    pub fn string_equal(path1: &str, path2: PathBuf) -> bool {
        path2 == Path::new(path1)
    }
    /// Are the paths different? Compares name by name, without the filesystem.
    #[rhai_fn(global, name = "!=", pure)]
    pub fn different(path1: &mut PathBuf, path2: PathBuf) -> bool {
        *path1 != path2
    }
    /// Is the path different from a string? Compares name by name, without the filesystem.
    #[rhai_fn(global, name = "!=", pure)]
    pub fn different_from_string(path1: &mut PathBuf, path2: &str) -> bool {
        *path1 != Path::new(path2)
    }
    /// Is the string different from a path? Compares name by name, without the filesystem.
    #[rhai_fn(global, name = "!=")]
    pub fn string_different(path1: &str, path2: PathBuf) -> bool {
        path2 != Path::new(path1)
    }
    /// The last name of the path, empty if there is none or it is not valid UTF-8.
    #[rhai_fn(global, pure, get = "file_name")]
    pub fn file_name(path: &mut PathBuf) -> ImmutableString {
        let name = path.file_name().and_then(|name| name.to_str());
        name.unwrap_or_default().into()
    }
    /// Join two paths. An absolute second path replaces the first.
    #[rhai_fn(global, name = "+", pure, return_raw)]
    pub fn add(path1: &mut PathBuf, path2: PathBuf) -> RhaiResultOf<PathBuf> {
        join(path1, path2)
    }
    /// Join a path and a string. An absolute second path replaces the first.
    #[rhai_fn(global, name = "+", pure, return_raw)]
    pub fn add_string(path1: &mut PathBuf, path2: &str) -> RhaiResultOf<PathBuf> {
        join(path1, path2)
    }
    /// Extend the path by another one. An absolute one replaces it.
    #[rhai_fn(global, name = "+=", name = "append", name = "push", return_raw)]
    pub fn append(path1: &mut PathBuf, path2: PathBuf) -> RhaiResultOf<()> {
        *path1 = join(path1, path2)?;
        Ok(())
    }
    /// Extend the path by a string. An absolute one replaces it.
    #[rhai_fn(global, name = "+=", name = "append", name = "push", return_raw)]
    pub fn append_string(path1: &mut PathBuf, path2: &str) -> RhaiResultOf<()> {
        *path1 = join(path1, path2)?;
        Ok(())
    }
    /// The path as a string, empty if it is not valid UTF-8.
    #[rhai_fn(global, name = "to_string", name = "to_debug", pure)]
    pub fn to_string(path: &mut PathBuf) -> ImmutableString {
        path.to_str().unwrap_or_default().into()
    }
}
