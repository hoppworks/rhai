//! Runs requests and follows redirects under the host's policy.

use crate::policy::{check_url, display, parse_url, Policy, PolicyResolver};
use crate::{HttpConfig, HttpError};
use rhai::{Blob, Dynamic, ImmutableString, Map};
use std::io::Read;
use std::time::{Duration, Instant};
use ureq::http::header::{self, HeaderMap, HeaderName, HeaderValue};
use ureq::http::{Method, Request, Response, StatusCode};
use ureq::tls::{parse_pem, Certificate, PemItem, RootCerts, TlsConfig};
use ureq::unversioned::transport::DefaultConnector;
use ureq::{Agent, Body};
use url::Url;

/// Headers that describe the connection or the message framing. `Host` could reach another site
/// behind the same server than the one the host allowed.
const RESERVED_HEADERS: [HeaderName; 11] = [
    header::CONNECTION,
    header::CONTENT_LENGTH,
    header::EXPECT,
    header::HOST,
    header::PROXY_AUTHORIZATION,
    HeaderName::from_static("proxy-connection"),
    HeaderName::from_static("keep-alive"),
    header::TE,
    header::TRAILER,
    header::TRANSFER_ENCODING,
    header::UPGRADE,
];

/// The only script headers that are kept when a redirect leads to another origin. Any other header
/// could hold a credential.
const CROSS_ORIGIN_HEADERS: [HeaderName; 4] = [
    header::ACCEPT,
    header::ACCEPT_LANGUAGE,
    header::CONTENT_TYPE,
    header::USER_AGENT,
];

#[derive(Default)]
pub struct RequestOptions {
    headers: HeaderMap,
    body: Option<Vec<u8>>,
    timeout: Option<Duration>,
    pub as_blob: bool,
}

impl RequestOptions {
    pub fn parse(options: Map) -> Result<Self, HttpError> {
        let mut result = Self::default();
        for (name, value) in options {
            match name.as_str() {
                "headers" => result.headers = parse_headers(value)?,
                "body" => result.body = Some(parse_body(value)?),
                // `()` means the host's limit.
                "timeout" if value.is_unit() => (),
                "timeout" => result.timeout = Some(parse_timeout(&value)?),
                "as_blob" => {
                    result.as_blob = value.as_bool().map_err(|t| wrong_type(&name, "bool", t))?;
                }
                _ => {
                    return Err(HttpError::invalid("", format!("unknown option `{name}`")));
                }
            }
        }
        Ok(result)
    }
}

fn wrong_type(option: &str, expected: &str, actual: &str) -> HttpError {
    HttpError::invalid(
        "",
        format!("option `{option}` must be {expected}, not {actual}"),
    )
}

fn parse_headers(value: Dynamic) -> Result<HeaderMap, HttpError> {
    let type_name = value.type_name();
    let map = value
        .try_cast::<Map>()
        .ok_or_else(|| wrong_type("headers", "an object map", type_name))?;
    let mut headers = HeaderMap::new();
    for (name, value) in map {
        let text = value
            .into_immutable_string()
            .map_err(|t| wrong_type(&format!("headers.{name}"), "a string", t))?;
        let invalid = || HttpError::invalid("", format!("invalid header `{name}`"));
        let header = HeaderName::from_bytes(name.as_bytes()).map_err(|_| invalid())?;
        if RESERVED_HEADERS.contains(&header) {
            return Err(HttpError::denied(
                "",
                format!("scripts cannot set the header `{header}`"),
            ));
        }
        let text = HeaderValue::from_str(&text).map_err(|_| invalid())?;
        headers.insert(header, text);
    }
    Ok(headers)
}

fn parse_body(value: Dynamic) -> Result<Vec<u8>, HttpError> {
    let type_name = value.type_name();
    if value.is_blob() {
        return Ok(value.cast::<Blob>());
    }
    value
        .try_cast::<ImmutableString>()
        .map(|text| text.as_bytes().to_vec())
        .ok_or_else(|| wrong_type("body", "a string or blob", type_name))
}

