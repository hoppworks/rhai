use crate::HttpError;
use std::time::{Duration, Instant};

/// What scripts may reach, and the limits they cannot raise. The default allows no request at all.
#[derive(Debug, Clone)]
pub struct HttpConfig {
    /// Allowed origins; the flag tells whether they may resolve to non-public addresses.
    pub(crate) origins: Vec<(String, bool)>,
    pub(crate) root_certificates: Vec<Vec<u8>>,
    pub(crate) timeout: Duration,
    pub(crate) max_response_bytes: u64,
    pub(crate) max_redirects: u32,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            origins: Vec::new(),
            root_certificates: Vec::new(),
            timeout: Duration::from_secs(30),
            max_response_bytes: 10 * 1024 * 1024,
            max_redirects: 5,
        }
    }
}

impl HttpConfig {
    /// Allow HTTPS requests to exactly this host on port 443. Subdomains are not included.
    #[must_use]
    pub fn allow_host(self, host: &str) -> Self {
        self.allow_origin(&format!("https://{host}"))
    }

    /// Allow requests to exactly this scheme, host and port, such as `https://example.com:8443`.
    ///
    /// An `http://` origin allows unencrypted requests.
    #[must_use]
    pub fn allow_origin(mut self, origin: &str) -> Self {
        self.origins.push((origin.into(), false));
        self
    }

    /// Like [`allow_origin`][Self::allow_origin], and also allow the host to be, or resolve to, a
    /// loopback, private, link-local or other non-public address.
    #[must_use]
    pub fn allow_private_origin(mut self, origin: &str) -> Self {
        self.origins.push((origin.into(), true));
        self
    }

    /// Trust the certificates in this PEM text as roots, in addition to Mozilla's list.
    #[must_use]
    pub fn add_root_certificates(mut self, pem: impl Into<Vec<u8>>) -> Self {
        self.root_certificates.push(pem.into());
        self
    }

    /// Set the time limit for a whole request: name lookup, connection, redirects and body.
    ///
    /// Scripts can ask for less, never for more. The default is 30 seconds.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Set the largest response body in bytes. A larger one raises an error. The default is 10 MiB.
    #[must_use]
    pub fn max_response_bytes(mut self, limit: u64) -> Self {
        self.max_response_bytes = limit;
        self
    }

    /// Set how many redirects one request may follow. The default is 5.
    ///
    /// With 0, scripts receive the redirect response itself.
    #[must_use]
    pub fn max_redirects(mut self, limit: u32) -> Self {
        self.max_redirects = limit;
        self
    }

    pub(crate) fn check_limits(&self) -> Result<(), HttpError> {
        if self.timeout.is_zero() || Instant::now().checked_add(self.timeout).is_none() {
            return Err(HttpError::invalid(
                "",
                "`timeout` must be positive and representable",
            ));
        }
        Ok(())
    }
}
