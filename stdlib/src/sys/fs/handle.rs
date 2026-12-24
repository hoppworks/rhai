//! Open files: the type `FileHandle` of scripts.

use super::path::to_path;
use super::roots::{map_io, Target};
use super::State;
#[cfg(not(feature = "no_index"))]
use crate::limit::max_array;
use crate::limit::{lock, max_string, shorten, Slot};
use crate::{FsAccess, RhaiResultOf, SysError};
use cap_std::fs::OpenOptions;
use rhai::plugin::*;
#[cfg(not(feature = "no_index"))]
use rhai::Blob;
use rhai::{Dynamic, NativeCallContext, INT};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// An open file and its place among the files a package may keep open.
pub struct OpenFile {
    file: Mutex<File>,
    path: PathBuf,
    /// Most bytes that one read may take.
    max_read: usize,
    _slot: Slot,
}

pub(super) type FileHandle = Arc<OpenFile>;

/// Open a file in a mode of `rhai-fs`. There, no mode empties an existing file.
pub(super) fn open_file(state: &State, path: Dynamic, mode: &str) -> RhaiResultOf<FileHandle> {
    let path = to_path(path)?;
    if !matches!(
        mode,
        "r" | "r+" | "w" | "wx" | "w+" | "a" | "ax" | "a+" | "ax+"
    ) {
        let message = format!("unknown file mode `{}`", shorten(mode));
        return Err(SysError::InvalidInput(message).into());
    }
    let has = |c| mode.contains(c);
    let mut options = OpenOptions::new();
    options
        .read(has('r') || has('+'))
        .write(has('w') || mode == "r+")
        .append(has('a'))
        .create(!has('r'))
        .create_new(has('x'));
    let need = if mode == "r" {
        FsAccess::Read
    } else {
        FsAccess::ReadWrite
    };
    let target = if has('x') {
        Target::NewEntry
    } else {
        Target::Content
    };
    let _guard = (need != FsAccess::Read).then(|| state.fs.changing());
    let resolved = state.fs.resolve_target(&path, need, target)?;
    let max = state.max_open_files;
    let slot = state
        .open_files
        .reserve(max)
        .ok_or_else(|| SysError::ResourceLimit(format!("{max} files are already open")))?;
    let file = resolved
        .open(&options)
        .map_err(|e| map_io("open file", &path, &e))?;
    Ok(Arc::new(OpenFile {
        file: Mutex::new(file),
        path,
        max_read: state.max_file_read,
        _slot: slot,
    }))
}

/// Run an operation on an open file.
fn with_file<T>(
    handle: &FileHandle,
    op: &'static str,
    f: impl FnOnce(&mut File) -> io::Result<T>,
) -> RhaiResultOf<T> {
    f(&mut lock(&handle.file)).map_err(|e| map_io(op, &handle.path, &e).into())
}

pub(super) fn to_int(count: u64) -> INT {
    INT::try_from(count).unwrap_or(INT::MAX)
}

/// Read up to `limit` bytes.
pub(super) fn read_up_to(file: &mut File, limit: usize) -> io::Result<Vec<u8>> {
    // Without any room, `read_to_end` starts with 32 bytes at a time.
    let mut bytes = Vec::with_capacity(limit.min(64 * 1024));
    file.take(limit as u64).read_to_end(&mut bytes)?;
    // A script may keep many short reads, and the engine counts only their length. Always giving
    // back the rest would make large reads several times slower.
    if bytes.len() < bytes.capacity() / 2 {
        bytes.shrink_to_fit();
    }
    Ok(bytes)
}

/// Read from the current position. A `length` of zero means up to the end of the file, which must
/// not be more than the limits allow.
fn read_open_file(handle: &FileHandle, length: INT, engine_limit: usize) -> RhaiResultOf<Vec<u8>> {
    let limit = handle.max_read.min(engine_limit);
    if length < 0 {
        return Err(SysError::InvalidInput("read length cannot be negative".into()).into());
    }
    let length = match usize::try_from(length).unwrap_or(usize::MAX) {
        // One byte more than allowed shows that the end was not reached.
        0 => limit.saturating_add(1),
        length => length.min(limit),
    };
    let bytes = with_file(handle, "read file", |file| read_up_to(file, length))?;
    if bytes.len() > limit {
        return Err(SysError::OutputLimit(format!(
            "the rest of the file is larger than the read limit of {limit} bytes"
        ))
        .into());
    }
    Ok(bytes)
}

