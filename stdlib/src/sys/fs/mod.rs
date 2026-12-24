//! Lets scripts use files in the directories that the host allows.

mod handle;
mod nested;
mod path;
mod roots;

#[cfg(not(feature = "no_index"))]
use crate::limit::max_array;
use crate::limit::Slots;
use crate::register::{functions, method, property, reg};
use crate::{into_text, FsAccess, RhaiResultOf, SysConfig, SysError};
use cap_std::fs::{DirEntry, FileType, OpenOptions, ReadDir};
#[cfg(not(feature = "no_index"))]
use handle::file_blob_functions;
use handle::{file_functions, open_file, read_up_to, to_int, FileHandle};
pub(crate) use path::to_path;
use path::{path_functions, MAX_PATH_DEPTH};
use rhai::packages::Package;
use rhai::plugin::*;
#[cfg(not(feature = "no_index"))]
use rhai::{Array, Blob};
use rhai::{Dynamic, Map, Module, Shared, INT};
pub(crate) use roots::FsState;
use roots::{lock_changes, lock_moves, map_io, on_path, OpenRoot, Resolved, Target};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::slice;

/// Gives scripts access to files.
///
/// It is created from a [`SysConfig`], so there is no `Default`.
///
/// ```no_run
/// use rhai::packages::Package;
/// use rhai_stdlib::{FsAccess, FsPackage, SysConfig};
///
/// let config = SysConfig::default().fs_root("./data", FsAccess::ReadWrite);
///
/// let mut engine = rhai::Engine::new();
/// FsPackage::new(&config)?.register_into_engine(&mut engine);
///
/// engine.run(r#"write_file("hello.txt", "hi")"#)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct FsPackage(Shared<Module>);

impl FsPackage {
    /// Create the package with what `config` allows.
    ///
    /// Fails when a granted directory cannot be opened.
    pub fn new(config: &SysConfig) -> Result<Self, SysError> {
        let mut module = Module::new();
        register(&mut module, config)?;
        module.build_index();
        Ok(Self(module.into()))
    }
}

impl Package for FsPackage {
    /// Does nothing, because the functions need the configuration. [`FsPackage::new`] adds them.
    fn init(_module: &mut Module) {}

    #[inline(always)]
    fn as_shared_module(&self) -> Shared<Module> {
        self.0.clone()
    }
}

/// State shared by every function of one package instance.
struct State {
    fs: FsState,
    max_file_copy: u64,
    max_file_read: usize,
    max_open_files: usize,
    open_files: Slots,
}

/// Read a whole file, refusing one that is larger than the host allows.
fn read_whole_file(state: &State, path: Dynamic) -> RhaiResultOf<Vec<u8>> {
    let path = to_path(path)?;
    let limit = state.max_file_read;
    // Read one byte more than allowed instead of trusting the reported length: the file may
    // grow meanwhile, and special files report no length at all.
    let bytes = state
        .fs
        .resolve(&path, FsAccess::Read)?
        .open(OpenOptions::new().read(true))
        .and_then(|mut file| read_up_to(&mut file, limit.saturating_add(1)))
        .map_err(|e| map_io("read file", &path, &e))?;
    if bytes.len() > limit {
        return Err(SysError::OutputLimit(format!(
            "file `{}` is larger than the read limit of {limit} bytes",
            path.display()
        ))
        .into());
    }
    Ok(bytes)
}

fn write_whole_file(state: &State, path: Dynamic, data: &[u8], append: bool) -> RhaiResultOf<()> {
    let path = to_path(path)?;
    let mut options = OpenOptions::new();
    options
        .create(true)
        .write(true)
        .append(append)
        .truncate(!append);
    let guard = state.fs.changing();
    let file = state.fs.resolve(&path, FsAccess::ReadWrite)?.open(&options);
    drop(guard);
    file.and_then(|mut file| file.write_all(data))
        .map_err(|e| map_io("write file", &path, &e).into())
}

