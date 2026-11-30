# Native Darwin F22 symlink and parent resolution — 2026-11-30

Status: accepted for the three named native Darwin F22 cases under four
profiles. The [combined independent review](independent-review.md) returned
Standards PASS and Spec PASS; its SHA-256 is
`590a38fdef89b16482e7e6bc52b46db11551138fa050952077416b357574765b`.
This package checks three F22 public Engine/OS path cases on native Darwin
under four `sys` profiles. The already accepted Linux F22 proof is reused at
its original source/lock binding. F19 is not accepted on macOS from these
runs: APFS rejected the invalid-byte filename fixture with `EILSEQ` in each
restored suite, so that test returned before its `NotUtf8` assertions.

## Inputs and execution

The clean fork-main input was
`0a6ce374929c805f86a90665080f34e93e81f4b4`; its tracked archive
excluded `.scratch` and had SHA-256
`3ade502bf0a2f8787a34e5d596a436f083123ef5394d36c6a1f18705d003cfe5`.
The host was Darwin arm64/kernel 27.2.0 using Rust/Cargo 1.77.2. The
private `Cargo.lock` was copied from tracked `Cargo.sys-msrv.lock` and
stayed SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`
through all `--locked` commands. `green-inputs.sha256` and
`restored-inputs.sha256` are byte-identical and bind `Cargo.toml`, the lock,
`tests/sys_fs.rs`, `tests/sys_policy.rs` and `src/packages/sys/fs.rs`.
No repository source, tests, configuration or runner changed.

The saved runner used one private build scope. It first changed only three
expected host-readback byte literals in its private source copy and ran the
exact public tests under `testing-environ,sys,metadata`:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,metadata \
  --test sys_fs test_unrestricted_symlinks_follow_host_semantics -- --exact --nocapture
cargo +1.77.2 test --locked --features testing-environ,sys,metadata \
  --test sys_fs test_unrestricted_symlink_then_parent_uses_host_resolution -- --exact --nocapture
cargo +1.77.2 test --locked --features testing-environ,sys,metadata \
  --test sys_policy test_configured_root_symlink_then_parent_uses_os_resolution -- --exact --nocapture
```

Each command returned Cargo 101 with its distinct `F22_*_HOST_READBACK_CONTROL`
marker and a separate top-level `0 passed; 1 failed`. The first test had
already written through an absolute symlink; the host read the actual target
bytes `changed`, not the wrong expectation. The second used a symlink followed
by `..`; after the script write, the host read `host path` from the
OS-selected target rather than the wrong bytes. The configured-root case
canonically selected the OS target, wrote through the script API and had a
fresh host readback of `script data`, not the wrong bytes. These controls
calibrate the three post-effect assertions, not every assertion in the suites.

The exact original test bytes were restored before GREEN. Each profile ran
the full `sys_fs`, `sys_policy` and `sys_env` targets:

```sh
cargo +1.77.2 test --locked --features "$features" \
  --test sys_fs --test sys_policy --test sys_env \
  -- --nocapture --test-threads=1
```

| Native Darwin feature suffix after `testing-environ,sys,metadata` | Top-level passed | Failed | Ignored |
|---|---:|---:|---:|
| none | 73 | 0 | 0 |
| `sync` | 74 | 0 | 0 |
| `unchecked` | 71 | 0 | 0 |
| `sync,unchecked` | 72 | 0 | 0 |

All twelve target results returned Cargo 0, and all three selected F22 tests
visibly ran and passed in every profile. The public scripts use the
registered `SysPackage` against real absolute/relative symlinks and a
symlink-parent configured root. Fresh `std::fs` readbacks verify written
target bytes, while lexical sentinels remain untouched. The F19 test is
included in the raw counts but reports `filesystem rejects non-UTF-8 fixture
with EILSEQ` in every suite; it is not an F19 behavior pass.

## Custody, proof and limits

Original records are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-f22/`.
All 35 files verify against `SHA256SUMS`, manifest SHA-256
`9c7d2a60196a2569e61849c2d9771b1344ea7f017d89e07ad0d6323ddd300283`.
The saved `launch.sh` records a 1,800-second bound; `run_scoped.py` returned
0. The scope used an owned unique absolute `TMPDIR` under
`~/.local/share/agent-builds/rhai/`, private `CARGO_HOME` and Cargo target
under `AGENT_RUNTIME_DIR`, and three jobs. The preflight recorded ample disk
above the project 16 GiB reserve and provisional 8 GiB additional-peak
estimate. After evidence export the runner removed its private runtime; the
empty outer session was removed and independently read back absent before
the original manifest was made. No foreign work or Windows VM was touched.

This closes only the three named native Darwin F22 cases under these four
profiles. Native Windows path semantics, F19 on macOS, other feature/toolchain
rows, Ticket 02/03, A–F and release acceptance remain open.
