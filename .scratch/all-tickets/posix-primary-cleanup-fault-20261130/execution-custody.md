# Executed-command custody for the native POSIX cleanup-fault checks

This supplements the original logs and manifests after the initial combined
review blocked on missing command provenance. It is a reconstruction from the
retained, pre-run launcher and test scripts, **not** a contemporaneous shell
`set -x` transcript. No build or test was repeated for this document.

## Scripts and temporal binding

| Host | Original launcher | SHA-256 | Original test script | SHA-256 |
| --- | --- | --- | --- | --- |
| Darwin | `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-primary-cleanup-fault/darwin-launch.sh` | `c74332e2f9a86b2792c9747e27ff9de3695477a5d6dc65bf79d24973147adf91` | `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-primary-cleanup-fault/run.sh` | `4af2238f828e95d59eba064f237fd8f92898d7dc64555fb3ca4d5f1bec2c370f` |
| Workhorse | `/root/projects/rhai-dev-infra/verification-20261130-primary-cleanup-fault/workhorse-launch.sh` | `8b2c57591d186ed582f1abae201d40cc045a81eeb0af68156de7c735fae2cb4d` | `/root/projects/rhai-dev-infra/verification-20261130-primary-cleanup-fault/run.sh` | `4af2238f828e95d59eba064f237fd8f92898d7dc64555fb3ca4d5f1bec2c370f` |

Exact byte copies are [Darwin launcher](darwin-launch.sh), [Workhorse
launcher](workhorse-launch.sh), and [test script](run.sh). Filesystem birth
and modification epoch seconds on the originals were identical: Darwin
test script `1796065121`, launcher `1796065127`, first RED log birth
`1796065159`, final runner status birth `1796065204`; Workhorse test script
`1796065142`, launcher `1796065147`, first RED log birth `1796065150`, final
runner status birth `1796065189`. These timestamps support, but cannot
cryptographically prove, that these were the scripts invoked at that time.
The original paths and script hashes were read again for this document.

Both launchers set an absolute owned session as `TMPDIR` and execute their
respective `python3 .../tools/run_scoped.py --timeout 1200 /bin/sh
<original-run.sh>`, with explicit archive, snapshot, fixture and evidence
environment variables. The runner was byte-identical on both hosts at
SHA-256 `25d42cec15827652d08148f51d7f226aa23bbb58ee96ffd68594548044428c2e`.
Both central agent-skills repositories were at `d6024420e9a829e97e1857ae3a853d832348c83f`;
`tools/run_scoped.py` had no working-tree modification on either host. Its
file modification epoch precedes both launches (`1791351680` Darwin,
`1791351739` Workhorse). The runner's private runtime is derived from
`TMPDIR`; the script sets `CARGO_HOME` and `CARGO_TARGET_DIR` below its
`AGENT_RUNTIME_DIR`, changes to the extracted source directory, and sets
`CARGO_BUILD_JOBS=2`, `CARGO_INCREMENTAL=0`.

## Commands selected by the retained script

The script selects these commands after verifying archive and overlay hashes,
copying the optional lock to `Cargo.lock`, and changing to its private source
directory. Both selectors are exact fully qualified library test names under
`packages::sys::process::unix::tests::`:

| Cases | Command shape | Expected and recorded result |
| --- | --- | --- |
| `timeout`, `output` RED | `RHAI_PRIMARY_CLEANUP_WRONG_EXPECTATION="$case_name" cargo +1.77.2 test --locked --lib --features testing-environ,sys "$selector" -- --exact --nocapture --test-threads=1` | Each exit 101 with the deliberate wrong-primary-cause assertion after the reaping marker and one failed selected test. |
| `timeout`, `output` base GREEN | `cargo +1.77.2 test --locked --lib --features testing-environ,sys "$selector" -- --exact --nocapture --test-threads=1` | Each exit 0 with one selected test passing, expected typed cause and reaping/frozen-report markers. |
| `timeout`, `output` combined GREEN | `cargo +1.77.2 test --locked --lib --features testing-environ,sys,net,no_index,sync,metadata,unchecked "$selector" -- --exact --nocapture --test-threads=1` | Each exit 0 with one selected test passing, expected typed cause and reaping/frozen-report markers. |

The two selectors are
`non_consuming_cleanup_wait_failure_publishes_frozen_snapshot` (`timeout`)
and `output_limit_cause_survives_secondary_cleanup_wait_failure` (`output`).
The retained script validates the exit codes, exact RED assertion text,
test-result text, and GREEN markers before it writes `Two secondary-cleanup
RED controls and four GREEN cases passed.` Each original host's
`runner.stdout` contains that final line and its `runner.status` is `0`.
Each launcher also records removal of its exact empty owned session.
Thus the `no_index` claim comes from the retained script's combined-profile
feature value, its pre-run temporal custody, the successful script terminal
marker, and the original per-case statuses/logs; the Cargo logs alone do not
echo feature arguments. This is the remaining provenance limitation.

The two original [Darwin](darwin-SHA256SUMS) and
[Linux](linux-SHA256SUMS) manifests and [validation](validation.txt) bind
all six case logs/statuses, input source hashes, optional lock, host/toolchain,
runner result, and cleanup. The same source archive SHA-256 on both hosts was
`b11578d96392377d367ba4016ab916ade1f612be2922b84a91890d204d9e46b5`.
