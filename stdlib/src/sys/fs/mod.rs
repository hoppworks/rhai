//! Lets scripts use files in the directories that the host allows.
//!
//! # Confinement
//!
//! Confinement is delegated to [`cap_std`]: every configured root is opened as a
//! [`Dir`] and all operations take paths relative to it. `cap-std` resolves symbolic
//! links and `..` components against the real filesystem and refuses anything that
//! would leave the root, so the checks here are only the first, lexical line of defence.
//!
//! One consequence: inside a confined root, symbolic links must have relative targets.
//! `cap-std` treats an absolute link target as an escape attempt even when it points back
//! into the root, and the operation fails with [`SysError::Denied`].

mod nested;

use crate::limit::{Slot, Slots};
#[cfg(not(feature = "no_index"))]
use crate::register::max_array;
use crate::register::{max_string, method, reg};
use crate::sys::config::FsPolicy;
use crate::{FsAccess, RhaiResultOf, SysConfig, SysError};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, OpenOptions};
use rhai::packages::Package;
use rhai::plugin::*;
use rhai::{Dynamic, Locked, Map, Module, NativeCallContext, Shared, INT};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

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
#[derive(Clone)]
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

/// Longest path in bytes. Rhai does not limit values of other types than its own, so a script could
/// otherwise double a path until the host runs out of memory.
const MAX_PATH_LENGTH: usize = 4096;

/// Most names in a path. On some systems, `cap-std` needs stack space and time for each of them.
const MAX_PATH_DEPTH: usize = 256;

/// Only one script at a time may change what is in granted directories that lie inside each other.
/// Another one could otherwise exchange a path after it was checked and before it is used.
static CHANGES: Mutex<()> = Mutex::new(());

/// State shared by every function of one package instance.
struct State {
    fs: FsState,
    max_file_copy: u64,
    max_file_read: usize,
    max_open_files: usize,
    open_files: Slots,
}

/// A configured root, opened.
pub(crate) struct OpenRoot {
    /// Absolute path as configured (after joining with the current directory).
    given: PathBuf,
    /// Canonical form of `given`, for matching absolute script paths.
    canonical: PathBuf,
    /// Exact absolute spellings that resolve to `canonical` and may name this root.
    aliases: Vec<PathBuf>,
    dir: Dir,
    access: FsAccess,
    /// Identities of this directory and of every directory above it.
    lineage: Vec<nested::FileId>,
}

/// Filesystem policy with roots opened.
pub(crate) enum FsState {
    Roots(Vec<OpenRoot>),
    Unrestricted(FsAccess),
}

/// An open file and its place among the files a package may keep open.
pub struct OpenFile {
    file: std::fs::File,
    _slot: Slot,
}

type FileHandle = Shared<Locked<OpenFile>>;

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

/// What an operation needs from the root it touches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Need {
    Read,
    Write,
    Delete,
}

impl Need {
    fn satisfied_by(self, access: FsAccess) -> bool {
        match self {
            Self::Read => true,
            Self::Write => access >= FsAccess::ReadWrite,
            Self::Delete => access >= FsAccess::ReadWriteDelete,
        }
    }
    const fn describe(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Delete => "delete",
        }
    }
}

/// What an operation does with the last component of its path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    /// Uses what is there, following a symbolic link.
    Content,
    /// Creates an entry and does not follow a symbolic link.
    NewEntry,
    /// Moves, replaces or removes the entry, with everything below it.
    Entry,
}

/// A script path resolved either to a host path or to a path inside a configured root.
struct Resolved<'a> {
    /// Present only for configured, capability-confined roots. Unrestricted operations use
    /// `host_path` directly and must not acquire an unrelated ambient directory handle.
    dir: Option<&'a Dir>,
    rel: PathBuf,
    /// Original OS path in unrestricted mode; those operations must follow host semantics.
    host_path: Option<PathBuf>,
    /// Index of the root, or `usize::MAX` in unrestricted mode.
    root: usize,
}

impl Resolved<'_> {
    /// Get the directory authority for a configured-root operation.
    fn dir(&self) -> &Dir {
        self.dir
            .as_ref()
            .expect("confined filesystem path has a root directory")
    }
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

/// Return the spelling of a root with a known OS prefix alias, when one exists.
fn prefix_alias(path: &Path) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let private_var = Path::new("/private/var");
        let var = Path::new("/var");
        if let Ok(rest) = path.strip_prefix(private_var) {
            return Some(var.join(rest));
        }
        if let Ok(rest) = path.strip_prefix(var) {
            return Some(private_var.join(rest));
        }
    }
    let _ = path;
    None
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
    aliases
}

