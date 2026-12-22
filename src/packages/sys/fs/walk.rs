//! Recursive directory listing.

use super::{map_io, os_to_string, FsState, Need, Res};
use crate::packages::sys::{reg, SysError, SysState};
use crate::{Array, Module, NativeCallContext, Shared, INT};
use std::io;

/// An entry found but not yet returned.
struct Pending {
    /// Path below the start directory, separated by `/`.
    path: String,
    /// A real directory; `false` for a symbolic link to one.
    is_dir: bool,
    /// 1 for an entry of the start directory itself.
    depth: INT,
}

/// List the directory `below` the start directory, sorted by name. Fails as soon as more than
/// `limit` entries are found.
fn list(
    fs: &FsState,
    start: &str,
    below: &str,
    limit: usize,
) -> Result<Vec<(String, bool)>, SysError> {
    let resolved = fs.resolve(start, Need::Read)?;
    let shown = if below.is_empty() {
        start.to_string()
    } else {
        format!("{start}/{below}")
    };
    let error = |e: io::Error| map_io("read directory", &shown, &e);

    let mut entries = Vec::new();
    let mut add = |name, file_type: io::Result<bool>| {
        if entries.len() >= limit {
            return Err(SysError::OutputLimit(format!(
                "`{start}` has more entries than the listing limit allows"
            )));
        }
        entries.push((
            os_to_string("directory entry", name)?,
            file_type.map_err(error)?,
        ));
        Ok(())
    };
    // `file_type` does not follow symbolic links.
    match &resolved.host_path {
        Some(path) => {
            for entry in std::fs::read_dir(path.join(below)).map_err(error)? {
                let entry = entry.map_err(error)?;
                add(entry.file_name(), entry.file_type().map(|t| t.is_dir()))?;
            }
        }
        None => {
            let dir = resolved.dir();
            for entry in dir.read_dir(resolved.rel.join(below)).map_err(error)? {
                let entry = entry.map_err(error)?;
                add(entry.file_name(), entry.file_type().map(|t| t.is_dir()))?;
            }
        }
    }
    entries.sort_unstable();
    Ok(entries)
}

fn walk(fs: &FsState, start: &str, max_depth: INT, limit: usize) -> Res<Array> {
    if max_depth < 1 {
        return Err(SysError::io(
            "read directory",
            start,
            &io::Error::new(io::ErrorKind::InvalidInput, "depth must be at least 1"),
        )
        .into());
    }

    let mut found = Array::new();
    // Entries still to be returned, the next one last.
    let mut pending: Vec<Pending> = Vec::new();
    let mut current = Some((String::new(), 1));
    loop {
        if let Some((below, depth)) = current.take() {
            let entries = list(fs, start, &below, limit - found.len() - pending.len())?;
            pending.extend(entries.into_iter().rev().map(|(name, is_dir)| Pending {
                path: if below.is_empty() {
                    name
                } else {
                    format!("{below}/{name}")
                },
                is_dir,
                depth,
            }));
        }
        let Some(entry) = pending.pop() else {
            return Ok(found);
        };
        if entry.is_dir && entry.depth < max_depth {
            current = Some((entry.path.clone(), entry.depth + 1));
        }
        found.push(entry.path.into());
    }
}

pub(super) fn register(module: &mut Module, state: &Shared<SysState>) {
    let limit = state.config.max_walk_entries;
    let limit = move |ctx: &NativeCallContext| {
        #[cfg(not(feature = "unchecked"))]
        if ctx.engine().max_array_size() > 0 {
            return limit.min(ctx.engine().max_array_size());
        }
        let _ = ctx;
        limit
    };

    let st = state.clone();
    reg(
        "walk_dir",
        &[
            "/// Return the paths of everything below a directory, relative to it and separated by `/`.",
            "/// Each directory comes right before its content and names are sorted. Symbolic links are",
            "/// listed but not followed. Fails when there are more entries than the host allows.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// for path in walk_dir(\"src\") {",
            "///     if path.ends_with(\".rs\") { print(path); }",
            "/// }",
            "/// ```",
        ],
    )
    .set_into_module(
        module,
        move |ctx: NativeCallContext, path: &str| -> Res<Array> {
            walk(&st.fs, path, INT::MAX, limit(&ctx))
        },
    );

    let st = state.clone();
    reg(
        "walk_dir",
        &["/// Same as `walk_dir(path)`, but at most `max_depth` levels deep. Level 1 is the directory itself."],
    )
    .set_into_module(
        module,
        move |ctx: NativeCallContext, path: &str, max_depth: INT| -> Res<Array> {
            walk(&st.fs, path, max_depth, limit(&ctx))
        },
    );
}
