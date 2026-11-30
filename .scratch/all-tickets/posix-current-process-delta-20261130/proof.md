# Current native POSIX process-target delta (2026-11-30)

Status: one combined independent Standards and Spec review plus a focused
control follow-up accepts **48 exact selector/host/profile rows**: twelve
selected public-process selectors on each of native Darwin arm64 and
Workhorse Linux x86_64, under each of
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde` at Rust/Cargo 1.77.2.

## Exact selected behavior

| Selectors | Contract slice |
|---|---|
| `direct_spawn_kill_wait_and_repeated_kill_preserve_terminal_result` | X25/X26 live kill, idempotence, cached terminal result and reaping. |
| `run_raw_captures_exact_stream_bytes_and_nonzero_exit_as_data` | X1/X3/X12/X15 raw/text, nonzero exit and byte fidelity. |
| `run_preserves_argv_boundaries_without_shell_interpolation` | X4–X6 distinct argv bytes, metacharacters and empty argument. |
| `run_removes_inherited_environment_variable_from_public_child` | X11 child environment removal with independent control child. |
| `default_and_nonmatching_process_policies_deny_public_run_without_starting_child`; `missing_program_and_cwd_report_not_found_without_starting_child` | P2/P10 and X2/X8 denials/errors leave child markers absent. |
| `run_io_contract_empty_output`; `run_io_contract_string_stdin_round_trip`; `run_io_contract_blob_stdin_round_trip_with_concurrent_output` | X14/X16/X17 stdout/stderr and stdin/child-file readbacks. |
| `process_supervisor_handles_large_simultaneous_io_and_exact_per_stream_caps` | X13 128-KiB input with simultaneous exact 256-KiB stream caps and child record. |
| `run_deadline_returns_bounded_partial_output_after_terminating_child` | X19/X20 deadline, partial output, termination and reaping. |
| `process_cwd_uses_the_opened_filesystem_capability_after_root_replacement` | P11/X7 opened-root cwd and escape denial. |

Each named selector is present and passing in all four original full
`sys_process` target logs. Darwin `f32_float` passed 58/0/2
(passed/failed/ignored), Darwin `metadata,serde` 57/0/2, Workhorse Linux
66/0/3 and 65/0/3. All four top-level Cargo and scoped runner statuses
are zero. Nested intentional controller failures printed inside the suite
are not top-level failures. The selected tests use public
Engine/registered SysPackage paths and their own child-written/host-file
records, exact capture/cwd assertions and child reaping/cleanup checks.
The review accepts only these selected contracts, not every test in the
full target.

## Source and assertion binding

The four new native GREENs used the same corrected immutable curated
archive from fork head `bab7fe85525b7f6ab78771f2ce1a94c979d0895e`,
SHA-256 `cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`.
Current relevant product, build and test inputs remain unchanged through
this proof; intervening commits change only documentation. The recorded
`tests/sys_process.rs` hash is
`86b61f1f1caa9c84c61bc1468f30300ba25ca0bac5247787b4bc7b004cd37f0c`;
Unix production source is
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`.
Both hosts use optional lock
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`
before and after. The earlier large feature suites predate changes to
`tests/sys_process.rs` and were not substituted for this current-source
GREEN.

The first combined read-only review passed 36 cells and blocked 12 for
specific assertion-control gaps. Historical reviewed controls at
`posix-direct-kill-20261130/`, `posix-process-capture-20261130/`,
`darwin-process-argv-env-20261130/`,
`darwin-process-no-start-20261130/`,
`posix-process-io-20261130/`, `posix-x13-four-mib-20261130/`,
`posix-process-deadline-20261130/` and
`posix-p11-x7-cwd-20261130/` calibrate the other matching assertions.
They do not establish current runtime/lock behavior, which the new
GREENs independently supply.

The focused correction ran eight exact Linux wrong-expectation controls
under `f32_float`: X4/X5/X6, X11, P2/P10 and X2/X8. Each exited 101 at
its intended assertion after child or no-start readback and one failed
libtest. On both hosts, a private one-line mutation of the exact-cap
selector added a deliberately wrong `stdout.len() == CAP + 1` assertion
*after* the child-record/reaping check. Both REDs exited 101 at that line;
the original test source and input manifest were restored byte-identically,
then the exact selector passed targeted GREEN 1/0. No repository source
or product code was changed. These f32 controls calibrate the identical
assertions in the accepted `metadata,serde` GREENs; no fresh
metadata-specific RED is claimed. The focused read-only follow-up accepted
all 12 previously blocked cells: final **48 PASS / 0 BLOCK**.

## Original receipts and limits

The original four full-target logs, source/lock/host manifests, scripts,
statuses, cleanup receipts, checksums and first review are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-process-delta/`.
The control logs, exact mutation patch and source, before/after hashes,
statuses, checksums, cleanup and focused review are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-process-delta-controls/`.
Each Workhorse folder is a checksum-verified mirror of its exact original
under `/root/projects/rhai-dev-infra/`. Every host invocation used a
unique owned absolute `TMPDIR` session, private `CARGO_HOME` and target
under `AGENT_RUNTIME_DIR`, three Cargo jobs and a 1,800-second scoped
runner. The four runner statuses are zero; exact private runtimes and
empty owned session scopes were removed. Separate host checks found the
two full-target and two control session paths absent. The immutable
source archive was reused; no compiled build survives.

These 48 feature rows do not close complete P/X criteria, Ticket 03,
Packages B/C/F, Windows, macOS F19, other features/toolchains, hosted CI
or release.
