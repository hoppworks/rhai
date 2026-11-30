# Natural Timeout followed by kernel ECHILD — current POSIX proof

Status: combined independent Standards **PASS** / Spec **PASS**. This packet
claims only the named public `run` DirectChild/Managed cases below; see
[combined-review.md](combined-review.md).

## Contract and real observation

An isolated Engine host ignores `SIGCHLD`; the regular test process never
changes its signal disposition. Its allowed real shell child atomically writes
a readiness record, then waits for a release file. The observer reads the
child's live parent and group through `/bin/ps`, checks its PID and Managed
PGID, and withholds release. A two-second public `run` deadline cancels the
child. The host checks a typed `SysError::Process` whose first cause is
`Timeout("...exceeded deadline")`; the report has no observed exit status,
`timed_out=false`, no captured stdout and an explicit lost-custody diagnostic
after the kernel returns `ECHILD`. The observer checks that no voluntary-exit
record appeared, then independently requires exact PID `ESRCH` and, for
Managed, group `ESRCH` before accepting the host result. An intentionally
wrong OutputLimit expectation fails only after those checks; restored
expectations pass. This does not claim a completed timeout cleanup: lost
custody makes that assertion false by design.

The public seam is a real Rhai script evaluated by `Engine` with a registered
host `SysPackage`, followed by real OS process readback. `Child.wait` has no
automatic cancellation deadline, so these two new cases use `run` only.

## Binding and results

- Fork-main parent: `793a4dd9087a9d4e2720f7d104167d1dfd6d3324`;
  test-only overlay SHA-256
  `714fdcda5322d17cbddefb68a35fa720890b13510cdc37103e5f628e8699f9d0`.
  Unix production source remains
  `6426c1ed589fdbe6cddb2819cd4458f05b1f7250c8cf83f3052f4430b081fc33`.
- Curated 516-file archive from `af209d129139a5456e647a6779e92d30dc6518a5`:
  `f2a3f0b5e2879365f4212c8d5a919c0aa5826b7e11ccb5b1469b6632ee79598b`.
  The selected integration target uses the archive with the current complete
  Unix source and test file overlaid. Other tests changed since that archive
  are separate targets and are not compiled by this command.
- Optional `Cargo.sys-msrv.lock` copied into the extracted source as
  `Cargo.lock`: SHA-256
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
  Both hosts used Rust/Cargo 1.77.2. Darwin is arm64/kernel 27.2.0;
  Workhorse is Linux x86_64/kernel 7.3.5-ogc3.1.fc45.
- Each host ran the base `testing-environ,sys` and combined
  `testing-environ,sys,net,no_index,sync,metadata,unchecked,no_float` profiles.
  In each profile, DirectChild and Managed wrong-cause controls returned Cargo
  101 with the intended final assertion and failed one selected test. The
  restored full `sys_process_natural_echild` target returned Cargo 0, with
  12 passed and zero failed/ignored. Totals: eight valid new RED controls and
  four full-target GREENs across the two hosts. `commands.log` records each
  extracted source CWD and exact command; `inputs.sha256`, versions, logs and
  statuses bind each run. Both outer scoped runners returned 0.
- Original Mac and hash-checked Workhorse exports are under
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-natural-echild-timeout/`.
  The final 66-file SHA-256 manifest is
  `8e6d30a45f4b2396cb947da6f5f7bcc0ee059d2e09b206cc4e1e1ebe9501eac4`.
  The nested Workhorse 26-file manifest is
  `35d3878274ca90424c99de8ef5ce5efcfddc8057f69131008b77701738980997`.
  `postexport-verify.txt` rechecks every RED/GREEN from the saved originals.

## Attempts and resource closure

Darwin attempt 01 reached a real timeout but stopped before the intended
wrong-cause assertion: the test binary used as the child printed its own
harness banner, violating the test's empty-output assumption. That is a
fixture error, not a product RED or product failure. The corrected attempt 02
uses the existing silent shell fixture held before output; the complete
existing no-primary and OutputLimit routes also pass in both profiles.
Attempt 01's source, log, status and cause remain in the original export.

Each host used one bounded owned `run_scoped.py` allocation for the valid
package, a unique absolute session `TMPDIR`, and private `CARGO_HOME` and
target under `AGENT_RUNTIME_DIR`. The runner removed each private runtime;
the exact Darwin session folders and Workhorse session folder were then
read back empty and removed. Workhorse originals were hash-verified on Mac
before the exact owned remote stage was retired. `darwin-cleanup-readback.txt`,
the Workhorse `cleanup-readback.txt`, and `remote-retirement.txt` preserve the
readback. No foreign build, VM or process was changed.

Native Windows process behavior, other timeout/fault combinations, all of
Package B/Ticket 03 and release acceptance remain open. The existing
OutputLimit-before-natural-ECHILD proof remains applicable and was not rerun
outside the affected full target.
