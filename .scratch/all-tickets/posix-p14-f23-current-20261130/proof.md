# Current native POSIX P14/F23 policy profiles (2026-11-30)

Status: one independent combined Standards and Spec review **PASS** for eight
exact selector/host/profile rows. This closes only these P14/F23 feature rows.

## Contract and native result

The two selected `tests/sys_policy.rs` cases passed on native Darwin
arm64/kernel 27.2.0 and Workhorse Linux x86_64/kernel 7.3.5, with
Rust/Cargo 1.77.2, under `testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde`:

- F23 `test_absolute_path_through_symlinked_root_ancestor` reads through
  alias and canonical root spellings, denies a write and outside read, and
  independently reads the original host byte from the real file.
- P14 `test_configured_root_symlink_then_parent_uses_os_resolution` uses
  OS-selected symlink/parent root resolution. Public Engine reads and writes
  the real selected root, while fresh host reads confirm the real output and
  unchanged lexical marker/substitute.

In each host/profile, the F23 wrong-host-byte control and P14 wrong-lexical
control each returned Cargo 101 at their named assertions after the real
Engine/host readback, with one failed libtest. The restored full `sys_policy`
target passed with both named selectors and zero failures: Darwin 27 and 28
tests, Workhorse 25 and 26. The other policy tests in those full targets are
not accepted by this packet.

## Source, inputs and custody

Both hosts reused the same corrected immutable curated source archive from
fork head `bab7fe85525b7f6ab78771f2ce1a94c979d0895e`, SHA-256
`cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`,
already retained with the current X36 packet. The relevant source and
build-input files remain unchanged through the reviewed current fork head.
Both recorded `tests/sys_policy.rs` SHA-256
`305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`
and optional `Cargo.sys-msrv.lock` SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The post-run lock hashes agree. The same extracted source copy served RED
and GREEN; runner commands set only process environment variables, not
test-source mutations. No post-run test-file hash was retained, so its
unchanged state within each invocation is procedural, not separately
demonstrated by a post-run manifest. The older large-suite logs predate
the two strengthened assertions and were not reused for them.

The Mac originals, verified Workhorse mirror, scripts, full logs/statuses,
host/toolchain/input receipts, per-host `SHA256SUMS`, independent review and
source-archive references are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-p14-f23-matrix/`.
The Workhorse originals remain at
`/root/projects/rhai-dev-infra/verification-20261130-current-p14-f23-matrix/`.
Each host used one owned absolute `TMPDIR` session, a 1,800-second scoped
runner, private `CARGO_HOME` and Cargo target, and three jobs. Both runners
returned zero and removed their private runtimes and empty owned sessions;
separate later host checks found both exact session paths absent. The shared
Cargo download caches were only read before private copies were used.

The prior base P14/F23 proofs remain valid at their original scope. This
packet does not close full P14/F23, Ticket 02, other profiles/toolchains,
Windows, integrated CI or release.
