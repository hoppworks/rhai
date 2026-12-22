# rhai-http-client

HTTP client for [Rhai](https://rhai.rs) scripts. The Rust host decides which servers a script may
reach. Without configuration every request is denied.

```rust
use rhai::packages::Package;
use rhai::Engine;
use rhai_http_client::{HttpConfig, HttpPackage};
use std::time::Duration;

let config = HttpConfig::default()
    .allow_host("api.example.com")                  // https, port 443, no subdomains
    .allow_private_origin("http://localhost:8080")  // may resolve to a non-public address
    .timeout(Duration::from_secs(10));

let mut engine = Engine::new();
HttpPackage::new(config)?.register_into_engine(&mut engine);
# Ok::<(), rhai_http_client::HttpError>(())
```

```rhai
let reply = http_get("https://api.example.com/items");
if reply.status == 200 {
    print(parse_json(reply.body));
}

http_request("POST", "https://api.example.com/items", #{
    headers: #{ "Content-Type": "application/json" },
    body: #{ name: "example" }.to_json(),
    timeout: 2.5
});
```

## Functions

| Function | Meaning |
|---|---|
| `http_get(url)`, `http_get(url, options)` | Send a GET request. |
| `http_request(method, url)`, `http_request(method, url, options)` | Send a GET, HEAD, POST, PUT, PATCH, DELETE or OPTIONS request. |

| Option | Meaning |
|---|---|
| `headers` | Object map of strings. |
| `body` | String or blob. Not for GET, HEAD and OPTIONS. |
| `timeout` | Seconds. Can only shorten the host's limit. |
| `as_blob` | `true` returns the body as a blob. Otherwise it is text, with invalid UTF-8 replaced. |

The result is an object map with `status`, `url` (after redirects), `headers` (lower-case names,
repeated headers joined with `, `) and `body`. A status such as 404 is a normal result.

Failures raise an `HttpError` with `kind`, `message` and `target`. The kinds are `Denied`,
`InvalidInput`, `Timeout`, `ResourceLimit`, `Tls` and `Io`. If a script does not catch it, the host
gets it with `try_cast::<HttpError>()` from the value in `EvalAltResult::ErrorRuntime`.

## What the host can rely on

- **Origins:** scheme, host and port must match an allowed origin exactly.
- **Addresses:** a name that resolves to a loopback, private, link-local or other non-public address
  is refused unless the origin was allowed with `allow_private_origin`. The connection uses the
  address that was checked.
- **TLS:** certificates are always verified, against Mozilla's roots and those added with
  `add_root_certificates`. There is no switch to turn this off.
- **Redirects:** every target is checked like a new request. At most `max_redirects` (5) are
  followed. On a change of origin, only `Accept`, `Accept-Language`, `Content-Type` and `User-Agent`
  are passed on, and a request body is never sent again.
- **Size:** a body above `max_response_bytes` (10 MiB) raises an error; it is not cut off.
- **Time:** `timeout` (30 seconds) covers the whole request, including redirects and the body.
- **Headers:** scripts cannot set `Host` or headers that control the connection.

Proxy settings in the environment are ignored, because a proxy would look up names itself. Cookies
are not stored and compressed responses are not decoded. A call blocks the engine's thread until it
ends; `Engine::on_progress` cannot interrupt it.

Requires Rust 1.85 and a `rhai` build with floats, arrays and object maps. Enable the `sync` feature
if `rhai` is built with `sync`.
