#!/bin/sh
set -eu
e=$RHAI_EVIDENCE_DIR
archive=$RHAI_SOURCE_ARCHIVE
snapshot=$RHAI_TEST_SNAPSHOT
unix_snapshot=$RHAI_UNIX_SNAPSHOT
fixture_snapshot=$RHAI_DARWIN_FIXTURE
source_copy="$AGENT_RUNTIME_DIR/source"
mkdir -p "$source_copy" "$AGENT_RUNTIME_DIR/cargo-home" "$AGENT_RUNTIME_DIR/target"
if command -v sha256sum >/dev/null 2>&1; then
    hash_cmd=sha256sum
else
    hash_cmd='shasum -a 256'
fi
for item in archive test-snapshot unix-snapshot darwin-fixture; do
    case "$item" in
        archive) path=$archive ;;
        test-snapshot) path=$snapshot ;;
        unix-snapshot) path=$unix_snapshot ;;
        darwin-fixture) path=$fixture_snapshot ;;
    esac
    actual=$($hash_cmd "$path" | awk '{print $1}')
    expected=$(awk '{print $1}' "$e/$item.sha256")
    test "$actual" = "$expected"
done
tar -xzf "$archive" -C "$source_copy"
test -f "$source_copy/build.template"
test -f "$source_copy/Cargo.sys-msrv.lock"
cp "$snapshot" "$source_copy/tests/sys_process.rs"
cp "$unix_snapshot" "$source_copy/src/packages/sys/process/unix.rs"
cp "$fixture_snapshot" "$source_copy/tests/fixtures/sys_process_darwin_first_cause_child.sh"
cp "$source_copy/Cargo.sys-msrv.lock" "$source_copy/Cargo.lock"
$hash_cmd "$source_copy/Cargo.toml" "$source_copy/Cargo.lock" "$source_copy/build.rs" \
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
for case_name in timeout output; do
    case "$case_name" in
        timeout) selector=packages::sys::process::unix::tests::kill_refusal_returns_boundedly_and_retains_real_child_after_package_drop ;;
        output) selector=packages::sys::process::unix::tests::output_limit_survives_kill_refusal_and_retains_owner ;;
    esac
    printf 'RHAI_PRIMARY_KILL_WRONG_EXPECTATION=%s cargo +1.77.2 test --locked --lib --features testing-environ,sys %s -- --exact --nocapture --test-threads=1\n' "$case_name" "$selector" >> "$e/commands.log"
    set +e
    RHAI_PRIMARY_KILL_WRONG_EXPECTATION="$case_name" cargo +1.77.2 test --locked --lib --features testing-environ,sys \
        "$selector" -- --exact --nocapture --test-threads=1 > "$e/$case_name-red.log" 2>&1
    rc=$?
    set -e
    printf '%s\n' "$rc" > "$e/$case_name-red.status"
    python3 - "$e/$case_name-red.log" "$rc" "$case_name" <<'PY'
from pathlib import Path
import sys
log=Path(sys.argv[1]).read_text(errors='replace')
assert sys.argv[2]=='101', f'expected RED 101, got {sys.argv[2]}'
for needle in (f'retained-owner-kill mode={sys.argv[3]}', 'deliberately wrong primary cause after secondary kill refusal', 'report_frozen=true', 'test result: FAILED. 0 passed; 1 failed'):
    assert needle in log, f'missing RED marker: {needle}'
PY
done
for profile in base combined; do
    case "$profile" in
        base) features=testing-environ,sys ;;
        combined) features=testing-environ,sys,net,no_index,sync,metadata,unchecked ;;
    esac
    for case_name in timeout output; do
        case "$case_name" in
            timeout) selector=packages::sys::process::unix::tests::kill_refusal_returns_boundedly_and_retains_real_child_after_package_drop; cause=Timeout ;;
            output) selector=packages::sys::process::unix::tests::output_limit_survives_kill_refusal_and_retains_owner; cause=OutputLimit ;;
        esac
        printf 'cargo +1.77.2 test --locked --lib --features %s %s -- --exact --nocapture --test-threads=1\n' "$features" "$selector" >> "$e/commands.log"
        set +e
        cargo +1.77.2 test --locked --lib --features "$features" \
            "$selector" -- --exact --nocapture --test-threads=1 > "$e/$profile-$case_name-green.log" 2>&1
        rc=$?
        set -e
        printf '%s\n' "$rc" > "$e/$profile-$case_name-green.status"
        python3 - "$e/$profile-$case_name-green.log" "$rc" "$case_name" "$cause" <<'PY'
from pathlib import Path
import sys
log=Path(sys.argv[1]).read_text(errors='replace')
assert sys.argv[2]=='0', f'expected GREEN 0, got {sys.argv[2]}'
for needle in (f'retained-owner-kill mode={sys.argv[3]}', f'cause={sys.argv[4]} reap=ESRCH report_frozen=true', 'test result: ok. 1 passed; 0 failed'):
    assert needle in log, f'missing GREEN marker: {needle}'
PY
    done
done
$hash_cmd tests/sys_process.rs > "$e/test-final.sha256"
$hash_cmd src/packages/sys/process/unix.rs > "$e/unix-final.sha256"
$hash_cmd tests/fixtures/sys_process_darwin_first_cause_child.sh > "$e/fixture-final.sha256"
$hash_cmd Cargo.lock > "$e/post-lock.sha256"
test "$(awk '{print $1}' "$e/test-final.sha256")" = "$(awk '{print $1}' "$e/test-snapshot.sha256")"
test "$(awk '{print $1}' "$e/unix-final.sha256")" = "$(awk '{print $1}' "$e/unix-snapshot.sha256")"
test "$(awk '{print $1}' "$e/fixture-final.sha256")" = "$(awk '{print $1}' "$e/darwin-fixture.sha256")"
printf 'Two kill-refusal RED controls and four GREEN cases passed.\n'
