//! The connection that scripts get from `connect` and `accept`.

use super::{closed, deadline, retry, NetError, State};
#[cfg(not(feature = "no_index"))]
use crate::limit::max_array;
use crate::limit::{lock, max_string, Slot};
use crate::{into_text, RhaiResultOf};
use rhai::plugin::*;
#[cfg(not(feature = "no_index"))]
use rhai::Blob;
use rhai::{Dynamic, Module, NativeCallContext, INT};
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
        let limit = config.max_write_bytes.min(engine_limit);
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
        let limit = length.min(config.max_read_bytes).min(engine_limit);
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
        // Replacing the characters that both ends of this read may cut in two takes up to 8 bytes
        // more.
        let read_limit = engine_limit.saturating_sub(8).max(1);
        let data = self.read(op, length, timeout, read_limit, to_end)?;
        let received = data.len();
        let text = into_text(data);
        // Replacing invalid UTF-8 makes the text longer.
        if text.len() > engine_limit {
            let message = format!("the text is longer than the engine's limit of {engine_limit}");
            return Err(
                NetError::resource_limit(op, self.0.peer.to_string(), message)
                    .with_partial_bytes(received)
                    .into(),
            );
        }
        Ok(text)
    }
}

pub(super) fn register(module: &mut Module) {
    module.set_custom_type::<NetStream>("NetStream");
    combine_with_exported_module!(module, "net_stream", functions);
    #[cfg(not(feature = "no_index"))]
    combine_with_exported_module!(module, "net_stream_blob", blob_functions);
}

// The properties are functions as well, because `no_object` has no properties.
#[export_module]
mod functions {
    /// Read once, up to `len` bytes, and return them as a string. Invalid UTF-8 is replaced with
    /// U+FFFD. If `len` is positive, an empty string means that the peer has sent everything.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn read_string(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        len: INT,
    ) -> RhaiResultOf<String> {
        stream.read_string("read_string", len, None, max_string(&ctx), false)
    }
    /// Read once, up to `len` bytes, and return them as a string. Invalid UTF-8 is replaced with
    /// U+FFFD. If `len` is positive, an empty string means that the peer has sent everything.
    /// This takes at most `seconds`, or less if the host allows less.
    #[rhai_fn(global, volatile, pure, return_raw, name = "read_string")]
    pub fn read_string_within(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        len: INT,
        seconds: Dynamic,
    ) -> RhaiResultOf<String> {
        stream.read_string("read_string", len, Some(seconds), max_string(&ctx), false)
    }
    /// Read until the peer has sent everything, but at most `max` bytes, and return them as a
    /// string. Invalid UTF-8 is replaced with U+FFFD.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn read_to_end_string(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        max: INT,
    ) -> RhaiResultOf<String> {
        stream.read_string("read_to_end_string", max, None, max_string(&ctx), true)
    }
    /// Read until the peer has sent everything, but at most `max` bytes, and return them as a
    /// string. Invalid UTF-8 is replaced with U+FFFD.
    /// This takes at most `seconds`, or less if the host allows less.
    #[rhai_fn(global, volatile, pure, return_raw, name = "read_to_end_string")]
    pub fn read_to_end_string_within(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        max: INT,
        seconds: Dynamic,
    ) -> RhaiResultOf<String> {
        stream.read_string(
            "read_to_end_string",
            max,
            Some(seconds),
            max_string(&ctx),
            true,
        )
    }
    /// Write a string once and return the number of bytes written, which may be fewer than given.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn write_string(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        text: &str,
    ) -> RhaiResultOf<INT> {
        stream.write(
            "write_string",
            text.as_bytes(),
            None,
            max_string(&ctx),
            false,
        )
    }
    /// Write a string once and return the number of bytes written, which may be fewer than given.
    /// This takes at most `seconds`, or less if the host allows less.
    #[rhai_fn(global, volatile, pure, return_raw, name = "write_string")]
    pub fn write_string_within(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        text: &str,
        seconds: Dynamic,
    ) -> RhaiResultOf<INT> {
        stream.write(
            "write_string",
            text.as_bytes(),
            Some(seconds),
            max_string(&ctx),
            false,
        )
    }
    /// Write a whole string and return its length in bytes.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn write_all_string(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        text: &str,
    ) -> RhaiResultOf<INT> {
        stream.write(
            "write_all_string",
            text.as_bytes(),
            None,
            max_string(&ctx),
            true,
        )
    }
    /// Write a whole string and return its length in bytes.
    /// This takes at most `seconds`, or less if the host allows less.
    #[rhai_fn(global, volatile, pure, return_raw, name = "write_all_string")]
    pub fn write_all_string_within(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        text: &str,
        seconds: Dynamic,
    ) -> RhaiResultOf<INT> {
        stream.write(
            "write_all_string",
            text.as_bytes(),
            Some(seconds),
            max_string(&ctx),
            true,
        )
    }
    /// Stop receiving. Sending is still possible.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn shutdown_read(stream: &mut NetStream) -> RhaiResultOf<()> {
        stream.shutdown("shutdown_read", Shutdown::Read)
    }
    /// Stop sending, which tells the peer that it has got everything. Receiving is still possible.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn shutdown_write(stream: &mut NetStream) -> RhaiResultOf<()> {
        stream.shutdown("shutdown_write", Shutdown::Write)
    }
    /// Close the connection and all its copies.
    #[rhai_fn(global, volatile, pure)]
    pub fn close(stream: &mut NetStream) {
        stream.close();
    }
    /// Has the script closed the connection?
    #[rhai_fn(global, volatile, pure, name = "closed", get = "closed")]
    pub fn closed(stream: &mut NetStream) -> bool {
        stream.is_closed()
    }
    /// The address and port of the peer.
    #[rhai_fn(global, volatile, pure, name = "peer_addr", get = "peer_addr")]
    pub fn peer_addr(stream: &mut NetStream) -> String {
        stream.0.peer.to_string()
    }
}

