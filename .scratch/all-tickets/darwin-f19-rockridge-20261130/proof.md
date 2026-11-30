# Native Darwin F19 `NotUtf8` on a raw Rock Ridge name — 2026-11-30

An owned read-only ISO9660/Rock Ridge image exposes the actual directory
entry `bad\xFF.txt` on native macOS. Workhorse `genisoimage -R -iso-level 3`
created the image from a raw-byte Linux file. `isoinfo -R` listed byte `FF`;
native macOS `os.listdir(bytes_path)` returned `b'bad\xff.txt'`, strict
UTF-8 decoding failed, and host file reads returned the exact payload
`native-invalid-byte-fixture\n`. The 360,448-byte [ISO](invalid-name.iso)
SHA-256 is `f5712871c552e27bd0d8966b2322995d7d82e2ba21b9452f0c7e841714f13d77`.
The [fixture source](create.py) and [custody](fixture-custody.md) retain
creation, original paths, owner, mount identity, export and exact retirement.
Earlier APFS, HFS+ and FAT probes remain historical limitations; this ISO
supplied a different, working native filesystem route.

The existing F19 `tests/sys_fs.rs::test_non_utf8_file_name` gained a macOS
branch selected by `RHAI_TEST_NON_UTF8_DIR`. Before the public Engine call it
requires the raw invalid filename and exact host payload. It registers
`SysPackage` with a read-only root at that mount, calls Rhai `read_dir(".")`,
requires typed `SysError::NotUtf8` and script kind `NotUtf8`, then reads the
host payload again. The ordinary APFS path and Linux behavior remain in the
same test. Only this test file changed, SHA-256
`e04fe58cb30f7367045c0dcc09b2e6bea1ab568ba1968593e2199236f2d32d6f`.
The unchanged production FS source SHA-256 is
`5721967d6fce9f5a463432ccab46caf95a334c6c45ab9f96113df4e4ecf6e4e6`.
The [archive comparison](source-archive-comparison.txt) explains the overlay;
the 515-file archive SHA-256 is
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`
and the copied optional lock SHA-256 is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

Native Darwin arm64/kernel 27.2.0, Rust/Cargo 1.77.2, ran one deliberately
wrong script-kind assertion under `testing-environ,sys,net`. Cargo returned
101 with the intended `deliberately wrong NotUtf8 kind after native readback`
assertion, after the raw-name, host payload and public typed-result checks.
Restoring the expected kind gave five Cargo 0 results with one selected test
passing each: base `testing-environ,sys,net` and the same plus respectively
`sync,unchecked`; `metadata,serde`; `f32_float`; and
`only_i32,no_float`. The selected test did not take its APFS EILSEQ skip in
any of these results. The [saved commands](commands.log) record the exact
source cwd, mount, features and selector before each invocation;
[validation](validation.txt) checks all statuses, markers, input/lock hashes,
runner result, host readback and owned cleanup. The single base RED calibrates
the same assertion in the other profiles, not separate profile REDs.

The bounded [run script](run.sh) and [launcher](launch.sh) used the existing
`tools/run_scoped.py --timeout 1800` runner, SHA-256
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
An absolute unique `TMPDIR` under `~/.local/share/agent-builds/rhai/`
contained a private Cargo home and target under `AGENT_RUNTIME_DIR`; two
Cargo jobs shared that one build scope. The outer runner exited zero and
removed the exact own scope. Original logs and 41-entry
[validated manifest](SHA256SUMS), SHA-256
`e50117d2fe8d745054606a92e3a99f12ed8762dd9e1376dc1e450e7920258f04`,
are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-f19-native-darwin/evidence/`.
The original mount `/dev/disk7` was read-only, was ejected after a final raw
[host readback](native-final-readback.txt), and its exact empty mount path
was removed; [detach](detach.log) and [absence](mount-after-detach.txt)
receipts are retained. The Linux staging file/directory and duplicate ISO
were removed after export; the immutable Mac ISO remains for reproducibility.

Independent read-only combined [Standards/Spec review](independent-review.md)
returned PASS/PASS with no concrete blocker. It validated the 41-file
manifest and source/lock/ISO hashes, the post-readback RED and five GREEN
logs, exact features and the detach/scope cleanup receipts. The result
establishes only these five native macOS F19 feature rows. The default APFS
fixture path still skips with EILSEQ when no external mount is supplied.
Windows, `no_index` exclusion, other feature/OS combinations, Ticket 02
and release acceptance remain open.
