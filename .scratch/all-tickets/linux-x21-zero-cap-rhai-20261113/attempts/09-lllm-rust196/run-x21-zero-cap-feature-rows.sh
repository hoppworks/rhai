#!/usr/bin/env bash
set -Eeuo pipefail

SESSION=/var/home/Daniel/.local/share/agent-builds/rhai/x21-zero-cap-lllm-20261113-a
INPUT="$SESSION/inputs/attempt-09"
EVIDENCE="$SESSION/evidence/attempt-09"
RUNTIME=${AGENT_RUNTIME_DIR:?run_scoped.py must provide AGENT_RUNTIME_DIR}
SOURCE="$RUNTIME/source"
SELECTOR=zero_output_cap_reports_output_limit_with_an_empty_retained_prefix
PROFILE_NAMES=(base sync metadata_serde net_sync_metadata_serde f32_float no_float sync_no_float unchecked sync_unchecked)
FEATURE_ROWS=(
  testing-environ,sys
  testing-environ,sys,sync
  testing-environ,sys,metadata,serde
  testing-environ,sys,net,sync,metadata,serde
  testing-environ,sys,f32_float
  testing-environ,sys,no_float
  testing-environ,sys,sync,no_float
  testing-environ,sys,unchecked
  testing-environ,sys,sync,unchecked
)

stage=extract
mkdir -p "$EVIDENCE" "$SOURCE"
trap 'rc=$?; printf "stage=%s exit=%s time=%s\n" "$stage" "$rc" "$(date --iso-8601=seconds)" > "$EVIDENCE/runner-failure.txt"; exit "$rc"' ERR

