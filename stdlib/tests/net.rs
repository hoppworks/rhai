//! TCP connections, tested with real scripts and real sockets.
//!
//! The scripts call `read_string(s, 9)` instead of `s.read_string(9)`, because that also works with
//! `no_object`.
#![cfg(feature = "net")]

use rhai::packages::Package;
use rhai::{Engine, EvalAltResult, Scope, INT};
use rhai_stdlib::{NetConfig, NetError, NetPackage};
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

const LOCAL: &str = "127.0.0.1:0";

fn engine(config: &NetConfig) -> Engine {
    let mut engine = Engine::new();
    NetPackage::new(config)
        .unwrap()
        .register_into_engine(&mut engine);
    engine
}

fn net_error(error: Box<EvalAltResult>) -> NetError {
    match error.unwrap_inner() {
        EvalAltResult::ErrorRuntime(value, _) => value.clone().try_cast().expect("a NetError"),
        other => panic!("{other:?}"),
    }
}

/// A script with variables that live from one `eval` to the next.
struct Script {
    engine: Engine,
    scope: Scope<'static>,
}

impl Script {
    fn new(config: &NetConfig) -> Self {
        Self {
            engine: engine(config),
            scope: Scope::new(),
        }
    }

    fn eval<T: Clone + Send + Sync + 'static>(&mut self, script: &str) -> T {
        self.engine
            .eval_with_scope(&mut self.scope, script)
            .unwrap_or_else(|error| panic!("{script}: {error}"))
    }

    fn error(&mut self, script: &str) -> NetError {
        let result = self.engine.run_with_scope(&mut self.scope, script);
        net_error(result.expect_err(script))
    }
}

/// Limit how long a test can hang if something is broken.
fn patient(stream: TcpStream) -> TcpStream {
    let limit = Some(Duration::from_secs(10));
    stream.set_read_timeout(limit).unwrap();
    stream.set_write_timeout(limit).unwrap();
    stream
}

fn read_to_end(mut stream: &TcpStream) -> Vec<u8> {
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).unwrap();
    bytes
}

