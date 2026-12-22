//! Decides which origins and addresses a request may reach.

use crate::HttpError;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::NextTimeout;
use url::Url;

#[derive(Debug)]
struct Origin {
    scheme: String,
    host: String,
    port: u16,
    allow_private: bool,
}

/// The allow-list. Cloning shares it.
#[derive(Debug, Clone)]
pub struct Policy(Arc<Vec<Origin>>);

impl Policy {
    pub fn new(origins: &[(String, bool)]) -> Result<Self, HttpError> {
        origins
            .iter()
            .map(|(text, allow_private)| {
                let url = parse_url(text)?;
                if url.path() != "/" || url.query().is_some() || url.fragment().is_some() {
                    return Err(HttpError::invalid(
                        text,
                        "an allowed origin is a scheme, host and optional port",
                    ));
                }
                Ok(Origin {
                    scheme: url.scheme().into(),
                    host: url.host_str().unwrap_or_default().into(),
                    port: url.port_or_known_default().unwrap_or_default(),
                    allow_private: *allow_private,
                })
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|origins| Self(origins.into()))
    }

    /// `None` if the origin is not allowed, otherwise whether it may use non-public addresses.
    fn find(&self, scheme: &str, host: &str, port: u16) -> Option<bool> {
        self.0
            .iter()
            .filter(|o| o.scheme == scheme && o.host == host && o.port == port)
            .map(|o| o.allow_private)
            .reduce(|a, b| a || b)
    }

    pub fn check(&self, url: &Url) -> Result<(), HttpError> {
        let host = url.host_str().unwrap_or_default();
        let port = url.port_or_known_default().unwrap_or_default();
        match self.find(url.scheme(), host, port) {
            Some(_) => Ok(()),
            None => Err(HttpError::denied(
                display(url),
                "the host does not allow this origin",
            )),
        }
    }
}

/// Parse a URL into its normalized form, which is the only form that is checked and requested.
pub fn parse_url(text: &str) -> Result<Url, HttpError> {
    // The text is not repeated in the error, as it may contain credentials.
    let url = Url::parse(text).map_err(|e| HttpError::invalid("", format!("invalid URL: {e}")))?;
    check_url(&url)?;
    Ok(url)
}

pub fn check_url(url: &Url) -> Result<(), HttpError> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(HttpError::invalid("", "the URL must use http or https"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(HttpError::invalid(
            display(url),
            "the URL must not contain credentials; use an `Authorization` header",
        ));
    }
    Ok(())
}

/// The URL without credentials, query and fragment, for error messages.
pub fn display(url: &Url) -> String {
    format!("{}{}", url.origin().ascii_serialization(), url.path())
}

/// Resolver that drops non-public addresses.
///
/// The transport connects to the addresses returned here and does no lookup of its own, so a name
/// cannot change its address between the check and the connection.
#[derive(Debug)]
pub struct PolicyResolver(pub Policy);

impl Resolver for PolicyResolver {
    fn resolve(
        &self,
        uri: &Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let target = || format!("{}://{}", uri.scheme_str().unwrap_or_default(), host(uri));
        let denied = |message| ureq::Error::Other(HttpError::denied(target(), message).into());

        let scheme = uri.scheme_str().unwrap_or_default();
        let default_port = if scheme == "https" { 443 } else { 80 };
        let allow_private = self
            .0
            .find(scheme, host(uri), uri.port_u16().unwrap_or(default_port))
            .ok_or_else(|| denied("the host does not allow this origin"))?;

        let resolved = DefaultResolver::default().resolve(uri, config, timeout)?;
        if allow_private {
            return Ok(resolved);
        }
        let mut public = self.empty();
        for address in resolved.iter().filter(|a| is_public(a.ip())) {
            public.push(*address);
        }
        if public.is_empty() {
            return Err(denied(
                "the name or address is not public; the host must allow it as a private origin",
            ));
        }
        Ok(public)
    }
}

fn host(uri: &Uri) -> &str {
    uri.host().unwrap_or_default()
}

/// Whether an address is on the public internet.
///
/// Based on the IANA special-purpose address registries; `IpAddr::is_global` is not stable.
fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(a == 0 // this network
        || ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_documentation()
        || (a == 100 && b & 0xc0 == 64) // carrier-grade NAT
        || (a == 192 && b == 0 && c == 0) // protocol assignments
        || (a == 192 && b == 88 && c == 99) // 6to4 relays
        || (a == 198 && b & 0xfe == 18) // benchmarking
        || a >= 224) // multicast, reserved and broadcast
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    let embedded_v4 = || {
        let [.., a, b, c, d] = ip.octets();
        Ipv4Addr::new(a, b, c, d)
    };
    match s {
        // IPv4-mapped, and the well-known NAT64 prefix used on IPv6-only networks.
        [0, 0, 0, 0, 0, 0xffff, _, _] | [0x64, 0xff9b, 0, 0, 0, 0, _, _] => {
            is_public_v4(embedded_v4())
        }
        // Protocol assignments including Teredo, documentation, 6to4, documentation.
        [0x2001, b, ..] if b < 0x200 || b == 0xdb8 => false,
        [0x2002, ..] => false,
        [0x3fff, b, ..] if b < 0x1000 => false,
        // Only this block is assigned for global unicast.
        [a, ..] => a & 0xe000 == 0x2000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_public_addresses_are_recognized() {
        for ip in [
            "0.0.0.0",
            "10.1.2.3",
            "100.64.0.1",
            "127.0.0.1",
            "169.254.169.254",
            "172.31.255.255",
            "192.0.0.1",
            "192.0.2.1",
            "192.168.0.1",
            "198.19.0.1",
            "203.0.113.1",
            "224.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "::127.0.0.1",
            "::ffff:127.0.0.1",
            "64:ff9b::10.0.0.1",
            "64:ff9b:1::1",
            "2001::1",
            "2001:db8::1",
            "2002:7f00:1::",
            "3fff::1",
            "fd00:ec2::254",
            "fe80::1",
            "ff02::1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "1.1.1.1",
            "100.128.0.1",
            "172.32.0.1",
            "198.20.0.1",
            "::ffff:1.1.1.1",
            "64:ff9b::1.1.1.1",
            "2001:4860:4860::8888",
            "2606:4700:4700::1111",
        ] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
    }
}
