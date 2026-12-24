# Files

Lets scripts use files in the directories that the host allows. Without
configuration, everything is denied.

```rust
use rhai::packages::Package;
use rhai_stdlib::{FsAccess, FsPackage, SysConfig};

let config = SysConfig::default().fs_root("./data", FsAccess::ReadWrite);

let mut engine = rhai::Engine::new();
FsPackage::new(&config)?.register_into_engine(&mut engine);

engine.run(r#"write_file("hello.txt", "hi")"#)?;
```

[`examples/files.rs`](../examples/files.rs) is a complete program. Failures raise a
[`SysError`](../README.md#errors).

**Do not register this package together with the one of `rhai-fs` in one engine.** Rhai then
prefers functions of `rhai-fs` such as `open_file`, and these do not check any grants.

**Register only one package with files per engine**, even under different namespaces. Methods and
properties such as `p.exists` are global, so those of one package would answer for all. To grant
several directories, call `fs_root` several times.

## Paths and grants

Every path must lie inside a directory granted with `SysConfig::fs_root(path, access)`. A relative
path belongs to the first one. Neither `..` nor symbolic links lead out of it, which
[`cap-std`](https://crates.io/crates/cap-std) enforces when a file is opened. Symbolic links with
absolute targets are refused, even if they point back inside.

The directory must exist. It is opened once, when the package is created, so a host that deletes and
recreates it must also create the package again. Scripts cannot move or remove a granted directory
or one that contains it. On Windows, nobody can until the package and its engines are dropped.

Granted directories may lie inside each other, for example `data` with `ReadWrite` and `data/secret`
with `Read`. The innermost one then limits what is allowed, whichever path leads there. A relative
path also needs the access of the first directory. A hard link in `data` to a file in `data/secret`
cannot be recognized, so do not create one. Another process that replaces directories by symbolic
links at the same moment can lead a script around the inner grant. The scripts of one process cannot
do that to each other.

An absolute path must begin exactly like the granted one, also in upper and lower case. On Windows,
names with a colon and names that end in a dot or a space are refused, and in a directory on a
network share scripts can only read, write and copy files.

| `FsAccess` | Allows |
| ---------- | ------ |
| `Read` | Reading. |
| `ReadWrite` | Also creating, changing and removing files and empty directories. |
| `ReadWriteDelete` | Also `remove_dir_all`. |

For scripts that you trust like the host itself, `SysConfig::fs_unrestricted(access)` allows the
whole filesystem without confinement. Relative paths then start at the current directory of the
host. Do not use `fs_root("/", access)` for that, because it refuses symbolic links with absolute
targets.

A path is a string or a path value made by `path("...")`. An empty one means the first granted
directory. It can have at most 4096 bytes and 100 names. Without arrays (`no_index`), `open_dir` and
the functions for BLOBs do not exist.

| Function | Effect |
| -------- | ------ |
| `read_file(path)`, `read_file_blob(path)` | Read a whole file. Larger than `max_file_read` (8 MiB by default) raises `OutputLimit`. `read_file` replaces invalid UTF-8 with U+FFFD. |
| `write_file(path, data)` | Create or replace a file from a string or BLOB. |
| `append_file(path, data)` | Add to the end of a file, creating it if needed. |
| `metadata(path)` | Map with `size`, `is_file`, `is_dir`, `is_symlink`, `modified` and `readonly`. `modified` is in seconds since 1970, or `()` if it is unknown or earlier. |
| `open_dir(path)` | Sorted array of the paths in a directory. |
| `create_dir(path)` | Create a directory and its missing parents. |
| `remove_file(path)`, `remove_dir(path)`, `remove_dir_all(path)` | Remove a file, an empty directory or a directory with its contents. |
| `rename(from, to)` | Rename or move inside one granted directory. What a moved directory contains must stay within 100 names. |
| `copy_file(from, to)` | Copy the content and permissions of a file, replacing the destination. Copying a file to itself is an error. Larger than `max_file_copy` (1 GiB by default) raises `OutputLimit`. |

Named pipes are refused, because opening one can block forever. In a granted directory, devices and
sockets are refused as well.

## What the host has to limit

This package limits the size of one read or copy and the number of file handles, not how much
scripts write. Moving or removing a directory also needs two open files for each of its levels. For
scripts you do not trust, use a file system with a quota. `Engine::on_progress` cannot interrupt a
call, so removing or listing a large directory takes as long as it takes. So does moving one further
down, and other calls of `rename` in the process wait for that.

## Path values

| Operation | Result |
| --------- | ------ |
| `path(text)` | A path value. |
| `cwd()` | The directory that relative paths start from: the first granted one, or without confinement the current directory of the host process. |
| `p + q`, `p += q`, `p.push(q)`, `p.append(q)` | Join, where `q` is a path value or a string. An absolute `q` replaces `p`. |
| `p.exists`, `p.is_file`, `p.is_dir`, `p.is_symlink` | Look at the filesystem. A path outside the grants raises `Denied`. |
| `p.is_absolute`, `p.is_relative` | Look at the path only. |
| `p.file_name` | The last name of the path, or an empty string if there is none. |
| `p == q`, `p != q` | Compare the paths name by name, without looking at the filesystem. `a//b/` equals `a/b`. One of them may be a string. |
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
| `f.read_string(len)`, `f.read_blob(len)` | Read up to `len` bytes, or to the end if `len` is 0. |
| `f.write(data)` | Write a string or BLOB and return the number of bytes written. |
| `f.seek(pos)`, `f.position()` | Move to a byte position, or return the current one. |
| `f.bytes()` | The size of the file. |
| `f.set_file_len(len)`, `f.truncate_file()` | Change the size of the file, or empty it. The position stays, so call `f.seek(0)` before writing from the start. |
| `blob.read_from_file(f)`, `blob.write_to_file(f)` | Fill the BLOB from the file, or write it. |

One read takes at most `max_file_read` bytes, and no more than the engine's string or array limit.
With `len`, a read stops there. Without it, a longer rest raises `OutputLimit`. `read_string` raises
an error if the bytes are not valid UTF-8, also when `len` cuts a character in two. Copies of a
handle share one file, which is closed with the last of them. At most `max_open_files` handles (64
by default) can be open at once per package; more raise `ResourceLimit`.

## Relation to `rhai-fs`

Every function that scripts use from [`rhai-fs`](https://github.com/rhaiscript/rhai-fs) 0.1.5 exists
here under the same name. These differences are intentional:

- The host decides which directories are used, and relative paths and `cwd()` start at the first one.
- Failures raise a `SysError` instead of a string. This includes a negative length or size and
  `p.exists` or a similar property for a path outside the grants.
- `read_blob(len)` returns only the bytes that were read, without padding.
- Reads, open files and named pipes are limited as described above.
- `remove_file` also takes a string, so there is no `remove_file_str`.
- `open_dir` is sorted and reports entries that cannot be read.

This package adds whole-file reading and writing, `metadata`, `rename`, `copy_file`,
`remove_dir_all`, `p.file_name` and the comparison of paths.