/// Connect a script to a peer. The script has its stream in `s`.
fn connected(config: NetConfig) -> (Script, TcpStream) {
    let listener = TcpListener::bind(LOCAL).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let mut script = Script::new(&config.allow_connect(endpoint));
    script.scope.push("port", INT::from(endpoint.port()));
    script.eval::<()>(r#"let s = connect("127.0.0.1", port);"#);
    (script, patient(listener.accept().unwrap().0))
}

/// Let a script listen. It has its listener in `l`.
fn listening(config: NetConfig) -> (Script, SocketAddr) {
    let mut script = Script::new(&config.allow_listen(LOCAL.parse().unwrap()));
    script.eval::<()>(r#"let l = listen("127.0.0.1", 0);"#);
    let address = script.eval::<String>("local_addr(l)").parse().unwrap();
    (script, address)
}

fn nobody_is_waiting(listener: &TcpListener) -> bool {
    listener.set_nonblocking(true).unwrap();
    matches!(listener.accept(), Err(e) if e.kind() == ErrorKind::WouldBlock)
}

fn has_ipv6() -> bool {
    let available = TcpListener::bind("[::1]:0").is_ok();
    if !available {
        eprintln!("skipped, because this machine has no IPv6");
    }
    available
}

// Grants

#[test]
fn only_the_exact_endpoint_can_be_connected_to() {
    let listener = TcpListener::bind(LOCAL).unwrap();
    let endpoint = listener.local_addr().unwrap();
    let other = SocketAddr::new(endpoint.ip(), endpoint.port() ^ 1);
    let call = format!(r#"connect("127.0.0.1", {})"#, endpoint.port());
    for config in [
        NetConfig::default(),
        NetConfig::default().allow_connect(other),
        NetConfig::default().allow_listen(endpoint),
    ] {
        let error = Script::new(&config).error(&call);
        assert_eq!(error.kind(), "Denied");
        assert_eq!(error.op(), "connect");
        assert_eq!(error.target(), endpoint.to_string());
        assert_eq!(error.io_kind(), None);
    }
    // The same address in another notation is another address.
    let mut script = Script::new(&NetConfig::default().allow_connect(endpoint));
    let call = format!(r#"connect("::ffff:127.0.0.1", {})"#, endpoint.port());
    assert_eq!(script.error(&call).kind(), "Denied");
    assert!(nobody_is_waiting(&listener));
}

#[test]
fn only_the_exact_endpoint_can_be_listened_on() {
    let endpoint = {
        let free = TcpListener::bind(LOCAL).unwrap();
        free.local_addr().unwrap()
    };
    let call = format!(r#"listen("127.0.0.1", {})"#, endpoint.port());
    for config in [
        NetConfig::default(),
        // A port that the system selects is not any port.
        NetConfig::default().allow_listen(LOCAL.parse().unwrap()),
        NetConfig::default().allow_connect(endpoint),
    ] {
        let error = Script::new(&config).error(&call);
        assert_eq!((error.kind(), error.op()), ("Denied", "listen"));
    }
    let mut script = Script::new(&NetConfig::default().allow_listen(endpoint));
    let error = script.error(r#"listen("127.0.0.1", 0)"#);
    assert_eq!(error.kind(), "Denied");
}

#[test]
fn addresses_must_be_numeric_and_ports_in_range() {
    let mut script = Script::new(&NetConfig::default());
    for call in ["connect", "listen"] {
        for arguments in [
            r#""localhost", 80"#,
            r#""", 80"#,
            r#""127.0.0.1", -1"#,
            r#""127.0.0.1", 65536"#,
        ] {
            let error = script.error(&format!("{call}({arguments})"));
            assert_eq!(error.kind(), "InvalidInput", "{call}({arguments})");
        }
    }
}

#[test]
fn ipv6_works_in_both_directions() {
    if !has_ipv6() {
        return;
    }
    let listener = TcpListener::bind("[::1]:0").unwrap();
    let endpoint = listener.local_addr().unwrap();
    let config = NetConfig::default()
        .allow_connect(endpoint)
        .allow_listen("[::1]:0".parse().unwrap());
    let mut script = Script::new(&config);
    script.scope.push("port", INT::from(endpoint.port()));

    script.eval::<INT>(
        r#"let s = connect("::1", port); let n = write_all_string(s, "hi"); close(s); n"#,
    );
    assert_eq!(read_to_end(&patient(listener.accept().unwrap().0)), b"hi");
    assert_eq!(
        script.error(r#"connect("127.0.0.1", port)"#).kind(),
        "Denied"
    );

    let address = script.eval::<String>(r#"let l = listen("::1", 0); local_addr(l)"#);
    let peer = TcpStream::connect(address).unwrap();
    let seen = script.eval::<String>("peer_addr(accept(l))");
    assert_eq!(seen, peer.local_addr().unwrap().to_string());
}

#[test]
fn invalid_limits_are_rejected() {
    let default = NetConfig::default;
    for config in [
        default().connect_timeout(Duration::ZERO),
        default().accept_timeout(Duration::ZERO),
        default().read_timeout(Duration::ZERO),
        default().write_timeout(Duration::ZERO),
        default().connect_timeout(Duration::MAX),
        default().accept_timeout(Duration::MAX),
        default().read_timeout(Duration::MAX),
        default().write_timeout(Duration::MAX),
        default().max_read_bytes(0),
        default().max_write_bytes(0),
    ] {
        let error = NetPackage::new(&config).err().unwrap();
        assert_eq!(error.kind(), "InvalidInput", "{config:?}");
    }
}

// Reading

#[test]
fn one_read_returns_what_is_there() {
    let (mut script, mut peer) = connected(NetConfig::default());
    peer.write_all(b"abc").unwrap();
    assert_eq!(script.eval::<String>("read_string(s, 2)"), "ab");
    // There is less than asked for, and the peer may send more.
    assert_eq!(script.eval::<String>("read_string(s, 100)"), "c");
    assert_eq!(script.eval::<String>("read_string(s, 0)"), "");
    peer.shutdown(Shutdown::Write).unwrap();
    assert_eq!(script.eval::<String>("read_string(s, 100)"), "");
    assert_eq!(script.error("read_string(s, -1)").kind(), "InvalidInput");
}

#[test]
fn reading_to_the_end_stops_at_the_limit_of_the_call() {
    let (mut script, mut peer) = connected(NetConfig::default());
    peer.write_all(b"abcde").unwrap();
    peer.shutdown(Shutdown::Write).unwrap();
    assert_eq!(script.eval::<String>("read_to_end_string(s, 3)"), "abc");
    assert_eq!(script.eval::<String>("read_to_end_string(s, 3)"), "de");
    assert_eq!(script.eval::<String>("read_to_end_string(s, 3)"), "");
}

#[test]
fn text_replaces_invalid_utf8() {
    let (mut script, mut peer) = connected(NetConfig::default());
    peer.write_all(b"a\xffb\xe2\x82").unwrap();
    peer.shutdown(Shutdown::Write).unwrap();
    let text = script.eval::<String>("read_to_end_string(s, 9)");
    assert_eq!(text, "a\u{fffd}b\u{fffd}");
}

#[cfg(not(feature = "no_index"))]
#[test]
fn blobs_keep_every_byte() {
    let (mut script, mut peer) = connected(NetConfig::default());
    let sent: Vec<u8> = (0..300_000_u32).map(|n| (n % 251) as u8).collect();
    let received = std::thread::scope(|threads| {
        threads.spawn(|| {
            peer.write_all(&sent).unwrap();
            peer.shutdown(Shutdown::Write).unwrap();
        });
        script.eval::<rhai::Blob>("read_to_end_blob(s, 1000000)")
    });
    assert!(received == sent);
    assert!(script.eval::<rhai::Blob>("read_blob(s, 9)").is_empty());

    script.scope.push("data", vec![0_u8, 255, 65]);
    assert_eq!(script.eval::<INT>("write_blob(s, data)"), 3);
    assert_eq!(script.eval::<INT>("write_all_blob(s, data)"), 3);
    script.eval::<()>("close(s)");
    assert_eq!(read_to_end(&peer), [0, 255, 65, 0, 255, 65]);
}

/// A script may keep many short reads, and the engine's limits see only their length.
#[cfg(not(feature = "no_index"))]
#[test]
fn a_short_read_uses_little_memory() {
    let (mut script, mut peer) = connected(NetConfig::default());
    for call in ["read_blob(s, 1000000)", "read_to_end_blob(s, 1000000)"] {
        peer.write_all(b"x").unwrap();
        if call.contains("end") {
            peer.shutdown(Shutdown::Write).unwrap();
        }
        let blob = script.eval::<rhai::Blob>(call);
        assert_eq!(blob, b"x");
        assert!(blob.capacity() < 1000, "{call}: {}", blob.capacity());
    }
}

#[test]
fn the_host_limits_every_read() {
    let config = NetConfig::default().max_read_bytes(2);
    let (mut script, peer) = connected(config.clone());
    // A looser limit of the engine changes nothing.
    #[cfg(not(feature = "unchecked"))]
    script.engine.set_max_string_size(100);
    let (mut other, address) = listening(config);
    let client = TcpStream::connect(address).unwrap();
    other.eval::<()>("let s = accept(l);");
    for (script, mut peer) in [(&mut script, &peer), (&mut other, &client)] {
        peer.write_all(b"abcdefgh").unwrap();
        assert_eq!(script.eval::<String>("read_string(s, 9)"), "ab");
        assert_eq!(script.eval::<String>("read_to_end_string(s, 9)"), "cd");
        #[cfg(not(feature = "no_index"))]
        {
            assert_eq!(script.eval::<rhai::Blob>("read_blob(s, 9)"), b"ef");
            assert_eq!(script.eval::<rhai::Blob>("read_to_end_blob(s, 9)"), b"gh");
        }
    }
}

// Writing

#[test]
fn written_text_reaches_the_peer() {
    let (mut script, peer) = connected(NetConfig::default());
    assert_eq!(script.eval::<INT>(r#"write_string(s, "hé")"#), 3);
    assert_eq!(script.eval::<INT>(r#"write_all_string(s, "llo", 1)"#), 3);
    assert_eq!(script.eval::<INT>(r#"write_string(s, "", 1)"#), 0);
    script.eval::<()>("close(s)");
    assert_eq!(read_to_end(&peer), "héllo".as_bytes());
}

#[test]
fn the_host_limits_every_write() {
    let config = NetConfig::default().max_write_bytes(3);
    let (mut script, peer) = connected(config.clone());
    let (mut other, address) = listening(config);
    let client = patient(TcpStream::connect(address).unwrap());
    other.eval::<()>("let s = accept(l);");
    for (script, peer) in [(&mut script, &peer), (&mut other, &client)] {
        for call in ["write_string", "write_all_string"] {
            let error = script.error(&format!(r#"{call}(s, "four")"#));
            assert_eq!((error.kind(), error.op()), ("ResourceLimit", call));
        }
        script.eval::<INT>(r#"write_string(s, "abc")"#);
        script.eval::<()>("close(s)");
        assert_eq!(read_to_end(peer), b"abc");
    }
}

/// One write does not wait until everything fits.
#[cfg(unix)]
#[test]
fn one_write_may_take_less_than_given() {
    let (mut script, peer) = connected(NetConfig::default());
    let data = "x".repeat(1024 * 1024);
    script.scope.push("data", data.clone());
    // The peer does not read, so the buffers of the system fill up.
    let mut sent = 0;
    loop {
        let count = script.eval::<INT>("write_string(s, data)") as usize;
        sent += count;
        if count < data.len() {
            break;
        }
    }
    script.eval::<()>("close(s)");
    assert_eq!(read_to_end(&peer).len(), sent);
}

#[test]
fn a_write_that_times_out_tells_how_much_was_sent() {
    let config = NetConfig::default()
        .read_timeout(Duration::from_secs(60))
        .write_timeout(Duration::from_millis(100));
    let (mut script, peer) = connected(config);
    script.scope.push("data", "x".repeat(1024 * 1024));
    let mut sent = 0;
    let started = Instant::now();
    // The peer does not read, so the buffers of the system fill up.
    let error = loop {
        let result = script
            .engine
            .eval_with_scope::<INT>(&mut script.scope, "write_all_string(s, data, 60)");
        match result {
            Ok(count) => sent += count as usize,
            Err(error) => break net_error(error),
        }
        assert!(sent < 256 * 1024 * 1024);
    };
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!((error.kind(), error.op()), ("Timeout", "write_all_string"));
    assert_eq!(error.io_kind(), Some(ErrorKind::TimedOut));
    script.eval::<()>("close(s)");
    assert_eq!(read_to_end(&peer).len(), sent + error.partial_bytes());
}

// Closing

#[test]
fn copies_of_a_stream_are_closed_together() {
    let (mut script, peer) = connected(NetConfig::default());
    let closed = "closed(s) && closed(copy)";
    script.eval::<()>("let copy = s;");
    assert!(!script.eval::<bool>(closed));
    script.eval::<()>("close(copy); close(s);");
    assert!(script.eval::<bool>(closed));
    assert_eq!(read_to_end(&peer), b"");
    for call in [
        "read_string(s, 1)",
        r#"write_string(s, "x")"#,
        r#"write_string(s, "")"#,
        "shutdown_read(s)",
        "shutdown_write(s)",
    ] {
        let error = script.error(call);
        assert_eq!(error.io_kind(), Some(ErrorKind::NotConnected), "{call}");
    }
}

#[test]
fn each_direction_can_be_shut_down_alone_and_twice() {
    let (mut script, mut peer) = connected(NetConfig::default());
    script.eval::<()>("shutdown_write(s); shutdown_write(s);");
    assert_eq!(script.error(r#"write_string(s, "x")"#).kind(), "Io");
    assert_eq!(read_to_end(&peer), b"");
    peer.write_all(b"reply").unwrap();
    assert_eq!(script.eval::<String>("read_string(s, 9)"), "reply");

    let (mut script, peer) = connected(NetConfig::default());
    script.eval::<()>("shutdown_read(s); shutdown_read(s);");
    assert_eq!(script.eval::<String>("read_string(s, 9)"), "");
    script.eval::<INT>(r#"write_all_string(s, "still here")"#);
    script.eval::<()>("shutdown_write(s); close(s);");
    assert_eq!(read_to_end(&peer), b"still here");
}

/// A script that only wants to say goodbye does not care that the peer has already gone.
#[cfg(unix)]
#[test]
fn shutting_down_after_the_peer_broke_off_is_no_error() {
    let (mut script, peer) = connected(NetConfig::default());
    reset(peer);
    assert_eq!(script.error("read_string(s, 9)").kind(), "Io");
    script.eval::<()>("shutdown_write(s); shutdown_read(s); close(s);");
}

/// The address stays known, for example for a log, after either side has closed the connection.
#[test]
fn the_address_of_a_peer_stays_known() {
    let (mut script, address) = listening(NetConfig::default());
    let peer = TcpStream::connect(address).unwrap();
    let expected = peer.local_addr().unwrap().to_string();
    script.eval::<()>("let s = accept(l);");
    drop(peer);
    assert_eq!(script.eval::<String>("read_string(s, 9)"), "");
    assert_eq!(script.eval::<String>("peer_addr(s)"), expected);
    script.eval::<()>("close(s)");
    assert_eq!(script.eval::<String>("peer_addr(s)"), expected);
}

// Listening

#[test]
fn listener_accepts_one_peer_after_the_other() {
    let (mut script, address) = listening(NetConfig::default());
    assert_ne!(address.port(), 0);
    for _ in 0..2 {
        let peer = patient(TcpStream::connect(address).unwrap());
        script.eval::<()>("let s = accept(l, 5);");
        let seen = script.eval::<String>("peer_addr(s)");
        assert_eq!(seen, peer.local_addr().unwrap().to_string());
        script.eval::<INT>(r#"let n = write_all_string(s, "hi"); close(s); n"#);
        assert_eq!(read_to_end(&peer), b"hi");
    }
}

/// Break off a connection without the usual goodbye.
#[cfg(unix)]
fn reset(peer: TcpStream) {
    use std::os::unix::io::AsRawFd;

    let linger = libc::linger {
        l_onoff: 1,
        l_linger: 0,
    };
    // SAFETY: the socket is open and `linger` is readable for the given size.
    let result = unsafe {
        libc::setsockopt(
            peer.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_LINGER,
            std::ptr::addr_of!(linger).cast(),
            std::mem::size_of_val(&linger) as libc::socklen_t,
        )
    };
    assert_eq!(result, 0);
}

/// Anybody who may connect can also break off, and that must not end a script that serves others.
#[cfg(unix)]
#[test]
fn a_peer_that_breaks_off_does_not_disturb_the_listener() {
    let (mut script, address) = listening(NetConfig::default());
    for _ in 0..3 {
        reset(TcpStream::connect(address).unwrap());
    }
    let mut peer = TcpStream::connect(address).unwrap();
    peer.write_all(b"hi").unwrap();
    let expected = peer.local_addr().unwrap().to_string();
    for _ in 0..4 {
        script.eval::<()>("let s = accept(l);");
        if script.eval::<String>("peer_addr(s)") == expected {
            assert_eq!(script.eval::<String>("read_string(s, 9)"), "hi");
            return;
        }
    }
    panic!("the last peer was not accepted");
}

#[test]
fn closing_or_dropping_a_listener_frees_the_address() {
    // Another program may take a port as soon as it is free.
    const TRIES: usize = 5;
    assert!((0..TRIES).any(|_| {
        let (mut script, address) = listening(NetConfig::default());
        script.eval::<()>("let copy = l; close(copy);");
        assert!(script.eval::<bool>("closed(l) && closed(copy)"));
        assert_eq!(
            script.error("accept(l)").io_kind(),
            Some(ErrorKind::NotConnected)
        );
        TcpListener::bind(address).is_ok()
    }));
    assert!((0..TRIES).any(|_| {
        let (script, address) = listening(NetConfig::default());
        assert!(TcpListener::bind(address).is_err());
        drop(script);
        TcpListener::bind(address).is_ok()
    }));
}

// Limits of time and number

#[test]
fn waiting_ends_at_the_time_limit() {
    let limit = Duration::from_millis(100);
    let minute = Duration::from_secs(60);
    let config = NetConfig::default()
        .read_timeout(limit)
        .accept_timeout(minute);
    let (mut script, mut peer) = connected(config);
    // A failed `accept` must not take one of the two places for good.
    let config = NetConfig::default()
        .read_timeout(minute)
        .accept_timeout(limit)
        .max_handles(2);
    let (mut other, address) = listening(config);
    let started = Instant::now();
    // A script cannot wait longer than the host allows.
    for call in ["read_string(s, 9)", "read_string(s, 9, 60)"] {
        let error = script.error(call);
        assert_eq!((error.kind(), error.op()), ("Timeout", "read_string"));
        assert_eq!(error.partial_bytes(), 0);
        let peer = peer.local_addr().unwrap();
        let expected = format!("Timeout (TimedOut): cannot read_string `{peer}`: ");
        assert!(error.to_string().starts_with(&expected), "{error}");
    }
    for call in [
        "accept(l)",
        "accept(l, 60)",
        "accept(l, 9223372036854775807)",
    ] {
        let error = other.error(call);
        assert_eq!((error.kind(), error.op()), ("Timeout", "accept"));
        assert_eq!(error.target(), address.to_string());
        assert_eq!(error.io_kind(), Some(ErrorKind::TimedOut));
    }
    peer.write_all(b"abc").unwrap();
    let error = script.error("read_to_end_string(s, 9)");
    script.scope.push("error", error.clone());
    assert_eq!(script.eval::<INT>("partial_bytes(error)"), 3);
    assert_eq!(
        (error.op(), error.partial_bytes()),
        ("read_to_end_string", 3)
    );
    #[cfg(not(feature = "no_index"))]
    {
        peer.write_all(b"ab").unwrap();
        let error = script.error("read_to_end_blob(s, 9)");
        assert_eq!((error.op(), error.partial_bytes()), ("read_to_end_blob", 2));
    }
    let elapsed = started.elapsed();
    assert!(elapsed >= 5 * limit && elapsed < Duration::from_secs(20));
}

/// The time limit is for the whole call, also if the peer sends or takes a little again and again.
#[test]
fn a_slow_peer_cannot_extend_the_time_limit() {
    let limit = Duration::from_millis(200);
    let config = NetConfig::default()
        .read_timeout(limit)
        .write_timeout(limit);
    for call in [
        "read_to_end_string(s, 1000)",
        "loop { write_all_string(s, data); }",
    ] {
        let (mut script, mut peer) = connected(config.clone());
        script.scope.push("data", "x".repeat(1024 * 1024));
        peer.set_nonblocking(true).unwrap();
        std::thread::scope(|threads| {
            let slow = threads.spawn(move || {
                for _ in 0..300 {
                    let _ = peer.read(&mut [0; 16 * 1024]);
                    if peer.write(b"x").is_err() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            });
            assert_eq!(script.error(call).kind(), "Timeout", "{call}");
            assert!(!slow.is_finished(), "{call}");
            script.eval::<()>("close(s)");
        });
    }
}

/// Waiting for a slow peer must not keep the processor busy.
#[cfg(unix)]
#[test]
fn waiting_costs_little() {
    fn busy() -> Duration {
        let mut time = std::mem::MaybeUninit::<libc::timespec>::uninit();
        // SAFETY: `time` is writable.
        let result =
            unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, time.as_mut_ptr()) };
        assert_eq!(result, 0);
        // SAFETY: the call has succeeded and filled it.
        let time = unsafe { time.assume_init() };
        Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
    }
    let (mut script, _peer) =
        connected(NetConfig::default().read_timeout(Duration::from_millis(500)));
    let before = busy();
    assert_eq!(script.error("read_string(s, 9)").kind(), "Timeout");
    let used = busy() - before;
    assert!(used < Duration::from_millis(100), "{used:?}");
}

#[cfg(not(feature = "no_float"))]
#[test]
fn script_can_shorten_the_time_limit() {
    let config = NetConfig::default()
        .read_timeout(Duration::from_secs(60))
        .accept_timeout(Duration::from_secs(60));
    let (mut script, _peer) = connected(config.clone());
    let (mut other, _) = listening(config);
    let started = Instant::now();
    assert_eq!(script.error("read_string(s, 9, 0.05)").kind(), "Timeout");
    assert_eq!(other.error("accept(l, 0.05)").kind(), "Timeout");
    assert!(started.elapsed() < Duration::from_secs(30));
}

#[test]
fn time_limits_must_be_positive_numbers() {
    let (mut script, _peer) = connected(NetConfig::default());
    let (mut other, _) = listening(NetConfig::default());
    let mut limits = vec!["0", "-1", r#""1""#, "()"];
    if cfg!(not(feature = "no_float")) {
        limits.extend(["0.0", "-0.5", "0.0 / 0.0", "1.0 / 0.0"]);
    }
    for limit in limits {
        for call in ["read_string(s, 1,", r#"write_string(s, "x","#] {
            let error = script.error(&format!("{call} {limit})"));
            assert_eq!(error.kind(), "InvalidInput", "{call} {limit})");
        }
        let error = other.error(&format!("accept(l, {limit})"));
        assert_eq!(error.kind(), "InvalidInput", "accept(l, {limit})");
    }
}

/// Streams and listeners count together, for all engines of a package.
#[test]
fn number_of_open_handles_is_limited() {
    let listener = TcpListener::bind(LOCAL).unwrap();
    let endpoint = listener.local_addr().unwrap();
    // Nobody listens on the port of a connection, and nobody else can take it.
    let busy = TcpStream::connect(endpoint).unwrap();
    let (occupied, refused) = (endpoint, busy.local_addr().unwrap());
    let config = NetConfig::default()
        .allow_connect(endpoint)
        .allow_connect(refused)
        .allow_listen(occupied)
        .allow_listen(LOCAL.parse().unwrap())
        .max_handles(2);
    let package = NetPackage::new(&config).unwrap();
    let mut scripts = [(); 2].map(|()| {
        let mut engine = Engine::new();
        package.clone().register_into_engine(&mut engine);
        let mut scope = Scope::new();
        scope.push("port", INT::from(endpoint.port()));
        scope.push("refused", INT::from(refused.port()));
        Script { engine, scope }
    });
    let [first, second] = &mut scripts;
    let connect = r#"connect("127.0.0.1", port)"#;

    // Failed attempts do not count.
    for _ in 0..3 {
        assert_eq!(first.error(r#"connect("127.0.0.1", refused)"#).kind(), "Io");
        assert_eq!(first.error(r#"listen("127.0.0.1", port)"#).kind(), "Io");
    }
    let address = first.eval::<String>(r#"let l = listen("127.0.0.1", 0); local_addr(l)"#);
    let _peer = TcpStream::connect(address).unwrap();
    first.eval::<()>("let s = accept(l);");
    for script in [&mut *first, &mut *second] {
        for call in [connect, r#"listen("127.0.0.1", 0)"#] {
            assert_eq!(script.error(call).kind(), "ResourceLimit", "{call}");
        }
    }
    assert_eq!(first.error("accept(l)").kind(), "ResourceLimit");

    // Closing and dropping free the place.
    first.eval::<()>("close(s)");
    second.eval::<()>(&format!("let s = {connect};"));
    assert_eq!(first.error(connect).kind(), "ResourceLimit");
    second.scope.clear();
    first.eval::<()>(&format!("let s = {connect};"));
}

#[cfg(not(feature = "unchecked"))]
#[test]
fn limits_of_the_engine_apply_as_well() {
    let (mut script, mut peer) = connected(NetConfig::default());
    script.scope.push("data", "x".repeat(15));
    script.engine.set_max_string_size(14);
    // Each read cuts a character in two, and the text still fits.
    peer.write_all("a😀😀😀abc".as_bytes()).unwrap();
    assert_eq!(script.eval::<String>("read_string(s, 99)"), "a😀\u{fffd}");
    let rest = script.eval::<String>("read_to_end_string(s, 99)");
    assert_eq!(rest, "\u{fffd}".repeat(4));
    assert_eq!(script.eval::<String>("read_string(s, 1)"), "\u{fffd}");
    assert_eq!(script.eval::<String>("read_string(s, 3)"), "abc");
    // Text that is invalid throughout gets too long.
    peer.write_all(&[0xff; 7]).unwrap();
    let error = script.error("read_to_end_string(s, 99)");
    assert_eq!((error.kind(), error.partial_bytes()), ("ResourceLimit", 6));
    for call in ["write_string(s, data)", "write_all_string(s, data)"] {
        assert_eq!(script.error(call).kind(), "ResourceLimit", "{call}");
    }

    #[cfg(not(feature = "no_index"))]
    {
        script.engine.set_max_array_size(2);
        peer.write_all(b"xyzab").unwrap();
        // One byte is left from above.
        let blob = script.eval::<rhai::Blob>("read_to_end_blob(s, 9)");
        assert_eq!(blob, b"\xffx");
        assert_eq!(script.eval::<rhai::Blob>("read_blob(s, 9)"), b"yz");
        script.scope.push("bytes", vec![0_u8; 3]);
        for call in ["write_blob(s, bytes)", "write_all_blob(s, bytes)"] {
            assert_eq!(script.error(call).kind(), "ResourceLimit", "{call}");
        }
    }
}

/// Closing a copy in another thread ends what is waiting.
#[cfg(feature = "sync")]
#[test]
fn closing_ends_a_call_in_another_thread() {
    let minute = Duration::from_secs(60);
    let config = NetConfig::default()
        .read_timeout(minute)
        .write_timeout(minute)
        .accept_timeout(minute);
    let (streaming, mut peer) = connected(config.clone());
    peer.write_all(b"a").unwrap();
    let (listening, _) = listening(config.clone());
    let (sending, receiver) = connected(config);
    for (script, handle, call) in [
        (&listening, "l", "accept(h)"),
        (&streaming, "s", "read_to_end_string(h, 9)"),
        // The receiver does not read, so the buffers of the system fill up.
        (&sending, "s", "loop { sent += write_all_string(h, data); }"),
    ] {
        let mut scope = Scope::new();
        scope.push_dynamic("h", script.scope.get(handle).unwrap().clone());
        scope.push("data", "x".repeat(1024 * 1024));
        scope.push("sent", INT::from(0));
        let mut waiting = scope.clone();
        let started = Instant::now();
        let error = std::thread::scope(|threads| {
            let call = threads.spawn(|| script.engine.run_with_scope(&mut waiting, call));
            std::thread::sleep(Duration::from_millis(200));
            script
                .engine
                .run_with_scope(&mut scope, "close(h)")
                .unwrap();
            net_error(call.join().unwrap().unwrap_err())
        });
        assert_eq!(error.kind(), "Io", "{call}: {error}");
        if call.contains("read") {
            assert_eq!(error.partial_bytes(), 1);
        }
        if call.contains("write") {
            let sent = waiting.get_value::<INT>("sent").unwrap() as usize;
            assert_eq!(read_to_end(&receiver).len(), sent + error.partial_bytes());
        }
        assert!(started.elapsed() < minute / 2, "{call}");
    }
}

// How the package looks to scripts and hosts

#[test]
fn errors_can_be_inspected() {
    let mut script = Script::new(&NetConfig::default());
    script.eval::<()>(r#"let e = (); try { connect("127.0.0.1", 9); } catch (err) { e = err; }"#);
    let inspected = script.eval::<bool>(
        r#"kind(e) == "Denied" && op(e) == "connect" && target(e) == "127.0.0.1:9"
            && io_kind(e) == () && partial_bytes(e) == 0 && message(e) == to_string(e)"#,
    );
    assert!(inspected);
    let expected = "Denied: cannot connect `127.0.0.1:9`: the host does not allow this endpoint";
    assert_eq!(script.eval::<String>("message(e)"), expected);
    let debug = script.eval::<String>("to_debug(e)");
    assert!(debug.starts_with("NetError {"), "{debug}");

    // A host that does not inspect the error still sees the reason.
    let error = script.engine.run(r#"connect("127.0.0.1", 9)"#).unwrap_err();
    let expected = format!("'net: {expected}'");
    assert!(error.to_string().contains(&expected), "{error}");

    // Rhai does not see how much memory an error takes, so it must not repeat endless input.
    let script = r#"let a = "ab"; for i in 0..16 { a += a; } connect(a, 9)"#;
    let error = net_error(Engine::run(&engine(&NetConfig::default()), script).unwrap_err());
    assert!(error.to_string().len() < 5000);
    assert!(error.target().starts_with("abab") && error.target().ends_with("...:9"));
}

/// The names `connect` and `listen` can live in a namespace instead of the global one.
#[cfg(not(feature = "no_object"))]
#[test]
fn package_works_as_a_namespace() {
    let config = NetConfig::default().allow_listen(LOCAL.parse().unwrap());
    let mut engine = Engine::new();
    engine.register_static_module("net", NetPackage::new(&config).unwrap().as_shared_module());
    let mut script = Script {
        engine,
        scope: Scope::new(),
    };
    let address = script.eval::<String>(r#"let l = net::listen("127.0.0.1", 0); l.local_addr"#);
    let mut peer = patient(TcpStream::connect(address).unwrap());
    peer.write_all(b"ping").unwrap();
    script.eval::<()>(
        r#"
            let s = l.accept(5);
            if s.read_string(9) != "ping" { throw; }
            s.write_all_string("pong");
            s.shutdown_write();
            if !s.peer_addr.starts_with("127.0.0.1:") || s.closed { throw; }
            s.close();
            let kind = "";
            try { net::connect("127.0.0.1", 9); } catch (e) { kind = e.kind; }
            if kind != "Denied" || !s.closed || l.closed { throw; }
            try { s.write_string("x"); } catch (e) {
                if e.op != "write_string" || e.target != s.peer_addr || e.partial_bytes != 0
                    || e.io_kind != "NotConnected" || e.message != e.to_string() { throw; }
                kind = e.kind;
            }
            if kind != "Io" { throw; }
            l.close();
        "#,
    );
    assert_eq!(read_to_end(&peer), b"pong");
}

#[cfg(feature = "no_index")]
#[test]
fn blobs_are_left_out_without_arrays() {
    let (mut script, _peer) = connected(NetConfig::default());
    let result = script
        .engine
        .run_with_scope(&mut script.scope, "read_blob(s, 1)");
    assert!(matches!(
        *result.unwrap_err(),
        EvalAltResult::ErrorFunctionNotFound(..)
    ));
}