/// Refuse a relative path that lexically climbs above its start.
fn check_relative(path: &std::path::Display, rel: &Path) -> Result<(), SysError> {
    let mut depth: isize = 0;
    for c in rel.components() {
        match c {
            Component::Normal(..) => depth += 1,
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

/// Refuse a path that no script needs, but that costs the host much memory, stack or time.
fn check_size(path: &Path) -> Result<(), SysError> {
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

impl FsState {
    /// Keep other scripts from moving things until the guard is dropped. To be called before a path
    /// is resolved for a change.
    fn changing(&self) -> Option<MutexGuard<'static, ()>> {
        match self {
            Self::Roots(roots) if roots.len() > 1 => {
                Some(CHANGES.lock().unwrap_or_else(PoisonError::into_inner))
            }
            _ => None,
        }
    }

    fn resolve(&self, path: &Path, need: Need) -> Result<Resolved<'_>, SysError> {
        self.resolve_target(path, need, Target::Content)
    }

    fn resolve_target(
        &self,
        path: &Path,
        need: Need,
        target: Target,
    ) -> Result<Resolved<'_>, SysError> {
        check_size(path)?;
        let p = if path.as_os_str().is_empty() {
            Path::new(".")
        } else {
            path
        };
        let path = path.display();

        match self {
            Self::Unrestricted(access) => {
                if !need.satisfied_by(*access) {
                    return Err(SysError::Denied(format!(
                        "filesystem access is {access:?}, `{path}` needs {}",
                        need.describe()
                    )));
                }
                Ok(Resolved {
                    dir: None,
                    rel: PathBuf::from("."),
                    // `std::fs` accepts relative paths directly. Do not require resolving cwd
                    // merely to route an unrestricted operation through its host path.
                    host_path: Some(p.to_path_buf()),
                    root: usize::MAX,
                })
            }
            Self::Roots(roots) => {
                let (ix, rel) = if p.is_absolute() {
                    let mut best: Option<(usize, &Path)> = None;
                    for (i, root) in roots.iter().enumerate() {
                        let mut aliases: Vec<&Path> =
                            root.aliases.iter().map(PathBuf::as_path).collect();
                        let given_alias = prefix_alias(&root.given);
                        let canonical_alias = prefix_alias(&root.canonical);
                        aliases.extend(given_alias.iter().map(PathBuf::as_path));
                        aliases.extend(canonical_alias.iter().map(PathBuf::as_path));
                        let hit = aliases.iter().find_map(|alias| p.strip_prefix(alias).ok());
                        if let Some(rel) = hit {
                            let depth = root.canonical.components().count();
                            let better = best.map_or(true, |(b, ..)| {
                                depth > roots[b].canonical.components().count()
                            });
                            if better {
                                best = Some((i, rel));
                            }
                        }
                    }
                    let Some((i, rel)) = best else {
                        return Err(SysError::Denied(format!(
                            "path `{path}` is outside every configured root"
                        )));
                    };
                    (i, rel.to_path_buf())
                } else {
                    if roots.is_empty() {
                        return Err(SysError::Denied(
                            "no filesystem root is configured".to_string(),
                        ));
                    }
                    (0, p.to_path_buf())
                };

                check_relative(&path, &rel)?;

                let root = &roots[ix];
                let check = |root: &OpenRoot| {
                    if need.satisfied_by(root.access) {
                        return Ok(());
                    }
                    Err(SysError::Denied(format!(
                        "root `{}` is {:?}, `{path}` needs {}",
                        root.given.display(),
                        root.access,
                        need.describe()
                    )))
                };
                check(root)?;

                // Every root can be read, so reading cannot exceed the access to another root.
                let rel = if need == Need::Read || roots.len() == 1 {
                    rel
                } else {
                    let real = nested::follow(roots, ix, &rel, target == Target::Content)
                        .map_err(|e| map_io("resolve", p, &e))?;
                    if let Some(inner) = real.inner {
                        check(&roots[inner])?;
                    }
                    // Moving or removing a granted directory would detach it from its grant.
                    if let (Target::Entry, Some(id)) = (target, real.id) {
                        if roots.iter().any(|root| root.lineage.contains(&id)) {
                            return Err(SysError::Denied(format!(
                                "`{path}` is or contains a directory with a grant of its own"
                            )));
                        }
                    }
                    real.path
                };

                let rel = if rel.as_os_str().is_empty() {
                    PathBuf::from(".")
                } else {
                    rel
                };

                Ok(Resolved {
                    dir: Some(&root.dir),
                    rel,
                    host_path: None,
                    root: ix,
                })
            }
        }
    }
}

/// Call the function of the same name in `std::fs` or on the root's directory.
macro_rules! on_path {
    ($resolved:expr, $name:ident $(, $arg:expr)*) => {
        match &$resolved.host_path {
            Some(path) => std::fs::$name(path $(, $arg)*),
            None => $resolved.dir().$name(&$resolved.rel $(, $arg)*),
        }
    };
}

impl Resolved<'_> {
    /// Refuse a named pipe, where even opening can block forever, and in a granted directory also
    /// devices and sockets.
    fn check_openable(&self) -> io::Result<()> {
        // Anything that goes wrong here is reported when the file is opened.
        let special = match &self.host_path {
            #[cfg(unix)]
            Some(path) => std::fs::metadata(path).map_or(false, |m| {
                std::os::unix::fs::FileTypeExt::is_fifo(&m.file_type())
            }),
            #[cfg(not(unix))]
            Some(_) => false,
            None => self
                .dir()
                .metadata(&self.rel)
                .map_or(false, |m| !m.is_file() && !m.is_dir()),
        };
        if special {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "it is a pipe, device or socket",
            ));
        }
        Ok(())
    }

    fn open(&self, mode: &FileMode) -> io::Result<std::fs::File> {
        macro_rules! options {
            ($options:ty) => {
                <$options>::new()
                    .read(mode.read)
                    .write(mode.write)
                    .append(mode.append)
                    .create(mode.create)
                    .create_new(mode.create_new)
                    .truncate(mode.truncate)
            };
        }
        self.check_openable()?;
        match &self.host_path {
            Some(path) => options!(std::fs::OpenOptions).open(path),
            None => self
                .dir()
                .open_with(&self.rel, options!(OpenOptions))
                .map(cap_std::fs::File::into_std),
        }
    }
}

