# Files, environment and programs

The optional `sys` feature adds [`SysPackage`](../src/packages/sys/mod.rs), which gives scripts access
to files, environment variables and programs. The host decides what a script gets. Without
configuration, everything is denied.

The feature needs Rust 1.77.2 and works on Unix and Windows. It cannot be combined with `no_std`,
`no_object` or WASM.

```rust
use rhai::packages::sys::{EnvPolicy, FsAccess, SysConfig, SysPackage};
use rhai::packages::Package;
use rhai::Engine;

let config = SysConfig::default()
    .fs_root("./data", FsAccess::ReadWrite)
    .env(EnvPolicy::AllowList(vec!["HOME".into()]));

let mut engine = Engine::new();
SysPackage::new(config)?.register_into_engine(&mut engine);

engine.run(r#"write_file("hello.txt", "hi from " + env_var("HOME"))"#)?;
```

[`examples/sys.rs`](../examples/sys.rs) is a complete program. Running programs has
[its own page](sys-process.md).

Names such as `run` and `exists` are short. To keep them out of the global namespace, register the
package as a static module. Scripts then call `sys::run(...)`, while methods such as `child.wait()`
stay as they are:

```rust
engine.register_static_module("sys", SysPackage::new(config)?.as_shared_module());
```

## Files

