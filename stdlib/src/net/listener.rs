//! Shared TCP listener lifecycle and bounded accept.

use super::NetState;
use crate::limit::Slot;
use rhai::plugin::*;
use rhai::{EvalAltResult, Module};
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// A script-visible TCP listener. Clones share close state and quota ownership.
#[derive(Clone)]
pub struct NetListener(Arc<SharedListenerState>);

struct SharedListenerState {
    listener: Mutex<Option<(TcpListener, Slot)>>,
    state: Arc<NetState>,
    address: SocketAddr,
}

impl NetListener {
    fn close(&mut self) {
        let mut listener = self
            .0
            .listener
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        listener.take();
    }

    fn is_closed(&mut self) -> bool {
        self.0
            .listener
            .lock()
            .map(|listener| listener.is_none())
            .unwrap_or(true)
    }

    fn local_addr(&mut self) -> Result<String, Box<EvalAltResult>> {
        let listener = self
            .0
            .listener
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (listener, _) = listener.as_ref().ok_or_else(|| {
            net_io_error(
                "local_addr",
                self.0.address,
                io::ErrorKind::NotConnected,
                "listener is closed",
            )
        })?;
        listener
            .local_addr()
            .map(|address| address.to_string())
            .map_err(|error| {
                super::NetError::io("local_addr", self.0.address.to_string(), &error).into()
            })
    }

    fn accept(&mut self, timeout: rhai::Dynamic) -> Result<super::NetStream, Box<EvalAltResult>> {
        let timeout = super::script_timeout(
            timeout,
            self.0.state.config.accept_timeout,
            "accept",
            &self.0.address.to_string(),
        )?;
        let deadline = Instant::now().checked_add(timeout).ok_or_else(|| {
            super::NetError::invalid(
                "accept",
                self.0.address.to_string(),
                "accept timeout is not representable",
            )
        })?;
        let slot = self.0.state.reserve("accept", self.0.address.to_string())?;

        let mut backoff = super::Backoff::new();
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(net_io_error(
                    "accept",
                    self.0.address,
                    io::ErrorKind::TimedOut,
                    "accept deadline expired",
                ));
            }
            let outcome = {
                let listener = self
                    .0
                    .listener
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let (listener, _) = listener.as_ref().ok_or_else(|| {
                    net_io_error(
                        "accept",
                        self.0.address,
                        io::ErrorKind::NotConnected,
                        "listener is closed",
                    )
                })?;
                listener.accept()
            };
            match outcome {
                Ok((stream, _peer)) => {
                    if let Err(error) = stream
                        .set_nodelay(true)
                        .and_then(|()| stream.set_nonblocking(true))
                    {
                        return Err(super::NetError::io(
                            "accept",
                            self.0.address.to_string(),
                            &error,
                        )
                        .into());
                    }
                    return Ok(super::NetStream::new(stream, slot, self.0.state.clone()));
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    backoff.pause(remaining);
                }
                Err(error) => {
                    return Err(
                        super::NetError::io("accept", self.0.address.to_string(), &error).into(),
                    )
                }
            }
        }
    }
}

pub(super) fn listen(
    state: &Arc<NetState>,
    address: &str,
    port: rhai::INT,
) -> Result<NetListener, Box<EvalAltResult>> {
    let endpoint = super::granted_endpoint("listen", address, port, 0, &state.config.listen)?;
    let target = endpoint.to_string();
    let slot = state.reserve("listen", target.clone())?;
    let listener = match TcpListener::bind(endpoint) {
        Ok(listener) => listener,
        Err(error) => return Err(super::NetError::io("listen", target, &error).into()),
    };
    if let Err(error) = listener.set_nonblocking(true) {
        return Err(super::NetError::io("listen", target, &error).into());
    }
    let address = match listener.local_addr() {
        Ok(address) => address,
        Err(error) => return Err(super::NetError::io("listen", target, &error).into()),
    };
    Ok(NetListener(Arc::new(SharedListenerState {
        listener: Mutex::new(Some((listener, slot))),
        state: state.clone(),
        address,
    })))
}

fn net_io_error(
    op: &'static str,
    address: SocketAddr,
    kind: io::ErrorKind,
    message: &str,
) -> Box<EvalAltResult> {
    super::NetError::io(op, address.to_string(), &io::Error::new(kind, message)).into()
}

pub(super) fn register(module: &mut Module) {
    combine_with_exported_module!(module, "net_listener", net_listener_functions);
}

#[export_module]
mod net_listener_functions {
    /// Closes the listener for every clone of this handle.
    #[rhai_fn(name = "close")]
    pub fn close(listener: &mut super::NetListener) {
        listener.close();
    }

    /// Whether this listener and all its clones are closed.
    #[rhai_fn(name = "closed", get = "closed")]
    pub fn closed(listener: &mut super::NetListener) -> bool {
        listener.is_closed()
    }

    /// Returns the local TCP endpoint where this listener is bound, or raises NetError.
    #[rhai_fn(name = "local_addr", get = "local_addr", return_raw)]
    pub fn local_addr(
        listener: &mut super::NetListener,
    ) -> Result<String, Box<rhai::EvalAltResult>> {
        listener.local_addr()
    }

    /// Accepts one connection within a positive timeout in seconds, capped by the host accept deadline.
    /// Raises NetError when the deadline expires or the listener cannot accept a connection.
    #[rhai_fn(name = "accept", return_raw)]
    pub fn accept(
        listener: &mut super::NetListener,
        timeout: rhai::Dynamic,
    ) -> Result<super::super::NetStream, Box<rhai::EvalAltResult>> {
        listener.accept(timeout)
    }
}
