## Standards: PASS

No blocking findings in the [33-row extension](/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113/.scratch/all-tickets/posix-f19-f22-current-reuse-20261130/proof.md:66). The twelve original `SHA256SUMS` files match their stated hashes, and every listed file verifies against its manifest. The saved Cargo and runner statuses are zero; each of the 14 top-level `sys_fs` results has zero failures.

The five selected source, test, helper, manifest and lock files match their stated hashes and are unchanged between each named execution revision and `e4e65001f`. The sync/unchecked runner records the archive and unrelated `sys_env.rs` overlay and checks its inputs before and after execution. Saved cleanup receipts record removal of the owned sessions.

## Spec: PASS

The extension supports **33 additional named rows**: five Linux F19 profile rows and 28 F22 selector/host/profile rows. Including the previously reviewed ten, the accepted scope is **43 rows**: seven Linux F19 rows and 36 rows for the two named F22 selectors across nine profiles on Linux and Darwin.

The Linux F19 logs show the named test passing without its EILSEQ skip. The five corresponding Darwin runs report EILSEQ and return before the assertion; both `no_index` profiles exclude the F19 test by configuration. Each F22 selector appears once and passes in every added host/profile `sys_fs` target. The tests exercise the registered package through the public Engine and use fresh host reads and path checks for the effects.

The historical wrong-expectation controls remain applicable as **assertion-sensitivity evidence** for the identified assertions. They are not fresh RED runs for each added profile, nor do they calibrate every assertion.

This acceptance is limited to those named tests, profiles, hosts and Rust/Cargo 1.77.2. It does not establish macOS F19, Windows, all F19/F22 cases, Ticket 02 or release closure. This was a read-only review of saved evidence; no Cargo, build or test commands were run, and no VMs or other people were contacted.