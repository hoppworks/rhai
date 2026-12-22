//! Lets a script run one program that the host has chosen.

use rhai::packages::sys::{EnvPolicy, ProgramPolicy, SysConfig, SysPackage};
use rhai::packages::Package;
use rhai::Engine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The script may run only `cargo`, which sees only these two variables of the host.
    let config = SysConfig::default()
        .programs(ProgramPolicy::AllowList(vec!["cargo".into()]))
        .child_env(EnvPolicy::AllowList(vec!["PATH".into(), "HOME".into()]))
        .default_timeout(Some(10.0));

    let mut engine = Engine::new();
    SysPackage::new(config)?.register_into_engine(&mut engine);

    engine.run(
        r#"
            // Run a program and wait for it.
            let result = run("cargo", ["--version"]);
            print(`cargo ended with code ${result.code}: ${result.stdout}`);

            // Start a program and do something else meanwhile.
            let child = start("cargo", ["--list"]);
            print(`started process ${child.id}`);
            print(`it printed ${child.wait().stdout.len} characters`);

            // Everything else is refused.
            try {
                run("hostname");
            } catch (err) {
                print(`${err.kind}: ${err.message}`);
            }
        "#,
    )?;
    Ok(())
}