Every path must lie inside a directory granted with `SysConfig::fs_root(path, access)`. A relative
path belongs to the first one. Neither `..` nor symbolic links lead out of it, which
[`cap-std`](https://crates.io/crates/cap-std) enforces when a file is opened. Symbolic links with
absolute targets are refused, even if they point back inside.

Granted directories may lie inside each other, for example `data` with `ReadWrite` and `data/secret`
with `Read`. The innermost one then limits what is allowed, whichever path leads there. A relative
path also needs the access of the first directory. If more than one directory is granted, scripts
cannot move or remove a granted directory or one that contains it. A hard link in `data` to a file in
`data/secret` cannot be recognized, so do not create one.

| `FsAccess` | Allows |
| ---------- | ------ |
| `Read` | Reading. |
| `ReadWrite` | Also creating, changing and removing files and empty directories. |
| `ReadWriteDelete` | Also `remove_dir_all`. |

| Function | Effect |
| -------- | ------ |
| `read_file(path)`, `read_file_blob(path)` | Read a whole file. Larger than `max_file_read` (8 MiB by default) raises `OutputLimit`. `read_file` replaces invalid UTF-8 with U+FFFD. |
| `write_file(path, data)` | Create or replace a file from a string or BLOB. |
| `append_file(path, data)` | Add to the end of a file, creating it if needed. |
| `exists(path)`, `is_file(path)`, `is_dir(path)` | Check a path. |
| `metadata(path)` | Map with `size`, `is_file`, `is_dir`, `is_symlink`, `modified` and `readonly`. |
| `read_dir(path)` | Sorted array of the names in a directory. |
| `create_dir(path)`, `create_dir_all(path)` | Create a directory, the second with its parents. |
| `remove_file(path)`, `remove_dir(path)`, `remove_dir_all(path)` | Remove a file, an empty directory or a directory with its contents. |
| `rename(from, to)` | Rename or move inside one granted directory. |
| `copy_file(from, to)` | Copy a file. |

## File handles

`open_file(path)` opens a streaming handle in `w+` mode. The mode creates a
missing file and reads and writes from its current byte cursor, while preserving the contents of
an existing file. Pass a mode explicitly to select other behavior:

| Mode | Access and open behavior |
| ---- | ------------------------ |
| `r` | Read an existing file. |
| `r+` | Read and write an existing file without truncating it. |
| `w` | Write, creating or truncating the file. |
| `wx` | Write a new file; fail if it already exists. |
| `w+` | Read and write, creating the file without truncating an existing file. |
| `a` | Append, creating the file if needed. |
| `ax` | Append to a new file; fail if it already exists. |
| `a+` | Read and append, creating the file if needed. |
| `ax+` | Read and append to a new file; fail if it already exists. |

Opening a mode that reads requires read access, and any mode that can create or modify a file
requires write access. The package checks those grants before opening the file, so a denied write
does not truncate or create it. `FileHandle` provides `read_string`, `read_blob`, `write`,
`seek`, and `position`. Reads and writes advance the shared byte cursor. Cloning a handle shares
the same cursor and file lifetime; there is no script-visible `close` method, and the host file
is released when the last handle clone is dropped.

For `read_string` and `read_blob`, a positive length requests up to that many bytes, stopping at
EOF and returning the bytes actually read. An omitted or zero length reads toward EOF, subject to
the configured cap. Negative lengths produce an error. String reads require strict UTF-8; if the
bytes read are invalid or end partway through a character, the read reports an error after
consuming those bytes. The default `max_file_read` host cap is 8 MiB and can be changed with
`SysConfig::max_file_read`. In checked builds, a nonzero Engine string or array limit may lower
the effective cap. The `unchecked` feature skips those Engine limits, while the host cap still
applies. Setting `max_file_read` to zero returns no bytes and leaves the cursor in place.
`read_blob` is unavailable with `no_index`; string operations remain available.

These streaming handles are separate from whole-file functions such as `read_file`,
`read_file_blob` and `write_file`. Whole-file reads raise an `OutputLimit` error for a file larger
than `max_file_read`. `read_file` replaces invalid UTF-8 with U+FFFD, while
`FileHandle.read_string` reports invalid UTF-8.

## Temporary files and recursive listing

`temp_file()` and `temp_dir()` create an entry with a random name and return a handle. Its `path`
is absolute and works with every other function. The entry is removed when the last copy of the
handle is dropped, so keep the handle in a variable; `keep()` cancels the removal and `remove()`
performs it at once. If the host process is killed, the entry stays behind. Entries are created in
the first root, or in the directory passed as argument. `temp_file` needs `ReadWrite` access and
`temp_dir` needs `ReadWriteDelete`, because its cleanup deletes recursively.

`walk_dir(path)` returns everything below a directory as sorted relative paths, and
`walk_dir(path, max_depth)` stops at a depth. Symbolic links are listed but not followed. A tree
with more than `SysConfig::max_walk_entries` entries (100,000 by default) raises `OutputLimit`.
`walk_dir` is unavailable with `no_index`.

## Paths

Paths are strings. These functions follow the rules of the host platform, never touch the
filesystem and need no grant:

| Function | Result |
| -------- | ------ |
| `join_path(base, path)` | Both joined with the host's separator. An absolute `path` replaces `base`. |
| `parent_path(path)` | The path without its last component. |
| `file_name(path)` | The last component. |
| `file_stem(path)` | The file name without its last extension. |
| `extension(path)` | The last extension, without the dot. |
| `with_extension(path, extension)` | The path with its last extension replaced, added or, for `""`, removed. |
| `is_absolute(path)` | Whether the path is independent of the current directory. |

`parent_path`, `file_name`, `file_stem` and `extension` return `()` when the path has no such part.

## Environment and time

`env_var(name)` returns `()` for a variable that is not set, not allowed by `SysConfig::env` or not
valid UTF-8. `env_vars()` returns a map of all others. `cwd()` returns the current directory of the
host process. Scripts cannot change the host's environment.

`unix_time()` returns the wall-clock time in seconds since the Unix epoch, the same unit as
`metadata(path).modified`. `format_time(seconds, format)` formats such a value in UTC and
`format_local_time(seconds, format)` in the host's time zone, with the
[`strftime` specifiers of `chrono`](https://docs.rs/chrono/latest/chrono/format/strftime/), for
example `format_time(metadata("data.bin").modified, "%Y-%m-%d %H:%M:%S")`. These functions need
no grant.

## Errors

Script-visible failures are catchable `ErrorRuntime` values carrying `SysError`. Scripts can read
`kind` and `message`; I/O failures also provide `io_kind`, `op` and `target`, while process failures
may include a `process` report. Rust callers can recover the value from the runtime error payload.
`SysError` is `Clone`, `Eq` and `Error`, and is marked `#[non_exhaustive]`: external Rust matches
must account for future variants. Its `Io` variant stores the `ErrorKind` and message rather than
the original `std::io::Error`.

## Relation to `rhai-fs`

The optional [`rhai-fs` package](https://github.com/rhaiscript/rhai-fs) and `sys` overlap in several
filesystem names. `sys` keeps the same names and argument order for `cwd()`, `exists(path)`,
`create_dir(path)`, `remove_dir(path)` and `remove_file(path)`, but those operations are confined
by the host's `SysConfig` grants. The streaming `FileHandle` API is a compatible subset with a
different handle contract: it shares its byte cursor across clones, has no script-visible `close`,
and applies the host `max_file_read` cap together with checked Engine limits. `read_blob` is not
registered with `no_index`. Whole-file `read_file` replaces invalid UTF-8, whereas streaming
`FileHandle.read_string` requires valid UTF-8. These differences are intentional; `sys` is not an
unrestricted substitute for `rhai-fs`.
