# Native POSIX process capture and result data — 2026-11-30

Accepted named slices: X1 successful exit 0, X3 exit 7 returned as data,
X12 separate stdout/stderr, and X15 exact binary `run_raw` versus lossy text
`run`. This covers native Darwin arm64/kernel 27.2.0 and LLLM Linux x86_64/
kernel 7.3.5-ogc3.1.fc45, Rust/Cargo 1.77.2, under `testing-environ,sys`
and `testing-environ,sys,sync,unchecked`. It does not close other feature
profiles, Windows, Ticket 03, A–F or release.

The test sends real Rhai scripts through the public Engine and registered
`SysPackage`, which re-executes the test binary as an OS child. For each exit
code 0 and 7, `run_raw` captures exact stdout containing `0x00` and invalid
UTF-8 `0xff`, and exact separate stderr containing `0xfe`; `run` returns
the specified lossy text. Both APIs check success/code, complete streams
and exact output values. The test now gives raw and text calls **different**
child-record paths. Each child writes its PID/exit record; the parent reads
each record independently and confirms that exact direct child is reaped
with `ESRCH`. This removes the old possibility that a stale raw-call record
could support the later text-call reaping assertion. Both calls have a
five-second process timeout.

Four opt-in final wrong expectations (`x1`, `x3`, `x12`, `x15`) prove the
respective success, nonzero result, stream separation and lossy-text
assertions respond to an incorrect expectation after the relevant child
readbacks. On each native host the four base-profile Cargo commands exited
101 at their intended assertions with `0 passed; 1 failed` from libtest.
The restored test passed under base and `sync,unchecked` on each host
(Cargo 0, `1 passed; 0 failed`). The GREEN logs expose both exit branches,
two distinct child records per branch, byte lengths and reaping. No product
source was changed.

The fork parent was `c59de3b6c6607a3c926ca25f740c6414e1ab52c9` and
the candidate `tests/sys_process.rs` SHA-256 was
`e9d00104cf32c42545777ac2ed49e698ebb5ee32bacb37899d1dc3dec92a9518`.
The reused immutable archive SHA-256 was
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`;
the committed env and policy test overlays were
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`
and `305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`.
The optional lock copied to Cargo.lock was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
Pre/post input manifests agree. Independent review confirmed all 160
archived `src` files match the candidate product source.

Original Darwin logs, status files, source/input manifests, commands, host
versions, cleanup and combined PASS are in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-capture-darwin/`.
Its final `SHA256SUMS` inventories 33 files and hashes to
`b495dd325aab5f1b2c2322d51cd41ba5db71152974b5d67c193a8d0c8d880caa`.
The LLLM Linux originals are at
`/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-capture-linux-lllm/`;
the hash-verified local copy contains 27 files and a manifest hashing to
`b233a9e05c25c377f9733d8271a54949028034a702521cb1b5bc2a08047f8d89`.
The Darwin evidence includes a fresh later SSH readback of the absent exact
Linux scope and remote manifest hash. Each host used one bounded
`tools/run_scoped.py --timeout 1200` invocation with unique absolute `TMPDIR`,
private Cargo home and target under `AGENT_RUNTIME_DIR`. Runner statuses
were 0; exact owned runtimes and session directories were removed after
proof export. The combined independent Standards/Spec/acceptance review
returned PASS without a blocking finding.

Earlier Linux process-options results retain their historical source and
feature scope. This package upgrades only the named current-source native
POSIX rows and does not imply all process or release behavior is complete.