fn metadata(state: &State, path: Dynamic) -> RhaiResultOf<Map> {
    let path = to_path(path)?;
    let resolved = state.fs.resolve(&path, FsAccess::Read)?;
    let found = resolved
        .metadata()
        .map_err(|e| map_io("read metadata of", &path, &e))?;
    let is_symlink = resolved
        .symlink_metadata()
        .map_or(false, |m| m.is_symlink());
    let modified = found
        .modified()
        .ok()
        .and_then(|t| t.into_std().duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|d| INT::try_from(d.as_secs()).ok())
        .map_or(Dynamic::UNIT, Into::into);

    let mut map = Map::new();
    map.insert("size".into(), to_int(found.len()).into());
    map.insert("is_file".into(), found.is_file().into());
    map.insert("is_dir".into(), found.is_dir().into());
    map.insert("is_symlink".into(), is_symlink.into());
    map.insert("readonly".into(), found.permissions().readonly().into());
    map.insert("modified".into(), modified);
    Ok(map)
}

/// Answer a question about a path. Like in `std::path::Path`, the answer is `false` if there is nothing
/// to look at, but a path that the host does not allow is an error.
fn look(
    state: &State,
    path: &Path,
    question: impl FnOnce(&Resolved) -> io::Result<bool>,
) -> RhaiResultOf<bool> {
    let resolved = state.fs.resolve(path, FsAccess::Read)?;
    match question(&resolved).map_err(|e| map_io("read metadata of", path, &e)) {
        Err(e @ SysError::Denied(..)) => Err(e.into()),
        answer => Ok(answer.unwrap_or(false)),
    }
}

fn canonicalize(state: &State, path: &Path) -> RhaiResultOf<PathBuf> {
    let resolved = state.fs.resolve(path, FsAccess::Read)?;
    match &resolved {
        Resolved::Host(path) => std::fs::canonicalize(path),
        // `Dir::canonicalize` can open the path, which blocks forever if it is a named pipe.
        Resolved::Below(root, rel) => resolved
            .metadata()
            .and_then(|_| nested::follow(slice::from_ref(*root), 0, rel, true))
            .map(|real| root.canonical.join(real.path).components().collect()),
    }
    .map_err(|e| map_io("resolve", path, &e).into())
}

fn copy_file(state: &State, from: Dynamic, to: Dynamic) -> RhaiResultOf<()> {
    let (from, to) = (to_path(from)?, to_path(to)?);
    let limit = state.max_file_copy;
    let too_large = || {
        SysError::OutputLimit(format!(
            "file `{}` is larger than the copy limit of {limit} bytes",
            from.display()
        ))
    };
    let guard = state.fs.changing();
    let source = state.fs.resolve(&from, FsAccess::Read)?;
    let target = state.fs.resolve(&to, FsAccess::ReadWrite)?;
    // What an error is about.
    let mut subject = ("copy", &from);
    // `Dir::copy` never returns if a file is copied to itself or gets shorter meanwhile.
    let copy = || {
        let invalid = |message| Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        let mut source = source.open(OpenOptions::new().read(true))?;
        let metadata = source.metadata()?;
        if !metadata.is_file() {
            return invalid("the source is not a regular file");
        }
        if metadata.len() > limit {
            return Ok(false);
        }
        subject = ("copy to", &to);
        // The target must not be emptied before it is known to be another file.
        let mut target = target.open(OpenOptions::new().write(true).create(true))?;
        drop(guard);
        if nested::id_of_file(&source)? == nested::id_of_file(&target)? {
            return invalid("the source and the destination are the same file");
        }
        if target.metadata()?.is_file() {
            target.set_len(0)?;
            // Before the content, so that nobody else can read what they could not read before.
            let permissions = metadata.permissions();
            // The copy may belong to somebody else, whose rights it must not lend.
            #[cfg(unix)]
            let permissions = {
                use std::os::unix::fs::PermissionsExt;
                std::fs::Permissions::from_mode(permissions.mode() & 0o777)
            };
            target.set_permissions(permissions)?;
        }
        // The source may grow meanwhile, and special files report no length at all. Except on Linux,
        // which copies without a buffer, `io::copy` alone would take steps of 8 KB.
        let mut content = io::BufReader::with_capacity(64 * 1024, (&mut source).take(limit));
        io::copy(&mut content, &mut target)?;
        Ok(source.read(&mut [0])? == 0)
    };
    match copy() {
        Ok(true) => Ok(()),
        Ok(false) => Err(too_large().into()),
        Err(e) => Err(map_io(subject.0, subject.1, &e).into()),
    }
}

