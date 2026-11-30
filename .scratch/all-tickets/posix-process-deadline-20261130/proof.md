# Native POSIX X19/X20 process deadlines — 2026-11-30

Accepted named rows: native Darwin arm64 and LLLM Linux x86_64,
Rust/Cargo 1.77.2, under `testing-environ,sys` and
`testing-environ,sys,sync,unchecked`. Public Rhai `Engine` calls the
registered `SysPackage` against real OS children. X19 covers `run_raw` and
`run` with a 100 ms API deadline, retained bounded partial stdout/stderr,
`timed_out=true`, incomplete streams, child-written readiness records and
direct-child reaping (`ESRCH`). X20 covers normal exit 0 before its five-second
deadline, `timed_out=false`, complete empty streams and child exit/reaping.
The 100 ms API deadline is not a scheduler-independent latency guarantee.
Windows, other features, the whole Ticket 03 and A–F/release remain open.

The first candidate added opt-in final wrong result expectations after the
child readbacks. On each host, X19 and X20 RED controls exited Cargo 101 at
their intended assertions with libtest `0 passed; 1 failed`. Both tests
restored GREEN 0/1 under base and `sync,unchecked`; pre/post input hashes
matched and the owned scopes were removed. The combined independent review
BLOCKED **only X19**: its held child could loop indefinitely if the API
deadline failed, and the test lacked an independent per-test watchdog.
The reviewer accepted the X20 evidence; the first attempt is preserved,
not rewritten or classified as a product defect.

The corrected X19 fixture supplies `RHAI_SYS_PROCESS_HOLD_FOR_MS=10000`,
an additional child-side fallback. Each host's corrected `run.sh` first
builds both feature binaries with `cargo test --no-run` in one 1200-second
`tools/run_scoped.py` invocation, then supervises each targeted Cargo test
with an independent Python `subprocess.run(timeout=30)`. A timeout would
produce status 124, fail the script and trigger exact scoped process-group
cleanup; that failure path was inspected, **not** exercised in these
successful runs. The child fallback may itself be delayed by a blocked
write, so the outer test watchdog is the binding independent bound.

On **each** host, both corrected prebuilds passed. The corrected X19 RED
returned Cargo 101 only after both `run_raw` and `run` reported `timed_out=true`,
retained their bounded partial output and had independently recorded/reaped
the exact children. The restored base and `sync,unchecked` X19 tests returned
Cargo 0 (`1 passed; 0 failed`). Both scoped runners returned 0, input hashes
matched before/after, and exact owned scopes were absent after cleanup.
The focused independent follow-up review returned PASS. The X19-only fixture
option does not affect X20's test or product path, so the first attempt's
X20 RED/GREEN remains valid without a repeat.

Fork parent: `8fe805966e96b10fa725cc6cd3d8abefb08dfefa`.
Final `tests/sys_process.rs` SHA-256:
`01cea5be0cf8394d602c470a516c86b1cf4fabc5369e3f4a1ebcb7f4b069fb1a`.
Reused immutable source archive SHA-256:
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`.
Committed env/policy test overlays:
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`,
`305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`.
Private resolved `Cargo.lock` was copied from the optional lock SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
No product source changed. The older X19 detail path named in the plan was
absent from this checkout and was not reconstructed or used for acceptance.

Original Darwin attempt01 and corrected attempt02 are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-deadline-darwin/`
and the same path with `-attempt02/`. Their `SHA256SUMS` hashes are
`57d00f59096833262ab0f8518ba56158820aff83f53f3f9c15c2666215ba6f9a`
(33 files) and
`c3ff50c1d1cc46862286437885d8fc199bda685fa53980008ddb55fb0e9dc0f1`
(32 files). Original Linux attempts are at
`/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-deadline-linux-lllm/`
and the same path with `-attempt02/`; their hash-verified local copies have
`SHA256SUMS` hashes
`d14100df129f0729c8d5a0f473d7fc9759bd4d713114753f6eb77644f1f92e73`
(28 files) and
`689bbce1057a8e4e2d82a5a8252d6e1e4bed143153ef7d25cca6b50ebc36f78e`
(26 files). The corrected Darwin evidence includes a fresh remote readback
that the exact Linux scope remains absent. Earlier accepted X19/X20 rows
retain their original source and feature bindings.
