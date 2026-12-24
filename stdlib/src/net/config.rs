//! What the host allows its scripts.

use super::NetError;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

/// Which TCP endpoints scripts may use, and how long and how much at a time.
///
/// The default grants nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetConfig {
    pub(crate) connect: Vec<SocketAddr>,
    pub(crate) listen: Vec<SocketAddr>,
    pub(crate) connect_timeout: Duration,
    pub(crate) accept_timeout: Duration,
    pub(crate) read_timeout: Duration,
    pub(crate) write_timeout: Duration,
    pub(crate) max_read_bytes: usize,
    pub(crate) max_write_bytes: usize,
    pub(crate) max_handles: usize,
}

impl Default for NetConfig {
    fn default() -> Self {
        Self {
            connect: Vec::new(),
            listen: Vec::new(),
            connect_timeout: Duration::from_secs(5),
            accept_timeout: Duration::from_secs(5),
            read_timeout: Duration::from_secs(5),
            write_timeout: Duration::from_secs(5),
            max_read_bytes: 1024 * 1024,
            max_write_bytes: 1024 * 1024,
            max_handles: 64,
        }
    }
}

impl NetConfig {
    /// Allow connections to exactly this address and port.
    #[must_use]
    pub fn allow_connect(mut self, endpoint: SocketAddr) -> Self {
        self.connect.push(endpoint);
        self
    }

    /// Allow listening on exactly this address and port. Port 0 allows a port that the operating
    /// system selects, and only that.
    #[must_use]
    pub fn allow_listen(mut self, endpoint: SocketAddr) -> Self {
        self.listen.push(endpoint);
        self
    }

    /// Longest time that `connect` may take. The default is 5 seconds.
    #[must_use]
    pub const fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// Longest time that `accept` may wait. Scripts can shorten it. The default is 5 seconds.
    #[must_use]
    pub const fn accept_timeout(mut self, timeout: Duration) -> Self {
        self.accept_timeout = timeout;
        self
    }

    /// Longest time that one read may take. Scripts can shorten it. The default is 5 seconds.
    #[must_use]
    pub const fn read_timeout(mut self, timeout: Duration) -> Self {
        self.read_timeout = timeout;
        self
    }

    /// Longest time that one write may take. Scripts can shorten it. The default is 5 seconds.
    #[must_use]
    pub const fn write_timeout(mut self, timeout: Duration) -> Self {
        self.write_timeout = timeout;
        self
    }

    /// Maximum number of bytes one read may take from the connection. The default is 1 MiB. The
    /// engine's limit for strings or arrays may lower it further.
    #[must_use]
    pub const fn max_read_bytes(mut self, bytes: usize) -> Self {
        self.max_read_bytes = bytes;
        self
    }

    /// Maximum number of bytes one write may take. The default is 1 MiB. The engine's limit for
    /// strings or arrays may lower it further.
    #[must_use]
    pub const fn max_write_bytes(mut self, bytes: usize) -> Self {
        self.max_write_bytes = bytes;
        self
    }

    /// Maximum number of streams and listeners that scripts may keep open at the same time, counted
    /// for all engines that share the package. The default is 64.
    #[must_use]
    pub const fn max_handles(mut self, handles: usize) -> Self {
        self.max_handles = handles;
        self
    }

    /// Reject limits that cannot be applied as given.
    pub(crate) fn validate(&self) -> Result<(), NetError> {
        let invalid = |name, problem| Err(NetError::invalid("use setting", name, problem));
        for (name, timeout) in [
            ("connect_timeout", self.connect_timeout),
            ("accept_timeout", self.accept_timeout),
            ("read_timeout", self.read_timeout),
            ("write_timeout", self.write_timeout),
        ] {
            if timeout.is_zero() || Instant::now().checked_add(timeout).is_none() {
                return invalid(
                    name,
                    "it must be positive and within the range of the clock",
                );
            }
        }
        for (name, bytes) in [
            ("max_read_bytes", self.max_read_bytes),
            ("max_write_bytes", self.max_write_bytes),
        ] {
            if bytes == 0 {
                return invalid(name, "it must be positive");
            }
        }
        Ok(())
    }
}