/// Return the paths of up to `limit` entries of a directory, sorted.
#[cfg(not(feature = "no_index"))]
fn open_dir(state: &State, path: Dynamic, limit: usize) -> RhaiResultOf<Array> {
    let path = to_path(path)?;
    let mut names = state
        .fs
        .resolve(&path, FsAccess::Read)?
        .names(limit)
        .map_err(|e| map_io("read directory", &path, &e))?;
    names.sort_unstable();
    Ok(names
        .into_iter()
        .map(|name| Dynamic::from(path.join(name)))
        .collect())
}

/// Change what is at one path.
fn change(
    state: &State,
    op: &'static str,
    path: Dynamic,
    target: Target,
    f: impl FnOnce(&Resolved) -> io::Result<()>,
) -> RhaiResultOf<()> {
    let path = to_path(path)?;
    let _guard = state.fs.changing();
    let resolved = state
        .fs
        .resolve_target(&path, FsAccess::ReadWrite, target)?;
    f(&resolved).map_err(|e| map_io(op, &path, &e).into())
}

fn rename(state: &State, from: Dynamic, to: Dynamic) -> RhaiResultOf<()> {
    let (from, to) = (to_path(from)?, to_path(to)?);
    let resolve = |path| {
        let need = FsAccess::ReadWrite;
        state.fs.resolve_target(path, need, Target::Entry)
    };
    // Also with a single root, which may lie inside the nested roots of another package.
    let _moves = lock_moves();
    match (resolve(&from)?, resolve(&to)?) {
        (Resolved::Host(from), Resolved::Host(to)) => {
            let _guard = lock_changes();
            std::fs::rename(from, to)
        }
        (Resolved::Below(root, from), Resolved::Below(other, to)) if std::ptr::eq(root, other) => {
            check_depth(root, &from, &to).and_then(|()| {
                let _guard = lock_changes();
                root.dir.rename(from, &root.dir, to)
            })
        }
        _ => {
            return Err(SysError::Denied(format!(
                "cannot rename `{}` to `{}`: different roots",
                from.display(),
                to.display()
            ))
            .into())
        }
    }
    .map_err(|e| {
        // The system does not say which path it means.
        let both = format!("{} -> {}", from.display(), to.display());
        map_io("rename", Path::new(&both), &e).into()
    })
}

/// Refuse to move a directory so far down that its content gets deeper than a path can be. Moving
/// again and again would otherwise build a tree that overflows the stack of whoever removes it.
fn check_depth(root: &OpenRoot, from: &Path, to: &Path) -> io::Result<()> {
    // A loop, because `ReadDir` takes so much stack on Windows that recursion could overflow it.
    fn is_deeper(top: io::Result<ReadDir>, levels: usize) -> io::Result<bool> {
        let mut open = Vec::new();
        let mut found = top;
        loop {
            match found {
                Ok(entries) => open.push(entries),
                Err(e) => match e.kind() {
                    // Nobody with the rights of the host can get any deeper there, or another
                    // script has just removed it.
                    io::ErrorKind::PermissionDenied | io::ErrorKind::NotFound => (),
                    _ => return Err(e),
                },
            }
            found = loop {
                let Some(entries) = open.last_mut() else {
                    return Ok(false);
                };
                match entries.next().transpose()? {
                    Some(entry) if is_dir(&entry)? => {
                        break entry.open_dir().and_then(|dir| dir.entries())
                    }
                    Some(_) => (),
                    None => drop(open.pop()),
                }
            };
            if open.len() > levels {
                return Ok(true);
            }
        }
    }

    if from.parent() == to.parent() {
        return Ok(());
    }
    let real = |path| nested::follow(slice::from_ref(root), 0, path, false);
    let depth = |real: &nested::Real| real.path.components().count();
    let (from, to) = (real(from)?, real(to)?);
    if from.id.is_some()
        && depth(&to) > depth(&from)
        && is_deeper(
            root.dir.read_dir(&from.path),
            MAX_PATH_DEPTH.saturating_sub(depth(&to)),
        )?
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("its content would be more than {MAX_PATH_DEPTH} levels deep"),
        ));
    }
    Ok(())
}