// `FLOAT` is `f32` when `rhai` is built with `f32_float`.
#[allow(clippy::unnecessary_cast)]
fn parse_timeout(value: &Dynamic) -> Result<Duration, HttpError> {
    let seconds = value
        .as_int()
        .map(|n| n as f64)
        .or_else(|_| value.as_float().map(|n| n as f64))
        .map_err(|t| wrong_type("timeout", "a number of seconds", t))?;
    if seconds.is_nan() || seconds <= 0.0 {
        return Err(HttpError::invalid("", "`timeout` must be positive"));
    }
    // A value too large for a duration is above any host limit.
    Ok(Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX))
}

pub struct ScriptResponse {
    pub status: u16,
    pub url: String,
    pub headers: Map,
    pub body: Vec<u8>,
}

pub struct Client {
    agent: Agent,
    policy: Policy,
    timeout: Duration,
    max_response_bytes: u64,
    max_redirects: u32,
}

impl Client {
    pub fn new(config: HttpConfig) -> Result<Self, HttpError> {
        config.check_limits()?;
        let policy = Policy::new(&config.origins)?;
        let tls = TlsConfig::builder()
            .root_certs(root_certificates(&config.root_certificates)?)
            .build();
        let agent_config = Agent::config_builder()
            .tls_config(tls)
            // A proxy from the environment would look names up itself and bypass the address check.
            .proxy(None)
            // Redirects are followed in `request`, where each target is checked.
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .user_agent(concat!("rhai-http-client/", env!("CARGO_PKG_VERSION")))
            .build();
        let resolver = PolicyResolver(policy.clone());
        Ok(Self {
            agent: Agent::with_parts(agent_config, DefaultConnector::default(), resolver),
            policy,
            timeout: config.timeout,
            max_response_bytes: config.max_response_bytes,
            max_redirects: config.max_redirects,
        })
    }

    pub fn request(
        &self,
        method: &str,
        url: &str,
        options: RequestOptions,
    ) -> Result<ScriptResponse, HttpError> {
        let mut method = parse_method(method)?;
        let mut url = parse_url(url)?;
        let RequestOptions {
            mut headers,
            mut body,
            timeout,
            ..
        } = options;
        if body.is_some() && matches!(method, Method::GET | Method::HEAD | Method::OPTIONS) {
            return Err(HttpError::invalid(
                display(&url),
                format!("a {method} request cannot have a body"),
            ));
        }
        let timeout = timeout.map_or(self.timeout, |t| t.min(self.timeout));
        let deadline = Instant::now() + timeout;

        let mut redirects = 0;
        loop {
            self.policy.check(&url)?;
            let response = self.send(&method, &url, &headers, body.as_deref(), deadline)?;

            let Some(next) = redirect_target(&response, &url)? else {
                return self.read(response, &url);
            };
            if self.max_redirects == 0 {
                return self.read(response, &url);
            }
            if redirects == self.max_redirects {
                return Err(HttpError::new(
                    "ResourceLimit",
                    display(&url),
                    format!("more than {redirects} redirects"),
                ));
            }
            redirects += 1;

            // The same method changes as in browsers.
            let status = response.status();
            if (status == StatusCode::SEE_OTHER && method != Method::HEAD)
                || (matches!(status, StatusCode::MOVED_PERMANENTLY | StatusCode::FOUND)
                    && method == Method::POST)
            {
                method = Method::GET;
                body = None;
                headers.remove(header::CONTENT_TYPE);
                headers.remove(header::CONTENT_ENCODING);
            }
            if next.origin() != url.origin() {
                self.policy.check(&next)?;
                if body.is_some() {
                    return Err(HttpError::denied(
                        display(&next),
                        "a redirect to another origin would resend the request body",
                    ));
                }
                headers = CROSS_ORIGIN_HEADERS
                    .into_iter()
                    .filter_map(|name| headers.remove(&name).map(|value| (name, value)))
                    .collect();
            }
            url = next;
        }
    }

