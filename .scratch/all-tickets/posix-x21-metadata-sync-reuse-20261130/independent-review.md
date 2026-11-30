**Standards: PASS. Spec: PASS** for the four claimed host/profile rows covering controlled same-step overflow/deadline precedence and the public cap+1 selector, plus the four previously accepted active-stream deadline rows.

The new evidence resolves the earlier cap-transfer blocker. Both original manifests verified locally: 42 Darwin entries and 43 exported Linux entries match their recorded hashes. Both contain the same SHA-256-bound, 515-file source archive; its files match commit `49cb2536` byte for byte. The only tracked non-`.scratch` change from that commit to current `c3b2bf` is `docs/sys-package-plan.md`, so the executed runtime and fixture inputs apply to current source.

For each native host and each of `testing-environ,sys,net,metadata,serde` and `testing-environ,sys,net,sync`, the saved commands and results show:

- The library wrong-cause controls returned 101 with both DirectChild and Managed assertions failing as intended; restored runs returned 0 with 2/2 passing. The records show child readiness, readable stdout with an expired deadline, observed overflow, child ESRCH and owner closure.
- The public cap wrong-prefix control returned 101 at the stdout assertion after child-record and reaping checks. The restored selector returned 0 with 1/1 passing and records for both stdout and stderr. The archived test uses the current non-interleaved fixture branch.
- Both scoped runners returned 0. Their saved cleanup receipts report removal of the exact empty owned outer sessions after private-runtime cleanup. The Linux assessment is based on the exported originals and receipts; I did not inspect the remote host.

The [corrected proof](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/.scratch/all-tickets/posix-x21-metadata-sync-reuse-20261130/proof.md) accurately says the active-stream deadline selector **was not rerun**. Its earlier accepted four rows remain applicable: the relevant selected test, production inputs and separate deadline fixture path were unchanged. Its sensitivity control was run under numeric profiles, not these metadata/serde or sync profiles.

The cap RED stops at stdout; it does not separately establish stderr assertion sensitivity. The earlier deadline RED stops at `run_raw`; restored GREENs cover both public APIs. These results do not close other X21 cases, TCP behavior, Windows, Ticket 03, A–F, or release acceptance.

This was a read-only evidence review. I ran no Cargo commands, builds or tests, edited no files, contacted nobody, and did not access VMs.