/// Map an I/O error from `cap-std`, turning its sandbox-escape error into `Denied`.
fn map_io(op: &'static str, path: &Path, err: &io::Error) -> SysError {
    if err.kind() == io::ErrorKind::PermissionDenied
        && err.to_string().contains("outside of the filesystem")
    {
        SysError::Denied(format!("path `{}` escapes its root", path.display()))
    } else {
        SysError::io(op, path.display().to_string(), err)
    }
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

#[derive(Default)]
struct FileMode {
    read: bool,
    write: bool,
    append: bool,
    create: bool,
    create_new: bool,
    truncate: bool,
}

impl FileMode {
    /// Parse a mode of `rhai-fs`. There, no mode empties an existing file.
    fn parse(mode: &str) -> Self {
        let has = |c| mode.contains(c);
        if !matches!(
            mode,
            "r" | "r+" | "w" | "wx" | "w+" | "a" | "ax" | "a+" | "ax+"
        ) {
            // `OpenOptions` reports that no access was selected.
            return Self::default();
        }
        Self {
            read: has('r') || has('+'),
            write: has('w') || mode == "r+",
            append: has('a'),
            create: !has('r'),
            create_new: has('x'),
            truncate: false,
        }
    }
}

fn open_file(state: &State, path: Dynamic, mode: &str) -> RhaiResultOf<FileHandle> {
    let path = to_path(path)?;
    let mode = FileMode::parse(mode);
    let need = if mode.write || mode.append {
        Need::Write
    } else {
        Need::Read
    };
    let target = if mode.create_new {
        Target::NewEntry
    } else {
        Target::Content
    };
    let _guard = (need != Need::Read).then(|| state.fs.changing());
    let resolved = state.fs.resolve_target(&path, need, target)?;
    let max = state.max_open_files;
    let slot = state
        .open_files
        .reserve(max)
        .ok_or_else(|| SysError::ResourceLimit(format!("{max} files are already open")))?;
    let file = resolved
        .open(&mode)
        .map_err(|e| map_io("open file", &path, &e))?;
    Ok(Shared::new(Locked::new(OpenFile { file, _slot: slot })))
}

/// Read a whole file, refusing one that is larger than the host allows.
fn read_whole_file(state: &State, path: Dynamic) -> RhaiResultOf<Vec<u8>> {
    let path = to_path(path)?;
    let limit = state.max_file_read;
    let mut bytes = Vec::new();
    // Read one byte more than allowed instead of trusting the reported length: the file may
    // grow meanwhile, and special files report no length at all.
    state
        .fs
        .resolve(&path, Need::Read)?
        .open(&FileMode::parse("r"))
        .and_then(|file| {
            file.take((limit as u64).saturating_add(1))
                .read_to_end(&mut bytes)
        })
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
    let mode = FileMode {
        write: !append,
        append,
        create: true,
        truncate: !append,
        ..FileMode::default()
    };
    let guard = state.fs.changing();
    let file = state.fs.resolve(&path, Need::Write)?.open(&mode);
    drop(guard);
    file.and_then(|mut file| file.write_all(data))
        .map_err(|e| map_io("write file", &path, &e).into())
}

fn metadata(state: &State, path: Dynamic) -> RhaiResultOf<Map> {
    let path = to_path(path)?;
    let r = state.fs.resolve(&path, Need::Read)?;
    macro_rules! collect {
        ($metadata:expr, $link:expr, $time:expr) => {
            $metadata.and_then(|m| {
                let link = $link?.file_type().is_symlink();
                let modified = m.modified().ok().map($time);
                Ok((
                    m.len(),
                    m.is_file(),
                    m.is_dir(),
                    link,
                    m.permissions().readonly(),
                    modified,
                ))
            })
        };
    }
    let (size, is_file, is_dir, is_symlink, readonly, modified) = match &r.host_path {
        Some(path) => collect!(
            std::fs::metadata(path),
            std::fs::symlink_metadata(path),
            |t| t
        ),
        None => collect!(
            r.dir().metadata(&r.rel),
            r.dir().symlink_metadata(&r.rel),
            |t| t.into_std()
        ),
    }
    .map_err(|e| map_io("read metadata of", &path, &e))?;
    let modified = modified
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|d| INT::try_from(d.as_secs()).ok())
        .map_or(Dynamic::UNIT, Into::into);

    let mut map = Map::new();
    map.insert(
        "size".into(),
        INT::try_from(size).unwrap_or(INT::MAX).into(),
    );
    map.insert("is_file".into(), is_file.into());
    map.insert("is_dir".into(), is_dir.into());
    map.insert("is_symlink".into(), is_symlink.into());
    map.insert("readonly".into(), readonly.into());
    map.insert("modified".into(), modified);
    Ok(map)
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
    let source = state.fs.resolve(&from, Need::Read)?;
    let target = state.fs.resolve(&to, Need::Write)?;
    // `Dir::copy` never returns if a file is copied to itself or gets shorter meanwhile.
    let copy = || {
        let invalid = |message| Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        let mut source = source.open(&FileMode::parse("r"))?;
        let metadata = source.metadata()?;
        if !metadata.is_file() {
            return invalid("the source is not a regular file");
        }
        if metadata.len() > limit {
            return Ok(false);
        }
        // The target must not be emptied before it is known to be another file.
        let mut target = target.open(&FileMode::parse("w"))?;
        drop(guard);
        if nested::id_of_file(&source)? == nested::id_of_file(&target)? {
            return invalid("the source and the destination are the same file");
        }
        if target.metadata()?.is_file() {
            target.set_len(0)?;
            // Before the content, so that nobody else can read what they could not read before.
            target.set_permissions(metadata.permissions())?;
        }
        // The source may grow meanwhile, and special files report no length at all.
        io::copy(&mut (&mut source).take(limit), &mut target)?;
        Ok(source.read(&mut [0])? == 0)
    };
    match copy() {
        Ok(true) => Ok(()),
        Ok(false) => Err(too_large().into()),
        Err(e) => Err(map_io("copy", &from, &e).into()),
    }
}

