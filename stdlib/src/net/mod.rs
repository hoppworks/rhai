//! Lets scripts use the TCP endpoints that the host allows.

mod config;
mod error;
mod listener;
mod stream;

pub use config::NetConfig;
pub use error::NetError;
pub use listener::NetListener;
pub use stream::NetStream;

pub(crate) const MAX_READ_BYTES: usize = 1024 * 1024;
pub(crate) const MAX_WRITE_BYTES: usize = 1024 * 1024;

use crate::limit::{Slot, Slots};
use crate::register::reg;
use rhai::packages::Package;
use rhai::{Dynamic, Module, Shared};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

/// Read a script's time limit in seconds. It can shorten the host's limit but not extend it.
fn script_timeout(
    value: Dynamic,
    host_limit: Duration,
    op: &'static str,
    target: &str,
) -> Result<Duration, NetError> {
    let seconds = value.as_int().map(|n| n as f64);
    #[cfg(not(feature = "no_float"))]
    let seconds = seconds.or_else(|_| value.as_float().map(|n| n as f64));

    seconds
        .ok()
        .and_then(|n| Duration::try_from_secs_f64(n).ok())
        .filter(|timeout| !timeout.is_zero())
        .map(|timeout| timeout.min(host_limit))
        .ok_or_else(|| {
            NetError::invalid(op, target, "timeout must be a positive number of seconds")
        })
}

/// Host policy for outgoing TCP connections.
pub(crate) struct NetState {
    config: NetConfig,
    open_handles: Slots,
}

impl NetState {
    /// Take a place among the open streams and listeners.
    fn reserve(&self, op: &'static str, target: String) -> Result<Slot, NetError> {
        self.open_handles
            .reserve(self.config.max_handles)
            .ok_or_else(|| NetError::resource_limit(op, target, "host TCP handle limit is reached"))
    }
}

/// Gives scripts access to the TCP endpoints that the host grants.
///
/// [`docs/net.md`](https://github.com/hoppworks/rhai/blob/main/stdlib/docs/net.md) describes the
/// script functions and their limits.
///
/// ```
/// use rhai::packages::Package;
/// use rhai_stdlib::{NetConfig, NetPackage};
///
/// let config = NetConfig::default().allow_connect("127.0.0.1:7000".parse()?);
///
/// let mut engine = rhai::Engine::new();
/// NetPackage::new(config)?.register_into_engine(&mut engine);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone)]
pub struct NetPackage(Shared<Module>);

impl NetPackage {
    /// Create the package with what `config` grants.
    ///
    /// Fails when a limit is outside its range.
    pub fn new(config: NetConfig) -> Result<Self, NetError> {
        for (op, name, timeout) in [
            (
                "configure connect timeout",
                "connect",
                config.connect_timeout,
            ),
            ("configure accept timeout", "accept", config.accept_timeout),
            ("configure read timeout", "read", config.read_timeout),
            ("configure write timeout", "write", config.write_timeout),
        ] {
            if timeout.is_zero() || std::time::Instant::now().checked_add(timeout).is_none() {
                return Err(NetError::invalid(
                    op,
                    format!("{timeout:?}"),
                    format!("{name} timeout must be finite, positive, and representable"),
                ));
            }
        }
        if config.max_read_bytes == 0 || config.max_read_bytes > MAX_READ_BYTES {
            return Err(NetError::invalid(
                "configure read limit",
                config.max_read_bytes.to_string(),
                "read limit must be between 1 and 1048576 bytes",
            ));
        }
        if config.max_write_bytes == 0 || config.max_write_bytes > MAX_WRITE_BYTES {
            return Err(NetError::invalid(
                "configure write limit",
                config.max_write_bytes.to_string(),
                "write limit must be between 1 and 1048576 bytes",
            ));
        }
        if config.max_handles == 0 || config.max_handles > 64 {
            return Err(NetError::invalid(
                "configure handle limit",
                config.max_handles.to_string(),
                "handle limit must be between 1 and 64",
            ));
        }

        let state = Arc::new(NetState {
            config,
            open_handles: Slots::default(),
        });
        let mut module = Module::new();
        NetError::register(&mut module);
        module.set_custom_type::<NetStream>("NetStream");
        module.set_custom_type::<NetListener>("NetListener");
        stream::register(&mut module);
        listener::register(&mut module);

        let st = state.clone();
        let registration = reg(
            "connect",
            &[
                "/// Connect to a host-granted numeric IP address and port from 1 through 65535.",
                "/// The host connect deadline bounds the attempt. Raises NetError for invalid input, denied grants, resource limits, or I/O failures.",
            ],
        );
        #[cfg(feature = "metadata")]
        let registration =
            registration.with_params_info(["address: &str", "port: rhai::INT", "NetStream"]);
        registration.set_into_module(&mut module, move |address: &str, port: rhai::INT| {
            connect(&st, address, port)
        });

        let st = state.clone();
        let registration = reg(
            "listen",
            &[
                "/// Listen on a host-granted numeric IP address and port from 0 through 65535.",
                "/// Port 0 requests an ephemeral port; inspect the bound endpoint with local_addr. Raises NetError for invalid input, denied grants, resource limits, or I/O failures.",
            ],
        );
        #[cfg(feature = "metadata")]
        let registration =
            registration.with_params_info(["address: &str", "port: rhai::INT", "NetListener"]);
        registration.set_into_module(&mut module, move |address: &str, port: rhai::INT| {
            listener::listen(&st, address, port)
        });

        module.build_index();
        Ok(Self(module.into()))
    }
}

