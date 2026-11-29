#!/usr/bin/env bash
set -Eeuo pipefail
SESSION=/var/home/workhorse/.local/share/agent-builds/rhai/ticket03-spawn-stdin-unchecked-workhorse-20261113-a
INPUT="$SESSION/inputs/attempt-01"
EVIDENCE="$SESSION/evidence/attempt-01"
RUNTIME=${AGENT_RUNTIME_DIR:?run_scoped.py must provide AGENT_RUNTIME_DIR}
SOURCE="$RUNTIME/source"
SELECTOR=spawn_retains_error_when_child_closes_stdin_with_unsent_input
FEATURES=testing-environ,sys,unchecked
stage=extract
mkdir -p "$EVIDENCE" "$SOURCE"
trap 'rc=$?; printf "stage=%s exit=%s time=%s\n" "$stage" "$rc" "$(date --iso-8601=seconds)" > "$EVIDENCE/runner-failure.txt"; exit "$rc"' ERR
printf 'run_started=%s\n' "$(date --iso-8601=seconds)" > "$EVIDENCE/run-meta.txt"
printf 'runtime_dir=%s\nsource_commit=db0c4604dd5d631a98423e5c2b1d0ef2bf006c12\nselector=%s\nfeatures=%s\nrunner=/var/home/workhorse/projects/agent-skills/tools/run_scoped.py\nrunner_timeout_seconds=900\n' "$RUNTIME" "$SELECTOR" "$FEATURES" >> "$EVIDENCE/run-meta.txt"
printf 'cargo=%s\nrustc=%s\nhost=%s\narchive_sha256=%s\nmanifest_sha256=%s\nlock_initial_sha256=%s\noriginal_test_sha256=%s\nred_test_sha256=%s\n' \
  "$(cargo +1.77.2 --version)" "$(rustc +1.77.2 --version)" "$(uname -a)" \
  "$(sha256sum "$INPUT/rhai-source.tar.gz" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/source-manifest.json" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/Cargo.lock.initial" | cut -d' ' -f1)" \
  "$(python3 -c 'import json,sys;print(next(x["sha256"] for x in json.load(open(sys.argv[1]))["files"] if x["path"]=="tests/sys_process.rs"))' "$INPUT/source-manifest.json")" \
  "$(sha256sum "$INPUT/tests-sys-process-red.rs" | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"
tar --warning=no-unknown-keyword -xzf "$INPUT/rhai-source.tar.gz" -C "$SOURCE"
python3 - "$INPUT/source-manifest.json" "$SOURCE" <<'PY'
import hashlib,json,pathlib,sys
m=json.load(open(sys.argv[1],encoding='utf-8'));r=pathlib.Path(sys.argv[2]);errs=[]
for e in m['files']:
 p=r/e['path']
 if not p.is_file(): errs.append('missing:'+e['path']); continue
 b=p.read_bytes()
 if len(b)!=e['bytes'] or hashlib.sha256(b).hexdigest()!=e['sha256']: errs.append('mismatch:'+e['path'])
for e in m.get('symlinks',[]):
 p=r/e['path']
 if not p.is_symlink() or p.readlink().as_posix()!=e['target']: errs.append('symlink:'+e['path'])