/// Run an operation on an open file.
fn with_file<T>(
    handle: &FileHandle,
    op: &'static str,
    f: impl FnOnce(&mut std::fs::File) -> io::Result<T>,
) -> RhaiResultOf<T> {
    #[cfg(not(feature = "sync"))]
    let guard = handle.try_borrow_mut();
    #[cfg(feature = "sync")]
    let guard = handle.write();
    guard
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "the file is in use"))
        .and_then(|mut open| f(&mut open.file))
        .map_err(|e| SysError::io(op, "file handle", &e).into())
}

fn to_int(count: u64) -> INT {
    INT::try_from(count).unwrap_or(INT::MAX)
}

/// Read from the cursor. A `length` of zero means up to the end, as far as the limits allow.
fn read_open_file(
    handle: &FileHandle,
    length: INT,
    host_limit: usize,
    engine_limit: usize,
) -> RhaiResultOf<Vec<u8>> {
    with_file(handle, "read file", |file| {
        if length < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "read length cannot be negative",
            ));
        }
        let mut limit = host_limit;
        for other in [engine_limit, usize::try_from(length).unwrap_or(usize::MAX)] {
            if other > 0 {
                limit = limit.min(other);
            }
        }
        let mut bytes = Vec::new();
        file.take(limit as u64).read_to_end(&mut bytes)?;
        Ok(bytes)
    })
}

