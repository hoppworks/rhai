# Expert27: X21 zero-cap sensitivity test compile failure

Reload current central `AGENTS.md`, common rules, `config/roles.toml`, project `AGENTS.md`, and relevant available TDD/build rules before diagnosis. Fresh non-fork Expert; read-only only. No source edits, builds, tests, SSH, commits, or messages to other chats.

Requirement: close only X21 Linux x86_64, Rust/Cargo 1.77.2, `testing-environ,sys` zero-cap silent-output branch. The public Engine `run` test must prove the wrong assertion fails after child record readback/reap, then pass restored with all `none/stdout/stderr` cases and independent reap checks. Other X21 rows and parent tickets remain open.

Source is base `db0c4604dd5d631a98423e5c2b1d0ef2bf006c12` plus the test-only overlay in `tests/sys_process.rs`. Workhorse attempt03 got past source/manifest and lock resolution, then compilation failed with E0716 at lines 6503–6504: `result["stdout"].as_immutable_string_ref().unwrap().as_str()` and the matching stderr expression borrow from a temporary. Full compile log: `/var/home/workhorse/.local/share/agent-builds/rhai/x21-zero-cap-workhorse-20261113-a/evidence/attempt-03/compile.log`.

Please independently confirm the exact lifetime cause and the smallest Rust-1.77-compatible correction. Check that the correction retains empty stdout/stderr assertions, the RED trigger, and ordering after child readback/reaping. Identify any concern that the failure could indicate a product issue rather than a test-source error. Do not run the next build; report concise findings and a suggested expression shape.

History: attempt01 stopped before Cargo due missing `examples/serde.rs` in a curated source archive. Attempt02 added all Cargo target entrypoints and then `--locked` rejected the copied MSRV lock. Attempt03 used the CI-compatible one-time unlocked no-run compile and reached Rust compilation, exposing this test lifetime error. No RED/GREEN assertion has executed; scoped targets were cleaned after each failure. Keep these causes distinct.

Current scoped route after the test fix: full manifest-complete source snapshot with test overlay; compile once allowing Cargo to resolve from `Cargo.msrv.lock`, preserve resolved `Cargo.lock` and diff; run RED and GREEN with that resolved lock `--locked` in one `run_scoped.py` scope, central logs outside private runtime, 900-second timeout. Do not add wrappers or another source-preparation layer.

Report whether the proposed local binding fix is correct and any better minimal alternative. No ticket acceptance or review conclusion is requested.
