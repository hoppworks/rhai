#!/bin/sh
set -eu
e=$RHAI_EVIDENCE_DIR
root=$RHAI_TEST_NON_UTF8_DIR
archive=$RHAI_SOURCE_ARCHIVE
test_snapshot=$RHAI_SYS_FS_SNAPSHOT
unix_snapshot=$RHAI_UNIX_SNAPSHOT
source_copy="$AGENT_RUNTIME_DIR/source"
mkdir -p "$source_copy" "$AGENT_RUNTIME_DIR/cargo-home" "$AGENT_RUNTIME_DIR/target"
for item in archive sys-fs-snapshot unix-snapshot iso; do
    case "$item" in
        archive) path=$archive ;;
        sys-fs-snapshot) path=$test_snapshot ;;
        unix-snapshot) path=$unix_snapshot ;;
        iso) path=$RHAI_ISO_IMAGE ;;
    esac
    test "$(shasum -a 256 "$path" | awk '{print $1}')" = "$(awk '{print $1}' "$e/$item.sha256")"
done
python3 - "$root" <<'PY' > "$e/native-preflight.txt"
import os,sys
root=os.fsencode(sys.argv[1])
names=os.listdir(root)
assert b'bad\xff.txt' in names,repr(names)
assert open(root+b'/bad\xff.txt','rb').read()==b'native-invalid-byte-fixture\n'
print('native_mount_raw_name=bad\\xff.txt utf8_invalid=true payload_exact=true')
PY
tar -xzf "$archive" -C "$source_copy"
test -f "$source_copy/build.template"
test -f "$source_copy/Cargo.sys-msrv.lock"
cp "$test_snapshot" "$source_copy/tests/sys_fs.rs"
cp "$unix_snapshot" "$source_copy/src/packages/sys/process/unix.rs"
cp "$source_copy/Cargo.sys-msrv.lock" "$source_copy/Cargo.lock"
shasum -a 256 "$source_copy/Cargo.toml" "$source_copy/Cargo.lock" "$source_copy/build.rs" \
    "$source_copy/build.template" "$source_copy/tests/sys_fs.rs" \
    "$source_copy/src/packages/sys/process/unix.rs" > "$e/inputs.sha256"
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
selector=test_non_utf8_file_name
printf 'RHAI_TEST_NON_UTF8_DIR=%s RHAI_TEST_NON_UTF8_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --test sys_fs --features testing-environ,sys,net %s -- --exact --nocapture --test-threads=1\n' "$root" "$selector" >> "$e/commands.log"
set +e
RHAI_TEST_NON_UTF8_WRONG_EXPECTATION=1 cargo +1.77.2 test --locked --test sys_fs --features testing-environ,sys,net \
    "$selector" -- --exact --nocapture --test-threads=1 > "$e/red.log" 2>&1
rc=$?
set -e
printf '%s\n' "$rc" > "$e/red.status"
python3 - "$e/red.log" "$rc" <<'PY'
from pathlib import Path
import sys
log=Path(sys.argv[1]).read_text(errors='replace')
assert sys.argv[2]=='101',f'expected RED 101, got {sys.argv[2]}'
for marker in ('f19_native_external raw_name=bad\\xff.txt host_readback=true kind=NotUtf8', 'deliberately wrong NotUtf8 kind after native readback', 'test result: FAILED. 0 passed; 1 failed'):
    assert marker in log,marker
PY
for profile in base sync-unchecked metadata-serde f32 onlyi32-nofloat; do
    case "$profile" in
        base) features=testing-environ,sys,net ;;
        sync-unchecked) features=testing-environ,sys,net,sync,unchecked ;;
        metadata-serde) features=testing-environ,sys,net,metadata,serde ;;
        f32) features=testing-environ,sys,net,f32_float ;;
        onlyi32-nofloat) features=testing-environ,sys,net,only_i32,no_float ;;
    esac
    printf 'RHAI_TEST_NON_UTF8_DIR=%s cargo +1.77.2 test --locked --test sys_fs --features %s %s -- --exact --nocapture --test-threads=1\n' "$root" "$features" "$selector" >> "$e/commands.log"
    set +e
    cargo +1.77.2 test --locked --test sys_fs --features "$features" \
        "$selector" -- --exact --nocapture --test-threads=1 > "$e/$profile-green.log" 2>&1
    rc=$?
    set -e
    printf '%s\n' "$rc" > "$e/$profile-green.status"
    python3 - "$e/$profile-green.log" "$rc" <<'PY'
from pathlib import Path
import sys
log=Path(sys.argv[1]).read_text(errors='replace')
assert sys.argv[2]=='0',f'expected GREEN 0, got {sys.argv[2]}'
for marker in ('f19_native_external raw_name=bad\\xff.txt host_readback=true kind=NotUtf8', 'test result: ok. 1 passed; 0 failed'):
    assert marker in log,marker
assert 'filesystem rejects non-UTF-8 fixture' not in log
PY
done
shasum -a 256 tests/sys_fs.rs > "$e/test-final.sha256"
shasum -a 256 src/packages/sys/process/unix.rs > "$e/unix-final.sha256"
shasum -a 256 Cargo.lock > "$e/post-lock.sha256"
test "$(awk '{print $1}' "$e/test-final.sha256")" = "$(awk '{print $1}' "$e/sys-fs-snapshot.sha256")"
test "$(awk '{print $1}' "$e/unix-final.sha256")" = "$(awk '{print $1}' "$e/unix-snapshot.sha256")"
python3 - "$root" <<'PY' > "$e/native-postflight.txt"
import os,sys
root=os.fsencode(sys.argv[1])
names=os.listdir(root)
assert b'bad\xff.txt' in names,repr(names)
assert open(root+b'/bad\xff.txt','rb').read()==b'native-invalid-byte-fixture\n'
print('native_mount_raw_name=bad\\xff.txt utf8_invalid=true payload_exact=true')
PY
printf 'F19 native Darwin RED and five GREEN profiles passed.\n'