fn register_file_handle(module: &mut Module, limit: usize) {
    module.set_custom_type::<FileHandle>("FileHandle");

    #[allow(unused_variables)]
    let read_string = move |ctx: &NativeCallContext, file: &FileHandle, length: INT| {
        let engine_limit = max_string(ctx);
        String::from_utf8(read_open_file(file, length, limit, engine_limit)?).map_err(|e| {
            let e = io::Error::new(io::ErrorKind::InvalidData, e);
            SysError::io("read file as string", "file handle", &e).into()
        })
    };
    method(
        "read_string",
        &["/// Read from the current position to the end, or as much as the limits allow, as a string."],
        &["file: FileHandle", "RhaiResultOf<String>"],
    )
    .set_into_module(module, move |ctx: NativeCallContext, file: FileHandle| -> RhaiResultOf<String> {
        read_string(&ctx, &file, 0)
    });
    method(
        "read_string",
        &["/// Read up to `len` bytes from the current position as a string. Zero reads to the end."],
        &["file: FileHandle", "len: INT", "RhaiResultOf<String>"],
    )
    .set_into_module(
        module,
        move |ctx: NativeCallContext, file: FileHandle, len: INT| -> RhaiResultOf<String> {
            read_string(&ctx, &file, len)
        },
    );

    #[cfg(not(feature = "no_index"))]
    {
        #[allow(unused_variables)]
        let read_blob = move |ctx: &NativeCallContext, file: &FileHandle, length: INT| {
            let engine_limit = max_array(ctx);
            read_open_file(file, length, limit, engine_limit)
        };
        method(
            "read_blob",
            &["/// Read from the current position to the end, or as much as the limits allow, as a BLOB."],
            &["file: FileHandle", "RhaiResultOf<Blob>"],
        )
        .set_into_module(
            module,
            move |ctx: NativeCallContext, file: FileHandle| -> RhaiResultOf<rhai::Blob> {
                read_blob(&ctx, &file, 0)
            },
        );
        method(
            "read_blob",
            &["/// Read up to `len` bytes from the current position as a BLOB. Zero reads to the end."],
            &["file: FileHandle", "len: INT", "RhaiResultOf<Blob>"],
        )
        .set_into_module(
            module,
            move |ctx: NativeCallContext, file: FileHandle, len: INT| -> RhaiResultOf<rhai::Blob> {
                read_blob(&ctx, &file, len)
            },
        );
        combine_with_exported_module!(module, "sys_file_blob", file_blob_functions);
    }
    combine_with_exported_module!(module, "sys_file", file_functions);
}

#[export_module]
mod file_functions {
    /// Write the string at the current position and return the number of bytes written.
    #[rhai_fn(global, pure, return_raw)]
    pub fn write(file: &mut FileHandle, data: &str) -> RhaiResultOf<INT> {
        with_file(file, "write file", |f| f.write(data.as_bytes())).map(|n| to_int(n as u64))
    }
    /// Move to a position in bytes from the start and return it. A negative one means the start.
    #[rhai_fn(global, pure, return_raw)]
    pub fn seek(file: &mut FileHandle, pos: INT) -> RhaiResultOf<INT> {
        let start = SeekFrom::Start(u64::try_from(pos).unwrap_or(0));
        with_file(file, "seek file", |f| f.seek(start)).map(to_int)
    }
    /// Return the current position in bytes from the start.
    #[rhai_fn(global, pure, return_raw)]
    pub fn position(file: &mut FileHandle) -> RhaiResultOf<INT> {
        with_file(file, "get file position", |f| f.stream_position()).map(to_int)
    }
    /// Return the size of the file in bytes.
    #[rhai_fn(global, pure, return_raw)]
    pub fn bytes(file: &mut FileHandle) -> RhaiResultOf<INT> {
        with_file(file, "get file size", |f| f.metadata()).map(|m| to_int(m.len()))
    }
    /// Cut the file off at `len` bytes, or fill it with zeros up to there.
    #[rhai_fn(global, pure, return_raw)]
    pub fn set_file_len(file: &mut FileHandle, len: INT) -> RhaiResultOf<INT> {
        let size = u64::try_from(len).unwrap_or(0);
        with_file(file, "set file size", |f| f.set_len(size)).map(|()| len)
    }
    /// Remove the content of the file.
    #[rhai_fn(global, pure, return_raw)]
    pub fn truncate_file(file: &mut FileHandle) -> RhaiResultOf<INT> {
        set_file_len(file, 0)
    }
}

