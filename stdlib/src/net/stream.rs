//! The connection that scripts get from `connect` and `accept`.

use super::{closed, deadline, lock, retry, NetError, State};
use crate::limit::Slot;
#[cfg(not(feature = "no_index"))]
use crate::register::max_array;
use crate::register::{max_string, method};
use crate::RhaiResultOf;
use rhai::{Dynamic, ImmutableString, Module, NativeCallContext, INT};
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};

/// Most bytes taken from the socket at once.
const CHUNK: usize = 64 * 1024;

/// A TCP connection of a script. Clones share one socket, so closing one closes them all.
#[derive(Clone)]
pub struct NetStream(Arc<Inner>);

struct Inner {
    socket: Mutex<Option<(Arc<TcpStream>, Slot)>>,
    peer: SocketAddr,
    state: Arc<State>,
}

/// The tighter one of the host's and the engine's limit, where the engine uses 0 for none.
const fn tighter(host: usize, engine: usize) -> usize {
    if engine == 0 || host < engine {
        host
    } else {
        engine
    }
}

impl NetStream {
    pub(super) fn new(
        socket: TcpStream,
        peer: SocketAddr,
        slot: Slot,
        state: &Arc<State>,
        op: &'static str,
    ) -> Result<Self, NetError> {
        socket
            .set_nonblocking(true)
            .map_err(|e| NetError::io(op, peer.to_string(), &e))?;
        // Send small writes at once instead of holding them back until the peer acknowledges. This
        // only saves time, and it fails on some systems if the peer has already gone.
        let _ = socket.set_nodelay(true);
        Ok(Self(Arc::new(Inner {
            socket: Mutex::new(Some((Arc::new(socket), slot))),
            peer,
            state: state.clone(),
        })))
    }

    fn error(&self, op: &'static str, error: &io::Error) -> NetError {
        NetError::io(op, self.0.peer.to_string(), error)
    }

    fn socket(&self, op: &'static str) -> Result<Arc<TcpStream>, NetError> {
        match &*lock(&self.0.socket) {
            Some((socket, _)) => Ok(socket.clone()),
            None => Err(self.error(op, &closed())),
        }
    }

    fn close(&self) {
        let socket = lock(&self.0.socket).take();
        if let Some((socket, _)) = socket {
            // This also ends a read or write that another thread is waiting for.
            let _ = socket.shutdown(Shutdown::Both);
        }
    }

    fn is_closed(&self) -> bool {
        lock(&self.0.socket).is_none()
    }

    fn shutdown(&self, op: &'static str, direction: Shutdown) -> RhaiResultOf<()> {
        match self.socket(op)?.shutdown(direction) {
            // There is nothing left to shut down.
            Err(e) if e.kind() == io::ErrorKind::NotConnected => Ok(()),
            result => result.map_err(|e| self.error(op, &e).into()),
        }
    }

    /// Write once, or until everything is written.
    fn write(
        &self,
        op: &'static str,
        data: &[u8],
        timeout: Option<Dynamic>,
        engine_limit: usize,
        all: bool,
    ) -> RhaiResultOf<INT> {
        let config = &self.0.state.config;
        let limit = tighter(config.max_write_bytes, engine_limit);
        if data.len() > limit {
            let message = format!("one write can take at most {limit} bytes");
            return Err(NetError::resource_limit(op, self.0.peer.to_string(), message).into());
        }
        let deadline = deadline(timeout, config.write_timeout, op, self.0.peer)?;
        let socket = self.socket(op)?;
        let mut written = 0;
        while written < data.len() {
            written += retry(deadline, || (&*socket).write(&data[written..]))
                .and_then(|count| match count {
                    0 => Err(io::ErrorKind::WriteZero.into()),
                    count => Ok(count),
                })
                .map_err(|e| self.error(op, &e).with_partial_bytes(written))?;
            if !all {
                break;
            }
        }
        Ok(INT::try_from(written).unwrap_or(INT::MAX))
    }

    /// Read once, or until the peer has sent everything or a limit is reached.
    fn read(
        &self,
        op: &'static str,
        length: INT,
        timeout: Option<Dynamic>,
        engine_limit: usize,
        to_end: bool,
    ) -> RhaiResultOf<Vec<u8>> {
        let config = &self.0.state.config;
        let length = usize::try_from(length).map_err(|_| {
            let message = "the length must not be negative";
            NetError::invalid(op, self.0.peer.to_string(), message)
        })?;
        let deadline = deadline(timeout, config.read_timeout, op, self.0.peer)?;
        let socket = self.socket(op)?;
        let limit = length.min(tighter(config.max_read_bytes, engine_limit));
        let mut data = Vec::new();
        while data.len() < limit {
            let received = data.len();
            data.resize(limit.min(received + CHUNK), 0);
            let count = retry(deadline, || (&*socket).read(&mut data[received..]))
                .and_then(|count| match count {
                    // Closing ends the read like a peer that has sent everything.
                    0 if self.is_closed() => Err(closed()),
                    count => Ok(count),
                })
                .map_err(|e| self.error(op, &e).with_partial_bytes(received))?;
            data.truncate(received + count);
            if count == 0 || !to_end {
                break;
            }
        }
        // A script may keep many short reads, and the engine counts only their length.
        data.shrink_to_fit();
        Ok(data)
    }

    fn read_string(
        &self,
        op: &'static str,
        length: INT,
        timeout: Option<Dynamic>,
        engine_limit: usize,
        to_end: bool,
    ) -> RhaiResultOf<String> {
        let data = self.read(op, length, timeout, engine_limit, to_end)?;
        let text = String::from_utf8_lossy(&data).into_owned();
        // Replacing invalid UTF-8 makes the text longer.
        if engine_limit > 0 && text.len() > engine_limit {
            let message = format!("the text is longer than the engine's limit of {engine_limit}");
            return Err(
                NetError::resource_limit(op, self.0.peer.to_string(), message)
                    .with_partial_bytes(data.len())
                    .into(),
            );
        }
        Ok(text)
    }
}

