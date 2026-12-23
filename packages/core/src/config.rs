//! What the host allows its scripts.

use super::error::SysError;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What a script may do inside a filesystem root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FsAccess {
    /// Read files, list directories, query metadata.
    Read,
    /// [`Read`][FsAccess::Read] plus create, write, append, rename and copy.
    /// Removing a single file or an empty directory is included.
    ReadWrite,
    /// [`ReadWrite`][FsAccess::ReadWrite] plus recursive deletion (`remove_dir_all`).
    ReadWriteDelete,
}

/// A set of environment variables, used for what a script may read, what a child process
/// inherits and what a script may set for a child process.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum EnvPolicy {
    /// No variable.
    #[default]
    None,
    /// Only the listed variables.
    AllowList(Vec<String>),
    /// Every variable.
    All,
}

impl EnvPolicy {
    /// Is the variable part of this policy?
    #[must_use]
    pub fn allows(&self, name: &str) -> bool {
        match self {
            Self::None => false,
            // Windows treats environment variable names as case-insensitive.
            Self::AllowList(list) if cfg!(windows) => {
                list.iter().any(|n| n.eq_ignore_ascii_case(name))
            }
            Self::AllowList(list) => list.iter().any(|n| n == name),
            Self::All => true,
        }
    }
}

/// Which programs a script may run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ProgramPolicy {
    /// No program may be run.
    #[default]
    None,
    /// Only the listed programs may be run. Entries are compared verbatim against the
    /// program string the script passes, so a list entry may be a bare name or a path.
    ///
    /// Each entry is located once, when the package is created: a bare name through the
    /// host's `PATH`, a relative path against the current directory. Nothing a script does
    /// later changes which file runs. Keep the located files outside directories the script
    /// may write to.
    AllowList(Vec<String>),
    /// Any program may be run.
    Any,
}

/// Process lifetime policy selected by the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ProcessScope {
    /// The supervisor owns only the direct child process.
    #[default]
    DirectChild,
    /// The supervisor owns the child and its managed worker scope.
    Managed,
}

impl ProgramPolicy {
    /// May the program be run under this policy?
    #[must_use]
    pub fn allows(&self, program: &str) -> bool {
        match self {
            Self::None => false,
            Self::AllowList(list) => list.iter().any(|p| p == program),
            Self::Any => true,
        }
    }
}

/// One filesystem root a script may access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsRoot {
    /// Directory on the host. Relative paths are resolved against the current directory
    /// when the package is created.
    pub path: PathBuf,
    /// Access level inside the root.
    pub access: FsAccess,
}

/// Which parts of the filesystem a script may access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FsPolicy {
    /// Access is confined to the listed roots. An empty list denies everything.
    Roots(Vec<FsRoot>),
    /// The whole filesystem, without confinement. For trusted scripts only.
    Unrestricted(FsAccess),
}

impl Default for FsPolicy {
    #[inline]
    fn default() -> Self {
        Self::Roots(Vec::new())
    }
}

/// What scripts may do with files, environment variables and programs.
///
/// One configuration serves every package: each of them reads the settings it needs and ignores
/// the others. The default denies everything. Grant capabilities with the builder methods, which
/// have the names of the fields.
///
/// # Example
///
/// ```
/// use rhai_system_core::{SysConfig, FsAccess, EnvPolicy, ProgramPolicy};
///
/// let cfg = SysConfig::default()
///     .fs_root("./data", FsAccess::ReadWrite)
///     .env(EnvPolicy::AllowList(vec!["HOME".into()]))
///     .programs(ProgramPolicy::AllowList(vec!["git".into()]));
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SysConfig {
    /// Set by [`fs_root`][Self::fs_root] and [`fs_unrestricted`][Self::fs_unrestricted].
    pub fs: FsPolicy,
    /// Set by [`env`][Self::env()].
    pub env: EnvPolicy,
    /// Set by [`child_env`][Self::child_env()].
    pub child_env: EnvPolicy,
    /// Set by [`script_child_env`][Self::script_child_env()].
    pub script_child_env: EnvPolicy,
    /// Set by [`programs`][Self::programs()].
    pub programs: ProgramPolicy,
    /// Set by [`default_timeout`][Self::default_timeout()].
    pub default_timeout: Option<f64>,
    /// Set by [`max_timeout`][Self::max_timeout()].
    pub max_timeout: Option<f64>,
    /// Set by [`max_output`][Self::max_output()].
    pub max_output: usize,
    /// Set by [`max_file_read`][Self::max_file_read()].
    pub max_file_read: usize,
    /// Set by [`max_open_files`][Self::max_open_files()].
    pub max_open_files: usize,
    /// Set by [`kill_on_drop`][Self::kill_on_drop()].
    pub kill_on_drop: bool,
    /// Set by [`process_scope`][Self::process_scope()].
    pub process_scope: ProcessScope,
}

impl Default for SysConfig {
    fn default() -> Self {
        Self {
            fs: FsPolicy::default(),
            env: EnvPolicy::default(),
            child_env: EnvPolicy::default(),
            script_child_env: EnvPolicy::default(),
            programs: ProgramPolicy::default(),
            default_timeout: Some(30.0),
            max_timeout: Some(300.0),
            max_output: 8 * 1024 * 1024,
            max_file_read: 8 * 1024 * 1024,
            max_open_files: 64,
            kill_on_drop: true,
            process_scope: ProcessScope::DirectChild,
        }
    }
}

impl SysConfig {
    /// Select the host-owned process lifetime scope. Defaults to [`ProcessScope::DirectChild`].
    #[must_use]
    pub const fn process_scope(mut self, scope: ProcessScope) -> Self {
        self.process_scope = scope;
        self
    }

