//! Helpers for the tests of TCP connections.
#![allow(dead_code)]

use rhai::packages::Package;
use rhai::Engine;
use rhai_stdlib::{NetConfig, NetPackage};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::time::Duration;

/// An engine with the package registered under `config`.
pub fn engine(config: NetConfig) -> Engine {
    let mut engine = Engine::new();
    NetPackage::new(config)
        .expect("valid NetConfig")
        .register_into_engine(&mut engine);
    engine
}

/// Run `script` with the port of a listener whose first connection goes to `peer_action`, and return
/// both results.
pub fn connected<F, P, R>(
    config: NetConfig,
    peer_action: F,
    script: impl FnOnce(&mut Engine, u16) -> R,
) -> (R, P)
where
    F: FnOnce(TcpStream) -> P + Send + 'static,
    P: Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint: SocketAddr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut engine = engine(config.allow_connect(endpoint));
    let peer = std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let (stream, _) = loop {
            match listener.accept() {
                Ok(peer) => break peer,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(
                        std::time::Instant::now() < deadline,
                        "script did not connect"
                    );
                    std::thread::yield_now();
                }
                Err(error) => panic!("peer accept failed: {error}"),
            }
        };
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        peer_action(stream)
    });
    let result = catch_unwind(AssertUnwindSafe(|| script(&mut engine, endpoint.port())));
    let peer_result = peer.join().expect("peer exits after script operation");
    match result {
        Ok(result) => (result, peer_result),
        Err(payload) => resume_unwind(payload),
    }
}
