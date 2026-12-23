//! Lets scripts use the TCP endpoints that the host allows.

mod config;
mod error;
mod listener;
mod stream;

pub use config::NetConfig;
pub use error::NetError;
pub use listener::NetListener;
pub use stream::NetStream;

use crate::limit::{shorten, Slot, Slots};
use crate::register::reg;
use crate::RhaiResultOf;
use rhai::packages::Package;
use rhai::{Dynamic, Module, Shared, INT};
use std::io;
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Gives scripts access to TCP connections.
///
/// It is created from a [`NetConfig`], so there is no `Default`.
///
/// ```
/// use rhai::packages::Package;
/// use rhai_stdlib::{NetConfig, NetPackage};
///
/// let config = NetConfig::default().allow_connect("127.0.0.1:7000".parse()?);
///
/// let mut engine = rhai::Engine::new();
/// NetPackage::new(&config)?.register_into_engine(&mut engine);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone)]
pub struct NetPackage(Shared<Module>);

impl NetPackage {
    /// Create the package with what `config` allows.
    ///
    /// Fails when a time limit or a byte limit is invalid.
    pub fn new(config: &NetConfig) -> Result<Self, NetError> {
        config.validate()?;
        let mut module = Module::new();
        register(&mut module, config);
        module.build_index();
        Ok(Self(module.into()))
    }
}

impl Package for NetPackage {
    /// Does nothing, because the functions need the configuration. [`NetPackage::new`] adds them.
    fn init(_module: &mut Module) {}

    #[inline(always)]
    fn as_shared_module(&self) -> Shared<Module> {
        self.0.clone()
    }
}

/// State shared by every function and handle of one package instance.
struct State {
    config: NetConfig,
    handles: Slots,
}

impl State {
    /// Take a place among the open streams and listeners.
    fn reserve(&self, op: &'static str, target: SocketAddr) -> Result<Slot, NetError> {
        let max = self.config.max_handles;
        self.handles.reserve(max).ok_or_else(|| {
            let message = format!("{max} streams and listeners are already open");
            NetError::resource_limit(op, target.to_string(), message)
        })
    }
}

fn register(module: &mut Module, config: &NetConfig) {
    let state = Arc::new(State {
        config: config.clone(),
        handles: Slots::default(),
    });
    NetError::register(module);
    stream::register(module);
    listener::register(module);

    let st = state.clone();
    reg(
        "connect",
        &[
            "/// Connect to a numeric IP address and port that the host allows.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// let stream = connect(\"127.0.0.1\", 7000);",
            "/// ```",
        ],
        &["address: &str", "port: INT", "RhaiResultOf<NetStream>"],
    )
    .set_into_module(
        module,
        move |address: &str, port: INT| -> RhaiResultOf<NetStream> {
            let endpoint = granted("connect", address, port, &st.config.connect)?;
            let slot = st.reserve("connect", endpoint)?;
            let socket = TcpStream::connect_timeout(&endpoint, st.config.connect_timeout)
                .map_err(|e| NetError::io("connect", endpoint.to_string(), &e))?;
            Ok(NetStream::new(socket, endpoint, slot, &st, "connect")?)
        },
    );

    reg(
        "listen",
        &[
            "/// Listen on a numeric IP address and port that the host allows. Port 0 lets the operating",
            "/// system select a port, which `local_addr` then shows.",
            "///",
            "/// # Example",
            "///",
            "/// ```rhai",
            "/// let listener = listen(\"127.0.0.1\", 0);",
            "/// print(listener.local_addr);",
            "/// ```",
        ],
        &["address: &str", "port: INT", "RhaiResultOf<NetListener>"],
    )
    .set_into_module(module, move |address: &str, port: INT| -> RhaiResultOf<NetListener> {
        let endpoint = granted("listen", address, port, &state.config.listen)?;
        let slot = state.reserve("listen", endpoint)?;
        TcpListener::bind(endpoint)
            .and_then(|socket| NetListener::new(socket, slot, &state))
            .map_err(|e| NetError::io("listen", endpoint.to_string(), &e).into())
    });
}

/// Turn a script's address and port into an endpoint, if the host allows it.
fn granted(
    op: &'static str,
    address: &str,
    port: INT,
    grants: &[SocketAddr],
) -> Result<SocketAddr, NetError> {
    let invalid = |message| NetError::invalid(op, format!("{}:{port}", shorten(address)), message);
    let ip: IpAddr = address
        .parse()
        .map_err(|_| invalid("the address must be a numeric IPv4 or IPv6 address"))?;
    let port = u16::try_from(port).map_err(|_| invalid("the port must be between 0 and 65535"))?;
    // The grant itself also has the scope that a link-local IPv6 address needs.
    let grant = grants
        .iter()
        .find(|grant| grant.ip() == ip && grant.port() == port);
    grant.copied().ok_or_else(|| {
        let endpoint = SocketAddr::new(ip, port).to_string();
        NetError::denied(op, endpoint, "the host does not allow this endpoint")
    })
}

/// The end of an operation that may take `host_limit`, or less if the script says so.
fn deadline(
    timeout: Option<Dynamic>,
    host_limit: Duration,
    op: &'static str,
    target: SocketAddr,
) -> Result<Instant, NetError> {
    let limit = match timeout {
        None => host_limit,
        Some(value) => {
            let seconds = value.as_int().map(|n| n as f64);
            #[cfg(not(feature = "no_float"))]
            let seconds = seconds.or_else(|_| value.as_float().map(|n| n as f64));
            seconds
                .ok()
                .and_then(|n| Duration::try_from_secs_f64(n).ok())
                .filter(|timeout| !timeout.is_zero())
                .ok_or_else(|| {
                    let message = "the timeout must be a positive number of seconds";
                    NetError::invalid(op, target.to_string(), message)
                })?
                .min(host_limit)
        }
    };
    let now = Instant::now();
    Ok(now.checked_add(limit).unwrap_or(now))
}

/// Repeat an operation on a non-blocking socket until it is done or the deadline has passed.
///
/// The pauses start short, so that a quick peer is answered quickly, and grow, so that a slow one
/// costs little.
fn retry<T>(deadline: Instant, mut attempt: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut pause = Duration::from_micros(10);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the time limit has passed",
            ));
        }
        match attempt() {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(pause.min(remaining));
                pause = (pause * 2).min(Duration::from_millis(2));
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            result => return result,
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn closed() -> io::Error {
    io::Error::new(io::ErrorKind::NotConnected, "it is closed")
}
