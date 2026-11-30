# F19 native macOS Rock Ridge fixture custody

- Owner: this Rhai implementation session only.
- Purpose: present an actual `bad\xFF.txt` directory entry to the native
  macOS public `read_dir` acceptance test; no foreign volume or process is used.
- Linux source: `/root/projects/rhai-dev-infra/verification-20261130-f19-iso-probe/stage/`.
  `create.py` wrote the raw filename and payload `native-invalid-byte-fixture\n`.
  `genisoimage -R -iso-level 3` made the read-only ISO. Linux `isoinfo -R`
  listed raw bytes `2f 62 61 64 ff 2e 74 78 74 0a`.
- ISO SHA-256: `f5712871c552e27bd0d8966b2322995d7d82e2ba21b9452f0c7e841714f13d77`.
  Mac copy: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-f19-iso-probe/invalid-name.iso`.
- Native macOS read-only mount: `/dev/disk7` at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-f19-iso-probe/mount`.
  Original attach receipt: `attach.log`. Initial host readback returned
  `b'bad\xff.txt'`, UTF-8 decode failure and exact payload bytes.
- The native F19 focused test and five GREEN profiles completed before
  2026-11-30 22:00 Europe/Berlin. `/dev/disk7` was ejected, the exact empty
  mount directory removed and the mount absence read back. The Workhorse
  staging file/directory and duplicate ISO were removed after the Mac ISO
  hash and source logs were exported. `remote-cleanup.log` records this.
  The small immutable Mac ISO and evidence remain for source-bound reuse.
- The public Rhai `read_dir` results are recorded separately under
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-f19-native-darwin/`.
