# Native POSIX P11 absolute outside-root cwd — 2026-11-30

The combined independent Standards and Spec review accepts **six exact
host/profile rows** of the P11 absolute-cwd slice. The public Rhai Engine
registers `SysPackage` with one read-only filesystem root and an exact
`/bin/sh` allow-list. `run(program, options)` with an absolute `cwd` in a
sibling directory returns typed `SysError::Denied`. The sibling sentinel is
unchanged and the denied fixture child record is absent. A valid absolute
`cwd` inside the root starts a real child, returns success/code 0 and exact
stdout, writes its PID to an independent host file, and is reaped (`ESRCH`).
Both calls have a finite five-second timeout. The fixture-record absence
proves that the denied child-start effect did not occur; it is not a census
of every transient OS process.

The test is `tests/sys_process.rs::scalar_run_denies_absolute_cwd_outside_root_before_child_start`.
It was added at fork parent `c65ef2a6609f468c14259cddd1818f7050f102b5`;
no product code changed. Both native hosts used the identical corrected
archive SHA-256 `cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`
from source `bab7fe85525b7f6ab78771f2ce1a94c979d0895e`, overlaid only
the current test snapshot SHA-256
`7d77e85ec4d9c85cde91748f5efb4a881de4f97ebe71c7bc2970c72869b31250`,
and copied `Cargo.sys-msrv.lock` to the private source's `Cargo.lock`.
The lock SHA-256 was `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`
before and after execution on both hosts. Source, manifest, build template,
Unix process implementation and test input hashes agree across hosts. Rust
and Cargo were both 1.77.2.

Each host first inverted only the final denied-record absence assertion in
its private test copy. Under `testing-environ,sys,net,no_index,sync,metadata`,
Cargo exited 101 at the intended `P11 absolute outside cwd started a child`
assertion, after typed denial, sentinel preservation, valid child PID and
reaping readbacks. Libtest reported one failed test. The exact test snapshot
was restored and matched its recorded hash before three targeted GREENs:

| Native host | Exact restored profiles | Result |
|---|---|---|
| Darwin arm64/kernel 27.2.0 | `testing-environ,sys,net,no_index,sync,metadata`; `testing-environ,sys`; `testing-environ,sys,only_i32,no_float` | Three Cargo 0; each one passed, no failures |
| Workhorse Linux x86_64/kernel 7.3.5 | Same three profiles | Three Cargo 0; each one passed, no failures |

The combined-profile RED calibrates the same absence assertion in the base
and integer-profile GREENs. No separate RED is claimed for those profiles.
Both hosts used one `tools/run_scoped.py --timeout 1200` invocation with a
unique absolute `TMPDIR` under `~/.local/share/agent-builds/rhai/`, private
source/Cargo home/target under `AGENT_RUNTIME_DIR`, and two Cargo jobs.
Runner status was zero; both exact own runtime and empty session scopes were
removed after exporting logs. No foreign resource was changed.

Original Darwin logs, statuses, input hashes and cleanup are at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-absolute-cwd/darwin/`.
Its validated `SHA256SUMS` SHA-256 is
`f7ad30c8c544ab9ced3944c16349c44042fe3693363ddbc314f774907b4e65c8`.
Workhorse originals are at
`/root/projects/rhai-dev-infra/verification-20261130-p11-absolute-cwd/workhorse/`;
the validated local mirror has `SHA256SUMS` SHA-256
`a81ffbb96f3d680972f15b7bc225764009d10b9f75da560fa6e44745f3f7b810`.
The read-only combined review is
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-p11-absolute-cwd/review-final.md`
(SHA-256 `efa91ed317201707ad8a52b14b8f43efc8c78c89d8f4f3fc3479e8d37d224596`):
Standards PASS, Spec PASS for the six named rows. It ran no test or build.

The earlier P11/X7 root-replacement and symlink-escape proof remains valid
at its own source and profile scope. This adds the absolute outside-root
spelling; other P11 forms, Windows, whole Ticket 03, A–F and release remain
open.