    /// Get the configured process lifetime scope.
    #[must_use]
    pub const fn process_scope_value(&self) -> ProcessScope {
        self.process_scope
    }
    /// A configuration that allows everything: the whole filesystem with
    /// [`FsAccess::ReadWriteDelete`], every environment variable and every program, without
    /// a time limit.
    ///
    /// Use only for scripts you trust as much as the host process itself.
    #[must_use]
    pub fn permissive() -> Self {
        Self {
            fs: FsPolicy::Unrestricted(FsAccess::ReadWriteDelete),
            env: EnvPolicy::All,
            child_env: EnvPolicy::All,
            script_child_env: EnvPolicy::All,
            default_timeout: None,
            max_timeout: None,
            programs: ProgramPolicy::Any,
            ..Self::default()
        }
    }

    /// Grant access to a directory and everything below it.
    ///
    /// Can be called several times. Relative script paths resolve against the first root;
    /// absolute script paths must lie inside one of the roots. Calling this after
    /// [`fs_unrestricted`][Self::fs_unrestricted] switches back to confined mode.
    #[must_use]
    pub fn fs_root(mut self, path: impl AsRef<Path>, access: FsAccess) -> Self {
        let root = FsRoot {
            path: path.as_ref().to_path_buf(),
            access,
        };
        match &mut self.fs {
            FsPolicy::Roots(roots) => roots.push(root),
            FsPolicy::Unrestricted(..) => self.fs = FsPolicy::Roots(vec![root]),
        }
        self
    }

    /// Grant access to the whole filesystem without confinement.
    #[must_use]
    pub fn fs_unrestricted(mut self, access: FsAccess) -> Self {
        self.fs = FsPolicy::Unrestricted(access);
        self
    }

    /// Set which environment variables a script may read. Default [`EnvPolicy::None`].
    #[must_use]
    pub fn env(mut self, policy: EnvPolicy) -> Self {
        self.env = policy;
        self
    }

    /// Set which host environment variables a child process inherits. Default
    /// [`EnvPolicy::None`].
    ///
    /// Many programs need `PATH` and `HOME`. A script that can run a program may be able to
    /// make it print its environment, so do not pass on secrets. On Windows, `SystemRoot` is
    /// always inherited unless the script removes it.
    #[must_use]
    pub fn child_env(mut self, policy: EnvPolicy) -> Self {
        self.child_env = policy;
        self
    }

    /// Set which environment variables a script may set for a child process through the `env`
    /// option. Default [`EnvPolicy::None`].
    ///
    /// Variables such as `PATH`, `LD_PRELOAD` or `GIT_SSH_COMMAND` can make an allowed
    /// program run something else, so list only variables you know to be harmless.
    #[must_use]
    pub fn script_child_env(mut self, policy: EnvPolicy) -> Self {
        self.script_child_env = policy;
        self
    }

    /// Set the program policy.
    #[must_use]
    pub fn programs(mut self, policy: ProgramPolicy) -> Self {
        self.programs = policy;
        self
    }

    /// Default timeout in seconds for `run` when the script gives none. The default is 30
    /// seconds. `None` means the ceiling set by [`max_timeout`][Self::max_timeout] applies.
    #[must_use]
    pub const fn default_timeout(mut self, seconds: Option<f64>) -> Self {
        self.default_timeout = seconds;
        self
    }

    /// Longest time in seconds a script can block in one `run` or `wait` call. The default is
    /// 300 seconds. `None` removes the ceiling.
    ///
    /// A script that asks `run` for more, or for no limit with `timeout: ()`, gets this
    /// ceiling. [`Engine::on_progress`][rhai::Engine::on_progress] cannot interrupt a call
    /// that is blocked, so this is the only bound on it. A child started with `start` may
    /// live longer; only the waiting is bounded.
    #[must_use]
    pub const fn max_timeout(mut self, seconds: Option<f64>) -> Self {
        self.max_timeout = seconds;
        self
    }

    /// Reject time limits that cannot be applied as given.
    ///
    /// The packages that use them call this when they are created.
    pub fn validate(&self) -> Result<(), SysError> {
        for (name, seconds) in [
            ("default_timeout", self.default_timeout),
            ("max_timeout", self.max_timeout),
        ] {
            if seconds.map_or(false, |s| Duration::try_from_secs_f64(s).is_err()) {
                return Err(SysError::InvalidInput(format!(
                    "`{name}` must be a finite, non-negative number of seconds"
                )));
            }
        }
        match (self.default_timeout, self.max_timeout) {
            (Some(default), Some(max)) if default > max => Err(SysError::InvalidInput(format!(
                "`default_timeout` ({default} s) is longer than `max_timeout` ({max} s)"
            ))),
            _ => Ok(()),
        }
    }

    /// Maximum number of bytes captured per output stream of a child process.
    #[must_use]
    pub const fn max_output(mut self, bytes: usize) -> Self {
        self.max_output = bytes;
        self
    }

    /// Maximum number of bytes one read may return. The default is 8 MiB. `read_file` and
    /// `read_file_blob` raise an `OutputLimit` error for a larger file; a file-handle read
    /// returns at most this many bytes. For file handles in checked builds,
    /// a nonzero Engine string or array limit may lower this cap further.
    #[must_use]
    pub const fn max_file_read(mut self, bytes: usize) -> Self {
        self.max_file_read = bytes;
        self
    }

    /// Maximum number of files that scripts may keep open with `open_file` at the same time,
    /// counted for all engines that share the package. The default is 64.
    #[must_use]
    pub const fn max_open_files(mut self, files: usize) -> Self {
        self.max_open_files = files;
        self
    }

    /// Whether a started child is killed when the script drops its handle. Default `true`.
    #[must_use]
    pub const fn kill_on_drop(mut self, kill: bool) -> Self {
        self.kill_on_drop = kill;
        self
    }
}
