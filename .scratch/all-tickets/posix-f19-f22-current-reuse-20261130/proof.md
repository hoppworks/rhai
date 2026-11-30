# Current native POSIX F19/F22 filesystem profile reuse (2026-11-30)

Status: 43 named rows accepted. The initial ten selector/host/profile rows
passed one read-only combined independent Standards and Spec review; the
33-row extension passed its focused [combined review](independent-review-extension.md)
(Standards PASS, Spec PASS; SHA-256
`a1a19cc8534f48f23c99c73ea6eae6bb701675934c2ed2d1cdf383772983d535`).
No new build or product test was launched for either reuse step.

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
The initial ten rows do not close full F19/F22, Ticket 02, macOS F19,
Windows, other profiles/toolchains, integrated CI or release.

## Additional current-profile F19/F22 rows — accepted

The existing full `sys_fs` target logs add five native LLLM Linux F19
`test_non_utf8_file_name` rows: base, `unchecked`, `sync,unchecked`,
`only_i32,no_float` and `sync`, each with `testing-environ,sys,net`.
Each raw-byte fixture creation succeeded: the named test passed without the
only permitted EILSEQ skip. The current public Engine/registered SysPackage
`read_dir` assertion checks both `SysError::NotUtf8` and the typed script
kind. These add to the previously reviewed `f32_float` and
`metadata,serde` rows, making seven **named Linux** profile rows.

The same saved suites add both F22 selectors on native Darwin and LLLM
Linux under seven more exact profiles. They use public Rhai scripts to
read/write/copy/remove through real absolute and relative symlinks, then
fresh host-file readback; the parent-resolution selector checks the
OS-selected target and the absence of the lexical substitute. Both
selectors passed once in the full top-level `sys_fs` target in each
host/profile cell, with Cargo 0 and no top-level failures. Together with
the initial two profiles, this makes nine profiles on two hosts for the
two named F22 selectors, or 36 rows.

The parent evidence root is `/Users/hoppworks/projects/rhai-dev-infra/`;
each directory below starts with `verification-20261130-`. The table names
the exact saved GREEN log stem (append `.log` and `.status`):

| Feature suffix after `testing-environ,sys,net` | Darwin directory / stem | Linux directory / stem | F19 | F22 selectors |
|---|---|---|---|---|
| base | `darwin-current-sys-net / green` | `linux-current-sys-net-lllm / green` | Linux pass; Darwin EILSEQ | both pass on both hosts |
| `unchecked` | `current-unchecked-darwin / green` | `current-unchecked-linux-lllm / green` | Linux pass; Darwin EILSEQ | both pass on both hosts |
| `sync,unchecked` | `posix-sync-unchecked-darwin / sync-unchecked-green` | `posix-sync-unchecked-linux-lllm / sync-unchecked-green` | Linux pass; Darwin EILSEQ | both pass on both hosts |
| `only_i32,no_float` | `current-numeric-darwin / onlyi32-nofloat-green` | `current-numeric-linux-lllm / onlyi32-nofloat-green` | Linux pass; Darwin EILSEQ | both pass on both hosts |
| `sync` | `current-metadata-sync-darwin / sync-green` | `current-metadata-sync-linux-lllm / sync-green` | Linux pass; Darwin EILSEQ | both pass on both hosts |
| `no_index,sync,metadata` | `noindex-sync-metadata-darwin / green` | `noindex-sync-metadata-linux-lllm / green` | cfg-excluded | both pass on both hosts |
| `no_index,sync,metadata,unchecked` | `posix-sync-unchecked-darwin / noindex-sync-metadata-unchecked-green` | `posix-sync-unchecked-linux-lllm / noindex-sync-metadata-unchecked-green` | cfg-excluded | both pass on both hosts |

All twelve unique original `SHA256SUMS` manifests were checked against
their actual local files, including the exported Linux originals. Their
SHA-256 values, in table order (Darwin then Linux; pair 3 also supplies the
final profile), are:

1. `cb9e94a4500d2aef5d416b5bebbf902be77b89f32ee4469a259eff5113bce96f`, `aeb9cd73b45303ecf77ab3fffa540308df47e5c71e7381422de116322ca002b7`;
2. `194e1aa5ef8d18f7caf92e7b009ede68e687b11180e4846e410c45ab92150335`, `688defad79552499c5b87c43a51a6d52c3ef72e33905e4d08c098882ef69175a`;
3. `2876db3c93033161e13802b503af6020b2cae6150e17672b13584fa9361ba82d`, `0d6037b386cfe86834b9e0d8fb74457e6a7740a73d55d4c395b8901bae8015a1`;
4. `c2ab275c44c4768ef6205e79b4b5fd1619e4c2c0b4234e8faa6fb8896053b4c7`, `a84e3cc3e210c458072efba6b07ed2ee9b263cca17dd9aa44f4a3b5442a292da`;
5. `ad7e42e01b60973906d903899fe6f195a563b96ea41360e6a61df04797a4bdb2`, `5b0675e246ca0a2fe1feea415687d3bf49c95e2d1350676b329a1d7bd2fe2990`;
6. `91d5d3e77abca010ae2c5478dbb151fcf1bbda55bedf8306d255ccb7c835cab8`, `7793f60a0e7218cd0893a5828b4a6e3231d08f3c655fe6737aa09c225f5a670e`.

The binding revisions in those original proofs are `b9b0bdd6`, `84c1c851`,
`6c2ee565`, `fa4248cd` (source archive `d34858c2` plus an unrelated
`tests/sys_env.rs` overlay), `5fbc738f`, `e6437fe3` and `4a745f86`.
From each execution binding to current main, the F19/F22 selected
`tests/sys_fs.rs`, `tests/sys_support/mod.rs`, `src/packages/sys/fs.rs`,
`Cargo.toml` and pinned `Cargo.sys-msrv.lock` remain byte-identical.
Their current SHA-256 values are respectively
`e1d0e35aa855341a5b19ad92e49f2e9f8f4075f262ba2e050a7a7deb68afd9ba`,
`316c7cc75590b2a0a37dec8a7eed664ac43268d9f9e07159c56d29149f57a811`,
`5721967d6fce9f5a463432ccab46caf95a334c6c45ab9f96113df4e4ecf6e4e6`,
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`,
and `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The prior Linux F19 and Darwin F22 wrong-expectation controls retain their
accepted, source-bound assertion-sensitivity scope; no new per-profile RED
is claimed. The earlier full-suite proofs retain their cleanup receipts;
this extension created no build or process resource.

Darwin F19 still exits after EILSEQ on all five index-enabled profiles and
is **not** accepted. `no_index` excludes F19 completely. This extension
does not close other filesystem cases, Windows, native macOS F19, Ticket 02
or the release matrix.
