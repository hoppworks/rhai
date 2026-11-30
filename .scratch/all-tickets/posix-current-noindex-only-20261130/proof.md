# Current native POSIX sys/net no_index-only profile — 2026-11-30

Status: accepted for the selected current-source
`testing-environ,sys,net,no_index` integration profile on native Darwin and
LLLM Linux after combined Standards/Spec review and focused custody follow-up
both passed. It is separate from the previously accepted
`no_index,sync,metadata` and `no_index,sync,metadata,unchecked` profiles;
feature removal can select different compile and runtime paths.

## Source, hosts and exact route

Both hosts used the same clean 515-file tracked archive originally created
at fork-main `49cb2536f0c98a02a1a514ef14c1280e0eda1caf`, excluding
`.scratch`, SHA-256
`53abc0f1fd96e4d37e2eee3dfb9300260f538755f1ef6206d8f55bf5feb7f030`.
The only tracked change outside `.scratch` between that revision and the
pre-run private fork main `676841f25a6cced460d76699f100be554bdf7a25`
was `docs/sys-package-plan.md`. Seven selected runtime/test/Cargo inputs
in the archive were compared byte-for-byte with this checkout. The private
`Cargo.lock` came from `Cargo.sys-msrv.lock`, SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`,
and all commands used `--locked`; each host's pre/post input manifest is
identical. The source archive and exact `run.sh`/`launch.sh` are preserved
in each original evidence directory.

Native Darwin was arm64/kernel 27.2.0; LLLM Linux was x86_64/kernel
7.3.5-ogc3.1.fc45. Both used Rust/Cargo 1.77.2. The saved runner used
the public Cargo entry, one unique absolute `TMPDIR` per host and a
30-minute external `tools/run_scoped.py` bound, with private Cargo home and
target under `AGENT_RUNTIME_DIR`, three jobs and no incremental compiler
cache. The measured free disk was about 277 GiB on Darwin and 134 GiB on
LLLM, above the project 16-GiB reserve and provisional 8-GiB peak. LLLM's
foreign `cargo-nextest` was observed and untouched.

The three targeted controls ran first with the exact feature string:

```sh
RHAI_COMBINED_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --features testing-environ,sys,net,no_index \
  --test combined_sys_net sys_and_net_packages_coexist_in_one_engine_with_os_readback_and_typed_errors -- --exact --nocapture
RHAI_SYS_NO_INDEX_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --features testing-environ,sys,net,no_index \
  --test sys_process run_without_arguments_works_and_array_overloads_are_absent -- --exact --nocapture
RHAI_NET_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --features testing-environ,sys,net,no_index \
  --test net_connect authorized_connect_is_observed_and_clone_close_is_shared -- --exact --nocapture
```

The restored full selected integration run used `cargo +1.77.2 test
--locked --features testing-environ,sys,net,no_index` with the eleven
targets named in `run.sh`: `sys_policy`, `sys_env`, `sys_fs`,
`combined_sys_net`, `net_connect`, `net_listen`, `net_reads`,
`net_writes`, `sys_process`, `sys_process_report` and `net_metadata`,
followed by `-- --nocapture --test-threads=1`.

## Sensitivity, real effects and results

Each host's three controls returned Cargo 101 with one named top-level
failure at the intended assertion. The combined control failed on the
deliberately wrong **fresh host-file** bytes after a public Rhai script
wrote the real file; it did not by itself complete the independent TCP
peer assertion. The scalar process control expected exit code 1 instead
of the actual 0 after the real system `true` command; the restored test
checks complete captures and absence of the array-taking overload.
The TCP control inverted the independent peer's EOF observation after a
public Engine `connect` and shared close. The restored combined test
checks the fresh file bytes plus independent peer bytes in both directions
and typed sys/net errors.

| Native host | Combined RED | Process RED | TCP RED | Full GREEN selected targets |
|---|---:|---:|---:|---:|
| Darwin arm64 | 101 (0/1) | 101 (0/1) | 101 (0/1) | 106 passed, 0 failed, 0 ignored |
| LLLM Linux x86_64 | 101 (0/1) | 101 (0/1) | 101 (0/1) | 104 passed, 0 failed, 0 ignored |

All eleven top-level target summaries per host have zero failures and
zero filtered tests. `net_metadata` selects zero tests without the
`metadata` feature, so no metadata behavior is claimed. The full
`sys_process` target additionally ran the real public `type_of(Child)`
case: the child's written PID matched its public handle and was observed
reaped on both hosts. The `no_index` scalar test reports exit 0, complete
captures and the absent array overload. The full target run also includes
real filesystem and TCP peer cases, with their test assertions and cleanup.
This package does not extend their full contract beyond the exact selected
profile and assertions.

## Original records and cleanup

- Darwin originals: `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-noindex-only-current-darwin/`.
  All 22 files in `SHA256SUMS` match; manifest SHA-256
  `fe45b8278b950353220c8b67e8c5e040b0457c0173a7b51c1d522bf9d52cbc48`.
- Linux originals: `/home/Daniel/projects/rhai-dev-infra/verification-20261130-noindex-only-current-linux-lllm/`,
  exported to the same-named local directory. All 23 local files and all
  23 remote original files matched their respective `SHA256SUMS` when
  checked separately. The preserved remote `sha256sum -c` receipt is
  `remote-original-check-pinned-alias.txt` (exit 0); manifest SHA-256
  `591ba5cf56439422d5dd5498bbc4a785876b7e496e94b82cab6134cb5022e815`.

Both Cargo GREENs and scoped runners exited 0. The runners removed their
private builds; each exact empty outer session was removed. Subsequent
read-only absence probes are preserved in `darwin-outer-readback.txt` and
`linux-outer-readback-pinned-alias.txt`. The first direct-IP SSH probe failed
host-key verification and is preserved in `remote-original-check.txt` and
`linux-outer-readback.txt`; no host key was overwritten or checking bypassed.
The subsequent `lllm` alias matched its pinned host key and returned the
remote checksum and absence receipts. Because that initial successful receipt
did not record its command or exact checked paths, the later read-only
`custody-readback.sh` and `custody-readback-transcript.txt` now bind the
explicit remote directory, 23 checksum `OK` lines, alias configuration,
OpenSSH's pinned ED25519 match at `known_hosts:17`, both exact outer-session
absence paths, and overall exit 0. This readback occurred after the product
run; it does not claim contemporaneous absence at the moment of cleanup.
No build artifact is retained. The
control failure lines are split
by `--nocapture`, so their status, named assertion and top-level result
were checked separately. Native Windows, other feature combinations,
cfg-excluded cases (including F19), Ticket 03 and whole A–F/release
acceptance remain open.

## Independent review

The initial combined review (`initial-independent-review.md`) verified the
source/lock binding, all three named assertion REDs and the 106/104 selected
GREEN totals, but blocked two overbroad custody statements. The first focused
follow-up (`first-focused-review.md`) found that the added receipts still lacked
the command/path binding. The traced read-only custody transcript above closed
both blockers; `final-independent-review.md` returned **Standards PASS and
Spec PASS**. No Cargo or product test was repeated for these evidence repairs.
