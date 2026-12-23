//! The listener that scripts get from `listen`.

use super::{closed, deadline, lock, retry, NetError, NetStream, State};
use crate::limit::Slot;
use crate::register::method;
use crate::RhaiResultOf;
use rhai::{Dynamic, Module};
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};

/// A TCP listener of a script. Clones share one socket, so closing one closes them all.
#[derive(Clone)]
pub struct NetListener(Arc<Inner>);

struct Inner {
    socket: Mutex<Option<(TcpListener, Slot)>>,
    address: SocketAddr,
    state: Arc<State>,
}

impl NetListener {
    pub(super) fn new(socket: TcpListener, slot: Slot, state: &Arc<State>) -> io::Result<Self> {
        socket.set_nonblocking(true)?;
        let address = socket.local_addr()?;
        Ok(Self(Arc::new(Inner {
            socket: Mutex::new(Some((socket, slot))),
            address,
            state: state.clone(),
        })))
    }

    fn accept(&self, timeout: Option<Dynamic>) -> Result<NetStream, NetError> {
        let Inner {
            socket,
            address,
            state,
        } = &*self.0;
        let deadline = deadline(timeout, state.config.accept_timeout, "accept", *address)?;
        let slot = state.reserve("accept", *address)?;
        let (stream, peer) = retry(deadline, || match &*lock(socket) {
            None => Err(closed()),
            Some((socket, _)) => socket.accept().map_err(|e| match e.kind() {
                // This peer has gone again. The next one may already be waiting.
                io::ErrorKind::ConnectionAborted | io::ErrorKind::ConnectionReset => {
                    io::ErrorKind::WouldBlock.into()
                }
                _ => e,
            }),
        })
        .map_err(|e| NetError::io("accept", address.to_string(), &e))?;
        NetStream::new(stream, peer, slot, state, "accept")
    }
}

pub(super) fn register(module: &mut Module) {
    module.set_custom_type::<NetListener>("NetListener");
    method(
        "accept",
        &["/// Wait for a connection, as long as the host allows, and return it."],
        &["listener: &mut NetListener", "RhaiResultOf<NetStream>"],
    )
    .set_into_module(
        module,
        |listener: &mut NetListener| -> RhaiResultOf<NetStream> { Ok(listener.accept(None)?) },
    );
    method(
        "accept",
        &["/// Wait up to `seconds` for a connection and return it. The host may allow less."],
        &[
            "listener: &mut NetListener",
            "seconds: Dynamic",
            "RhaiResultOf<NetStream>",
        ],
    )
    .set_into_module(
        module,
        |listener: &mut NetListener, seconds: Dynamic| -> RhaiResultOf<NetStream> {
            Ok(listener.accept(Some(seconds))?)
        },
    );
    method(
        "close",
        &["/// Close the listener and all its copies."],
        &["listener: &mut NetListener"],
    )
    .set_into_module(module, |listener: &mut NetListener| {
        lock(&listener.0.socket).take();
    });
    // The properties are functions as well, because `no_object` has no properties.
    for name in ["closed", "get$closed"] {
        method(
            name,
            &["/// Is the listener closed?"],
            &["listener: &mut NetListener", "bool"],
        )
        .set_into_module(module, |listener: &mut NetListener| {
            lock(&listener.0.socket).is_none()
        });
    }
    for name in ["local_addr", "get$local_addr"] {
        method(
            name,
            &["/// The address and port of the listener."],
            &["listener: &mut NetListener", "String"],
        )
        .set_into_module(module, |listener: &mut NetListener| {
            listener.0.address.to_string()
        });
    }
}
