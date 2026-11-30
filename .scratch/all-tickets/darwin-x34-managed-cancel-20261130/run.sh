#!/bin/sh
set -eu
e=$RHAI_EVIDENCE_DIR
archive=$RHAI_SOURCE_ARCHIVE
test_snapshot=$RHAI_PROCESS_SNAPSHOT
unix_snapshot=$RHAI_UNIX_SNAPSHOT
fixture_snapshot=$RHAI_DARWIN_FIXTURE
source_copy="$AGENT_RUNTIME_DIR/source"
mkdir -p "$source_copy" "$AGENT_RUNTIME_DIR/cargo-home" "$AGENT_RUNTIME_DIR/target"
for item in archive sys-process-snapshot unix-snapshot darwin-fixture; do
    case "$item" in
        archive) path=$archive ;;
        sys-process-snapshot) path=$test_snapshot ;;
        unix-snapshot) path=$unix_snapshot ;;
        darwin-fixture) path=$fixture_snapshot ;;
    esac
    test "$(shasum -a 256 "$path" | awk '{print $1}')" = "$(awk '{print $1}' "$e/$item.sha256")"
done
tar -xzf "$archive" -C "$source_copy"
test -f "$source_copy/build.template"
test -f "$source_copy/Cargo.sys-msrv.lock"
cp "$test_snapshot" "$source_copy/tests/sys_process.rs"
cp "$unix_snapshot" "$source_copy/src/packages/sys/process/unix.rs"
cp "$fixture_snapshot" "$source_copy/tests/fixtures/sys_process_darwin_first_cause_child.sh"
cp "$source_copy/Cargo.sys-msrv.lock" "$source_copy/Cargo.lock"
shasum -a 256 "$source_copy/Cargo.toml" "$source_copy/Cargo.lock" "$source_copy/build.rs" \
    "$source_copy/build.template" "$source_copy/tests/sys_process.rs" \
    "$source_copy/src/packages/sys/process/unix.rs" \
    "$source_copy/tests/fixtures/sys_process_darwin_first_cause_child.sh" > "$e/inputs.sha256"
rustc +1.77.2 --version > "$e/rust-version.txt"
cargo +1.77.2 --version > "$e/cargo-version.txt"
uname -a > "$e/host.txt"
export CARGO_HOME="$AGENT_RUNTIME_DIR/cargo-home"
export CARGO_TARGET_DIR="$AGENT_RUNTIME_DIR/target"
export CARGO_BUILD_JOBS=2
export CARGO_INCREMENTAL=0
if test -d "$HOME/.cargo/registry"; then
    mkdir -p "$CARGO_HOME/registry"
    rsync -a "$HOME/.cargo/registry/" "$CARGO_HOME/registry/"
fi
if test -d "$HOME/.cargo/git"; then
    mkdir -p "$CARGO_HOME/git"
    rsync -a "$HOME/.cargo/git/" "$CARGO_HOME/git/"
fi
cd "$source_copy"
printf 'source_cwd=%s\n' "$PWD" > "$e/commands.log"
for mode in output deadline; do
    case "$mode" in
        output) selector=darwin_managed_run_output_limit_closes_group_before_return ;;
        deadline) selector=darwin_managed_run_deadline_closes_group_before_return ;;
    esac
    printf 'RHAI_DARWIN_X34_WRONG_EXPECTATION=%s cargo +1.77.2 test --locked --test sys_process --features testing-environ,sys %s -- --exact --nocapture --test-threads=1\n' "$mode" "$selector" >> "$e/commands.log"
    set +e
    RHAI_DARWIN_X34_WRONG_EXPECTATION="$mode" cargo +1.77.2 test --locked --test sys_process --features testing-environ,sys \
        "$selector" -- --exact --nocapture --test-threads=1 > "$e/$mode-red.log" 2>&1
    rc=$?
    set -e
    printf '%s\n' "$rc" > "$e/$mode-red.status"
    python3 - "$e/$mode-red.log" "$rc" "$mode" <<'PY'
from pathlib import Path
import sys
log=Path(sys.argv[1]).read_text(errors='replace')
assert sys.argv[2]=='101',f'expected RED 101, got {sys.argv[2]}'
for marker in (f'darwin_managed_cancel_boundary mode={sys.argv[3]}',f'darwin_managed_cancel_cleanup mode={sys.argv[3]} all_absent=true sentinel_absent=true',f'darwin_managed_cancel_result mode={sys.argv[3]} group_closed=true host_preserved=true sentinel_preserved=true','deliberately wrong managed cancellation expectation after native cleanup','test result: FAILED. 0 passed; 1 failed'):
    assert marker in log,marker
PY
done
for profile in base sync unchecked sync-unchecked; do
    case "$profile" in
        base) features=testing-environ,sys ;;
        sync) features=testing-environ,sys,sync ;;
        unchecked) features=testing-environ,sys,unchecked ;;
        sync-unchecked) features=testing-environ,sys,sync,unchecked ;;
    esac
    for mode in output deadline; do
        case "$mode" in
            output) selector=darwin_managed_run_output_limit_closes_group_before_return ;;
            deadline) selector=darwin_managed_run_deadline_closes_group_before_return ;;
        esac
        printf 'cargo +1.77.2 test --locked --test sys_process --features %s %s -- --exact --nocapture --test-threads=1\n' "$features" "$selector" >> "$e/commands.log"
        set +e
        cargo +1.77.2 test --locked --test sys_process --features "$features" \
            "$selector" -- --exact --nocapture --test-threads=1 > "$e/$profile-$mode-green.log" 2>&1
        rc=$?
        set -e
        printf '%s\n' "$rc" > "$e/$profile-$mode-green.status"
        python3 - "$e/$profile-$mode-green.log" "$rc" "$mode" <<'PY'
from pathlib import Path
import sys
log=Path(sys.argv[1]).read_text(errors='replace')
assert sys.argv[2]=='0',f'expected GREEN 0, got {sys.argv[2]}'
for marker in (f'darwin_managed_cancel_boundary mode={sys.argv[3]}',f'darwin_managed_cancel_cleanup mode={sys.argv[3]} all_absent=true sentinel_absent=true',f'darwin_managed_cancel_result mode={sys.argv[3]} group_closed=true host_preserved=true sentinel_preserved=true','test result: ok. 1 passed; 0 failed'):
    assert marker in log,marker
PY
    done
done
shasum -a 256 tests/sys_process.rs > "$e/test-final.sha256"
shasum -a 256 src/packages/sys/process/unix.rs > "$e/unix-final.sha256"
shasum -a 256 tests/fixtures/sys_process_darwin_first_cause_child.sh > "$e/fixture-final.sha256"
shasum -a 256 Cargo.lock > "$e/post-lock.sha256"
test "$(awk '{print $1}' "$e/test-final.sha256")" = "$(awk '{print $1}' "$e/sys-process-snapshot.sha256")"
test "$(awk '{print $1}' "$e/unix-final.sha256")" = "$(awk '{print $1}' "$e/unix-snapshot.sha256")"
test "$(awk '{print $1}' "$e/fixture-final.sha256")" = "$(awk '{print $1}' "$e/darwin-fixture.sha256")"
printf 'Darwin managed deadline/output two RED controls and eight GREEN profiles passed.\n'
