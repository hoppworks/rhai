#!/usr/bin/env bash
set -Eeuo pipefail
SESSION=/var/home/workhorse/.local/share/agent-builds/rhai/x21-zero-cap-workhorse-20261113-a
INPUT="$SESSION/inputs/attempt-05"
EVIDENCE="$SESSION/evidence/attempt-05"
RED_EVIDENCE="$SESSION/evidence/attempt-04"
RUNTIME=${AGENT_RUNTIME_DIR:?run_scoped.py must provide AGENT_RUNTIME_DIR}
SOURCE="$RUNTIME/source"
SELECTOR=zero_output_cap_reports_output_limit_with_an_empty_retained_prefix
FEATURES=testing-environ,sys
stage=extract
mkdir -p "$EVIDENCE" "$SOURCE"
trap 'rc=$?; printf "stage=%s exit=%s time=%s\n" "$stage" "$rc" "$(date --iso-8601=seconds)" > "$EVIDENCE/runner-failure.txt"; exit "$rc"' ERR

printf 'run_started=%s\n' "$(date --iso-8601=seconds)" > "$EVIDENCE/run-meta.txt"
printf 'runtime_dir=%s\nsource_commit=db0c4604dd5d631a98423e5c2b1d0ef2bf006c12\nfeatures=%s\nselector=%s\n' "$RUNTIME" "$FEATURES" "$SELECTOR" >> "$EVIDENCE/run-meta.txt"
printf 'runner=/var/home/workhorse/projects/agent-skills/tools/run_scoped.py\nrunner_timeout_seconds=900\nred_reused=attempt-04-saved-trace\n' >> "$EVIDENCE/run-meta.txt"
printf 'cargo=%s\nrustc=%s\npython=%s\nhost=%s\n' "$(cargo +1.77.2 --version)" "$(rustc +1.77.2 --version)" "$(python3 --version)" "$(uname -a)" >> "$EVIDENCE/run-meta.txt"
printf 'archive_sha256=%s\nmanifest_sha256=%s\nmetadata_sha256=%s\nresolved_lock_sha256=%s\nbaseline_msrv_lock_sha256=%s\noverlay_sha256=%s\n' \
  "$(sha256sum "$INPUT/rhai-source-attempt05.tar.gz" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/source-manifest-compact.json" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/cargo-metadata-curated.json" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/Cargo.lock.resolved" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/Cargo.msrv.lock.baseline" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/test-overlay.diff" | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"

stage=red_replay
python3 - "$INPUT/source-manifest-compact.json" "$INPUT/Cargo.lock.resolved" "$RED_EVIDENCE/run-meta.txt" "$RED_EVIDENCE/runner-failure.txt" "$RED_EVIDENCE/zero-cap-red.log" "$RED_EVIDENCE/red-replay.json" <<'PY'
import hashlib, json, pathlib, re, sys
manifest_path, lock_path, meta_path, failure_path, log_path, replay_path = map(pathlib.Path, sys.argv[1:])
manifest=json.loads(manifest_path.read_text())
replay=json.loads(replay_path.read_text())
meta=meta_path.read_text(); failure=failure_path.read_text(); log=log_path.read_text()
test=next(x for x in manifest['files'] if x['path']=='tests/sys_process.rs')
lock_hash=hashlib.sha256(lock_path.read_bytes()).hexdigest()
checks={
 'red_status_101': replay.get('cargo_exit_status')==101 and 'stage=red exit=101' in failure,
 'same_source_commit': replay.get('source_commit')==manifest['source_commit']=='db0c4604dd5d631a98423e5c2b1d0ef2bf006c12',
 'same_test_sha256': replay.get('test_source_sha256')==test['sha256'],
 'same_resolved_lock': replay.get('resolved_lock_sha256')==manifest['cargo_lock_sha256']==lock_hash,
 'same_features_toolchain': replay.get('features')=='testing-environ,sys' and 'features=testing-environ,sys' in meta and replay.get('cargo')=='1.77.2' and 'cargo=cargo 1.77.2' in meta and replay.get('rustc')=='1.77.2' and 'rustc=rustc 1.77.2' in meta,
 'matching_assertion_and_failure_summary':'deliberately wrong zero-cap silent-output expectation' in log and 'test zero_output_cap_reports_output_limit_with_an_empty_retained_prefix ... FAILED' in log and 'test result: FAILED. 0 passed; 1 failed;' in log,
 'child_reap_precedes_failure': bool(re.search(r'^x21_zero_cap stream=none child_pid=[0-9]+ child_absent=true$',log,re.M)) and log.index('x21_zero_cap stream=none') < log.index('deliberately wrong zero-cap silent-output expectation'),
}
if not all(checks.values()):
    print(json.dumps(checks,indent=2),file=sys.stderr)
    raise SystemExit(1)
print(json.dumps({'checks':checks,'red_log_sha256':hashlib.sha256(log_path.read_bytes()).hexdigest()},indent=2))
PY
cp "$RED_EVIDENCE/red-replay.json" "$EVIDENCE/red-replay.json"
printf 'red_trace_replay=PASS\nred_log_sha256=%s\n' "$(sha256sum "$RED_EVIDENCE/zero-cap-red.log" | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"

