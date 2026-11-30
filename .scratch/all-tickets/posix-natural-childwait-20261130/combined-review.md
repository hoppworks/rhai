# Independent combined review — native POSIX Child.wait ECHILD diagnostic

Initial Standards: **BLOCK**. Initial Spec: **PASS**. The production fix and
the named native proof passed Spec review, but `docs/sys-process.md` initially
implied that an auto-reap `ECHILD` always displaces an earlier primary cause.
The implementation instead retains the first committed cause and adds the
lost-custody diagnostic. The process documentation and proof were narrowed to
that behavior. A focused read-only recheck returned Standards **PASS**; the
prior Spec **PASS** remains valid. No actionable finding remains.

The review checked the pre-fix Darwin product RED with an empty diagnostic,
the corrected five-line Rust branch, original source/test/lock pins, the two
hosts' eight intended wrong-cause REDs and eight GREENs each, the separate
32-PID/eight-group absence readbacks per host, manifests and owned cleanup.
It found no basis to claim arbitrary wait faults, `no_index`, Windows or the
whole package/release criteria. Neither review changed files or ran builds.
