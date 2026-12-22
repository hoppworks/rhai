//! Temporary files and directories that are removed with their last script handle.

use super::{map_io, FsState, Need, Res};
use crate::packages::sys::{reg, SysError, SysState};
use crate::plugin::*;
use crate::{Module, Shared};
use cap_std::fs::OpenOptions;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Script handle of a temporary file or directory. Clones share the same entry.
#[derive(Clone)]
pub struct TempPath(Shared<TempEntry>);

struct TempEntry {
    state: Shared<SysState>,
    /// Index of the root, unused in unrestricted mode.
    root: usize,
    /// Path inside the root, or the absolute host path in unrestricted mode.
    location: PathBuf,
    /// Absolute path given to scripts.
    path: String,
    is_dir: bool,
    /// Cleared once the entry was removed or handed over to the script.
    owned: AtomicBool,
}

impl TempEntry {
    fn create(state: &Shared<SysState>, parent: Option<&str>, is_dir: bool) -> Res<Self> {
        // Removing a directory also removes whatever a script moved into it, so it needs the
        // same access as `remove_dir_all`.
        let need = if is_dir { Need::Delete } else { Need::Write };
        let system_temp;
        let parent = match (parent, &state.fs) {
            (Some(parent), _) => parent,
            (None, FsState::Roots(..)) => ".",
            (None, FsState::Unrestricted(..)) => {
                system_temp = path_to_string(&std::env::temp_dir())?;
                &system_temp
            }
        };
        let resolved = state.fs.resolve(parent, need)?;
        let (base, inner) = match (&resolved.host_path, &state.fs) {
            (None, FsState::Roots(roots)) => {
                (roots[resolved.root].canonical.clone(), &resolved.rel)
            }
            (Some(path), _) if path.is_absolute() => (PathBuf::new(), path),
            // Cleanup must not depend on a later change of the current directory.
            (Some(path), _) => (
                std::env::current_dir()
                    .map_err(|e| SysError::io("get current directory", ".", &e))?,
                path,
            ),
            (None, FsState::Unrestricted(..)) => unreachable!("unrestricted paths are host paths"),
        };
        let confined = resolved.host_path.is_none();

        loop {
            // `RandomState` is seeded by the operating system, so names are not predictable.
            let name = format!("tmp-{:016x}", RandomState::new().build_hasher().finish());
            let host_path = if inner.as_path() == Path::new(".") {
                base.join(&name)
            } else {
                base.join(inner).join(&name)
            };
            let path = path_to_string(&host_path)?;
            let location = if confined {
                inner.join(&name)
            } else {
                host_path
            };

            let created = match (resolved.dir, is_dir) {
                (Some(dir), true) => {
                    #[allow(unused_mut)]
                    let mut builder = cap_std::fs::DirBuilder::new();
                    #[cfg(unix)]
                    cap_std::fs::DirBuilderExt::mode(&mut builder, 0o700);
                    dir.create_dir_with(&location, &builder)
                }
                (Some(dir), false) => {
                    let mut options = OpenOptions::new();
                    options.write(true).create_new(true);
                    #[cfg(unix)]
                    cap_std::fs::OpenOptionsExt::mode(&mut options, 0o600);
                    dir.open_with(&location, &options).map(|_| ())
                }
                (None, true) => {
                    #[allow(unused_mut)]
                    let mut builder = std::fs::DirBuilder::new();
                    #[cfg(unix)]
                    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
                    builder.create(&location)
                }
                (None, false) => {
                    let mut options = std::fs::OpenOptions::new();
                    options.write(true).create_new(true);
                    #[cfg(unix)]
                    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
                    options.open(&location).map(|_| ())
                }
            };
            match created {
                Ok(()) => {
                    return Ok(Self {
                        state: state.clone(),
                        root: resolved.root,
                        location,
                        path,
                        is_dir,
                        owned: AtomicBool::new(true),
                    })
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(map_io("create temporary entry in", parent, &e).into()),
            }
        }
    }

    /// Remove the entry if it is still owned. An entry that is already gone is not an error.
    fn remove(&self) -> Result<(), SysError> {
        if !self.owned.load(Ordering::Acquire) {
            return Ok(());
        }
        let result = match (&self.state.fs, self.is_dir) {
            (FsState::Roots(roots), true) => roots[self.root].dir.remove_dir_all(&self.location),
            (FsState::Roots(roots), false) => roots[self.root].dir.remove_file(&self.location),
            (FsState::Unrestricted(..), true) => std::fs::remove_dir_all(&self.location),
            (FsState::Unrestricted(..), false) => std::fs::remove_file(&self.location),
        };
        match result {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                Err(map_io("remove temporary entry", &self.path, &e))
            }
            _ => {
                self.owned.store(false, Ordering::Release);
                Ok(())
            }
        }
    }
}

