# Independent combined P11 review — 2026-11-30

Standards: **PASS**. Spec: **PASS** for the reviewed P11 slice. No actionable
findings.

The reviewer checked the current test, Unix and optional-lock hashes, both
original/mirrored checksum manifests, the two intended post-readback RED 101
controls, seven selected GREEN 0 results per host, feature commands,
child-file/PID/reaping markers, and recorded scoped cleanup. The review was
read-only and ran no build or test.

Supported scope: native Darwin arm64 and Workhorse Linux x86_64 on Rust/Cargo
1.77.2. The scalar `run` test denies absolute, parent and symlink escape in
four named profiles. The opened-root test exercises `run_raw` and `spawn` in
three named profiles, including `run_raw` symlink denial. The deliberate REDs
were observed only in the combined profile; they calibrate identical
assertions in the other GREEN profiles.

Marker absence is not a census of transient processes. Windows, other feature
combinations and full P11/Ticket 03/release acceptance remain open. Historical
evidence retains its recorded source binding.
