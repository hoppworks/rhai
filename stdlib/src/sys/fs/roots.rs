//! Finds out which file a path of a script means and whether the host allows it.
//!
//! # Confinement
//!
//! Every configured root is opened as a [`Dir`] of [`cap_std`], and all operations take paths
//! relative to it. `cap-std` does not let symbolic links and `..` lead out of the root. It knows nothing
//! of granted directories that lie inside each other, which is what `nested` is for. `check_relative`
//! refuses names with a special meaning on Windows.
//!
//! Inside a root, symbolic links must have relative targets. `cap-std` treats an absolute target as
//! an escape attempt even when it points back into the root, and the operation fails with
//! [`SysError::Denied`].

use super::nested;
use super::path::check_size;
use crate::limit::lock;
use crate::sys::config::FsPolicy;
use crate::{FsAccess, SysError};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, File, Metadata, OpenOptions};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// Only one script at a time may change what is in granted directories that lie inside each other.
/// Another one could otherwise exchange a path after it was checked and before it is used.
static CHANGES: Mutex<()> = Mutex::new(());

/// Only one script at a time may move things. Nothing but a move can exchange a path, so other changes
/// need not wait while it looks at what it is going to move. Taken before `CHANGES`.
static MOVES: Mutex<()> = Mutex::new(());

pub(super) fn lock_changes() -> MutexGuard<'static, ()> {
    lock(&CHANGES)
}

pub(super) fn lock_moves() -> MutexGuard<'static, ()> {
    lock(&MOVES)
}

/// A configured root, opened.
pub(crate) struct OpenRoot {
    /// Absolute path as configured (after joining with the current directory).
    pub(super) given: PathBuf,
    /// Canonical form of `given`, for matching absolute script paths.
    pub(super) canonical: PathBuf,
    /// Exact absolute spellings that resolve to `canonical` and may name this root.
    aliases: Vec<PathBuf>,
    pub(super) dir: Dir,
    access: FsAccess,
    /// Identities of this directory and of every directory above it.
    pub(super) lineage: Vec<nested::FileId>,
}

/// Filesystem policy with roots opened.
pub(crate) enum FsState {
    Roots(Vec<OpenRoot>),
    Unrestricted(FsAccess),
}

impl FsState {
    pub(crate) fn open(policy: &FsPolicy) -> Result<Self, SysError> {
        match policy {
            FsPolicy::Unrestricted(access) => Ok(Self::Unrestricted(*access)),
            FsPolicy::Roots(roots) => {
                let mut opened = Vec::with_capacity(roots.len());
                for root in roots {
                    let given = if root.path.is_absolute() {
                        root.path.clone()
                    } else {
                        std::env::current_dir()
                            .map_err(|e| SysError::io("get current directory", ".", &e))?
                            .join(&root.path)
                    };
                    let target = || given.display().to_string();
                    let canonical = strip_verbatim(
                        std::fs::canonicalize(&given)
                            .map_err(|e| SysError::io("open root", target(), &e))?,
                    );
                    let aliases = root_aliases(&given, &canonical);
                    let dir = Dir::open_ambient_dir(&given, ambient_authority())
                        .map_err(|e| SysError::io("open root", target(), &e))?;
                    let lineage = nested::lineage(&dir, &canonical)
                        .map_err(|e| SysError::io("open root", target(), &e))?;
                    opened.push(OpenRoot {
                        given,
                        canonical,
                        aliases,
                        dir,
                        access: root.access,
                        lineage,
                    });
                }
                Ok(Self::Roots(opened))
            }
        }
    }
}

/// What an operation does with the last component of its path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    /// Uses what is there, following a symbolic link.
    Content,
    /// Creates an entry and does not follow a symbolic link.
    NewEntry,
    /// Moves, replaces or removes the entry, with everything below it.
    Entry,
}

