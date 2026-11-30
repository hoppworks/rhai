#!/bin/sh
set -eu
proof=/root/projects/rhai-dev-infra/verification-20261130-primary-kill-fault
e="$proof/workhorse"
session=/root/.local/share/agent-builds/rhai/primary-kill-fault-20261130-48b832
mkdir -p "$session"
printf '%s\n' "$session" > "$e/session-dir.txt"
sha256sum "$proof/run.sh" > "$e/run-script.sha256"
sha256sum "$proof/workhorse-launch.sh" > "$e/launcher.sha256"
sha256sum /var/home/workhorse/projects/agent-skills/tools/run_scoped.py > "$e/scoped-runner.sha256"
git -c safe.directory=/var/home/workhorse/projects/agent-skills -C /var/home/workhorse/projects/agent-skills rev-parse HEAD > "$e/agent-skills-revision.txt"
set +e
TMPDIR="$session" RHAI_EVIDENCE_DIR="$e" RHAI_SOURCE_ARCHIVE=/root/projects/rhai-dev-infra/verification-20261130-r6-metadata-linux-workhorse/source.tar.gz RHAI_TEST_SNAPSHOT="$proof/test-snapshot.rs" RHAI_UNIX_SNAPSHOT="$proof/unix-snapshot.rs" RHAI_DARWIN_FIXTURE="$proof/darwin-fixture.sh" python3 /var/home/workhorse/projects/agent-skills/tools/run_scoped.py --timeout 1200 /bin/sh "$proof/run.sh" > "$e/runner.stdout" 2> "$e/runner.stderr"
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
