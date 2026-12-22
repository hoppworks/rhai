//! Gives a script access to the files of one directory.

use rhai::packages::sys::{FsAccess, SysConfig, SysPackage};
use rhai::packages::Package;
use rhai::Engine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::temp_dir().join(format!("rhai-sys-example-{}", std::process::id()));
    std::fs::create_dir(&directory)?;

    // The script may read and write below `directory`, and nowhere else.
    let config = SysConfig::default().fs_root(&directory, FsAccess::ReadWrite);

    let mut engine = Engine::new();
    SysPackage::new(config)?.register_into_engine(&mut engine);

    let result = engine.run(
        r#"
            // Whole files. Relative paths start at the granted directory.
            write_file("notes.txt", "first line\n");
            append_file("notes.txt", "second line\n");
            print(read_file("notes.txt"));

            // A handle reads and writes piece by piece.
            let file = open_file("notes.txt", "r+");
            file.seek(6);
            print(file.read_string(4));

            // Everything outside is refused.
            try {
                read_file("../secret.txt");
            } catch (err) {
                print(`${err.kind}: ${err.message}`);
            }
        "#,
    );

    std::fs::remove_dir_all(&directory)?;
    Ok(result?)
}
