# Bounded environment-fixture output draining — 2026-11-30

Status: targeted native macOS RED and final GREEN; independent read-only
review PASS for the named fixture behavior and accepted OS exception boundary.

The existing `run_env_fixture` waited for an exact child test to exit before it
read the child's piped stdout and stderr. A child that filled either pipe could
not finish, and the helper killed it only after its 30-second deadline. The new
regression runs the exact child test and writes 2 MiB to each stream. On the
unchanged helper it reached the timeout panic after 30.01 seconds (Cargo status
101). The existing timeout path killed and reaped the child before reporting
the failure. This is a child-fixture test; it does not simulate a Rhai script's
process API.

The corrected helper drains both pipes concurrently while retaining at most
16 KiB per stream for diagnostics. It records truncation, and still requires
the exact child-selection marker and successful child exit. Failure to start
either drain thread requests child termination and reaping. The parent test
environment and current directory are unchanged.

The final `cargo +1.77.2 test --locked --features testing-environ,sys --test
sys_env -- --nocapture` passed 10/10 tests on native macOS 27.2.1. This
includes the 2 MiB-per-stream regression and the prior zero-test selector
regression. Two earlier GREEN implementations passed 10/10 but were superseded
first by explicit reader-thread start cleanup, then by a review-driven common
Exit/Timeout/PollError path. The final path attempts termination when needed,
calls `Child::wait`, and joins both readers before reporting an error. The full
target passed again. No production source was changed.

The source base was fork-main
`aca2da196d7259584e3a21784b383a4c61fad6b7`; `Cargo.toml` SHA-256 was
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
The selected/exported lock SHA-256 was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The regression test SHA-256 was
`a6817d7b42a1cbf3f34e715d944c61a972ee18a46a502f91866688128efae2e6`.
RED helper SHA-256 was
`ffd5f975a4f50fc9f6cd0da4eb2479ada9ce653c6b99ef1391fedf8c37b5d05d`;
final GREEN helper SHA-256 was
`f026810839d0bf026ba2f27e5c5bd2b123c7b42351fc15e84ad3f8a01bc062c1`.

Each run used an owned source copy inside the reviewed POSIX scoped runner,
with a 600 s outer deadline, three Cargo jobs and private target, Cargo home
and temporary files. The RED Cargo status was 101; the final GREEN Cargo status
was 0. Both runner statuses were 0, both exact scopes were absent afterward,
and raw logs, lock bytes, source hashes, commands and limits remain locally
and unpublished under
`$HOME/projects/rhai-dev-infra/verification-20261130-env-fixture-output/`
and `$HOME/projects/rhai-dev-infra/verification-20261130-env-fixture-output-reviewed/`.
The earlier GREEN logs in the original and `-final` directories are historical;
the `-reviewed` directory binds the final code. This verifies the named fixture
behavior on macOS and does not close the platform release matrix or other
process-lifecycle requirements.
The 30-second timeout bounds normal fixture execution up to the termination
request. If the OS refuses termination or cannot reap its own child, no absolute
completion-time guarantee is claimed; the timeout diagnostic includes the
termination and reap results. The successful GREEN run did not inject such an
OS fault.

The same final test/helper bytes also passed a Rust/Cargo 1.77.2
`cargo check --locked --target x86_64-pc-windows-msvc --features
testing-environ,sys --test sys_env` compiler preflight. Cargo and scoped-runner
statuses were 0; the exact scope was absent. Its hashes, lock bytes, log and
limits are retained locally under
`$HOME/projects/rhai-dev-infra/verification-20261130-env-fixture-output-windows-check/`.
This did not execute the fixture on Windows.
