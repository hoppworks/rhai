# Native POSIX X9/X10 process environment — 2026-11-30

Accepted rows: X9 exact `env` override and X10 `env_clear` with only explicit
variables in the child on Darwin arm64 and LLLM Linux x86_64, Rust/Cargo
1.77.2, under `testing-environ,sys` and
`testing-environ,sys,sync,unchecked`. This is public Rhai `Engine` with the
registered `SysPackage` calling `run` against a real re-executed OS child.
It does not establish Windows, other feature profiles, every possible
environment value, the whole Ticket 03 or A–F/release.

The child writes independent PID/exit, queried `PATH`, and sorted environment
name records. The inherited control observes `PATH`; the override case
observes the exact supplied value; the cleared case observes no `PATH` and
exactly the six explicitly supplied fixture keys. Each call has a five-second
timeout and output cap, exits 0, and its direct child is reaped (`ESRCH`).
Neither fixture nor test mutates the parent environment. The prior X11
`env_remove` test is unchanged, so its accepted source-specific evidence
remains valid.

The first candidate proved only `PATH` absence for X10. Its two native REDs
per host and two restored GREEN profiles passed, and the combined independent
review returned PASS with that stated limitation. It is preserved in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-env-darwin/`
and `/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-process-env-linux-lllm/`.
The Darwin inventory has 29 files, `SHA256SUMS` SHA-256
`84ce9b9deb58950d0112b2d98f7f6c4d6bb43526bf6acb16d1ae9ff6f6792f7b`;
the Linux inventory has 24 files, SHA-256
`3c5946b1d5e924459020d2dbe220a77d473a21536b4210055b4645ac7261e9b2`.

The corrected candidate adds a full child-side environment name census and
makes the expected-value fixture key explicit in all calls. On **each** host,
the `x9` and `x10` wrong-expectation controls exited 101 at their intended
assertions after the child readbacks, with libtest `0 passed; 1 failed`.
The restored test exited 0 and reported `1 passed; 0 failed` under each of
the two feature profiles. Both hosts independently recorded exactly the six
explicit names in the cleared child; the override child recorded
`matches_expected=true`. Both runners exited 0; pre/post input hashes
matched; exact owned build scopes were absent after cleanup. A focused
independent follow-up review returned PASS with no blocking finding.

Final candidate `tests/sys_process.rs` SHA-256:
`5a3eddcae6ad8d6faa1fae4f90844dd826d0b3eceebeec53e3a70f5a3b80fa1a`.
Fork parent: `15f833d41fa77cc112c09eee7b447f27f7666de0`.
The reused immutable archive SHA-256 was
`f43613966cc6a9c183dab09a3b04cd3d41fd31d50991c138101cfed9506591db`;
the committed env and policy test overlays were
`d1ab960ce982a92b678e2a2e1630d8fc054615d3154324eac96f3e3d9da23af7`
and `305b59ba0ffe12b79f1fe57dac94c22153454f0727c76c9053921ef6039c7cc4`.
The optional resolved lock copied to `Cargo.lock` was
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
No product source changed. The source archive's product files were already
bound to this unchanged fork parent in the preceding POSIX capture review.

Original corrected Darwin evidence is in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-posix-process-env-darwin-attempt02/`:
`run.sh`, source and input hashes, four case logs/statuses, runner and review
outputs, host/tool versions, cleanup and fresh Linux readback. Its 30-file
`SHA256SUMS` hashes to
`be5745ebaca3335da2bec79a4d8b1ff452e3fb844cfb029b29bb595ad85eb643`.
Original Linux evidence is in
`/home/Daniel/projects/rhai-dev-infra/verification-20261130-posix-process-env-linux-lllm-attempt02/`;
the hash-verified local copy has 24 files and a `SHA256SUMS` hash of
`0fb8b7fc4e31423258cb118c1bd1f3a282f15e895f7551e6940fc01e62dec570`.
Each host used one 1200-second bounded `tools/run_scoped.py` invocation per
candidate with a unique absolute `TMPDIR`, private Cargo home and target,
three Cargo jobs, and exact owned-scope removal after exporting evidence.
