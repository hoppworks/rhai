//! The contract of the package, checked with real scripts against servers on the loopback interface.

use rhai::packages::Package;
use rhai::{Engine, EvalAltResult, Map, Scope};
use rhai_http_client::{HttpConfig, HttpError, HttpPackage};
use rustls::pki_types::PrivateKeyDer;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// A server that answers each connection with `reply(request)` and records the requests.
struct Server {
    address: SocketAddr,
    requests: Arc<Mutex<Vec<String>>>,
}

impl Server {
    fn start(reply: impl Fn(&str) -> String + Send + 'static) -> Self {
        Self::with_writer(move |request, stream| {
            let _ = stream.write_all(reply(request).as_bytes());
        })
    }

    fn with_writer(answer: impl Fn(&str, &mut dyn Write) + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = requests.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let request = read_request(&mut stream);
                log.lock().unwrap().push(request.clone());
                answer(&request, &mut stream);
            }
        });
        Self { address, requests }
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

fn read_request(stream: &mut impl Read) -> String {
    let mut data = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        let text = String::from_utf8_lossy(&data).into_owned();
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .map_or(0, |(_, value)| value.trim().parse().unwrap());
            if body.len() >= length {
                return text;
            }
        }
        match stream.read(&mut buffer) {
            Ok(n) if n > 0 => data.extend_from_slice(&buffer[..n]),
            _ => return text,
        }
    }
}

