# Native POSIX R6: rendered comments on every registered function

Status: accepted for the exact native POSIX metadata profiles below after one
combined independent Standards PASS / Spec PASS review. Windows, `no_index`,
`no_object`, other feature combinations and integrated release remain open.

## Public contract and source

The private fork parent is `150dd83023f35c91fa932ce737fdd520f869b063`.
The change adds package-isolated public `Engine::gen_fn_metadata_to_json(false)`
tests in `tests/sys_policy.rs` and `tests/net_metadata.rs`. Each registers its
actual package into `Engine::new_raw()` and requires a nonempty rendered
`docComments` entry on **every** exported function and overload. The prior
metadata tests still verify selected semantic comments, parameter names,
types, overloads and return types. This is a read-only metadata contract;
it needs no invented filesystem or TCP effect.

The initial Net test exposed a real R6 defect: `NetError.to_string` had no
rendered comment. The only tracked source-archive change from that failing
Net run to the restored run is one accurate Rust doc comment in
`src/packages/net/error.rs`. The initial archive SHA-256 is
`43a704e10179aa11e0360954be12e8278d20b9b4c36bb161d1b04c6d62ab243c`;
the final, identical-on-both-hosts 515-input archive is
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
`source-delta.txt` in the final Darwin originals checks every regular archive
entry and identifies only `src/packages/net/error.rs` as changed. The Sys
test and relevant Sys source match the final revision across the two Darwin
runs. All commands used Rust/Cargo 1.77.2 and private `Cargo.lock` copied
from tracked `Cargo.sys-msrv.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

## Test-first results

| Host and features | Intended assertion control | Full target result |
|---|---|---|
| Darwin `testing-environ,sys,metadata,serde` | Wrong `read_file` comment phrase: Cargo 101, 0/1 | `sys_policy` 29/0/0; all 70 Sys function entries have comments |
| Darwin `testing-environ,sys,net,metadata,serde`, initial | Wrong `connect` phrase: Cargo 101, 0/1 | `net_metadata` 2/1/0: actual missing `NetError.to_string` comments |
| Darwin same Net features, fixed | Existing control reused; only the doc comment changed | `net_metadata` 3/0/0; all 44 Net entries have comments |
| Workhorse Linux `testing-environ,sys,net,metadata,serde`, fixed | Wrong Sys and Net phrases: two Cargo 101, each 0/1 | `sys_policy` 27/0/0 and `net_metadata` 3/0/0; 70 Sys and 44 Net entries have comments |

The intended controls fail on named assertions after the real Engine metadata
was generated. The initial Net 2/1/0 is classified as a **product defect**,
not an accepted GREEN. Full restored targets also retain R7 catchability and
the existing metadata semantic/signature assertions. Pre/post build-input
hashes match in every run. No broad suite or native Windows result is inferred.

## Originals, review and cleanup

- Darwin Sys originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-r6-sys-metadata-darwin/`;
  19-file `SHA256SUMS` hash
  `4e7a2d3a1b83da98580951561e7343df8fed5b313acc6475b8645f9e61aad68a`.
- Darwin initial Net originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-r6-net-metadata-darwin/`;
  19-file manifest hash
  `83c51d38dfe8124aa355a2d1e0e3b477c9481dd8de3fcf0ba130cae465e2202e`.
- Darwin fixed Net originals:
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-r6-metadata-fix-darwin/`;
  22-file manifest hash
  `1f87eab210f01a35edb963876f81b93bbf1fff14fb7a853fdc5a53edb7a00547`.
- Workhorse originals:
  `/root/projects/rhai-dev-infra/verification-20261130-r6-metadata-linux-workhorse/`;
  21-file manifest hash
  `7e0d7a75ef04455d5089034691a2f88cb606c7d0243b98a3644c1086e0ce8800`,
  verified on Workhorse and in the Mac `verification-20261130-r6-metadata-linux-mirror/` copy.

Every scoped runner returned 0, exported per-Cargo statuses and removed its
private runtime. Each exact empty outer session was retired and read back
absent. No foreign builds or VM sessions were touched. The independent review
in the fixed Darwin folder, SHA-256
`08957e6c32aecb783b1bd48e3a8d817b0f796fbe6e9f214852fc613015d6cbd5`,
found no blocking Standards or Spec issue and accepted only these R6 profiles.
