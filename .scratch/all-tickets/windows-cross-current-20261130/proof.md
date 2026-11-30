# Current-lock Windows target compiler preflight — 2026-11-30

## Named result

From native Darwin arm64, Rust/Cargo 1.77.2 successfully checked the current
private-fork Rhai library for the already installed
`x86_64-pc-windows-msvc` target under eleven named feature profiles. This is a
cross-target compiler preflight for the later Windows guest run, not native
Windows execution, Engine behavior, a real OS readback, or release acceptance.

## Exact input and dependency binding

The fork `main` base was `75d9fc1eaf87802299ff98fbe78f48a3e135e19d`.
The 516-file source archive from `af209d129139a5456e647a6779e92d30dc6518a5`
has SHA-256 `f2a3f0b5e2879365f4212c8d5a919c0aa5826b7e11ccb5b1469b6632ee79598b`.
Between that archive commit and the base HEAD, the only changed library,
manifest, build-script, codegen or Cargo-configuration input is the Unix
process source; its complete current overlay SHA-256 is
`6426c1ed589fdbe6cddb2819cd4458f05b1f7250c8cf83f3052f4430b081fc33`.
The Windows code path itself is unchanged in this interval. `Cargo.toml` is
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
The exact optional `Cargo.sys-msrv.lock` copied to `Cargo.lock` is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The scoped runner SHA-256 is
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
The original `commands.log`, `inputs.sha256`, toolchain versions and installed
target inventory are retained with every compiler result.

The earlier native Windows release-matrix lock is retained at
`../windows-rhai-native-20261028/release-matrix-windows-20261028/combined-default-attempt01/media-input/Cargo.lock`
with SHA-256 `12084a90214418632e80bbaf95983925c2c3886f57f40e2a305b4a1ec353d802`.
It differs materially: the old `cap-primitives` 4.0.3 lock entry uses
`windows-sys` 0.60.2, whereas the current entry uses 0.61.2, and the locked
`clipboard-win` version differs (5.4.1 versus 5.4.0). Both files were read;
no claim of identical Windows dependency closure is made. Historical native
behavior proofs retain their own source/lock applicability and do not alone
certify the current lock.

## Command and result

Each command was `cargo +1.77.2 check --locked --target
x86_64-pc-windows-msvc --lib --features <profile>` from the extracted source
CWD. The exact feature strings are in `commands.log`.

| Profile | Status |
|---|---:|
| `testing-environ,sys` | 0 |
| `testing-environ,net` | 0 |
| `testing-environ,sys,net` | 0 |
| `testing-environ,sys,net,sync` | 0 |
| `testing-environ,sys,net,no_index,sync,metadata` | 0 |
| `testing-environ,sys,net,metadata,serde` | 0 |
| `testing-environ,sys,net,only_i32,no_float` | 0 |
| `testing-environ,sys,net,unchecked` | 0 |
| `testing-environ,sys,net,f32_float` | 0 |
| `testing-environ,net,no_object` | 0 |
| `testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float` | 0 |

All eleven logs show Rhai compilation, Cargo completion and no compiler
error. The shell invocation returned 0 in this session, but its redirected
outer log is empty and no separate outer-status receipt was exported; the
stored proof therefore relies on the eleven original Cargo status files,
not an independently verifiable outer status. An initial post-run log checker
expected Cargo's `Checking rhai` wording, but this build logged `Compiling
rhai`; the corrected read-only checker accepted all saved status-0 logs
without another build. `verified.txt` records the eleven final checks.

Original logs and scripts are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-windows-cross-current/`.
The 34-file original SHA-256 manifest is
`b3129138a86c10cccc8e04d8c265586143bb6918ef2286a194ee9599b1daa18e`;
it was checked after export. A separate read-only filesystem check found the
exact private runtime and owned session path absent after the scoped run. No
native Windows guest, foreign VM, or existing build was modified.

## Current Windows integration-test target addendum

At the same fork-main source and optional lock, a later owned Darwin scope ran
`cargo +1.77.2 check --locked --target x86_64-pc-windows-msvc --tests` for
three exact profiles: `testing-environ,sys,net`,
`testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float`, and
`testing-environ,net,no_object`. Each Cargo status is 0, with a completed
target check and no compiler error. `--tests` checks the test targets enabled
by each profile, including their Windows-gated source, but executes no test.
It does not prove a Windows process, file, socket or guest readback.

The source archive and current Unix overlay above were reused. The only test
files changed since the archive commit were overlaid from fork main:
`tests/sys_process.rs` SHA-256
`bdce4d6526dfcade2d762b2cf456e40db8e8c0f91fdb3fcd2a4e5314c90cc8b5`,
`tests/sys_process_darwin_zombie.rs`
`c06c6cd3003f0c076f1418eb0905b41277d4a016482480472ce6a5e104254c72`,
and `tests/sys_process_natural_echild.rs`
`66e1027d0967e6529112f22c93b815587684b5d78c10fc55338235ad0e086f2a`.
These three files are Unix/macOS gated; the Windows-specific test files and
`tests/sys_support/mod.rs` match the source archive. The current lock and
Rust/Cargo 1.77.2 pins are unchanged. `commands.log` records the extracted
source CWD and exact three feature strings; `inputs.sha256` records all
overlays, Cargo inputs and the shared test helper.

Original test-target logs, statuses, script, source overlays and
`cleanup-readback.txt` are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-windows-test-cross-current/`.
The separate 22-file SHA-256 manifest is
`130ca5de9262cc6bb4144dc8293001bae2f3e87a13cdd47726152a1bd25f363a`.
It validates after export. The exact runtime and session directories are
absent. As in the earlier library preflight, the original outer runner status
was not exported separately; this addendum relies on the three original Cargo
status files and logs. Independent combined review of this addendum returned
Standards **PASS** / Spec **PASS**; see
[combined-review.md](combined-review.md). The reviewer made no edits or builds.

## Review and next dependency

The [single combined review and focused recheck](combined-review.md) first
returned Standards **BLOCK** / Spec **PASS**:
the eleven compiler checks were supported, but the prior proof and plan
overclaimed an exported outer runner status. This proof now states the missing
receipt and uses the original Cargo statuses. Focused recheck returned
Standards **PASS** / Spec **PASS** without another build or edit by the reviewer.
The next native Windows release step still needs a usable owned RhaiTest guest
session, then current
source/lock runtime checks with actual Windows Engine, filesystem, TCP and
process effects plus independent guest/host readback. The password-expiry
access issue is unresolved; this compiler preflight does not close it.
