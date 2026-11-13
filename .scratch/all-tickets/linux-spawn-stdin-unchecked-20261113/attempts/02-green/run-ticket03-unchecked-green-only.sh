#!/usr/bin/env bash
set -Eeuo pipefail
SESSION=/var/home/workhorse/.local/share/agent-builds/rhai/ticket03-spawn-stdin-unchecked-workhorse-20261113-a
INPUT="$SESSION/inputs/attempt-02"
EVIDENCE="$SESSION/evidence/attempt-02"
RED="$SESSION/evidence/attempt-01"
RED_RUNNER="$SESSION/inputs/attempt-01/run-ticket03-unchecked.sh"
RUNTIME=$AGENT_RUNTIME_DIR
SOURCE="$RUNTIME/source"
SELECTOR=spawn_retains_error_when_child_closes_stdin_with_unsent_input
FEATURES=testing-environ,sys,unchecked
stage=red_replay
mkdir -p "$EVIDENCE" "$SOURCE"
trap 'rc=$?; printf "stage=%s exit=%s time=%s\n" "$stage" "$rc" "$(date --iso-8601=seconds)" > "$EVIDENCE/runner-failure.txt"; exit "$rc"' ERR
python3 - "$INPUT" "$RED" "$RED_RUNNER" <<'PY'
from pathlib import Path
import hashlib,sys
i=Path(sys.argv[1]); r=Path(sys.argv[2])
meta=(r/'run-meta.txt').read_text()
fail=(r/'runner-failure.txt').read_text()
log=(r/'red.log').read_text()
script=Path(sys.argv[3]).read_text()
expected={
 'source_commit=db0c4604dd5d631a98423e5c2b1d0ef2bf006c12',
 'selector=spawn_retains_error_when_child_closes_stdin_with_unsent_input',
 'features=testing-environ,sys,unchecked',
 'cargo=cargo 1.77.2 (e52e36006 2024-03-26)',
 'rustc=rustc 1.77.2 (25ef9e3d8 2024-04-09)',
 'original_test_sha256=9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736',
 'lock_initial_sha256=0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff',
}
missing=[x for x in expected if x not in meta]
if missing: raise SystemExit('RED binding mismatch: '+repr(missing))
if 'stage=red exit=1' not in fail: raise SystemExit('missing saved parser failure')
if 'deliberately wrong unchecked acceptance control: expected Unit after full cleanup' not in log: raise SystemExit('missing wrong assertion')
if 'test result: FAILED. 0 passed; 1 failed;' not in log: raise SystemExit('missing Cargo failure summary')
if 'reaped=true group_empty=true' not in log or 'host_live=true' not in log or 'sentinel_live=true' not in log or 'sentinel_reaped=true' not in log: raise SystemExit('missing independent cleanup readback')
bad='grep -Fq "test $SELECTOR ... FAILED"'
guard='if [ "$red_status" -ne 101 ]'
if script.index(guard)>script.index(bad): raise SystemExit('unexpected validator order')
if 'test spawn_retains_error_when_child_closes_stdin_with_unsent_input ... FAILED' in log: raise SystemExit('adjacent test-name/result line unexpectedly present')
for name,sha in [('rhai-source.tar.gz','7412fbf15e1bad49d811117eff67956bbda09b330b0c637c169c9ad6df71680e'),('source-manifest.json','70963e904bf38f161038c008daaafd6cd9255bf878200da4c0f8e6ebaee06512'),('Cargo.lock.initial','0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff')]:
 if hashlib.sha256((i/name).read_bytes()).hexdigest()!=sha: raise SystemExit('input hash mismatch: '+name)
