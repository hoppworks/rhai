# Independent combined review — native POSIX natural ECHILD under `no_index`

Standards: **PASS**. Spec: **PASS** for the named DirectChild/Managed public
`run` and `spawn`/`Child.wait` rows on Darwin and Workhorse Linux. No
actionable findings.

The reviewer inspected the changed test, project rules, source and lock pins,
the saved command/checker and the original Darwin/Linux logs and validated
manifests. The owned mode-0700 wrapper quotes the executable and uses `exec`
for the exact child selector. Its contents and mode, and the live child's
parent and process group, are checked before release. Expected REDs require
the post-cleanup wrong-cause assertion and failed test result; GREENs require
the selected passing test. Each host has 16 cases, followed by independent
readback of 32 PIDs and eight Managed groups.

The review was read-only; it ran no builds or tests. Earlier base proofs remain
historical at their recorded inputs. This verdict does not cover other wait
faults, Windows, whole Package B/C, Ticket 03 or release acceptance.