tar --warning=no-unknown-keyword -xzf "$INPUT/rhai-source-attempt05.tar.gz" -C "$SOURCE"
python3 - "$INPUT/source-manifest-compact.json" "$SOURCE" <<'PY'
import hashlib, json, pathlib, sys
manifest=json.load(open(sys.argv[1],encoding='utf-8')); root=pathlib.Path(sys.argv[2]); errors=[]
for entry in manifest['files']:
    path=root/entry['path']
    if not path.is_file(): errors.append(f"missing:{entry['path']}"); continue
    data=path.read_bytes()
    if len(data)!=entry['bytes'] or hashlib.sha256(data).hexdigest()!=entry['sha256']: errors.append(f"mismatch:{entry['path']}")
for entry in manifest.get('symlinks',[]):
    path=root/entry['path']
    if not path.is_symlink() or path.readlink().as_posix()!=entry['target']: errors.append(f"symlink_mismatch:{entry['path']}")
if errors: print('\n'.join(errors),file=sys.stderr); raise SystemExit(1)
if manifest['source_commit']!='db0c4604dd5d631a98423e5c2b1d0ef2bf006c12': raise SystemExit('source commit mismatch')
if manifest['cargo_lock_sha256']!='0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff': raise SystemExit('resolved lock mismatch')
if manifest['baseline_msrv_lock_sha256']!='b137b249846d9ec0efd0f30c900ad968468f0773182f3f01f11e647beceac275': raise SystemExit('baseline MSRV lock mismatch')
print(f"source_manifest_verified={len(manifest['files'])} files")
PY
cmp "$INPUT/Cargo.lock.resolved" "$SOURCE/Cargo.lock"
cmp "$INPUT/Cargo.msrv.lock.baseline" "$SOURCE/Cargo.msrv.lock"
if ! grep -Fq 'deliberately wrong zero-cap silent-output expectation' "$SOURCE/tests/sys_process.rs"; then echo 'missing sensitivity assertion' >&2; exit 1; fi
python3 - "$SOURCE/build.template" "$SOURCE/src/config/hashing_env.rs" <<'PY'
import pathlib,sys
expected=pathlib.Path(sys.argv[1]).read_text().replace('{{HASHING_SEED}}','None')
if pathlib.Path(sys.argv[2]).read_text()!=expected: raise SystemExit('pre-build hashing_env mismatch')
print('pre-build hashing_env matches default build template')
PY

export CARGO_TARGET_DIR="$RUNTIME/cargo-target"
cd "$SOURCE"
stage=compile
cargo +1.77.2 test --locked --features "$FEATURES" --test sys_process --no-run > "$EVIDENCE/compile.log" 2>&1
cp "$SOURCE/Cargo.lock" "$EVIDENCE/Cargo.lock.resolved"
if diff -u "$INPUT/Cargo.msrv.lock.baseline" "$SOURCE/Cargo.lock" > "$EVIDENCE/Cargo.lock.diff"; then :; else diff_status=$?; if [ "$diff_status" -ne 1 ]; then exit "$diff_status"; fi; fi
python3 - "$INPUT/source-manifest-compact.json" "$SOURCE" <<'PY'
import hashlib,json,pathlib,sys
m=json.load(open(sys.argv[1],encoding='utf-8')); r=pathlib.Path(sys.argv[2]); errs=[]
for e in m['files']:
 p=r/e['path']; h=hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else 'missing'
 if h!=e['sha256']: errs.append(f"changed:{e['path']}:{h}")
if errs: print('\n'.join(errs),file=sys.stderr); raise SystemExit(1)
print(f"post-build source identity preserved={len(m['files'])} files")
PY
python3 - "$SOURCE/build.template" "$SOURCE/src/config/hashing_env.rs" <<'PY'
import pathlib,sys
expected=pathlib.Path(sys.argv[1]).read_text().replace('{{HASHING_SEED}}','None')
if pathlib.Path(sys.argv[2]).read_text()!=expected: raise SystemExit('post-build hashing_env mismatch')
print('post-build hashing_env matches default build template')
PY
printf 'compiled_lock_sha256=%s\n' "$(sha256sum "$SOURCE/Cargo.lock" | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"

stage=green
unset RHAI_X21_ZERO_CAP_WRONG_EXPECTATION || true
cargo +1.77.2 test --locked --features "$FEATURES" --test sys_process "$SELECTOR" -- --exact --nocapture > "$EVIDENCE/zero-cap-green.log" 2>&1
grep -Fq "test $SELECTOR ... ok" "$EVIDENCE/zero-cap-green.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$EVIDENCE/zero-cap-green.log"
for stream in none stdout stderr; do grep -Eq "^x21_zero_cap stream=$stream child_pid=[0-9]+ child_absent=true$" "$EVIDENCE/zero-cap-green.log"; done
printf 'green_exit=0\ngreen_test_result=1 passed\ngreen_child_reaped=none,stdout,stderr\nrun_finished=%s\n' "$(date --iso-8601=seconds)" >> "$EVIDENCE/run-meta.txt"
sha256sum "$EVIDENCE/compile.log" "$EVIDENCE/zero-cap-green.log" "$EVIDENCE/Cargo.lock.resolved" > "$EVIDENCE/logs.sha256"
rm -f "$EVIDENCE/runner-failure.txt"
stage=complete
