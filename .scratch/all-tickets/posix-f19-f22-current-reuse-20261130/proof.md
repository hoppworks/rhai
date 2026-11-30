# Current native POSIX F19/F22 filesystem profile reuse (2026-11-30)

Status: one read-only combined independent Standards and Spec review **PASS**
for ten exact selector/host/profile rows. No new build or test was launched.

## Accepted behavior

Native LLLM Linux x86_64/Rust-Cargo 1.77.2 accepts F19
`test_non_utf8_file_name` under both
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde`. The test creates the raw
`bad\xFF.txt` filename and then invokes public Engine/registered SysPackage
`read_dir`, expecting both `SysError::NotUtf8` and typed kind `NotUtf8`.
Both `--nocapture` logs show the test passed without the only permitted
fixture-skip diagnostic. A creation error other than EILSEQ would panic.

On native Darwin arm64 and LLLM Linux x86_64, under those same profiles and
toolchain, F22 accepts the two unchanged `tests/sys_fs.rs` selectors
`test_unrestricted_symlinks_follow_host_semantics` and
`test_unrestricted_symlink_then_parent_uses_host_resolution`. Public Rhai
scripts read/write/copy/remove through real absolute and relative symlinks;
fresh host reads confirm selected target bytes and preserved targets. The
parent-resolution case checks the OS-selected write and absence of the
lexical substitute. These are eight F22 rows.

The two Darwin F19 runs print the EILSEQ fixture-creation diagnostic and
return before `NotUtf8`. They provide **no** macOS F19 behavior proof. The
later-added `tests/sys_policy.rs` F23/P14 assertions are also outside this
reuse.

## Source binding, controls and original receipts

The four previously retained full integration-suite evidence folders are:

- `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-numeric-darwin/`
- `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-numeric-linux-lllm/`
- `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-metadata-sync-darwin/`
- `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-metadata-sync-linux-lllm/`

Numeric source head `5fbc738f1110a68216c6634aab67fea719f6dcd1` and
metadata source head `e6437fe3bd7935f7ef318dbfb8f7f36ac797d597`
retain byte-identical `tests/sys_fs.rs`, `src/packages/sys/fs.rs`,
`Cargo.toml` and `Cargo.sys-msrv.lock` through the reviewed current fork
head. The original manifests and post-run lock hashes bind optional lock
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Each named selector visibly passed in its real `sys_fs` target; compile,
GREEN Cargo and outer runner statuses are zero, with native host/toolchain
and exact private-session cleanup receipts. Other deliberately nested test
controls in the full logs do not alter these top-level results.

The previously accepted Linux F19/F22 controls in
`linux-filesystem-msrv-20261025/` calibrate the error assertion and two
host-semantics expectations. The Darwin controls in
`darwin-f22-20261130/` calibrate specific post-effect host readbacks.
These are historical assertion-sensitivity controls, not fresh REDs for
the two new profiles or proof that every assertion was mutated. Current
GREENs establish the new source/lock/runtime behavior.

The combined review, prompt, status and checksums are retained in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-f19-f22-reuse-review/`.
The ten rows do not close full F19/F22, Ticket 02, macOS F19, Windows,
other profiles/toolchains, integrated CI or release.