#[cfg(not(feature = "no_index"))]
#[export_module]
mod blob_functions {
    /// Read once, up to `len` bytes, and return them as a BLOB. If `len` is positive, an empty
    /// BLOB means that the peer has sent everything.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn read_blob(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        len: INT,
    ) -> RhaiResultOf<Blob> {
        stream.read("read_blob", len, None, max_array(&ctx), false)
    }
    /// Read once, up to `len` bytes, and return them as a BLOB. If `len` is positive, an empty
    /// BLOB means that the peer has sent everything.
    /// This takes at most `seconds`, or less if the host allows less.
    #[rhai_fn(global, volatile, pure, return_raw, name = "read_blob")]
    pub fn read_blob_within(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        len: INT,
        seconds: Dynamic,
    ) -> RhaiResultOf<Blob> {
        stream.read("read_blob", len, Some(seconds), max_array(&ctx), false)
    }
    /// Read until the peer has sent everything, but at most `max` bytes, and return them as a
    /// BLOB.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn read_to_end_blob(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        max: INT,
    ) -> RhaiResultOf<Blob> {
        stream.read("read_to_end_blob", max, None, max_array(&ctx), true)
    }
    /// Read until the peer has sent everything, but at most `max` bytes, and return them as a
    /// BLOB.
    /// This takes at most `seconds`, or less if the host allows less.
    #[rhai_fn(global, volatile, pure, return_raw, name = "read_to_end_blob")]
    pub fn read_to_end_blob_within(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        max: INT,
        seconds: Dynamic,
    ) -> RhaiResultOf<Blob> {
        stream.read(
            "read_to_end_blob",
            max,
            Some(seconds),
            max_array(&ctx),
            true,
        )
    }
    /// Write a BLOB once and return the number of bytes written, which may be fewer than given.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn write_blob(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        data: Blob,
    ) -> RhaiResultOf<INT> {
        stream.write("write_blob", &data, None, max_array(&ctx), false)
    }
    /// Write a BLOB once and return the number of bytes written, which may be fewer than given.
    /// This takes at most `seconds`, or less if the host allows less.
    #[rhai_fn(global, volatile, pure, return_raw, name = "write_blob")]
    pub fn write_blob_within(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        data: Blob,
        seconds: Dynamic,
    ) -> RhaiResultOf<INT> {
        stream.write("write_blob", &data, Some(seconds), max_array(&ctx), false)
    }
    /// Write a whole BLOB and return its length.
    #[rhai_fn(global, volatile, pure, return_raw)]
    pub fn write_all_blob(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        data: Blob,
    ) -> RhaiResultOf<INT> {
        stream.write("write_all_blob", &data, None, max_array(&ctx), true)
    }
    /// Write a whole BLOB and return its length.
    /// This takes at most `seconds`, or less if the host allows less.
    #[rhai_fn(global, volatile, pure, return_raw, name = "write_all_blob")]
    pub fn write_all_blob_within(
        ctx: NativeCallContext,
        stream: &mut NetStream,
        data: Blob,
        seconds: Dynamic,
    ) -> RhaiResultOf<INT> {
        stream.write(
            "write_all_blob",
            &data,
            Some(seconds),
            max_array(&ctx),
            true,
        )
    }
}
