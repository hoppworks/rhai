# Native Darwin Managed scope with a foreign-held zombie — 2026-11-30

## Named acceptance

The public Rhai `Engine` calls the registered `SysPackage` Managed `run`
through a separate test-owned host process. Its real leader starts in a new
process group and waits for an identity acknowledgment. A separate parent
starts another real process, makes it join that live group, and retains its
exact `Child` handle without calling `wait`. This process exits and remains a
zombie under the separate parent while the Engine host reaches its two-second
deadline. The worker's native PID/parent/group/start record precedes exit;
native `ps` then reads back its `Z` state, parent and group. The Engine host is
not that worker's parent and cannot reap it.

At public return, the Engine reports a typed `SysError::Process` with primary
`Timeout`, an exact captured `T` byte and an incomplete-group cleanup
diagnostic. Independent `libproc` and `ps` reads find the direct leader reaped, the
Engine host alive, the exact worker still `Z`, and the original group returning
`EPERM` rather than `ESRCH`. After the separate parent reaps its exact worker,
the group returns `ESRCH`; the host exits and is reaped. This test extends only
Darwin X35's honest incomplete-cleanup boundary. It adds no product runtime
code and does not claim that a foreign group member is a child descendant.

## Source, attempts and result

Private-fork HEAD `0b7b5197dc34ae9bf50a4ba0b1170340cf2e4a36` plus the new
`tests/sys_process_darwin_zombie.rs` SHA-256
`c06c6cd3003f0c076f1418eb0905b41277d4a016482480472ce6a5e104254c72`
ran on native Darwin arm64/kernel 27.2.0 with Rust/Cargo 1.77.2. The
516-file predecessor archive SHA-256
`f2a3f0b5e2879365f4212c8d5a919c0aa5826b7e11ccb5b1469b6632ee79598b`
received the current committed Unix test source overlay SHA-256
`8e4eaa5a926b146d70c8c226b801902ed151f8e8cbe74917b8d3c136ea266af7`
and the new integration test. No other compiler input changed since the
archive's base. The tracked optional lock SHA-256 was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.

The preceding bounded native kernel probe observed a held worker state `Z`:
group signal-zero returned `EPERM` after leader reap and `ESRCH` only after
exact worker reap. Its original output is under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-held-zombie-probe/`
(manifest SHA-256
`fa120774881f97494b2e3f251ede1e2c29d170f3201a6fffc2d595d0761ea4a4`).
It is a diagnostic prerequisite, not product acceptance.

Attempt 01's public test stopped before its intended assertion: `proc_pidinfo`
hid the held zombie on this host even while native `ps` could see it. Cargo
returned 101 and the runner returned 1; this is a fixture observation failure,
not an accepted RED or a product failure. The original source, log, status and
exact cleanup remain in `attempt01/`. Attempt 02 changed only that observation
to `ps`; the exact owned Child handle and pre-exit identity record still bind
the worker. Its intended *post-cleanup* wrong-expectation RED returned 101 and
two one-test GREEN 0 results. The first combined review passed this narrower
group boundary, but a coordinator audit found that `proc_pidinfo` also hides a
zombie leader. The later group `ESRCH` excluded a lingering leader indirectly;
its *API-return* absence had not been independently proven. Attempt 03 added
an exact native `ps` absence check for the leader at that return boundary; its
RED and both GREENs passed. A focused review nevertheless blocked it because
any silent nonzero `ps` status could have been read as absence. The original
attempt 03 results and blocker are retained. Before attempt 04, a cheap native
preflight recorded the actual no-match behavior for a valid absent PID:
exit code 1 with empty stdout/stderr. Attempt 04 now accepts only that exact
status and empty streams as absence, rejecting other errors and signal exits.
Its intended post-cleanup RED returned 101 at the named assertion, followed by
two restored one-test GREEN 0 results under
`testing-environ,sys` and
`testing-environ,sys,net,sync,metadata,unchecked,no_float`. A separate Python
host process found all nine recorded PIDs and three groups `ESRCH` after the
three Cargo results. The 600-second private runner exited 0, with its own
Cargo home/target under `AGENT_RUNTIME_DIR`, two build jobs, and removed its
empty owned session directory. The X35 assertion and both profile results use
the same source/lock; no new cache is retained.

Original test source, source archive/overlay, commands, full logs, statuses,
per-case host readback, tool versions, scripts and cleanup are under
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-held-zombie-engine/`.
Its 120-file manifest SHA-256 is
`a60106fe2242ed93ea9485ed3f26ae24e3e9657923320d6c898e2c5a69827d51`.
Focused independent recheck of attempt 04: **PASS**. The reviewer confirmed
that only the observed no-match status 1 with empty output counts as absence,
and verified current source/lock, manifest, affected RED/GREENs, native
readbacks and exact cleanup without another build. The result does not
prove Linux current-source held-zombie behavior, natural kernel wait faults,
Darwin descendant-parent zombies, Windows Jobs, whole X35/Package C/Ticket 03,
or release acceptance.