impl Package for NetPackage {
    fn init(_module: &mut Module) {}

    #[inline(always)]
    fn as_shared_module(&self) -> Shared<Module> {
        self.0.clone()
    }
}

/// Turn a script's address and port into an endpoint, if the host grants it.
fn granted_endpoint(
    op: &'static str,
    address: &str,
    port: rhai::INT,
    lowest_port: rhai::INT,
    grants: &[SocketAddr],
) -> Result<SocketAddr, NetError> {
    let target = format!("{address}:{port}");
    let ip: IpAddr = address.parse().map_err(|_| {
        NetError::invalid(
            op,
            target.clone(),
            "address must be a numeric IPv4 or IPv6 address",
        )
    })?;
    if !(lowest_port..=u16::MAX as rhai::INT).contains(&port) {
        return Err(NetError::invalid(
            op,
            target,
            format!("port must be between {lowest_port} and 65535"),
        ));
    }
    let endpoint = SocketAddr::new(ip, port as u16);
    if !grants.contains(&endpoint) {
        return Err(NetError::denied(
            op,
            endpoint.to_string(),
            "host policy does not grant this endpoint",
        ));
    }
    Ok(endpoint)
}

fn connect(
    state: &Arc<NetState>,
    address: &str,
    port: rhai::INT,
) -> Result<NetStream, Box<rhai::EvalAltResult>> {
    let endpoint = granted_endpoint("connect", address, port, 1, &state.config.connect)?;
    let target = endpoint.to_string();
    let slot = state.reserve("connect", target.clone())?;
    let socket = match TcpStream::connect_timeout(&endpoint, state.config.connect_timeout) {
        Ok(socket) => socket,
        Err(error) => return Err(NetError::io("connect", target, &error).into()),
    };
    // Send small writes at once instead of holding them back until the peer acknowledges.
    if let Err(error) = socket
        .set_nodelay(true)
        .and_then(|()| socket.set_nonblocking(true))
    {
        return Err(NetError::io("connect", target, &error).into());
    }
    Ok(NetStream::new(socket, slot, state.clone()))
}

/// Pauses between attempts on a non-blocking socket. They start short, so that a quick peer is
/// answered quickly, and grow, so that a slow one costs little.
pub(crate) struct Backoff(Duration);

impl Backoff {
    pub(crate) const fn new() -> Self {
        Self(Duration::from_micros(10))
    }
    pub(crate) fn pause(&mut self, remaining: Duration) {
        std::thread::sleep(remaining.min(self.0));
        self.0 = (self.0 * 2).min(Duration::from_millis(2));
    }
}