#[export_module]
pub(super) mod file_functions {
    /// Read from the current position to the end as a string.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn read_string(ctx: NativeCallContext, file: &mut FileHandle) -> RhaiResultOf<String> {
        read_string_up_to(ctx, file, 0)
    }
    /// Read up to `len` bytes from the current position as a string. Zero reads to the end.
    #[rhai_fn(global, volatile, pure, return_raw, name = "read_string")]
    pub fn read_string_up_to(
        ctx: NativeCallContext,
        file: &mut FileHandle,
        len: INT,
    ) -> RhaiResultOf<String> {
        String::from_utf8(read_open_file(file, len, max_string(&ctx))?).or_else(|e| {
            let e = io::Error::new(io::ErrorKind::InvalidData, e);
            with_file(file, "read file as string", |_| Err(e))
        })
    }
    /// Write the string at the current position and return the number of bytes written.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn write(file: &mut FileHandle, data: &str) -> RhaiResultOf<INT> {
        with_file(file, "write file", |f| f.write_all(data.as_bytes()))?;
        Ok(to_int(data.len() as u64))
    }
    /// Move to a position in bytes from the start and return it. A negative one means the start.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn seek(file: &mut FileHandle, pos: INT) -> RhaiResultOf<INT> {
        let start = SeekFrom::Start(u64::try_from(pos).unwrap_or(0));
        with_file(file, "seek file", |f| f.seek(start)).map(to_int)
    }
    /// Return the current position in bytes from the start.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn position(file: &mut FileHandle) -> RhaiResultOf<INT> {
        with_file(file, "get file position", |f| f.stream_position()).map(to_int)
    }
    /// Return the size of the file in bytes.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn bytes(file: &mut FileHandle) -> RhaiResultOf<INT> {
        with_file(file, "get file size", |f| f.metadata()).map(|m| to_int(m.len()))
    }
    /// Cut the file off at `len` bytes, or fill it with zeros up to there. The position stays.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn set_file_len(file: &mut FileHandle, len: INT) -> RhaiResultOf<INT> {
        let size = u64::try_from(len)
            .map_err(|_| SysError::InvalidInput("a file size cannot be negative".into()))?;
        with_file(file, "set file size", |f| f.set_len(size)).map(|()| len)
    }
    /// Remove the content of the file. The position stays.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn truncate_file(file: &mut FileHandle) -> RhaiResultOf<INT> {
        set_file_len(file, 0)
    }
}

#[cfg(not(feature = "no_index"))]
#[export_module]
pub(super) mod file_blob_functions {
    /// Read from the current position to the end as a BLOB.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn read_blob(ctx: NativeCallContext, file: &mut FileHandle) -> RhaiResultOf<Blob> {
        read_open_file(file, 0, max_array(&ctx))
    }
    /// Read up to `len` bytes from the current position as a BLOB. Zero reads to the end.
    #[rhai_fn(global, volatile, pure, return_raw, name = "read_blob")]
    pub fn read_blob_up_to(
        ctx: NativeCallContext,
        file: &mut FileHandle,
        len: INT,
    ) -> RhaiResultOf<Blob> {
        read_open_file(file, len, max_array(&ctx))
    }
    /// Write the BLOB at the current position and return the number of bytes written.
    #[rhai_fn(global, volatile, pure, return_raw, name = "write")]
    pub fn write_blob(file: &mut FileHandle, data: Blob) -> RhaiResultOf<INT> {
        with_file(file, "write file", |f| f.write_all(&data))?;
        Ok(to_int(data.len() as u64))
    }
    /// Write the BLOB at the current position and return the number of bytes written.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn write_to_file(blob: &mut Blob, file: FileHandle) -> RhaiResultOf<INT> {
        with_file(&file, "write file", |f| f.write_all(blob))?;
        Ok(to_int(blob.len() as u64))
    }
    /// Read into the BLOB, as much as it has room for, and return the number of bytes read.
    #[rhai_fn(global, volatile, return_raw)]
    pub fn read_from_file(blob: &mut Blob, file: FileHandle) -> RhaiResultOf<INT> {
        let room = blob.len().min(file.max_read);
        with_file(&file, "read file", |f| f.read(&mut blob[..room])).map(|n| to_int(n as u64))
    }
}
