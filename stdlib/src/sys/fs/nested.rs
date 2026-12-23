//! Protects granted directories that lie inside another granted directory.
//!
//! A path is matched to a root by its spelling, but `..`, symbolic links and, on some systems,
//! upper and lower case let a path lead into another root that the host granted less access to.
//! Directories are therefore compared by identity here, not by name.

use super::OpenRoot;
use cap_std::fs::Dir;
use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Same limit as Linux.
const MAX_LINKS: usize = 40;

/// Identifies a file or directory: device and file number.
pub(super) type FileId = (u64, u64);

/// Where a path really leads.
pub(super) struct Real {
    /// Path below the starting root, without symbolic links and `..`. Empty for the root itself.
    pub path: PathBuf,
    /// Index of the innermost other root the path leads through.
    pub inner: Option<usize>,
    /// The path itself if it is a directory.
    pub id: Option<FileId>,
}

#[cfg(unix)]
pub(super) fn id_of_file(file: &File) -> io::Result<FileId> {
    use std::os::unix::fs::MetadataExt;
    file.metadata().map(|m| (m.dev(), m.ino()))
}

#[cfg(windows)]
pub(super) fn id_of_file(file: &File) -> io::Result<FileId> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
    };

    // SAFETY: all-zero is valid for this plain structure.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: the handle is open and `info` is writable.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((
        u64::from(info.dwVolumeSerialNumber),
        u64::from(info.nFileIndexHigh) << 32 | u64::from(info.nFileIndexLow),
    ))
}

#[cfg(unix)]
fn id_of(dir: &Dir, path: &Path) -> io::Result<FileId> {
    use cap_std::fs::MetadataExt;
    dir.symlink_metadata(path).map(|m| (m.dev(), m.ino()))
}

#[cfg(windows)]
fn id_of(dir: &Dir, path: &Path) -> io::Result<FileId> {
    id_of_file(&dir.open_dir(path)?.into_std_file())
}

/// Identities of a root and of every directory above it, the root first.
pub(super) fn lineage(root: &Dir, canonical: &Path) -> io::Result<Vec<FileId>> {
    let mut ids = vec![id_of(root, Path::new("."))?];
    for parent in canonical.ancestors().skip(1) {
        // A directory that the host cannot open is not inside another root.
        if let Ok(dir) = Dir::open_ambient_dir(parent, cap_std::ambient_authority()) {
            ids.push(id_of(&dir, Path::new("."))?);
        }
    }
    Ok(ids)
}

fn escapes() -> io::Error {
    // The text that `map_io` recognizes, as used by `cap-std`.
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "a path led outside of the filesystem",
    )
}

/// Follow `path` from the root `start`. The last component may be missing, and a symbolic link in
/// that place is followed only with `follow_last`.
pub(super) fn follow(
    roots: &[OpenRoot],
    start: usize,
    path: &Path,
    follow_last: bool,
) -> io::Result<Real> {
    let dir = &roots[start].dir;
    let mut pending: VecDeque<OsString> = path.iter().map(Into::into).collect();
    // The names walked through so far, with the directory each one stands for.
    let mut walked: Vec<(OsString, Option<FileId>)> = Vec::new();
    let mut links = 0;

    while let Some(name) = pending.pop_front() {
        match Path::new(&name).components().next() {
            None | Some(Component::CurDir) => continue,
            Some(Component::ParentDir) => match walked.pop() {
                None => return Err(escapes()),
                Some((_, Some(_))) => continue,
                // Neither a missing entry nor a file has a parent entry.
                Some((_, None)) => return Err(io::ErrorKind::NotFound.into()),
            },
            Some(Component::Prefix(..) | Component::RootDir) => return Err(escapes()),
            Some(Component::Normal(..)) => (),
        }

        let here: PathBuf = walked.iter().map(|(name, _)| name).chain([&name]).collect();
        let id = match dir.symlink_metadata(&here) {
            Ok(m) if m.is_symlink() && (follow_last || !pending.is_empty()) => {
                links += 1;
                if links > MAX_LINKS {
                    return Err(io::Error::new(
                        io::ErrorKind::Other,
                        "too many levels of symbolic links",
                    ));
                }
                for part in dir.read_link(&here)?.iter().rev() {
                    pending.push_front(part.into());
                }
                continue;
            }
            Ok(m) if m.is_dir() => Some(id_of(dir, &here)?),
            Ok(_) => None,
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        walked.push((name, id));
    }

    let inner = walked.iter().rev().find_map(|(_, id)| {
        let id = (*id)?;
        roots.iter().position(|root| root.lineage[0] == id)
    });
    Ok(Real {
        id: walked
            .last()
            .map_or(Some(roots[start].lineage[0]), |(_, id)| *id),
        path: walked.into_iter().map(|(name, _)| name).collect(),
        inner: inner.filter(|&i| i != start),
    })
}