fn ok(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn redirect(status: u16, location: &str) -> String {
    format!(
        "HTTP/1.1 {status} Moved\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )
}

/// Run a script with `url` in scope.
fn eval(config: HttpConfig, url: &str, script: &str) -> Result<Map, Box<EvalAltResult>> {
    let mut engine = Engine::new();
    HttpPackage::new(config)
        .unwrap()
        .register_into_engine(&mut engine);
    let mut scope = Scope::new();
    scope.push("url", url.to_string());
    engine.eval_with_scope(&mut scope, script)
}

fn get(config: HttpConfig, url: &str) -> Result<Map, Box<EvalAltResult>> {
    eval(config, url, "http_get(url)")
}

#[track_caller]
fn assert_fails(result: Result<Map, Box<EvalAltResult>>, kind: &str) -> HttpError {
    match *result.expect_err("the script must fail") {
        EvalAltResult::ErrorRuntime(value, _) => {
            let error = value.cast::<HttpError>();
            assert_eq!(error.kind(), kind, "{error}");
            error
        }
        error => panic!("unexpected error: {error}"),
    }
}

fn private(server: &Server) -> HttpConfig {
    HttpConfig::default().allow_private_origin(&server.url())
}

#[test]
fn everything_is_denied_by_default() {
    let server = Server::start(|_| ok(""));
    assert_fails(get(HttpConfig::default(), &server.url()), "Denied");
    assert!(server.requests().is_empty());
}

#[test]
fn request_and_response_reach_the_other_side() {
    let server = Server::start(|_| {
        "HTTP/1.1 404 Not Found\r\nX-Test: one\r\nX-Test: two\r\nContent-Length: 3\r\n\
         Connection: close\r\n\r\na\u{ff}"
            .into()
    });
    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let reply = eval(
            private(&server),
            &format!("{}/items?id=1#part", server.url()),
            &format!(
                r#"http_request("{method}", url, #{{ headers: #{{ "X-Key": "k" }}, body: "data" }})"#
            ),
        )
        .unwrap();
        assert_eq!(reply["status"].as_int().unwrap(), 404);
        assert_eq!(reply["body"].to_string(), "a\u{ff}");
        assert_eq!(
            reply["headers"].read_lock::<Map>().unwrap()["x-test"].to_string(),
            "one, two"
        );
        let request = server.requests().pop().unwrap();
        assert!(request.starts_with(&format!("{method} /items?id=1 HTTP/1.1\r\n")));
        assert!(request.contains("x-key: k\r\n"), "{request}");
        assert!(request.ends_with("\r\n\r\ndata"), "{request}");
    }

    let reply = eval(
        private(&server),
        &server.url(),
        "http_get(url, #{ as_blob: true })",
    );
    assert_eq!(
        reply.unwrap()["body"].clone().into_blob().unwrap(),
        "a\u{ff}".as_bytes()
    );
}

#[test]
fn only_the_exact_origin_is_allowed() {
    let server = Server::start(|_| ok(""));
    let port = server.address.port();
    for url in [
        format!("https://127.0.0.1:{port}"),
        "http://127.0.0.1".into(),
        format!("http://localhost:{port}"),
        format!("http://127.0.0.1.example.com:{port}"),
    ] {
        assert_fails(get(private(&server), &url), "Denied");
    }
    let misleading = format!("http://127.0.0.1:{port}@example.com");
    assert_fails(get(private(&server), &misleading), "InvalidInput");
    // Another spelling of the same address is the same origin.
    get(private(&server), &format!("http://0x7f.1:{port}")).unwrap();
    assert_fails(get(private(&server), "file:///etc/passwd"), "InvalidInput");
    assert_eq!(server.requests().len(), 1);
}

#[test]
fn private_addresses_need_their_own_permission() {
    let server = Server::start(|_| ok(""));
    let by_name = format!("http://localhost:{}", server.address.port());
    for url in [server.url(), by_name.clone()] {
        let config = HttpConfig::default().allow_origin(&url);
        assert_fails(get(config, &url), "Denied");
    }
    assert!(server.requests().is_empty());
    get(
        HttpConfig::default().allow_private_origin(&by_name),
        &by_name,
    )
    .unwrap();
}

#[test]
fn redirect_to_an_origin_that_is_not_allowed_is_denied() {
    let target = Server::start(|_| ok("secret"));
    let location = target.url();
    let server = Server::start(move |_| redirect(302, &location));

    assert_fails(get(private(&server), &server.url()), "Denied");
    // Allowed by name, but on a private address without permission for that.
    let config = private(&server).allow_origin(&target.url());
    assert_fails(get(config, &server.url()), "Denied");
    assert!(target.requests().is_empty());
}

#[test]
fn redirect_to_another_origin_drops_credentials_and_body() {
    let target = Server::start(|_| ok("arrived"));
    let location = target.url();
    let server = Server::start(move |request| {
        let status = if request.starts_with("POST /keep") {
            307
        } else {
            302
        };
        redirect(status, &location)
    });
    let config = private(&server).allow_private_origin(&target.url());
    let script = r#"http_request("POST", url, #{
        headers: #{ "Authorization": "a", "X-Key": "k", "Accept": "text/plain" },
        body: "data"
    })"#;

    let reply = eval(config.clone(), &server.url(), script).unwrap();
    assert_eq!(reply["body"].to_string(), "arrived");
    assert_eq!(reply["url"].to_string(), format!("{}/", target.url()));
    let request = target.requests().pop().unwrap();
    assert!(request.starts_with("GET / "), "{request}");
    assert!(request.contains("accept: text/plain"), "{request}");
    for dropped in ["authorization", "x-key", "data"] {
        assert!(!request.contains(dropped), "{request}");
    }

    assert_fails(
        eval(config, &format!("{}/keep", server.url()), script),
        "Denied",
    );
    assert_eq!(target.requests().len(), 1);
}

#[test]
fn redirects_are_limited() {
    let server = Server::start(|_| redirect(302, "/again"));
    let config = private(&server).max_redirects(2);
    assert_fails(get(config.clone(), &server.url()), "ResourceLimit");
    assert_eq!(server.requests().len(), 3);

    let reply = get(config.max_redirects(0), &server.url()).unwrap();
    assert_eq!(reply["status"].as_int().unwrap(), 302);
}

#[test]
fn a_response_above_the_size_limit_is_an_error() {
    let server = Server::start(|request| {
        if request.starts_with("GET /chunked") {
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nabcd\r\n2\r\nef\r\n0\r\n\r\n"
                .into()
        } else {
            ok("abcdef")
        }
    });
    for path in ["", "/chunked"] {
        let url = format!("{}{path}", server.url());
        let config = private(&server);
        assert_fails(
            get(config.clone().max_response_bytes(5), &url),
            "ResourceLimit",
        );
        let reply = get(config.max_response_bytes(6), &url).unwrap();
        assert_eq!(reply["body"].to_string(), "abcdef");
    }
}