/// Register a read or write with and without a time limit chosen by the script.
macro_rules! transfer {
    (
        $module:ident, $name:literal, $param:ident : $type:ty as $shown:literal,
        $result:ty as $shown_result:literal, $doc:literal,
        |$stream:ident, $timeout:ident, $ctx:ident| $call:expr
    ) => {
        let param = concat!(stringify!($param), ": ", $shown);
        let result = concat!("RhaiResultOf<", $shown_result, ">");
        method($name, &[$doc], &["stream: &mut NetStream", param, result]).set_into_module(
            $module,
            |ctx: NativeCallContext,
             $stream: &mut NetStream,
             $param: $type|
             -> RhaiResultOf<$result> {
                let ($timeout, $ctx) = (None, &ctx);
                $call
            },
        );
        method(
            $name,
            &[
                $doc,
                "/// This takes at most `seconds`, or less if the host allows less.",
            ],
            &["stream: &mut NetStream", param, "seconds: Dynamic", result],
        )
        .set_into_module(
            $module,
            |ctx: NativeCallContext,
             $stream: &mut NetStream,
             $param: $type,
             seconds: Dynamic|
             -> RhaiResultOf<$result> {
                let ($timeout, $ctx) = (Some(seconds), &ctx);
                $call
            },
        );
    };
}

pub(super) fn register(module: &mut Module) {
    module.set_custom_type::<NetStream>("NetStream");

    transfer!(
        module,
        "read_string",
        len: INT as "INT",
        String as "String",
        "/// Read once, up to `len` bytes, and return them as a string. Invalid UTF-8 is replaced with\n\
         /// U+FFFD. If `len` is positive, an empty string means that the peer has sent everything.",
        |s, timeout, ctx| s.read_string("read_string", len, timeout, max_string(ctx), false)
    );
    transfer!(
        module,
        "read_to_end_string",
        max: INT as "INT",
        String as "String",
        "/// Read until the peer has sent everything, but at most `max` bytes, and return them as a string.\n\
         /// Invalid UTF-8 is replaced with U+FFFD.",
        |s, timeout, ctx| s.read_string("read_to_end_string", max, timeout, max_string(ctx), true)
    );
    transfer!(
        module,
        "write_string",
        text: ImmutableString as "&str",
        INT as "INT",
        "/// Write a string once and return the number of bytes written, which may be fewer than given.",
        |s, timeout, ctx| s.write("write_string", text.as_bytes(), timeout, max_string(ctx), false)
    );
    transfer!(
        module,
        "write_all_string",
        text: ImmutableString as "&str",
        INT as "INT",
        "/// Write a whole string and return its length in bytes.",
        |s, timeout, ctx| s.write("write_all_string", text.as_bytes(), timeout, max_string(ctx), true)
    );

    #[cfg(not(feature = "no_index"))]
    {
        use rhai::Blob;

        transfer!(
            module,
            "read_blob",
            len: INT as "INT",
            Blob as "Blob",
            "/// Read once, up to `len` bytes, and return them as a BLOB. If `len` is positive, an empty\n\
             /// BLOB means that the peer has sent everything.",
            |s, timeout, ctx| s.read("read_blob", len, timeout, max_array(ctx), false)
        );
        transfer!(
            module,
            "read_to_end_blob",
            max: INT as "INT",
            Blob as "Blob",
            "/// Read until the peer has sent everything, but at most `max` bytes, and return them as a BLOB.",
            |s, timeout, ctx| s.read("read_to_end_blob", max, timeout, max_array(ctx), true)
        );
        transfer!(
            module,
            "write_blob",
            data: Blob as "Blob",
            INT as "INT",
            "/// Write a BLOB once and return the number of bytes written, which may be fewer than given.",
            |s, timeout, ctx| s.write("write_blob", &data, timeout, max_array(ctx), false)
        );
        transfer!(
            module,
            "write_all_blob",
            data: Blob as "Blob",
            INT as "INT",
            "/// Write a whole BLOB and return its length.",
            |s, timeout, ctx| s.write("write_all_blob", &data, timeout, max_array(ctx), true)
        );
    }

    method(
        "shutdown_read",
        &["/// Stop receiving. Sending is still possible."],
        &["stream: &mut NetStream", "RhaiResultOf<()>"],
    )
    .set_into_module(module, |stream: &mut NetStream| {
        stream.shutdown("shutdown_read", Shutdown::Read)
    });
    method(
        "shutdown_write",
        &["/// Stop sending, which tells the peer that it has got everything. Receiving is still possible."],
        &["stream: &mut NetStream", "RhaiResultOf<()>"],
    )
    .set_into_module(module, |stream: &mut NetStream| {
        stream.shutdown("shutdown_write", Shutdown::Write)
    });
    method(
        "close",
        &["/// Close the connection and all its copies."],
        &["stream: &mut NetStream"],
    )
    .set_into_module(module, |stream: &mut NetStream| stream.close());
    // The properties are functions as well, because `no_object` has no properties.
    for name in ["closed", "get$closed"] {
        method(
            name,
            &["/// Has the script closed the connection?"],
            &["stream: &mut NetStream", "bool"],
        )
        .set_into_module(module, |stream: &mut NetStream| stream.is_closed());
    }
    for name in ["peer_addr", "get$peer_addr"] {
        method(
            name,
            &["/// The address and port of the peer."],
            &["stream: &mut NetStream", "String"],
        )
        .set_into_module(module, |stream: &mut NetStream| stream.0.peer.to_string());
    }
}
