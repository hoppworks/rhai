Rhai - Embedded Scripting for Rust
==================================

![GitHub last commit](https://img.shields.io/github/last-commit/rhaiscript/rhai?logo=github)
[![Build Status](https://github.com/rhaiscript/rhai/workflows/Build/badge.svg)](https://github.com/rhaiscript/rhai/actions)
[![Stars](https://img.shields.io/github/stars/rhaiscript/rhai?style=flat&logo=github)](https://github.com/rhaiscript/rhai)
[![License](https://img.shields.io/crates/l/rhai)](https://github.com/license/rhaiscript/rhai)
[![crates.io](https://img.shields.io/crates/v/rhai?logo=rust)](https://crates.io/crates/rhai/)
[![crates.io](https://img.shields.io/crates/d/rhai?logo=rust)](https://crates.io/crates/rhai/)
[![API Docs](https://docs.rs/rhai/badge.svg?logo=docs-rs)](https://docs.rs/rhai/)
[![VS Code plugin installs](https://img.shields.io/visual-studio-marketplace/i/rhaiscript.vscode-rhai?logo=visual-studio-code&label=vs%20code)](https://marketplace.visualstudio.com/items?itemName=rhaiscript.vscode-rhai)
[![JetBrains plugin downloads](https://img.shields.io/jetbrains/plugin/d/30068-rhai-language-support?logo=jetbrains&label=jetbrains)](https://plugins.jetbrains.com/plugin/30068-rhai-language-support)
[![Sublime Text package downloads](https://img.shields.io/packagecontrol/dt/Rhai.svg?logo=sublime-text&label=sublime%20text)](https://packagecontrol.io/packages/Rhai)
[![Discord Chat](https://img.shields.io/discord/767611025456889857.svg?logo=discord&label=discord)](https://discord.gg/HquqbYFcZ9)
[![Reddit Channel](https://img.shields.io/reddit/subreddit-subscribers/Rhai?logo=reddit&label=reddit)](https://www.reddit.com/r/Rhai)

[![Rhai logo](https://rhai.rs/book/images/logo/rhai-banner-transparent-colour.svg)](https://rhai.rs)

Rhai is an embedded scripting language and evaluation engine for Rust that gives a safe and easy way
to add scripting to any application.


Targets and builds
------------------

* All CPU and O/S targets supported by Rust, including:
  * WebAssembly (WASM)
  * `no-std`
* Minimum Rust version 1.66.0


Standard features
-----------------

* Simple language similar to JavaScript+Rust with [dynamic](https://rhai.rs/book/language/dynamic.html) typing.
* Fairly efficient evaluation - 1 million iterations in 0.14 sec on a single-core 2.6 GHz Linux VM running [this script](https://github.com/rhaiscript/rhai/blob/main/scripts/speed_test.rhai) by the standard AST walker.
* [Rhai Grain](https://rhai.rs/book/grain/index.html) bytecodes compiler and VM for even faster evaluation (around 1.8-2x). Enable with the `grain` feature.
* Tight integration with native Rust [functions](https://rhai.rs/book/rust/functions.html) and [types](https://rhai.rs/book/rust/custom-types.html), including [getters/setters](https://rhai.rs/book/rust/getters-setters.html), [methods](https://rhai.rs/book/rust/methods.html) and [indexers](https://rhai.rs/book/rust/indexers.html).
* Freely pass Rust values into a script as [variables](https://rhai.rs/book/language/variables.html)/[constants](https://rhai.rs/book/language/constants.html) via an external [`Scope`](https://rhai.rs/book/engine/scope.html) - all clonable Rust types are supported; no need to implement any special trait. Or tap directly into the [variable resolution process](https://rhai.rs/book/engine/var.html).
* Built-in support for most common [data types](https://rhai.rs/book/language/values-and-types.html) including booleans, [integers](https://rhai.rs/book/language/numbers.html), [floating-point numbers](https://rhai.rs/book/language/numbers.html) (including [`Decimal`](https://crates.io/crates/rust_decimal)), [strings](https://rhai.rs/book/language/strings-chars.html), [Unicode characters](https://rhai.rs/book/language/strings-chars.html), [arrays](https://rhai.rs/book/language/arrays.html) (including packed [byte arrays](https://rhai.rs/book/language/blobs.html)) and [object maps](https://rhai.rs/book/language/object-maps.html).
* Easily [call a script-defined function](https://rhai.rs/book/engine/call-fn.html) from Rust.
* Relatively little `unsafe` code (yes there are some for performance reasons).
* Few dependencies - currently only [`smallvec`](https://crates.io/crates/smallvec), [`thin-vec`](https://crates.io/crates/thin-vec), [`num-traits`](https://crates.io/crates/num-traits), [`once_cell`](https://crates.io/crates/once_cell), [`ahash`](https://crates.io/crates/ahash), [`bitflags`](https://crates.io/crates/bitflags) and [`smartstring`](https://crates.io/crates/smartstring).
* Re-entrant scripting engine can be made `Send + Sync` (via the `sync` feature).
* Compile once to [AST](https://rhai.rs/book/engine/compile.html) form for repeated evaluations.
* Scripts are [optimized](https://rhai.rs/book/engine/optimize) (useful for template-based machine-generated scripts).
* Easy custom API development via [plugins](https://rhai.rs/book/plugins) system powered by procedural macros.
* [Function overloading](https://rhai.rs/book/language/overload.html) and [operator overloading](https://rhai.rs/book/rust/operators.html).
* Dynamic dispatch via [function pointers](https://rhai.rs/book/language/fn-ptr.html) with additional support for [currying](https://rhai.rs/book/language/fn-curry.html).
* [Closures](https://rhai.rs/book/language/fn-closure.html) (anonymous functions) that can capture shared values.
* Some syntactic support for [object-oriented programming (OOP)](https://rhai.rs/book/patterns/oop.html).
* Organize code base with dynamically-loadable [modules](https://rhai.rs/book/language/modules), optionally [overriding the resolution process](https://rhai.rs/book/rust/modules/resolvers.html).
* Serialization/deserialization support via [serde](https://crates.io/crates/serde) (requires the `serde` feature).
* Support for [minimal builds](https://rhai.rs/book/start/builds/minimal.html) by excluding unneeded language [features](https://rhai.rs/book/start/features.html).
* A [debugging](https://rhai.rs/book/engine/debugging) interface.


Host filesystem access
----------------------

The optional `sys` feature adds [`SysPackage`](src/packages/sys/mod.rs) for granting scripts
specific filesystem capabilities. Register a package configured with the directories and access
levels the script needs; the default configuration denies filesystem, environment and program
access. The feature declares Rust 1.77.2 as its minimum version and requires `std` and object-map
support, so it cannot build on WASM, `no_std`, or `no_object` targets. Consult the crate's CI and
release configuration for the current platform and feature matrix.

When the host grants environment access, `env_var(name)` returns `()` for an unset, denied or
non-UTF-8 value. `env_vars()` omits entries whose names or values are not valid UTF-8. The
package does not change the host process environment.

`unix_time()` returns the wall-clock time in seconds since the Unix epoch, the same unit as
`metadata(path).modified`. `format_time(seconds, format)` formats such a value in UTC and
`format_local_time(seconds, format)` in the host's time zone, with the
[`strftime` specifiers of `chrono`](https://docs.rs/chrono/latest/chrono/format/strftime/), for
example `format_time(metadata("data.bin").modified, "%Y-%m-%d %H:%M:%S")`. These functions need
no grant.

With `sys` enabled, `open_file(path)` opens a streaming handle in `w+` mode. The mode creates a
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

### Temporary files and recursive listing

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

### Paths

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

### Host configuration and errors

The Rust host grants capabilities through `SysConfig`. `SysConfig::default()` denies filesystem,
environment and program access; use `fs_root(path, access)`, `env(policy)` and `programs(policy)`
to grant only what a script needs. A child process inherits only the variables granted with
`child_env(policy)`, and a script can set only those granted with `script_child_env(policy)`. The
builder also sets process behavior and read/output limits, including `default_timeout`,
`max_timeout`, `max_output`, `max_file_read`, `kill_on_drop`, `allow_batch_files`
and `process_scope`. See the [`SysConfig` API](src/packages/sys/config.rs) and
[`Child` process guide](docs/sys-process.md) for their defaults and effects.

Script-visible failures are catchable `ErrorRuntime` values carrying `SysError`. Scripts can read
`kind` and `message`; I/O failures also provide `io_kind`, `op` and `target`, while process failures
may include a `process` report. Rust callers can recover the value from the runtime error payload.
`SysError` is `Clone`, `Eq` and `Error`, and is marked `#[non_exhaustive]`: external Rust matches
must account for future variants. Its `Io` variant stores the `ErrorKind` and message rather than
the original `std::io::Error`.

### Relationship to `rhai-fs`

The optional [`rhai-fs` package](https://github.com/rhaiscript/rhai-fs) and `sys` overlap in several
filesystem names. `sys` keeps the same names and argument order for `cwd()`, `exists(path)`,
`create_dir(path)`, `remove_dir(path)` and `remove_file(path)`, but those operations are confined
by the host's `SysConfig` grants. The streaming `FileHandle` API is a compatible subset with a
different handle contract: it shares its byte cursor across clones, has no script-visible `close`,
and applies the host `max_file_read` cap together with checked Engine limits. `read_blob` is not
registered with `no_index`. Whole-file `read_file` replaces invalid UTF-8, whereas streaming
`FileHandle.read_string` requires valid UTF-8. These differences are intentional; `sys` is not an
unrestricted substitute for `rhai-fs`.

See [`examples/sys.rs`](examples/sys.rs) for a runnable example that confines a script to a
temporary directory and verifies the script's write from the host.

For the child-process API on Unix and Windows, host-selected lifetime scopes, shared handles and
cleanup reports, see [Child process access](docs/sys-process.md).

Names such as `run` and `exists` are short. To keep them out of the global namespace, register the
package as a static module. Scripts then call `sys::run(...)`, while methods such as `child.wait()`
stay as they are:

```rust
engine.register_static_module("sys", SysPackage::new(config)?.as_shared_module());
```


Host TCP network access
-----------------------

The optional `net` feature adds [`NetPackage`](src/packages/net/mod.rs) for granting scripts
specific TCP endpoints. It is separate from `sys`, and either feature can be enabled alone. It
targets Rust 1.77.2 as its minimum version and requires `std`, so it cannot build on WASM or
`no_std` targets. It covers plain TCP only: there is no hostname lookup, TLS or UDP.

### Grants

`NetConfig::default()` grants nothing, so every `connect` and `listen` call is denied until the
host allows an endpoint. The two directions are granted separately, and neither implies the other:

```rust
use rhai::packages::net::{NetConfig, NetPackage};
use rhai::packages::Package;
use rhai::Engine;
use std::time::Duration;

let config = NetConfig::default()
    .allow_connect("127.0.0.1:7000".parse()?)   // scripts may connect here
    .allow_listen("127.0.0.1:0".parse()?)       // scripts may listen on an OS-selected port
    .read_timeout(Duration::from_secs(2))
    .max_handles(4);

let mut engine = Engine::new();
NetPackage::new(config)?.register_into_engine(&mut engine);
```

Each grant matches one exact numeric IPv4 or IPv6 address and port; there are no wildcards or
ranges. Port 0 is valid only for listening, where it must be granted as port 0 and allows only an
OS-selected port. Scripts read the resulting endpoint from the listener's `local_addr`. A listen
grant does not filter which peers may connect to that listener.

### Script operations

| Operation | Result |
| --------- | ------ |
| `connect(address, port)` | Opens a `NetStream` to a granted endpoint. |
| `listen(address, port)` | Opens a `NetListener` on a granted endpoint. |
| `listener.accept(timeout)` | Waits for one connection and returns its `NetStream`. |
| `stream.read_string(len)`, `stream.read_blob(len)` | Return the bytes from one read, which may be fewer than requested. For a positive length, an empty result means EOF. |
| `stream.read_to_end_string(max)`, `stream.read_to_end_blob(max)` | Read until EOF or the effective byte cap. |
| `stream.write_string(text)`, `stream.write_blob(blob)` | Make one socket write and return the number of bytes accepted, which may be short. |
| `stream.write_all_string(text)`, `stream.write_all_blob(blob)` | Continue until all the input is accepted, or raise an error. |
| `stream.shutdown_read()`, `stream.shutdown_write()` | Close one direction and leave the other open. |
| `stream.peer_addr`, `listener.local_addr` | The remote or bound endpoint as a string. |
| `close()`, `closed` | Close a stream or listener, or check whether it is closed. |

Reads and writes also take an optional final `timeout` argument in seconds. Clones of a handle share one
socket, so closing one closes them all. String reads replace invalid UTF-8, including a character
split between two reads; use blobs when exact bytes matter. Blob operations are unavailable with
`no_index`. With `no_object`, call the same operations as functions, such as `peer_addr(stream)`.

### Limits and timeouts

| `NetConfig` setting | Default | Allowed values |
| ------------------- | ------- | -------------- |
| `connect_timeout`, `accept_timeout`, `read_timeout`, `write_timeout` | 5 seconds each | any positive duration the system clock can represent |
| `max_read_bytes`, `max_write_bytes` (per call) | 1 MiB each | 1 byte to 1 MiB |
| `max_handles` (open streams and listeners together) | 64 | 1 to 64 |

`NetPackage::new` returns an error for a value outside these ranges. Calls block the engine's
thread until they finish or their deadline expires. Script timeouts are positive seconds, such as `0.5`,
and can shorten the host's timeout but not extend it; `connect` always uses the host's timeout.

A read never returns more than its byte cap, so `read_to_end_*` can stop at the cap before EOF
without raising an error. A write larger than its cap is rejected before anything is sent. In checked
builds, a nonzero Engine string or array limit may lower these caps. The `unchecked` feature skips
those Engine limits, while the host limits still apply. All engines that register clones of one
`NetPackage` share its handle limit.

### Errors

Script-visible failures are catchable `ErrorRuntime` values carrying `NetError`. Its `kind` is
`Denied`, `InvalidInput`, `ResourceLimit`, `Timeout` or `Io`; scripts can also read `message`,
`io_kind`, `op`, `target` and `partial_bytes`. The last is the number of bytes the failed call had
already received or handed to the socket. A successful write means that the local socket accepted
the bytes, not that the peer received them.

See [`examples/net.rs`](examples/net.rs) for a runnable example that grants a script one loopback
endpoint, exchanges a message with an independent peer and checks both sides:

```sh
cargo run --example net --features net
```


Protected against attacks
-------------------------

* [_Don't Panic_](https://rhai.rs/book/safety/index.html#dont-panic-guarantee--any-panic-is-a-bug) guarantee - Any panic is a bug. Rhai subscribes to the motto that a library should never panic the host system, and is coded with this in mind.
* [Sand-boxed](https://rhai.rs/book/safety/sandbox.html) - the scripting engine, if declared immutable, cannot mutate the containing environment unless [explicitly permitted](https://rhai.rs/book/patterns/control.html).
* Rugged - protected against malicious attacks (such as [stack-overflow](https://rhai.rs/book/safety/max-call-stack.html), [over-sized data](https://rhai.rs/book/safety/max-string-size.html), and [runaway scripts](https://rhai.rs/book/safety/max-operations.html) etc.) that may come from untrusted third-party user-land scripts.
* Track script evaluation [progress](https://rhai.rs/book/safety/progress.html) and manually terminate a script run.
* Passes Miri.


For those who actually want their own language
----------------------------------------------

* Use as a [DSL](https://rhai.rs/book/engine/dsl.html).
* Disable certain [language features](https://rhai.rs/book/engine/options.html#language-features) such as [looping](https://rhai.rs/book/engine/disable-looping.html).
* Further restrict the language by surgically [disabling keywords and operators](https://rhai.rs/book/engine/disable-keywords.html).
* Define [custom operators](https://rhai.rs/book/engine/custom-op.html).
* Extend the language with [custom syntax](https://rhai.rs/book/engine/custom-syntax.html).


Example
-------

The [`scripts`](https://github.com/rhaiscript/rhai/tree/master/scripts) subdirectory contains sample Rhai scripts.

Below is the standard _Fibonacci_ example for scripting languages:

```ts
// This Rhai script calculates the n-th Fibonacci number using a
// really dumb algorithm to test the speed of the scripting engine.

const TARGET = 28;
const REPEAT = 5;
const ANSWER = 317_811;

fn fib(n) {
    if n < 2 {
        n
    } else {
        fib(n-1) + fib(n-2)
    }
}

print(`Running Fibonacci(${TARGET}) x ${REPEAT} times...`);
print("Ready... Go!");

let result;
let now = timestamp();

for n in 0..REPEAT {
    result = fib(TARGET);
}

print(`Finished. Run time = ${now.elapsed} seconds.`);

print(`Fibonacci number #${TARGET} = ${result}`);

if result != ANSWER {
    print(`The answer is WRONG! Should be ${ANSWER}!`);
}
```

Project Site
------------

[`rhai.rs`](https://rhai.rs)


Documentation
-------------

See [_The Rhai Book_](https://rhai.rs/book) for details on the Rhai scripting engine and language.


Playground
----------

An [_Online Playground_](https://rhai.rs/playground) is available with syntax-highlighting editor,
powered by WebAssembly.

Scripts can be evaluated directly from the editor.


License
-------

Licensed under either of the following, at your choice:

* [Apache License, Version 2.0](https://github.com/rhaiscript/rhai/blob/master/LICENSE-APACHE.txt), or
* [MIT license](https://github.com/rhaiscript/rhai/blob/master/LICENSE-MIT.txt)

Unless explicitly stated otherwise, any contribution intentionally submitted
for inclusion in this crate, as defined in the Apache-2.0 license, shall
be dual-licensed as above, without any additional terms or conditions.