print('saved RED binding and cleanup markers verified')
print('RED cargo status=101: the runner advanced past its explicit status-101 guard to the test-name grep; outer exit 1 is the later parser failure')
PY
printf 'run_started=%s\n' "$(date --iso-8601=seconds)" > "$EVIDENCE/run-meta.txt"
printf 'runtime_dir=%s\nsource_commit=db0c4604dd5d631a98423e5c2b1d0ef2bf006c12\nselector=%s\nfeatures=%s\nrustc=%s\ncargo=%s\nhost=%s\nred_trace=attempt-01/red.log\nred_trace_status=101_from_runner_guard\nred_trace_sha256=%s\nrunner_timeout_seconds=900\n' \
 "$RUNTIME" "$SELECTOR" "$FEATURES" \
 "$(rustc +1.77.2 --version)" "$(cargo +1.77.2 --version)" "$(uname -a)" \
 "$(sha256sum "$RED/red.log" | cut -d' ' -f1)" >> "$EVIDENCE/run-meta.txt"
tar --warning=no-unknown-keyword -xzf "$INPUT/rhai-source.tar.gz" -C "$SOURCE"
python3 - "$INPUT/source-manifest.json" "$SOURCE" <<'PY'
import hashlib,json,pathlib,sys
m=json.load(open(sys.argv[1],encoding='utf-8'));r=pathlib.Path(sys.argv[2]);errs=[]
for e in m['files']:
 p=r/e['path']
 if not p.is_file(): errs.append('missing:'+e['path']); continue
 b=p.read_bytes()
 if len(b)!=e['bytes'] or hashlib.sha256(b).hexdigest()!=e['sha256']: errs.append('mismatch:'+e['path'])
if errs: print('\n'.join(errs),file=sys.stderr); raise SystemExit(1)
if m['cargo_lock_sha256']!='0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff': raise SystemExit('resolved lock mismatch')
print(f"green_source_manifest_verified={len(m['files'])} files")
PY
cmp "$INPUT/Cargo.lock.initial" "$SOURCE/Cargo.lock"
export CARGO_TARGET_DIR="$RUNTIME/cargo-target"
export CARGO_INCREMENTAL=0
cd "$SOURCE"
stage=green
cargo +1.77.2 test --locked --features "$FEATURES" --test sys_process "$SELECTOR" -- --exact --nocapture --test-threads=1 > "$EVIDENCE/green.log" 2>&1
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$EVIDENCE/green.log"
grep -Fq 'first=error=ErrorRuntime' "$EVIDENCE/green.log"
grep -Eq 'spawn-stdin-closure child=.* reaped=true group_empty=true .*host_live=true .*sentinel_live=true .*stdout_marker=true stderr_marker=true' "$EVIDENCE/green.log"
grep -Eq 'spawn-stdin-closure-final .*sentinel_reaped=true .*child_reaped=true group_empty=true' "$EVIDENCE/green.log"
python3 - "$INPUT/source-manifest.json" "$SOURCE" <<'PY'
import hashlib,json,pathlib,sys
m=json.load(open(sys.argv[1],encoding='utf-8'));r=pathlib.Path(sys.argv[2]);errs=[]
for e in m['files']:
 p=r/e['path']; h=hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else 'missing'
 if h!=e['sha256']: errs.append(f"changed:{e['path']}:{h}")
if errs: print('\n'.join(errs),file=sys.stderr); raise SystemExit(1)
print(f"green_source_identity_preserved={len(m['files'])} files")
PY
cmp "$INPUT/Cargo.lock.initial" "$SOURCE/Cargo.lock"
cp "$SOURCE/Cargo.lock" "$EVIDENCE/Cargo.lock.final"
printf 'green_exit=0\ngreen_result=1_passed\ngreen_child_group_host_sentinel_cleanup=verified\nrun_finished=%s\n' "$(date --iso-8601=seconds)" >> "$EVIDENCE/run-meta.txt"
sha256sum "$EVIDENCE/green.log" "$EVIDENCE/Cargo.lock.final" "$RED/red.log" > "$EVIDENCE/artifacts.sha256"
rm -f "$EVIDENCE/runner-failure.txt"
stage=complete