/// Where a path of a script leads.
pub(super) enum Resolved<'a> {
    /// A path of the host in unrestricted mode, which follows the host's own rules.
    Host(PathBuf),
    /// A path below a granted directory.
    Below(&'a OpenRoot, PathBuf),
}

/// Turn a Windows verbatim path (`\\?\C:\dir`) back into its ordinary spelling (`C:\dir`),
/// so that it can be compared with paths scripts write. `std::fs::canonicalize` always
/// returns the verbatim form on Windows. Other paths are returned unchanged.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        use std::path::Prefix;
        let mut components = path.components();
        if let Some(Component::Prefix(prefix)) = components.next() {
            let rest: PathBuf = components.collect();
            match prefix.kind() {
                Prefix::VerbatimDisk(drive) => {
                    let mut out = PathBuf::from(format!("{}:\\", drive as char));
                    out.push(rest);
                    return out;
                }
                Prefix::VerbatimUNC(server, share) => {
                    let mut out = PathBuf::from(format!(
                        "\\\\{}\\{}\\",
                        server.to_string_lossy(),
                        share.to_string_lossy()
                    ));
                    out.push(rest);
                    return out;
                }
                _ => (),
            }
        }
    }
    path
}

/// Return additional spellings of a configured root that the OS resolves to the
/// same canonical directory. This accounts for symlinked ancestors such as
/// `/root` -> `/var/roothome` without treating lexical normalization as proof of
/// equivalence: every candidate is canonicalized and compared with the opened
/// root's canonical path.
fn root_aliases(given: &Path, canonical: &Path) -> Vec<PathBuf> {
    let mut aliases = vec![given.to_path_buf(), canonical.to_path_buf()];
    for prefix in given.ancestors() {
        let Ok(resolved_prefix) = std::fs::canonicalize(prefix) else {
            continue;
        };
        let resolved_prefix = strip_verbatim(resolved_prefix);
        let Ok(suffix) = canonical.strip_prefix(&resolved_prefix) else {
            continue;
        };
        let candidate = prefix.join(suffix);
        if aliases.contains(&candidate) {
            continue;
        }
        let Ok(resolved_candidate) = std::fs::canonicalize(&candidate) else {
            continue;
        };
        if strip_verbatim(resolved_candidate) == canonical {
            aliases.push(candidate);
        }
    }
    // macOS keeps the targets of `/var`, `/tmp` and `/etc` in `/private`.
    if let Ok(rest) = canonical.strip_prefix("/private") {
        let candidate = Path::new("/").join(rest);
        if std::fs::canonicalize(&candidate).map_or(false, |real| real == canonical) {
            aliases.push(candidate);
        }
    }
    aliases
}

/// Refuse a relative path that lexically climbs above its start.
fn check_relative(path: &std::path::Display, rel: &Path) -> Result<(), SysError> {
    let mut depth: isize = 0;
    for c in rel.components() {
        match c {
            Component::Normal(name) => {
                // Windows takes `x:y` for a stream of the file `x` and, in some calls, `x.` for `x`.
                let name = name.to_string_lossy();
                if cfg!(windows) && (name.contains(':') || name.ends_with(['.', ' '])) {
                    return Err(SysError::Denied(format!(
                        "path `{path}` contains a name with a special meaning on Windows"
                    )));
                }
                depth += 1;
            }
            Component::CurDir => (),
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return Err(SysError::Denied(format!("path `{path}` escapes its root")));
                }
            }
            Component::Prefix(..) | Component::RootDir => {
                return Err(SysError::Denied(format!("path `{path}` escapes its root")));
            }
        }
    }
    Ok(())
}

/// Find the innermost root that contains an absolute path, and what follows it. If a directory is
/// granted twice, the first grant counts.
fn find_root<'a>(roots: &[OpenRoot], path: &'a Path) -> Option<(usize, &'a Path)> {
    let matching = roots.iter().enumerate().filter_map(|(ix, root)| {
        let mut aliases = root.aliases.iter();
        Some((ix, aliases.find_map(|alias| path.strip_prefix(alias).ok())?))
    });
    // `max_by_key` returns the last one of several.
    matching
        .rev()
        .max_by_key(|(ix, _)| roots[*ix].canonical.components().count())
}

