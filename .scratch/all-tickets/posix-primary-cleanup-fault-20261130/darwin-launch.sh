#!/bin/sh
set -eu
proof=/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-primary-cleanup-fault
e="$proof/darwin"
session=/Users/hoppworks/.local/share/agent-builds/rhai/primary-cleanup-fault-20261130-c416af
mkdir -p "$session"
printf '%s\n' "$session" > "$e/session-dir.txt"
set +e
TMPDIR="$session" RHAI_EVIDENCE_DIR="$e" RHAI_SOURCE_ARCHIVE=/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-r6-metadata-fix-darwin/source.tar.gz RHAI_TEST_SNAPSHOT="$proof/test-snapshot.rs" RHAI_UNIX_SNAPSHOT="$proof/unix-snapshot.rs" RHAI_DARWIN_FIXTURE="$proof/darwin-fixture.sh" python3 /Users/hoppworks/projects/agent-skills/tools/run_scoped.py --timeout 1200 /bin/sh "$proof/run.sh" > "$e/runner.stdout" 2> "$e/runner.stderr"
run_exit=$?
set -e
printf '%s\n' "$run_exit" > "$e/runner.status"
if test -z "$(ls -A "$session")"; then
    rmdir "$session"
    printf 'removed empty owned session %s\n' "$session" > "$e/cleanup.txt"
else
    printf 'retained nonempty owned session %s\n' "$session" > "$e/cleanup.txt"
fi
cat "$e/runner.stdout" "$e/runner.stderr" "$e/cleanup.txt"
printf 'runner_rc=%s\n' "$run_exit"
exit "$run_exit"
