# Pinned optional `sys`/`net` MSRV Cargo entry

The repository now carries `Cargo.sys-msrv.lock` for the optional packages'
Rust/Cargo 1.77.2 entry. It is a byte-for-byte copy of the previously accepted
resolved v3 lock at
`.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/attempts/07/Cargo.lock.initial`,
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The existing `Cargo.msrv.lock` remains the core Rust 1.66.0 lock. Neither the
manifest nor package source changed. This establishes a reproducible Cargo
entry; it does not complete the native release matrix.

## Current-source checks

- Fork-main base `6d69cf77f58d15b89a68df3c56d8895f4ea31094` plus the new
  lock, native macOS 27.2.1 arm64, Rust/Cargo 1.77.2. `Cargo.toml` SHA-256
  `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
- With the core `Cargo.msrv.lock` copied to `Cargo.lock`, `cargo +1.77.2
  metadata --locked --format-version 1 --features testing-environ,sys,net`
  failed 101 because the lock requires an update. With
  `Cargo.sys-msrv.lock`, `cargo +1.77.2 check --locked --features
  testing-environ,sys,net --lib` passed natively, and the same check with
  `--target x86_64-pc-windows-msvc` passed as a compile-only cross-target
  check. `Cargo.lock` remained byte-identical after both checks.
- In a second owned invocation, the documented `cargo +1.77.2 test --locked
  --features testing-environ,sys,net --test sys_policy --test sys_env --test
  sys_fs --test combined_sys_net --test net_connect --test net_listen` exited
  0 on native macOS: six targets, 86 passed, zero failed/ignored/filtered.
  The lock remained byte-identical. This is a contributor command check, not
  an assertion-control or native Windows proof.

Both successful invocations declared one heavy run, three Cargo jobs and
finite outer deadlines before launch; source copies, Cargo home, target and
temp files were private. Both exact session scopes are absent. Their raw
commands, source/lock hashes, statuses and logs remain local and unpublished
at `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-optional-msrv-lock/`
and `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-optional-msrv-lock-contributor-attempt02/`.
The first contributor-script attempt completed the six green test targets but
its own zsh bookkeeping failed on the reserved variable `status`; attempt 02
records the command and runner exits as 0 and is the accepted entry check.

This does not enable GitHub Actions. Core Rust 1.66.0 behavior, native Linux
and Windows execution, remaining feature combinations, and release acceptance
retain their separate gates.

The independent combined Standards/Spec review found no remaining issue. It
checked the exact archived lock identity, command statuses, native/cross-target
scope, absent runner scopes and the contributor instructions' refusal to
overwrite an existing ignored `Cargo.lock`.
