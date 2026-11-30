#!/bin/sh
set -eu
proof=/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-darwin-x34-managed-cancel
e="$proof/evidence"
session=/Users/hoppworks/.local/share/agent-builds/rhai/darwin-x34-managed-cancel-20261130-71c4e2
mkdir -p "$session"
printf '%s\n' "$session" > "$e/session-dir.txt"
shasum -a 256 "$proof/run.sh" > "$e/run-script.sha256"
shasum -a 256 "$proof/launch.sh" > "$e/launcher.sha256"
shasum -a 256 /Users/hoppworks/projects/agent-skills/tools/run_scoped.py > "$e/scoped-runner.sha256"
git -C /Users/hoppworks/projects/agent-skills rev-parse HEAD > "$e/agent-skills-revision.txt"
set +e
TMPDIR="$session" RHAI_EVIDENCE_DIR="$e" RHAI_SOURCE_ARCHIVE=/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-r6-metadata-fix-darwin/source.tar.gz RHAI_PROCESS_SNAPSHOT="$proof/sys-process-snapshot.rs" RHAI_UNIX_SNAPSHOT="$proof/unix-snapshot.rs" RHAI_DARWIN_FIXTURE="$proof/darwin-fixture.sh" python3 /Users/hoppworks/projects/agent-skills/tools/run_scoped.py --timeout 1800 /bin/sh "$proof/run.sh" > "$e/runner.stdout" 2> "$e/runner.stderr"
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
