# TCP connections

Gives scripts access to specific TCP endpoints. It covers plain TCP only:
there is no hostname lookup, TLS or UDP.

## Grants

`NetConfig::default()` grants nothing, so every `connect` and `listen` call is denied until the
host allows an endpoint. The two directions are granted separately, and neither implies the other:

```rust
use rhai_stdlib::{NetConfig, NetPackage};
use rhai::packages::Package;
use rhai::Engine;
use std::time::Duration;

let config = NetConfig::default()
    .allow_connect("127.0.0.1:7000".parse()?)   // scripts may connect here
    .allow_listen("127.0.0.1:0".parse()?)       // scripts may listen on an OS-selected port
    .read_timeout(Duration::from_secs(2))
    .max_handles(4);

let mut engine = Engine::new();
NetPackage::new(&config)?.register_into_engine(&mut engine);
```

Each grant matches one exact numeric IPv4 or IPv6 address and port; there are no wildcards or
ranges. Port 0 is valid only for listening, where it must be granted as port 0 and allows only an
OS-selected port. Scripts read the resulting endpoint from the listener's `local_addr`. A listen
grant does not filter which peers may connect to that listener.

## Script operations

| Operation | Result |
| --------- | ------ |
| `connect(address, port)` | Opens a `NetStream` to a granted endpoint. |
| `listen(address, port)` | Opens a `NetListener` on a granted endpoint. |
| `listener.accept()` | Waits for one connection and returns its `NetStream`. |
| `stream.read_string(len)`, `stream.read_blob(len)` | Return the bytes from one read, which may be fewer than requested. For a positive length, an empty result means EOF. |
| `stream.read_to_end_string(max)`, `stream.read_to_end_blob(max)` | Read until EOF or the effective byte cap. |
| `stream.write_string(text)`, `stream.write_blob(blob)` | Make one socket write and return the number of bytes accepted, which may be short. |
| `stream.write_all_string(text)`, `stream.write_all_blob(blob)` | Continue until all the input is accepted, or raise an error. |
| `stream.shutdown_read()`, `stream.shutdown_write()` | Close one direction and leave the other open. |
| `stream.peer_addr`, `listener.local_addr` | The remote or bound endpoint as a string, also after closing. |
| `close()`, `closed` | Close a stream or listener, or check whether it is closed. |

`accept`, reads and writes also take an optional final `timeout` argument in seconds. Clones of a
handle share one socket, so closing one closes them all. String reads replace invalid UTF-8, which
can make the text up to three times as long, including a character split between two reads; use
blobs when exact bytes matter. Blob operations are unavailable with `no_index`.

Closing or dropping a stream while received data is still unread can lose the last reply, because
the operating system then resets the connection. To be sure that the peer gets everything, call
`shutdown_write()`, read until EOF and close.

With `no_object`, call the same operations as functions, such as `peer_addr(stream)`.

## Limits and timeouts

| `NetConfig` setting | Default | Allowed values |
| ------------------- | ------- | -------------- |
| `connect_timeout`, `accept_timeout`, `read_timeout`, `write_timeout` | 5 seconds each | any positive duration the system clock can represent |
| `max_read_bytes`, `max_write_bytes` (per call) | 1 MiB each | at least 1 byte |
| `max_handles` (open streams and listeners together) | 64 | any number |

`NetPackage::new` returns an error for a value outside these ranges. Calls block the engine's thread
until they finish or their deadline expires. Script timeouts are positive seconds, such as `0.5`,
and can shorten the host's timeout but not extend it; `connect` always uses the host's timeout.

A read never takes more than its byte cap from the connection, so `read_to_end_*` can stop at the
cap before EOF without raising an error. If it does raise one, the bytes received so far are lost;
to keep them, call `read_string` or `read_blob` in a loop. A write larger than its cap is rejected
before anything is sent. In checked builds, a nonzero Engine string or array limit may lower these
caps. The `unchecked` feature skips those Engine limits, while the host limits still apply. All
engines that register clones of one `NetPackage` share its handle limit.

## Errors

Scripts can catch every failure as a `NetError`, and [hosts can take it out](../README.md#errors) of
the error that the engine returns. Its `kind` is `Denied`, `InvalidInput`, `ResourceLimit`,
`Timeout` or `Io`; scripts can also read `message`, `io_kind`, `op`, `target` and `partial_bytes`.
The last is the number of bytes the failed call had already received or handed to the socket. A
successful write means that the local socket accepted the bytes, not that the peer received them.

[`examples/net.rs`](../examples/net.rs) is a complete program.