impl FsState {
    /// Keep other scripts from moving things until the guard is dropped. To be called before a path
    /// is resolved for a change.
    pub(super) fn changing(&self) -> Option<MutexGuard<'static, ()>> {
        match self {
            Self::Roots(roots) if roots.len() > 1 => Some(lock_changes()),
            _ => None,
        }
    }

    pub(super) fn resolve(&self, path: &Path, need: FsAccess) -> Result<Resolved<'_>, SysError> {
        self.resolve_target(path, need, Target::Content)
    }

    pub(super) fn resolve_target(
        &self,
        path: &Path,
        need: FsAccess,
        target: Target,
    ) -> Result<Resolved<'_>, SysError> {
        check_size(path)?;
        let shown = path.display();
        let roots = match self {
            Self::Unrestricted(access) if *access >= need => {
                return Ok(Resolved::Host(path.to_path_buf()));
            }
            Self::Unrestricted(access) => {
                return Err(SysError::Denied(format!(
                    "filesystem access is {access:?}, `{shown}` needs {need:?}"
                )));
            }
            Self::Roots(roots) if roots.is_empty() => {
                let message = "no filesystem root is configured";
                return Err(SysError::Denied(message.into()));
            }
            Self::Roots(roots) => roots,
        };
        let check_access = |root: &OpenRoot| {
            if root.access >= need {
                return Ok(());
            }
            Err(SysError::Denied(format!(
                "root `{}` is {:?}, `{shown}` needs {need:?}",
                root.given.display(),
                root.access,
            )))
        };

        let (ix, rel) = if path.is_absolute() {
            find_root(roots, path).ok_or_else(|| {
                SysError::Denied(format!("path `{shown}` is outside every configured root"))
            })?
        } else {
            (0, path)
        };
        check_relative(&shown, rel)?;
        check_access(&roots[ix])?;

        let mut rel = rel.to_path_buf();
        if target == Target::Entry {
            // `cap-std` would empty a directory given as `.`, `..` or `dir/` and then fail to remove
            // it.
            if rel.file_name().is_none() {
                return Err(SysError::Denied(format!(
                    "`{shown}` cannot be moved or removed, only what it contains"
                )));
            }
            rel = rel.components().collect();
        }
        // Every root can be read, so reading cannot exceed the access to another root.
        if need != FsAccess::Read && roots.len() > 1 {
            let real = nested::follow(roots, ix, &rel, target == Target::Content)
                .map_err(|e| map_io("resolve", path, &e))?;
            if let Some(inner) = real.inner {
                check_access(&roots[inner])?;
            }
            // Moving or removing a granted directory would detach it from its grant.
            if let (Target::Entry, Some(id)) = (target, real.id) {
                if roots.iter().any(|root| root.lineage.contains(&id)) {
                    return Err(SysError::Denied(format!(
                        "`{shown}` is or contains a granted directory"
                    )));
                }
            }
            rel = real.path;
        }
        if rel.as_os_str().is_empty() {
            rel.push(".");
        }
        Ok(Resolved::Below(&roots[ix], rel))
    }

    /// Open the working directory for a child, if the host allows it. The child changes to this
    /// handle, so the path cannot be exchanged after it was checked.
    #[cfg(all(unix, feature = "process"))]
    pub(crate) fn open_dir(&self, path: &Path) -> Result<std::fs::File, SysError> {
        match self.resolve(path, FsAccess::Read)? {
            Resolved::Host(path) => Dir::open_ambient_dir(path, ambient_authority()),
            Resolved::Below(root, path) => root.dir.open_dir(path),
        }
        .map(Dir::into_std_file)
        .map_err(|e| map_io("open process working directory", path, &e))
    }
}