    fn send(
        &self,
        method: &Method,
        url: &Url,
        headers: &HeaderMap,
        body: Option<&[u8]>,
        deadline: Instant,
    ) -> Result<Response<Body>, HttpError> {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(HttpError::new(
                "Timeout",
                display(url),
                "the time limit was reached",
            ));
        }
        let mut request = Request::builder().method(method).uri(url.as_str());
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let failed = |e| HttpError::transport(display(url), e);

        // The limit also covers reading the body.
        macro_rules! run {
            ($body:expr) => {{
                let request = request.body($body).map_err(|e| failed(e.into()))?;
                let request = self
                    .agent
                    .configure_request(request)
                    .timeout_global(Some(remaining))
                    // Needed for DELETE with a body.
                    .allow_non_standard_methods(true)
                    .build();
                self.agent.run(request).map_err(failed)
            }};
        }
        match body {
            Some(body) => run!(body),
            None if matches!(*method, Method::POST | Method::PUT | Method::PATCH) => run!(&[][..]),
            None => run!(()),
        }
    }

    fn read(&self, response: Response<Body>, url: &Url) -> Result<ScriptResponse, HttpError> {
        let (parts, body) = response.into_parts();
        let mut bytes = Vec::new();
        body.into_with_config()
            .limit(self.max_response_bytes)
            .reader()
            .read_to_end(&mut bytes)
            .map_err(|e| HttpError::transport(display(url), e.into()))?;

        let mut headers = Map::new();
        for name in parts.headers.keys() {
            let values: Vec<_> = parts
                .headers
                .get_all(name)
                .iter()
                .map(|value| String::from_utf8_lossy(value.as_bytes()))
                .collect();
            headers.insert(name.as_str().into(), values.join(", ").into());
        }
        Ok(ScriptResponse {
            status: parts.status.as_u16(),
            url: url.to_string(),
            headers,
            body: bytes,
        })
    }
}

fn parse_method(method: &str) -> Result<Method, HttpError> {
    Ok(match method {
        "GET" => Method::GET,
        "HEAD" => Method::HEAD,
        "POST" => Method::POST,
        "PUT" => Method::PUT,
        "PATCH" => Method::PATCH,
        "DELETE" => Method::DELETE,
        "OPTIONS" => Method::OPTIONS,
        _ => {
            return Err(HttpError::invalid(
                "",
                "the method must be GET, HEAD, POST, PUT, PATCH, DELETE or OPTIONS",
            ))
        }
    })
}

/// The absolute URL a response redirects to, if it does.
fn redirect_target(response: &Response<Body>, url: &Url) -> Result<Option<Url>, HttpError> {
    if !matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
        return Ok(None);
    }
    let Some(location) = response.headers().get(header::LOCATION) else {
        return Ok(None);
    };
    let next = location
        .to_str()
        .ok()
        .and_then(|location| url.join(location).ok())
        .ok_or_else(|| HttpError::new("Io", display(url), "the redirect target is invalid"))?;
    check_url(&next)?;
    Ok(Some(next))
}

fn root_certificates(extra: &[Vec<u8>]) -> Result<RootCerts, HttpError> {
    if extra.is_empty() {
        return Ok(RootCerts::WebPki);
    }
    let mut roots: Vec<Certificate<'static>> = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .map(|der| Certificate::from_der(der))
        .collect();
    for pem in extra {
        let before = roots.len();
        for item in parse_pem(pem) {
            match item {
                Ok(PemItem::Certificate(certificate)) => roots.push(certificate),
                Ok(_) => (),
                Err(e) => {
                    return Err(HttpError::invalid("", format!("invalid certificate: {e}")));
                }
            }
        }
        if roots.len() == before {
            return Err(HttpError::invalid("", "the PEM text has no certificate"));
        }
    }
    Ok(RootCerts::from(roots))
}
