# Native POSIX X18 evidence reuse — 2026-11-30

Accepted: fourteen **recorded-source** native Darwin arm64 and LLLM Linux
x86_64 rows for `stdin: ()` through the public Rhai `Engine`, registered
`SysPackage`, `run_raw`, and a real re-executed child. Rust/Cargo is 1.77.2
and the optional lock is SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`
for each current integration GREEN. Acceptance is bound to each original
suite's source revision and feature profile; it does not declare every row
at this proof's later fork HEAD, Windows, `no_index`, Ticket 03 or release.

| Feature suffix after `testing-environ,sys,net` | Darwin original directory under `/Users/hoppworks/projects/rhai-dev-infra/` | Linux copied original directory under the same root | Source revision |
|---|---|---|---|
| none | `verification-20261130-darwin-current-sys-net/` | `verification-20261130-linux-current-sys-net-lllm/` | Darwin `b9b0bdd6b`, Linux `84c1c8511` |
| `unchecked` | `verification-20261130-current-unchecked-darwin/` | `verification-20261130-current-unchecked-linux-lllm/` | `6c2ee5655` |
| `f32_float` | `verification-20261130-current-numeric-darwin/` (`f32-green`) | `verification-20261130-current-numeric-linux-lllm/` (`f32-green`) | `5fbc738f1` |
| `only_i32,no_float` | same numeric root (`onlyi32-nofloat-green`) | same numeric root (`onlyi32-nofloat-green`) | `5fbc738f1` |
| `metadata,serde` | `verification-20261130-current-metadata-sync-darwin/` (`metadata-serde-green`) | `verification-20261130-current-metadata-sync-linux-lllm/` (`metadata-serde-green`) | `e6437fe3b` |
| `sync` | same metadata/sync root (`sync-green`) | same metadata/sync root (`sync-green`) | `e6437fe3b` |
| `sync,unchecked` | `verification-20261130-posix-sync-unchecked-darwin/` (`sync-unchecked-green`) | `verification-20261130-posix-sync-unchecked-linux-lllm/` (`sync-unchecked-green`) | `fa4248cd1` |

All fourteen original GREEN status files are 0, and their logs report the
top-level `unit_stdin_means_immediate_eof ... ok`. Each suite's runner
returned 0 and its original package proof binds commands, feature flags,
native host, source, lock, manifest and exact cleanup. All ten local
`SHA256SUMS` inventories were rechecked successfully. The test's public
`run_raw` call supplies unit stdin with a five-second bound; its child
returns `stdin-eof` and the normal test then checks the child-written exit
record and direct-child absence (`ESRCH`). This proves completion within the
test bound, not scheduler-independent latency.

The previously accepted [Darwin X18 proof](../darwin-x18-unit-stdin-20261008/proof.md)
binds attempt02 RED 101 and attempt03 GREEN 0 at the **same** revision
`bcb524b866103f9a684b8da41725c802a00d2458`, lock SHA-256
`2ba4b3a0807e32b613ff2e972b893c3fd2e0923fd91803611963f09e93265425`,
`testing-environ,sys`, Darwin arm64 and Rust/Cargo 1.93.0. Attempt02 changed
only expected `stdin-eof` to `stdin-not-eof`. Its raw log reaches the intended
stdout equality assertion and reports libtest `0 passed; 1 failed`; an old
output parser missed the interleaved failure text. Attempt03 restored the
expectation and passed. The RED happens **before** `assert_child_record`, so
it proves assertion sensitivity, not reaping. The GREENs execute the later
record and reaping assertions.

The complete current `unit_stdin_means_immediate_eof` test body is byte-identical
to the old baseline (SHA-256
`68fb0d07d5e46f6576b6ee5544f2c4bd86f87c9565491d4d13922e3b43b7f864`),
as is the child fixture's stdin-reading branch (SHA-256
`30594ddddda5c16077053c43fdeeea68c4e9a1f0ba8abd8d2f99826d0503e407`).
Other fixture branches changed but are not selected: the test uses
`env_clear: true` and supplies only the fixture, record and stdin-read
variables. The old RED transfers **only** the unchanged equality assertion's
sensitivity; distinct source, lock, host and features are supplied by each
row's own native GREEN. The sole `src` difference from the Linux base-suite
revision to this HEAD is in `#[cfg(test)]` process unit-test helpers, outside
the integration-test runtime path. No build was repeated for this reuse.

An independent combined Standards/Spec/acceptance review returned PASS
for the fourteen named rows and these limits. Its prompt, result and checksum
inventory are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-x18-reuse/`;
the five-file `SHA256SUMS` hashes to
`6fe59c2424108425e41c1d577c359d3b944e08b9c9f1c62234c5d4d014cffcd8`.
All prior source-specific X18 proofs retain their original scope.