#[cfg(not(feature = "no_index"))]
#[export_module]
mod file_blob_functions {
    use rhai::Blob;

    /// Write the BLOB at the current position and return the number of bytes written.
    #[rhai_fn(global, pure, return_raw, name = "write")]
    pub fn write_blob(file: &mut FileHandle, data: Blob) -> RhaiResultOf<INT> {
        with_file(file, "write file", |f| f.write(&data)).map(|n| to_int(n as u64))
    }
    /// Write the BLOB at the current position and return the number of bytes written.
    #[rhai_fn(global, pure, return_raw)]
    pub fn write_to_file(blob: &mut Blob, file: FileHandle) -> RhaiResultOf<INT> {
        with_file(&file, "write file", |f| f.write(blob)).map(|n| to_int(n as u64))
    }
    /// Read into the BLOB, as much as it has room for, and return the number of bytes read.
    #[rhai_fn(global, return_raw)]
    pub fn read_from_file(blob: &mut Blob, file: FileHandle) -> RhaiResultOf<INT> {
        with_file(&file, "read file", |f| f.read(blob)).map(|n| to_int(n as u64))
    }
}

/// Join two paths, unless the result is too long.
fn join(path1: &Path, path2: impl AsRef<Path>) -> RhaiResultOf<PathBuf> {
    let path = path1.join(path2);
    check_size(&path)?;
    Ok(path)
}