printf 'run_started=%s\n' "$(date --iso-8601=seconds)" > "$EVIDENCE/run-meta.txt"
printf 'runtime_dir=%s\nsource_commit=db0c4604dd5d631a98423e5c2b1d0ef2bf006c12\nselector=%s\nrunner=/var/home/Daniel/projects/agent-skills/tools/run_scoped.py\nrunner_timeout_seconds=900\n' "$RUNTIME" "$SELECTOR" >> "$EVIDENCE/run-meta.txt"
printf 'cargo_home=%s/cargo-home\ncargo_target_dir=%s/cargo-target\ncargo=%s\nrustc=%s\nhost=%s\narchive_sha256=%s\nmanifest_sha256=%s\nsource_test_sha256=%s\ntest_overlay_sha256=%s\nrunner_sha256=%s\ninitial_lock_sha256=%s\n' \
  "$RUNTIME" "$RUNTIME" "$(cargo +1.96.0 --version)" "$(rustc +1.96.0 --version)" "$(uname -a)" \
  "$(sha256sum "$INPUT/rhai-source-attempt08.tar.gz" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/source-manifest-compact.json" | cut -d' ' -f1)" \
  "$(tar -xOzf "$INPUT/rhai-source-attempt08.tar.gz" ./tests/sys_process.rs | sha256sum | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/test-overlay.diff" | cut -d' ' -f1)" \
  "$(sha256sum "$0" | cut -d' ' -f1)" \
  "$(sha256sum "$INPUT/Cargo.lock.initial" | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"

export CARGO_HOME="$RUNTIME/cargo-home"
export CARGO_TARGET_DIR="$RUNTIME/cargo-target"
export CARGO_INCREMENTAL=0
export PYTHONDONTWRITEBYTECODE=1

stage=source_extract
tar --warning=no-unknown-keyword -xzf "$INPUT/rhai-source-attempt08.tar.gz" -C "$SOURCE"
python3 - "$INPUT/source-manifest-compact.json" "$SOURCE" <<'PY'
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
if m['source_commit']!='db0c4604dd5d631a98423e5c2b1d0ef2bf006c12': raise SystemExit('source commit mismatch')
if m['cargo_lock_sha256']!='0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff': raise SystemExit('initial resolved lock mismatch')
print(f"source_manifest_verified={len(m['files'])} files")
PY
printf 'source_test_verified=%s\n' "$(sha256sum "$SOURCE/tests/sys_process.rs" | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"
cmp "$INPUT/Cargo.lock.initial" "$SOURCE/Cargo.lock"
cp "$SOURCE/Cargo.lock" "$EVIDENCE/Cargo.lock.initial"
cd "$SOURCE"

for i in "${!PROFILE_NAMES[@]}"; do
    profile=${PROFILE_NAMES[$i]}
    features=${FEATURE_ROWS[$i]}
    stage="compile_${profile}"
    cargo +1.96.0 test --locked --features "$features" --test sys_process --no-run > "$EVIDENCE/compile-${profile}.log" 2>&1
    cp Cargo.lock "$EVIDENCE/Cargo.lock-${profile}.resolved"
    if diff -u "$EVIDENCE/Cargo.lock.initial" Cargo.lock > "$EVIDENCE/Cargo.lock-${profile}.diff"; then :; else diff_status=$?; if [ "$diff_status" -ne 1 ]; then exit "$diff_status"; fi; fi
    printf 'profile.%s.features=%s\nprofile.%s.lock_sha256=%s\n' "$profile" "$features" "$profile" "$(sha256sum Cargo.lock | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"

    stage="red_${profile}"
    if RHAI_X21_ZERO_CAP_WRONG_EXPECTATION=none cargo +1.96.0 test --locked --features "$features" --test sys_process "$SELECTOR" -- --exact --nocapture > "$EVIDENCE/red-${profile}.log" 2>&1; then
        red_status=0
    else
        red_status=$?
    fi
    if [ "$red_status" -ne 101 ]; then echo "${profile}: expected RED 101, got $red_status" >&2; exit 1; fi
    grep -Fq 'deliberately wrong zero-cap silent-output expectation' "$EVIDENCE/red-${profile}.log"
    grep -Fq "test $SELECTOR ... FAILED" "$EVIDENCE/red-${profile}.log"
    grep -Fq 'test result: FAILED. 0 passed; 1 failed;' "$EVIDENCE/red-${profile}.log"
    grep -Eq '^x21_zero_cap stream=none child_pid=[0-9]+ child_absent=true$' "$EVIDENCE/red-${profile}.log"
    printf 'profile.%s.red_exit=101\nprofile.%s.red_assertion=matched\nprofile.%s.red_result=FAILED\nprofile.%s.red_child_reaped=true\n' "$profile" "$profile" "$profile" "$profile" >> "$EVIDENCE/run-meta.txt"

    stage="green_${profile}"
    unset RHAI_X21_ZERO_CAP_WRONG_EXPECTATION || true
    cargo +1.96.0 test --locked --features "$features" --test sys_process "$SELECTOR" -- --exact --nocapture > "$EVIDENCE/green-${profile}.log" 2>&1
    grep -Fq "test $SELECTOR ... ok" "$EVIDENCE/green-${profile}.log"
    grep -Fq 'test result: ok. 1 passed; 0 failed;' "$EVIDENCE/green-${profile}.log"
    for stream in none stdout stderr; do grep -Eq "^x21_zero_cap stream=$stream child_pid=[0-9]+ child_absent=true$" "$EVIDENCE/green-${profile}.log"; done
    printf 'profile.%s.green_exit=0\nprofile.%s.green_result=1_passed\nprofile.%s.green_child_reaped=none,stdout,stderr\n' "$profile" "$profile" "$profile" >> "$EVIDENCE/run-meta.txt"
done

stage=source_identity
python3 - "$INPUT/source-manifest-compact.json" "$SOURCE" <<'PY'
import hashlib,json,pathlib,sys
m=json.load(open(sys.argv[1],encoding='utf-8'));r=pathlib.Path(sys.argv[2]);errs=[]
for e in m['files']:
 if e['path']=='Cargo.lock': continue
 p=r/e['path']; h=hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else 'missing'
 if h!=e['sha256']: errs.append(f"changed:{e['path']}:{h}")
if errs: print('\n'.join(errs),file=sys.stderr); raise SystemExit(1)
print(f"post-build source identity preserved={len(m['files'])-1} immutable files")
PY
printf 'run_finished=%s\n' "$(date --iso-8601=seconds)" >> "$EVIDENCE/run-meta.txt"
sha256sum "$EVIDENCE"/*.log "$EVIDENCE"/*.resolved > "$EVIDENCE/logs-and-locks.sha256"
rm -f "$EVIDENCE/runner-failure.txt"
stage=complete
