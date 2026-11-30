# Current-source Linux X35 held-zombie boundary — 2026-11-30

## Behavior and source

The existing public Rhai `Engine` test launches a Managed leader with worker
and leaf descendants. A separate fixture reaper holds the stopped worker and
leaf as exact identified zombies after the direct leader exits. The test
previously accepted either a successful report or a typed incomplete-cleanup
error at this boundary. That assertion was too broad for the project contract:
the held group is still present. The test now requires `SysError::Process` with
`observe_process_group_closure` / `TimedOut` and its matching cleanup diagnostic.
A deliberately wrong success expectation runs only after exact fixture cleanup
to demonstrate assertion sensitivity. No product runtime code changed.

Private-fork HEAD `4ddac3df0d4b76356907dd54c04fa98b510e7c2b` plus the
test-only `tests/sys_process.rs` SHA-256
`bdce4d6526dfcade2d762b2cf456e40db8e8c0f91fdb3fcd2a4e5314c90cc8b5`.
The 516-file predecessor archive SHA-256
`f2a3f0b5e2879365f4212c8d5a919c0aa5826b7e11ccb5b1469b6632ee79598b`
received that test and the unchanged committed Unix source overlay SHA-256
`8e4eaa5a926b146d70c8c226b801902ed151f8e8cbe74917b8d3c136ea266af7`.
No other compiler input changed between the archive base and HEAD. The
optional `Cargo.sys-msrv.lock` SHA-256 is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
The older accepted Linux held-zombie proof at revision `257edf695...` remains
valid at its own source, but extensive intervening process/test changes do
not let it certify this current fork source.

## Native result

Workhorse Linux x86_64/kernel 7.3.5, Rust/Cargo 1.77.2, ran one bounded
900-second private scope with two Cargo jobs. Before the live run, its saved
historical stdout/stderr trace exposed a parser-only regex assumption about a
later `held=` field. The validator was corrected and replayed successfully
without another build; this replay is a preflight, not current product proof.

The intended wrong-success RED under `testing-environ,sys` returned Cargo 101
at the post-cleanup assertion. Restored GREEN returned Cargo 0 in base and
`testing-environ,sys,net,sync,metadata,unchecked`: one selected test each.
The test independently acquired live PIDFD/start/parent/group identities,
observed a live Engine host, reaped direct leader, exact worker/leaf `Z` states
under the fixture reaper and positive group signal-zero at API return. The
typed error retained `exit=Some(0)`, complete captures and the matching
diagnostic. After the reaper's exact waits, a separate Python host process
found all 12 recorded PIDs and three original groups `ESRCH` across the
three Cargo cases. Runner exit was 0; its private Cargo home/target and empty
owned session scope were removed after export.

Original archive, overlays, scripts, commands, full logs, statuses,
per-case readbacks, versions and cleanup are under
`/root/projects/rhai-dev-infra/verification-20261130-linux-held-zombie-current-workhorse/`
with a local mirror at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-linux-held-zombie-current/linux-workhorse/`.
The 33-file Linux mirror manifest SHA-256 is
`df0b8a61ba50adb1d970e9e51a6aad2b8d72201ed1512e8e6b9c35a6b7e74f30`;
the 43-file local root manifest SHA-256 is
`975d25d5a38a73a4d6a950b57d312b3b5540c3b6f82a82ecdfaf0b01ff62c003`.
Both hosts use scoped runner SHA-256
`25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.

Combined independent Standards/Spec review: **PASS**. The reviewer verified
source/lock and both manifests, the post-cleanup RED, two GREENs, exact native
boundary/readback and scoped cleanup without another run. This accepts only the
named current-source Linux held-descendant boundary and two feature profiles.
`no_index`/`no_float` are cfg-excluded; other X35 triggers, Darwin actual
leader descendants, Windows Jobs, Ticket 03 and release remain open.