impl Drop for TempEntry {
    fn drop(&mut self) {
        // Nobody is left to receive an error; `remove` reports it to scripts that care.
        let _ = self.remove();
    }
}

fn path_to_string(path: &Path) -> Result<String, SysError> {
    super::os_to_string("temporary path", path.as_os_str().to_os_string())
}

pub(super) fn register(module: &mut Module, state: &Shared<SysState>) {
    module.set_custom_type::<TempPath>("TempPath");
    combine_with_exported_module!(module, "temp_path", temp_path_functions);

    let st = state.clone();
    reg(
        "temp_file",
        &[
            "/// Create an empty temporary file in the first root (in unrestricted mode, in the system's",
            "/// temporary directory). It is removed when the last copy of the returned handle is dropped,",
            "/// so keep the handle in a variable while using its `path`.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// let tmp = temp_file();",
            "/// write_file(tmp.path, \"draft\");",
            "/// ```",
        ],
    )
    .set_into_module(module, move || -> Res<TempPath> {
        Ok(TempPath(TempEntry::create(&st, None, false)?.into()))
    });

    let st = state.clone();
    reg(
        "temp_file",
        &["/// Create an empty temporary file in an existing directory."],
    )
    .set_into_module(module, move |parent: &str| -> Res<TempPath> {
        Ok(TempPath(
            TempEntry::create(&st, Some(parent), false)?.into(),
        ))
    });

    let st = state.clone();
    reg(
        "temp_dir",
        &[
            "/// Create a temporary directory in the first root (in unrestricted mode, in the system's",
            "/// temporary directory). It is removed with everything in it when the last copy of the",
            "/// returned handle is dropped. Needs `FsAccess::ReadWriteDelete`.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// let tmp = temp_dir();",
            "/// write_file(tmp.path + \"/part.txt\", \"data\");",
            "/// ```",
        ],
    )
    .set_into_module(module, move || -> Res<TempPath> {
        Ok(TempPath(TempEntry::create(&st, None, true)?.into()))
    });

    let st = state.clone();
    reg(
        "temp_dir",
        &["/// Create a temporary directory in an existing directory. Needs `FsAccess::ReadWriteDelete`."],
    )
    .set_into_module(module, move |parent: &str| -> Res<TempPath> {
        Ok(TempPath(TempEntry::create(&st, Some(parent), true)?.into()))
    });
}

#[export_module]
mod temp_path_functions {
    /// Absolute path of the temporary file or directory.
    #[rhai_fn(global, get = "path", pure)]
    pub fn path(temp: &mut TempPath) -> ImmutableString {
        temp.0.path.as_str().into()
    }
    /// Turn off the automatic removal and return the path.
    ///
    /// # Example
    ///
    /// ```rhai
    /// let tmp = temp_file();
    /// write_file(tmp.path, "result");
    ///
    /// let path = tmp.keep();      // the file stays
    /// ```
    #[rhai_fn(global, name = "keep", pure)]
    pub fn keep(temp: &mut TempPath) -> ImmutableString {
        temp.0.owned.store(false, Ordering::Release);
        temp.0.path.as_str().into()
    }
    /// Remove the temporary file or directory now and report a failure. Does nothing when it is
    /// already gone or was kept.
    #[rhai_fn(global, name = "remove", pure, return_raw)]
    pub fn remove(temp: &mut TempPath) -> Result<(), Box<EvalAltResult>> {
        Ok(temp.0.remove()?)
    }
}