fn remove_dir_all(state: &State, path: Dynamic) -> RhaiResultOf<()> {
    fn remove_content(entries: ReadDir) -> io::Result<()> {
        for entry in entries {
            let entry = entry?;
            if !is_dir(&entry)? {
                if let Err(e) = entry.remove_file() {
                    // Windows removes a link to a directory like a directory.
                    if !cfg!(windows) || entry.remove_dir().is_err() {
                        return Err(e);
                    }
                }
            } else if cfg!(windows) {
                // This is left to `std`, which also removes what is read-only.
                entry.open_dir()?.remove_open_dir_all()?;
            } else {
                // `cap-std` would rely on the listing to tell what a directory is.
                let content = entry.open_dir().and_then(|dir| dir.entries());
                remove_content(content?)?;
                entry.remove_dir()?;
            }
        }
        Ok(())
    }

    let path = to_path(path)?;
    let guard = state.fs.changing();
    let need = FsAccess::ReadWriteDelete;
    let resolved = state.fs.resolve_target(&path, need, Target::Entry)?;
    let found_dir = || resolved.symlink_metadata().map_or(false, |m| m.is_dir());
    let result = match &resolved {
        Resolved::Below(root, rel) if found_dir() => {
            // The path itself may lead through the content, so it is not used again.
            let parent = root.dir.open_dir(rel.with_file_name("."));
            parent.and_then(|parent| {
                let name = rel.file_name().unwrap_or_default();
                let dir = parent.open_dir(name)?;
                // Much content takes long, and other scripts need not wait for that. On Windows, they
                // cannot put anything else in the place of a directory that is open.
                drop(guard);
                remove_content(dir.entries()?)?;
                drop(dir);
                parent.remove_dir(name)
            })
        }
        // At most a link. On Windows, `Dir::remove_dir_all` would not keep a directory open.
        Resolved::Below(root, rel) if cfg!(windows) => root.dir.remove_dir(rel),
        _ => on_path!(resolved, remove_dir_all),
    };
    result.map_err(|e| map_io("remove directory", &path, &e).into())
}

/// Is it a directory? Some filesystems, such as NFS, do not always say so in a listing.
fn is_dir(entry: &DirEntry) -> io::Result<bool> {
    let kind = entry.file_type()?;
    let unknown = kind == FileType::unknown();
    Ok(kind.is_dir() || unknown && entry.metadata().map_or(false, |m| m.is_dir()))
}