/// The functions of a path value that do not touch the filesystem.
#[export_module]
mod path_functions {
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

/// Register a function that needs the package's state.
macro_rules! function {
    ($module:ident, $state:ident, $register:ident($name:expr, $doc:expr $(,)?), |$($arg:ident : $ty:ty),*| -> $ret:ty $body:block) => {{
        let st = $state.clone();
        let params = &[$(concat!(stringify!($arg), ": ", stringify!($ty)),)* stringify!($ret)];
        $register($name, $doc, params).set_into_module($module, move |$($arg: $ty),*| -> $ret {
            let $state = &*st;
            $body
        });
    }};
}

/// Register a function of one path that only calls the function of that name in `std::fs`.
macro_rules! path_operation {
    ($module:ident, $state:ident, $name:literal, $call:ident, $need:ident, $target:ident, $op:literal, $doc:expr) => {
        function!(
            $module,
            $state,
            reg($name, $doc),
            |path: Dynamic| -> RhaiResultOf<()> {
                let path = to_path(path)?;
                let _guard = $state.fs.changing();
                let r = $state
                    .fs
                    .resolve_target(&path, Need::$need, Target::$target)?;
                on_path!(r, $call).map_err(|e| map_io($op, &path, &e).into())
            }
        );
    };
}

/// Register a property of a path. Like `std::path::Path`, it is `false` if there is nothing to
/// look at, but a path that the host does not allow is an error.
macro_rules! path_property {
    ($module:ident, $state:ident, $name:literal, $call:ident, $check:expr, $doc:expr) => {
        let st = $state.clone();
        let params = &["path: &mut PathBuf", "RhaiResultOf<bool>"];
        method(concat!("get$", $name), $doc, params).set_into_module(
            $module,
            move |path: &mut PathBuf| -> RhaiResultOf<bool> {
                let r = st.fs.resolve(path, Need::Read)?;
                let found = match &r.host_path {
                    Some(path) => std::fs::$call(path)
                        .map(|m| $check(m.file_type().is_symlink(), m.is_file(), m.is_dir())),
                    None => r
                        .dir()
                        .$call(&r.rel)
                        .map(|m| $check(m.file_type().is_symlink(), m.is_file(), m.is_dir())),
                };
                match found.map_err(|e| map_io("read metadata of", path, &e)) {
                    Ok(found) => Ok(found),
                    Err(e @ SysError::Denied(..)) => Err(e.into()),
                    Err(_) => Ok(false),
                }
            },
        );
    };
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
    register_file_handle(module, state.max_file_read);
    module.set_custom_type::<PathBuf>("Path");
    combine_with_exported_module!(module, "sys_path", path_functions);

    path_property!(
        module,
        state,
        "exists",
        metadata,
        |_, _, _| true,
        &["/// Is there anything at this path? Follows symbolic links."]
    );
    path_property!(
        module,
        state,
        "is_file",
        metadata,
        |_, file, _| file,
        &["/// Is there a regular file at this path? Follows symbolic links."]
    );
    path_property!(
        module,
        state,
        "is_dir",
        metadata,
        |_, _, dir| dir,
        &["/// Is there a directory at this path? Follows symbolic links."]
    );
    path_property!(
        module,
        state,
        "is_symlink",
        symlink_metadata,
        |link, _, _| link,
        &["/// Is there a symbolic link at this path?"]
    );

    function!(module, state,
        reg("cwd", &[
            "/// Return the directory that relative paths start from: the first granted directory, or in",
            "/// unrestricted mode the current directory of the host process.",
        ]),
        | | -> RhaiResultOf<PathBuf> {
            match &state.fs {
                FsState::Unrestricted(..) => std::env::current_dir()
                    .map_err(|e| SysError::io("get current directory", ".", &e).into()),
                FsState::Roots(roots) => match roots.first() {
                    Some(root) => Ok(root.given.clone()),
                    None => Err(SysError::Denied("no filesystem root is configured".into()).into()),
                },
            }
        });

    function!(module, state,
        method("canonicalize", &[
            "/// Return the absolute path without `.`, `..` and symbolic links. The path must exist.",
        ]),
        |path: &mut PathBuf| -> RhaiResultOf<PathBuf> {
            let r = state.fs.resolve(path, Need::Read)?;
            let real = on_path!(r, canonicalize).map_err(|e| map_io("resolve", path, &e))?;
            Ok(match &state.fs {
                FsState::Unrestricted(..) => real,
                FsState::Roots(roots) => roots[r.root].canonical.join(real).components().collect(),
            })
        });

    function!(module, state,
        reg("open_file", &["/// Open a file for reading and writing, creating it if needed. Same as mode `w+`."]),
        |path: Dynamic| -> RhaiResultOf<FileHandle> { open_file(state, path, "w+") });
    function!(module, state,
        reg("open_file", &["/// Open a file with one of the modes `r`, `r+`, `w`, `wx`, `w+`, `a`, `ax`, `a+` or `ax+`."]),
        |path: Dynamic, mode: &str| -> RhaiResultOf<FileHandle> { open_file(state, path, mode) });

    function!(
        module,
        state,
        reg(
            "read_file",
            &[
                "/// Read a whole file as a string. Invalid UTF-8 is replaced with U+FFFD.",
                "///",
                "/// # Example",
                "///",
                "/// ```rhai",
                "/// let text = read_file(\"notes.txt\");",
                "/// ```",
            ]
        ),
        |path: Dynamic| -> RhaiResultOf<String> {
            Ok(String::from_utf8_lossy(&read_whole_file(state, path)?).into_owned())
        }
    );
    function!(
        module,
        state,
        reg(
            "write_file",
            &[
                "/// Write a string to a file, creating it or replacing its content.",
                "///",
                "/// # Example",
                "///",
                "/// ```rhai",
                "/// write_file(\"out.txt\", \"hello\");",
                "/// ```",
            ]
        ),
        |path: Dynamic, data: &str| -> RhaiResultOf<()> {
            write_whole_file(state, path, data.as_bytes(), false)
        }
    );
    function!(
        module,
        state,
        reg(
            "append_file",
            &["/// Append a string to a file, creating it if needed."]
        ),
        |path: Dynamic, data: &str| -> RhaiResultOf<()> {
            write_whole_file(state, path, data.as_bytes(), true)
        }
    );

    #[cfg(not(feature = "no_index"))]
    {
        function!(
            module,
            state,
            reg("read_file_blob", &["/// Read a whole file as a BLOB."]),
            |path: Dynamic| -> RhaiResultOf<rhai::Blob> { read_whole_file(state, path) }
        );
        function!(
            module,
            state,
            reg(
                "write_file",
                &["/// Write a BLOB to a file, creating it or replacing its content."]
            ),
            |path: Dynamic, data: rhai::Blob| -> RhaiResultOf<()> {
                write_whole_file(state, path, &data, false)
            }
        );
        function!(
            module,
            state,
            reg(
                "append_file",
                &["/// Append a BLOB to a file, creating it if needed."]
            ),
            |path: Dynamic, data: rhai::Blob| -> RhaiResultOf<()> {
                write_whole_file(state, path, &data, true)
            }
        );

        function!(
            module,
            state,
            reg(
                "open_dir",
                &[
                    "/// Return the paths of the entries of a directory, sorted.",
                    "///",
                    "/// # Example",
                    "///",
                    "/// ```rhai",
                    "/// for entry in open_dir(\"reports\") {",
                    "///     if entry.is_file { print(entry); }",
                    "/// }",
                    "/// ```",
                ]
            ),
            |path: Dynamic| -> RhaiResultOf<rhai::Array> {
                let path = to_path(path)?;
                let r = state.fs.resolve(&path, Need::Read)?;
                macro_rules! names {
                    ($entries:expr) => {
                        $entries?
                            .map(|entry| entry.map(|e| e.file_name()))
                            .collect::<io::Result<Vec<_>>>()
                    };
                }
                let list = || match &r.host_path {
                    Some(path) => names!(std::fs::read_dir(path)),
                    None => names!(r.dir().read_dir(&r.rel)),
                };
                let mut names = list().map_err(|e| map_io("read directory", &path, &e))?;
                names.sort_unstable();
                Ok(names
                    .into_iter()
                    .map(|name| Dynamic::from(path.join(name)))
                    .collect())
            }
        );
    }

    function!(module, state,
        reg("metadata", &[
            "/// Return an object map describing the path: `size`, `is_file`, `is_dir`, `is_symlink`,",
            "/// `readonly` and `modified` (seconds since the Unix epoch, or `()` when unavailable).",
        ]),
        |path: Dynamic| -> RhaiResultOf<Map> { metadata(state, path) });

    path_operation!(
        module,
        state,
        "create_dir",
        create_dir_all,
        Write,
        Content,
        "create directory",
        &["/// Create a directory and every missing parent."]
    );
    path_operation!(
        module,
        state,
        "remove_file",
        remove_file,
        Write,
        Entry,
        "remove file",
        &["/// Remove a file."]
    );
    path_operation!(
        module,
        state,
        "remove_dir",
        remove_dir,
        Write,
        Entry,
        "remove directory",
        &["/// Remove an empty directory."]
    );
    path_operation!(
        module,
        state,
        "remove_dir_all",
        remove_dir_all,
        Delete,
        Entry,
        "remove directory",
        &["/// Remove a directory and everything below it. Needs `FsAccess::ReadWriteDelete`."]
    );

    function!(
        module,
        state,
        reg(
            "rename",
            &["/// Rename or move a file or directory. Both paths must lie inside the same root."]
        ),
        |from: Dynamic, to: Dynamic| -> RhaiResultOf<()> {
            let (from, to) = (to_path(from)?, to_path(to)?);
            let _guard = state.fs.changing();
            let a = state.fs.resolve_target(&from, Need::Write, Target::Entry)?;
            let b = state.fs.resolve_target(&to, Need::Write, Target::Entry)?;
            if a.root != b.root {
                return Err(SysError::Denied(format!(
                    "cannot rename `{}` to `{}`: different roots",
                    from.display(),
                    to.display()
                ))
                .into());
            }
            match (&a.host_path, &b.host_path) {
                (Some(from), Some(to)) => std::fs::rename(from, to),
                _ => a.dir().rename(&a.rel, b.dir(), &b.rel),
            }
            .map_err(|e| map_io("rename", &from, &e).into())
        }
    );
    function!(
        module,
        state,
        reg(
            "copy_file",
            &["/// Copy a file. The destination is created or replaced."]
        ),
        |from: Dynamic, to: Dynamic| -> RhaiResultOf<()> { copy_file(state, from, to) }
    );
    Ok(())
}

#[cfg(all(unix, feature = "process"))]
impl FsState {
    /// Open the working directory for a child, if the host allows it. The child changes to this
    /// handle, so the path cannot be exchanged after it was checked.
    pub(crate) fn open_dir(&self, path: &Path) -> Result<std::fs::File, SysError> {
        let resolved = self.resolve(path, Need::Read)?;
        let unrestricted = resolved.host_path.is_some();
        let directory = if let Some(host_path) = resolved.host_path {
            Dir::open_ambient_dir(host_path, ambient_authority())
        } else {
            resolved.dir().open_dir(&resolved.rel)
        };
        directory.map(Dir::into_std_file).map_err(|e| {
            if unrestricted {
                SysError::io(
                    "open process working directory",
                    path.display().to_string(),
                    &e,
                )
            } else {
                map_io("open process working directory", path, &e)
            }
        })
    }
}