if errs: print('\n'.join(errs),file=sys.stderr); raise SystemExit(1)
print(f"source_manifest_verified={len(m['files'])} files")
if m['source_commit']!='db0c4604dd5d631a98423e5c2b1d0ef2bf006c12': raise SystemExit('source commit mismatch')
if m['cargo_lock_sha256']!='0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff': raise SystemExit('lock hash mismatch')
PY
cmp "$INPUT/Cargo.lock.initial" "$SOURCE/Cargo.lock"
cp "$SOURCE/tests/sys_process.rs" "$RUNTIME/tests-sys-process-original.rs"
printf 'original_source_sha256=%s\n' "$(sha256sum "$RUNTIME/tests-sys-process-original.rs" | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"
export CARGO_TARGET_DIR="$RUNTIME/cargo-target"
export CARGO_INCREMENTAL=0
cd "$SOURCE"
cp "$INPUT/tests-sys-process-red.rs" "$SOURCE/tests/sys_process.rs"
cp "$SOURCE/tests/sys_process.rs" "$EVIDENCE/tests-sys-process-red.rs"
cp "$INPUT/red-overlay.diff" "$EVIDENCE/red-overlay.diff"
stage=red
if cargo +1.77.2 test --locked --features "$FEATURES" --test sys_process "$SELECTOR" -- --exact --nocapture --test-threads=1 > "$EVIDENCE/red.log" 2>&1; then red_status=0; else red_status=$?; fi
if [ "$red_status" -ne 101 ]; then echo "expected RED 101, got $red_status" >&2; exit 1; fi
grep -Fq 'deliberately wrong unchecked acceptance control: expected Unit after full cleanup' "$EVIDENCE/red.log"
grep -Fq "test $SELECTOR ... FAILED" "$EVIDENCE/red.log"
grep -Fq 'test result: FAILED. 0 passed; 1 failed;' "$EVIDENCE/red.log"
grep -Eq '^spawn-stdin-closure child=.* reaped=true group_empty=true .*host_live=true .*sentinel_live=true .*stdout_marker=true stderr_marker=true' "$EVIDENCE/red.log"
grep -Eq '^spawn-stdin-closure-final .*sentinel_reaped=true .*child_reaped=true group_empty=true' "$EVIDENCE/red.log"
printf 'red_exit=101\nred_assertion=wrong_Unit_expectation_after_cleanup\nred_cleanup=child_group_host_sentinel_verified\n' >> "$EVIDENCE/run-meta.txt"
cp "$RUNTIME/tests-sys-process-original.rs" "$SOURCE/tests/sys_process.rs"
if ! cmp "$SOURCE/tests/sys_process.rs" "$RUNTIME/tests-sys-process-original.rs"; then echo 'source restore mismatch' >&2; exit 1; fi
stage=green
cargo +1.77.2 test --locked --features "$FEATURES" --test sys_process "$SELECTOR" -- --exact --nocapture --test-threads=1 > "$EVIDENCE/green.log" 2>&1
grep -Fq "test $SELECTOR ... ok" "$EVIDENCE/green.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$EVIDENCE/green.log"
grep -Eq '^spawn-stdin-closure child=.* reaped=true group_empty=true .*host_live=true .*sentinel_live=true .*stdout_marker=true stderr_marker=true' "$EVIDENCE/green.log"
grep -Eq '^spawn-stdin-closure-final .*sentinel_reaped=true .*child_reaped=true group_empty=true' "$EVIDENCE/green.log"
printf 'green_exit=0\ngreen_result=1_passed\ngreen_cleanup=child_group_host_sentinel_verified\n' >> "$EVIDENCE/run-meta.txt"
python3 - "$INPUT/source-manifest.json" "$SOURCE" <<'PY'
import hashlib,json,pathlib,sys
m=json.load(open(sys.argv[1],encoding='utf-8'));r=pathlib.Path(sys.argv[2]);errs=[]
for e in m['files']:
 p=r/e['path']; h=hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else 'missing'
 if h!=e['sha256']: errs.append(f"changed:{e['path']}:{h}")
if errs: print('\n'.join(errs),file=sys.stderr); raise SystemExit(1)
print(f"post-build source identity preserved={len(m['files'])} files")
PY
cp "$SOURCE/Cargo.lock" "$EVIDENCE/Cargo.lock.final"
if ! cmp "$INPUT/Cargo.lock.initial" "$SOURCE/Cargo.lock"; then echo 'locked build changed Cargo.lock' >&2; exit 1; fi
printf 'run_finished=%s\n' "$(date --iso-8601=seconds)" >> "$EVIDENCE/run-meta.txt"
sha256sum "$EVIDENCE"/red.log "$EVIDENCE"/green.log "$EVIDENCE"/Cargo.lock.final "$EVIDENCE"/tests-sys-process-red.rs "$EVIDENCE"/red-overlay.diff > "$EVIDENCE/artifacts.sha256"
rm -f "$EVIDENCE/runner-failure.txt"
stage=complete