#[test]
fn scripts_cannot_raise_the_time_limit() {
    // Sends a byte often enough that a limit per read would never expire.
    let server = Server::with_writer(|_, stream| {
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n");
        for _ in 0..100 {
            if stream.write_all(b"x").is_err() {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
    });
    for (host_limit, option) in [(300, "60"), (300, "()"), (60_000, "0.3")] {
        let config = private(&server).timeout(Duration::from_millis(host_limit));
        let start = Instant::now();
        let script = format!("http_get(url, #{{ timeout: {option} }})");
        assert_fails(eval(config, &server.url(), &script), "Timeout");
        assert!(start.elapsed() < Duration::from_secs(3));
    }
}

#[test]
fn unusable_options_are_rejected_before_sending() {
    let server = Server::start(|_| ok(""));
    for (call, kind) in [
        ("http_get(url, #{ tiemout: 1 })", "InvalidInput"),
        ("http_get(url, #{ timeout: 0 })", "InvalidInput"),
        ("http_get(url, #{ timeout: \"1\" })", "InvalidInput"),
        ("http_get(url, #{ body: \"x\" })", "InvalidInput"),
        (
            "http_get(url, #{ headers: #{ \"A\": \"b\\r\\nC: d\" } })",
            "InvalidInput",
        ),
        (
            "http_get(url, #{ headers: #{ \"host\": \"other\" } })",
            "Denied",
        ),
        ("http_request(\"CONNECT\", url)", "InvalidInput"),
    ] {
        assert_fails(eval(private(&server), &server.url(), call), kind);
    }
    assert!(server.requests().is_empty());

    for config in [
        HttpConfig::default().allow_host("example.com/path"),
        HttpConfig::default().allow_origin("ftp://example.com"),
        HttpConfig::default().timeout(Duration::ZERO),
        HttpConfig::default().add_root_certificates("no certificate"),
    ] {
        assert_eq!(
            HttpPackage::new(config).err().unwrap().kind(),
            "InvalidInput"
        );
    }
}

#[test]
fn works_under_a_namespace_with_readable_errors() {
    let mut engine = Engine::new();
    let package = HttpPackage::new(HttpConfig::default()).unwrap();
    engine.register_static_module("http", package.as_shared_module());
    let result: String = engine
        .eval(
            r#"
                let seen = "";
                try { http::http_get("https://example.com/a?token=secret"); }
                catch (e) { seen = `${e.kind} ${e.target} ${e.message.is_empty()}`; }
                seen
            "#,
        )
        .unwrap();
    assert_eq!(result, "Denied https://example.com/a false");
}

#[test]
fn certificates_are_verified() {
    let certified = rcgen::generate_simple_self_signed(["localhost".to_string()]).unwrap();
    let pem = certified.cert.pem();
    let key = PrivateKeyDer::try_from(certified.signing_key.serialize_der()).unwrap();
    let tls = rustls::ServerConfig::builder_with_provider(
        rustls::crypto::aws_lc_rs::default_provider().into(),
    )
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![certified.cert.der().clone()], key)
    .unwrap();
    let tls = Arc::new(tls);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let connection = rustls::ServerConnection::new(tls.clone()).unwrap();
            let mut stream = rustls::StreamOwned::new(connection, stream.unwrap());
            if !read_request(&mut stream).is_empty() {
                let _ = stream.write_all(ok("encrypted").as_bytes());
                stream.conn.send_close_notify();
                let _ = stream.flush();
            }
        }
    });

    let by_name = format!("https://localhost:{port}");
    let by_address = format!("https://127.0.0.1:{port}");
    let config = HttpConfig::default()
        .allow_private_origin(&by_name)
        .allow_private_origin(&by_address);
    assert_fails(get(config.clone(), &by_name), "Tls");

    let trusting = config.add_root_certificates(pem);
    let reply = get(trusting.clone(), &by_name).unwrap();
    assert_eq!(reply["body"].to_string(), "encrypted");
    // The certificate is trusted, but it is for another name.
    assert_fails(get(trusting, &by_address), "Tls");
}
