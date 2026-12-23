# Files, environment and programs

The optional `sys` feature adds [`SysPackage`](../src/packages/sys/mod.rs), which gives scripts access
to files, environment variables and programs. The host decides what a script gets. Without
configuration, everything is denied.

The feature works on Unix with the same Rust version as Rhai itself, and on Windows with Rust 1.74 or
later, which [`cap-std`](https://crates.io/crates/cap-std) needs there. It cannot be combined with `no_std`,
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

Names such as `run` and `rename` are short. To keep them out of the global namespace, register the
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

A path is a string or a path value made by `path("...")`.

| Function | Effect |
| -------- | ------ |
| `read_file(path)`, `read_file_blob(path)` | Read a whole file. Larger than `max_file_read` (8 MiB by default) raises `OutputLimit`. `read_file` replaces invalid UTF-8 with U+FFFD. |
| `write_file(path, data)` | Create or replace a file from a string or BLOB. |
| `append_file(path, data)` | Add to the end of a file, creating it if needed. |
| `metadata(path)` | Map with `size`, `is_file`, `is_dir`, `is_symlink`, `modified` and `readonly`. |
| `open_dir(path)` | Sorted array of the paths in a directory. |
| `create_dir(path)` | Create a directory and its missing parents. |
| `remove_file(path)`, `remove_dir(path)`, `remove_dir_all(path)` | Remove a file, an empty directory or a directory with its contents. |
| `rename(from, to)` | Rename or move inside one granted directory. |
| `copy_file(from, to)` | Copy a file. |

Named pipes are refused, because opening one can block forever. In a granted directory, devices and
sockets are refused as well.

## Path values

| Operation | Result |
| --------- | ------ |
| `path(text)` | A path value. |
| `cwd()` | The directory that relative paths start from: the first granted one, or without confinement the current directory of the host process. |
| `p + "name"`, `p + q`, `p += q`, `p.push(q)`, `p.append(q)` | Join. An absolute second path replaces the first. |
| `p.exists`, `p.is_file`, `p.is_dir`, `p.is_symlink` | Look at the filesystem. A path outside the grants raises `Denied`. |
| `p.is_absolute`, `p.is_relative` | Look at the path only. |
| `p.canonicalize()` | The absolute path without `..` and symbolic links. |
| `p.to_string()` | The path as a string, empty if it is not valid UTF-8. |

## File handles

`open_file(path, mode)` opens a file to read and write it piece by piece. The mode is `w+` if it is
left out.

| Mode | Access | File |
| ---- | ------ | ---- |
| `r` | Read | Must exist. |
| `r+` | Read and write | Must exist. |
| `w` | Write | Created if needed. |
| `w+` | Read and write | Created if needed. |
| `a` | Append | Created if needed. |
| `a+` | Read and append | Created if needed. |
| `wx`, `ax`, `ax+` | As without `x` | Must not exist. |

No mode empties an existing file. Use `truncate_file` or `write_file` for that.

| Operation | Result |
| --------- | ------ |
| `f.read_string()`, `f.read_blob()` | Read to the end of the file. |
| `f.read_string(len)`, `f.read_blob(len)` | Read up to `len` bytes. |
| `f.write(data)` | Write a string or BLOB and return the number of bytes written. |
| `f.seek(pos)`, `f.position()` | Move to a byte position, or return the current one. |
| `f.bytes()` | The size of the file. |
| `f.set_file_len(len)`, `f.truncate_file()` | Change the size of the file, or empty it. |
| `blob.read_from_file(f)`, `blob.write_to_file(f)` | Fill the BLOB from the file, or write it. |

One read returns at most `max_file_read` bytes, and no more than the engine's string or array limit.
`read_string` raises an error if the bytes are not valid UTF-8, also when `len` cuts a character in
two. Copies of a handle share one file, which is closed with the last of them. At most
`max_open_files` handles (64 by default) can be open at once per package.

## Environment

`env_var(name)` returns `()` for a variable that is not set, not allowed by `SysConfig::env` or not
valid UTF-8. `env_vars()` returns a map of all others. Scripts cannot change the host's environment.

## Errors

Script-visible failures are catchable `ErrorRuntime` values carrying `SysError`. Scripts can read
`kind` and `message`; I/O failures also provide `io_kind`, `op` and `target`, while process failures
may include `process`, the map that `run` returns. Rust callers can recover the value from the runtime error payload.
`SysError` is `Clone`, `Eq` and `Error`, and is marked `#[non_exhaustive]`: external Rust matches
must account for future variants. Its `Io` variant stores the `ErrorKind` and message rather than
the original `std::io::Error`.

## Relation to `rhai-fs`

Every function that scripts use from [`rhai-fs`](https://github.com/rhaiscript/rhai-fs) 0.1.5 exists here
under the same name. These differences are intentional:

- The host decides which directories are used, and relative paths and `cwd()` start at the first one.
- Failures raise a `SysError` instead of a string. This includes a negative read length and
  `p.exists` or a similar property for a path outside the grants.
- `read_blob(len)` returns only the bytes that were read, without padding.
- Reads, open files and named pipes are limited as described above.
- `remove_file` also takes a string, so there is no `remove_file_str`.
- `open_dir` is sorted and reports entries that cannot be read.

`sys` adds whole-file reading and writing, `metadata`, `rename`, `copy_file` and `remove_dir_all`.