/// Call the function of the same name in `std::fs` or on the root's directory.
macro_rules! on_path {
    ($resolved:expr, $name:ident) => {
        match $resolved {
            Resolved::Host(path) => std::fs::$name(path),
            Resolved::Below(root, path) => root.dir.$name(path),
        }
    };
}
pub(super) use on_path;

impl Resolved<'_> {
    /// The names in a directory, up to `limit`.
    #[cfg(not(feature = "no_index"))]
    pub(super) fn names(&self, limit: usize) -> io::Result<Vec<std::ffi::OsString>> {
        macro_rules! names {
            ($entries:expr) => {
                $entries?
                    .take(limit)
                    .map(|entry| Ok(entry?.file_name()))
                    .collect()
            };
        }
        match self {
            Self::Host(path) => names!(std::fs::read_dir(path)),
            Self::Below(root, path) => names!(root.dir.read_dir(path)),
        }
    }

    pub(super) fn metadata(&self) -> io::Result<Metadata> {
        match self {
            Self::Host(path) => std::fs::metadata(path).map(Metadata::from_just_metadata),
            Self::Below(root, path) => root.dir.metadata(path),
        }
    }

    /// Like `metadata`, but about a symbolic link itself.
    pub(super) fn symlink_metadata(&self) -> io::Result<Metadata> {
        match self {
            Self::Host(path) => std::fs::symlink_metadata(path).map(Metadata::from_just_metadata),
            Self::Below(root, path) => root.dir.symlink_metadata(path),
        }
    }

    pub(super) fn open(&self, options: &OpenOptions) -> io::Result<std::fs::File> {
        // Opening a named pipe can block forever. In a granted directory, devices and sockets are
        // refused as well. Anything that goes wrong here is reported when the file is opened.
        let special = match self {
            #[cfg(unix)]
            Self::Host(_) => self
                .metadata()
                .map_or(false, |m| cap_std::fs::FileTypeExt::is_fifo(&m.file_type())),
            // Looking at a named pipe would already use up a connection.
            #[cfg(windows)]
            Self::Host(_) => false,
            Self::Below(..) => self
                .metadata()
                .map_or(false, |m| !m.is_file() && !m.is_dir()),
        };
        if special {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "it is a pipe, device or socket",
            ));
        }
        match self {
            Self::Host(path) => File::open_ambient_with(path, options, ambient_authority()),
            #[cfg(unix)]
            Self::Below(root, path) => open_at_once(&root.dir, path, options),
            #[cfg(not(unix))]
            Self::Below(root, path) => root.dir.open_with(path, options),
        }
        .map(File::into_std)
    }
}

/// Open a file without waiting for the other end of a named pipe, which another script may have
/// moved here since the check.
#[cfg(unix)]
fn open_at_once(dir: &Dir, path: &Path, options: &OpenOptions) -> io::Result<File> {
    use cap_std::fs::OpenOptionsExt;
    use std::time::{Duration, Instant};

    let mut options = options.clone();
    options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
    let started = Instant::now();
    loop {
        match dir.open_with(path, &options) {
            // Another program, such as a file server, has a lease on the file and gives it back now.
            Err(e)
                if e.kind() == io::ErrorKind::WouldBlock
                    && started.elapsed() < Duration::from_secs(10) =>
            {
                std::thread::sleep(Duration::from_millis(2));
            }
            result => return result,
        }
    }
}

/// Map an I/O error from `cap-std`, turning its sandbox-escape error into `Denied`.
pub(super) fn map_io(op: &'static str, path: &Path, err: &io::Error) -> SysError {
    if err.kind() == io::ErrorKind::PermissionDenied
        && err.to_string().contains("outside of the filesystem")
    {
        SysError::Denied(format!("path `{}` escapes its root", path.display()))
    } else {
        SysError::io(op, path.display().to_string(), err)
    }
}
