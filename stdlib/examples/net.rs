//! Lets a script talk to one TCP endpoint that the host has chosen.

use rhai::packages::Package;
use rhai::{Engine, Scope, INT};
use rhai_stdlib::{NetConfig, NetPackage};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A server for the script: it answers with what it has received, in capital letters.
    let server = TcpListener::bind("127.0.0.1:0")?;
    let endpoint = server.local_addr()?;
    thread::spawn(move || -> std::io::Result<()> {
        let (mut client, _) = server.accept()?;
        let mut text = String::new();
        client.read_to_string(&mut text)?;
        client.write_all(text.to_uppercase().as_bytes())
    });

    // The script may connect only there, and no read may take longer than two seconds.
    let config = NetConfig::default()
        .allow_connect(endpoint)
        .read_timeout(Duration::from_secs(2));

    let mut engine = Engine::new();
    NetPackage::new(&config)?.register_into_engine(&mut engine);

    let mut scope = Scope::new();
    scope.push("port", INT::from(endpoint.port()));

    engine.run_with_scope(
        &mut scope,
        r#"
            let server = connect("127.0.0.1", port);
            server.write_all_string("hello");
            server.shutdown_write();
            print(`the server answered ${server.read_to_end_string(100)}`);
            server.close();

            // Everything else is refused.
            try {
                connect("192.0.2.1", 80);
            } catch (err) {
                print(err.message);
            }
        "#,
    )?;
    Ok(())
}