/// Add the functions to a module, for a package that combines several.
///
/// Fails when a granted directory cannot be opened.
pub(crate) fn register(module: &mut Module, config: &SysConfig) -> Result<(), SysError> {
    let state = &Shared::new(State {
        fs: FsState::open(&config.fs)?,
        max_file_copy: config.max_file_copy,
        max_file_read: config.max_file_read,
        max_open_files: config.max_open_files,
        open_files: Slots::default(),
    });
    SysError::register(module);
    module.set_custom_type::<FileHandle>("FileHandle");
    combine_with_exported_module!(module, "sys_file", file_functions);
    #[cfg(not(feature = "no_index"))]
    combine_with_exported_module!(module, "sys_file_blob", file_blob_functions);
    module.set_custom_type::<PathBuf>("Path");
    combine_with_exported_module!(module, "sys_path", path_functions);

    functions! { property, module, state;
        /// Is there anything at this path? Follows symbolic links.
        fn exists(path: &mut PathBuf) -> RhaiResultOf<bool> {
            look(state, path, |found| found.metadata().map(|_| true))
        }
        /// Is there a regular file at this path? Follows symbolic links.
        fn is_file(path: &mut PathBuf) -> RhaiResultOf<bool> {
            look(state, path, |found| found.metadata().map(|m| m.is_file()))
        }
        /// Is there a directory at this path? Follows symbolic links.
        fn is_dir(path: &mut PathBuf) -> RhaiResultOf<bool> {
            look(state, path, |found| found.metadata().map(|m| m.is_dir()))
        }
        /// Is there a symbolic link at this path?
        fn is_symlink(path: &mut PathBuf) -> RhaiResultOf<bool> {
            look(state, path, |found| found.symlink_metadata().map(|m| m.is_symlink()))
        }
    }
    functions! { method, module, state;
        /// Return the absolute path without `.`, `..` and symbolic links. The path must exist.
        fn canonicalize(path: &mut PathBuf) -> RhaiResultOf<PathBuf> {
            canonicalize(state, path)
        }
    }
    functions! { reg, module, state;
        /// Return the directory that relative paths start from: the first granted directory, or in
        /// unrestricted mode the current directory of the host process.
        fn cwd() -> RhaiResultOf<PathBuf> {
            match &state.fs {
                FsState::Unrestricted(..) => std::env::current_dir()
                    .map_err(|e| SysError::io("get current directory", ".", &e).into()),
                FsState::Roots(roots) => match roots.first() {
                    Some(root) => Ok(root.given.clone()),
                    None => Err(SysError::Denied("no filesystem root is configured".into()).into()),
                },
            }
        }
        /// Open a file for reading and writing, creating it if needed. Same as mode `w+`.
        fn open_file(path: Dynamic) -> RhaiResultOf<FileHandle> {
            open_file(state, path, "w+")
        }
        /// Open a file with one of the modes `r`, `r+`, `w`, `wx`, `w+`, `a`, `ax`, `a+` or `ax+`.
        fn open_file(path: Dynamic, mode: &str) -> RhaiResultOf<FileHandle> {
            open_file(state, path, mode)
        }
        /// Read a whole file as a string. Invalid UTF-8 is replaced with U+FFFD.
        ///
        /// # Example
        ///
        /// ```rhai
        /// let text = read_file("notes.txt");
        /// ```
        fn read_file(path: Dynamic) -> RhaiResultOf<String> {
            Ok(into_text(read_whole_file(state, path)?))
        }
        /// Write a string to a file, creating it or replacing its content.
        ///
        /// # Example
        ///
        /// ```rhai
        /// write_file("out.txt", "hello");
        /// ```
        fn write_file(path: Dynamic, data: &str) -> RhaiResultOf<()> {
            write_whole_file(state, path, data.as_bytes(), false)
        }
        /// Append a string to a file, creating it if needed.
        fn append_file(path: Dynamic, data: &str) -> RhaiResultOf<()> {
            write_whole_file(state, path, data.as_bytes(), true)
        }
        /// Return an object map describing the path: `size`, `is_file`, `is_dir`, `is_symlink`,
        /// `readonly` and `modified` (seconds since the Unix epoch, or `()` when unavailable or
        /// earlier).
        fn metadata(path: Dynamic) -> RhaiResultOf<Map> {
            metadata(state, path)
        }
        /// Create a directory and every missing parent.
        fn create_dir(path: Dynamic) -> RhaiResultOf<()> {
            change(state, "create directory", path, Target::Content, |r| on_path!(r, create_dir_all))
        }
        /// Remove a file.
        fn remove_file(path: Dynamic) -> RhaiResultOf<()> {
            change(state, "remove file", path, Target::Entry, |r| on_path!(r, remove_file))
        }
        /// Remove an empty directory.
        fn remove_dir(path: Dynamic) -> RhaiResultOf<()> {
            change(state, "remove directory", path, Target::Entry, |r| on_path!(r, remove_dir))
        }
        /// Remove a directory and everything below it. Needs `FsAccess::ReadWriteDelete`.
        fn remove_dir_all(path: Dynamic) -> RhaiResultOf<()> {
            remove_dir_all(state, path)
        }
        /// Rename or move a file or directory. Both paths must lie inside the same root.
        fn rename(from: Dynamic, to: Dynamic) -> RhaiResultOf<()> {
            rename(state, from, to)
        }
        /// Copy a file. The destination is created or replaced.
        fn copy_file(from: Dynamic, to: Dynamic) -> RhaiResultOf<()> {
            copy_file(state, from, to)
        }
    }
    #[cfg(not(feature = "no_index"))]
    functions! { reg, module, state;
        /// Read a whole file as a BLOB.
        fn read_file_blob(path: Dynamic) -> RhaiResultOf<Blob> {
            read_whole_file(state, path)
        }
        /// Write a BLOB to a file, creating it or replacing its content.
        fn write_file(path: Dynamic, data: Blob) -> RhaiResultOf<()> {
            write_whole_file(state, path, &data, false)
        }
        /// Append a BLOB to a file, creating it if needed.
        fn append_file(path: Dynamic, data: Blob) -> RhaiResultOf<()> {
            write_whole_file(state, path, &data, true)
        }
        /// Return the paths of the entries of a directory, sorted.
        ///
        /// # Example
        ///
        /// ```rhai
        /// for entry in open_dir("reports") {
        ///     if entry.is_file { print(entry); }
        /// }
        /// ```
        fn open_dir[ctx](path: Dynamic) -> RhaiResultOf<Array> {
            // With one entry too many, the engine raises its error. More would only take memory.
            open_dir(state, path, max_array(&ctx).saturating_add(1))
        }
    }
    Ok(())
}
