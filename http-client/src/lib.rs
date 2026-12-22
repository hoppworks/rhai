#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod client;
mod config;
mod error;
mod policy;

pub use config::HttpConfig;
pub use error::HttpError;

use client::{Client, RequestOptions};
use rhai::packages::Package;
use rhai::{Dynamic, EvalAltResult, FuncRegistration, Map, Module, Shared};

/// Package that gives scripts `http_get` and `http_request`, limited by an [`HttpConfig`].
#[derive(Clone)]
pub struct HttpPackage(Shared<Module>);

impl HttpPackage {
    /// Build the package.
    ///
    /// # Errors
    ///
    /// Returns an `InvalidInput` error when the configuration contains an unusable origin,
    /// certificate or limit.
    pub fn new(config: HttpConfig) -> Result<Self, HttpError> {
        let client = Shared::new(Client::new(config)?);
        let mut module = Module::new();
        HttpError::register(&mut module);

        let c = client.clone();
        function("http_get").set_into_module(&mut module, move |url: &str| {
            request(&c, "GET", url, Map::new())
        });
        let c = client.clone();
        function("http_get").set_into_module(&mut module, move |url: &str, options: Map| {
            request(&c, "GET", url, options)
        });
        let c = client.clone();
        function("http_request").set_into_module(&mut module, move |method: &str, url: &str| {
            request(&c, method, url, Map::new())
        });
        function("http_request")
            .set_into_module(&mut module, move |method: &str, url: &str, options: Map| {
                request(&client, method, url, options)
            });

        module.build_index();
        Ok(Self(module.into()))
    }
}

impl Package for HttpPackage {
    fn init(_module: &mut Module) {}

    fn as_shared_module(&self) -> Shared<Module> {
        self.0.clone()
    }
}

/// Requests have side effects, so the optimizer must never evaluate them ahead of time.
fn function(name: &str) -> FuncRegistration {
    FuncRegistration::new(name).with_volatility(true)
}

fn request(
    client: &Client,
    method: &str,
    url: &str,
    options: Map,
) -> Result<Map, Box<EvalAltResult>> {
    let options = RequestOptions::parse(options)?;
    let as_blob = options.as_blob;
    let response = client.request(method, url, options)?;

    let body = if as_blob {
        Dynamic::from_blob(response.body)
    } else {
        String::from_utf8_lossy(&response.body).into_owned().into()
    };
    let mut result = Map::new();
    result.insert("status".into(), Dynamic::from_int(response.status.into()));
    result.insert("url".into(), response.url.into());
    result.insert("headers".into(), Dynamic::from_map(response.headers));
    result.insert("body".into(), body);
    Ok(result)
}
