#!/usr/bin/env bash
set -Eeuo pipefail

REPO=/Users/hoppworks/.codex/worktrees/rhai-x14-zero-cap-20261113
ATTEMPT="$REPO/.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/attempts/12-darwin-rust177-green"
PRIOR="$REPO/.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/attempts/10-darwin-rust177/evidence"
INPUT="$REPO/.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/attempts/08/inputs"
EVIDENCE="$ATTEMPT/evidence"
RUNTIME=${AGENT_RUNTIME_DIR:?run_scoped.py must provide AGENT_RUNTIME_DIR}
SOURCE="$RUNTIME/source"
SELECTOR=zero_output_cap_reports_output_limit_with_an_empty_retained_prefix
FEATURES=testing-environ,sys,unchecked
stage=setup
mkdir -p "$EVIDENCE" "$SOURCE"
trap 'rc=$?; printf "stage=%s exit=%s time=%s\\n" "$stage" "$rc" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$EVIDENCE/runner-failure.txt"; exit "$rc"' ERR

EXPECTED_ARCHIVE=7412fbf15e1bad49d811117eff67956bbda09b330b0c637c169c9ad6df71680e
EXPECTED_MANIFEST=70963e904bf38f161038c008daaafd6cd9255bf878200da4c0f8e6ebaee06512
EXPECTED_OVERLAY=20b2cf91fbcfdcb3744664c1d6cae064156cb1b52f3181b9c4751a3707f34bdf
EXPECTED_LOCK=0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff
EXPECTED_TEST=9916b6f94688422a973e52b1d53deea76718bed64e80d63fe4781fa10dbad736

stage=bind_prior_red
python3 - "$PRIOR" "$EXPECTED_TEST" "$EXPECTED_LOCK" "$FEATURES" "$SELECTOR" "$EXPECTED_OVERLAY" "$EXPECTED_ARCHIVE" "$EXPECTED_MANIFEST" "$REPO/.scratch/all-tickets/linux-x21-zero-cap-rhai-20261113/attempts/10-darwin-rust177/inputs/run-x21-darwin-unchecked.sh" <<'PY'
import hashlib, pathlib, re, sys
prior = pathlib.Path(sys.argv[1])
prior_runner = pathlib.Path(sys.argv[9])
prior_runner_hash = hashlib.sha256(prior_runner.read_bytes()).hexdigest()
log = (prior / 'red-unchecked.log').read_text(errors='replace')
meta = (prior / 'run-meta.txt').read_text(errors='replace')
status = (prior / 'scoped-run-status.txt').read_text()
failure = (prior / 'runner-failure.txt').read_text()
checks = {
    'scoped status 101': 'run_scoped_exit=101' in status,
    'runner stopped only at expected RED command': 'stage=red_unchecked exit=101' in failure,
    'same test source': 'source_test_sha256=' + sys.argv[2] in meta,
    'same lock': 'initial_lock_sha256=' + sys.argv[3] in meta and 'profile.unchecked.lock_sha256=' + sys.argv[3] in meta,
    'same feature row': 'features=' + sys.argv[4] in meta and 'profile.unchecked.features=' + sys.argv[4] in meta,
    'same selector': 'selector=' + sys.argv[5] in meta and sys.argv[5] in log,
    'same overlay': 'test_overlay_sha256=' + sys.argv[6] in meta,
    'same source archive and manifest': 'archive_sha256=' + sys.argv[7] in meta and 'manifest_sha256=' + sys.argv[8] in meta,
    'same source revision': 'source_commit=db0c4604dd5d631a98423e5c2b1d0ef2bf006c12' in meta,
    'same native Darwin toolchain': 'rustc=rustc 1.77.2' in meta and 'cargo=cargo 1.77.2' in meta and 'host=Darwin' in meta and 'host: aarch64-apple-darwin' in meta,
    'prior RED runner hash matches saved input': 'runner_sha256=' + prior_runner_hash in meta,
    'prior RED set deliberate wrong expectation': 'RHAI_X21_ZERO_CAP_WRONG_EXPECTATION=none' in prior_runner.read_text(),
    'expected assertion': 'deliberately wrong zero-cap silent-output expectation' in log,
    'one-test FAILED result': 'test result: FAILED. 0 passed; 1 failed;' in log,
    'independent child readback before assertion': bool(re.search(r'^x21_zero_cap stream=none child_pid=[0-9]+ child_absent=true$', log, re.M)) and log.index('child_absent=true') < log.index('deliberately wrong zero-cap silent-output expectation'),
}
for name, ok in checks.items():
    print(f'prior_red.{name}={"verified" if ok else "missing"}')
if not all(checks.values()):
    raise SystemExit('prior RED does not bind to this GREEN run')
print('prior_red_log_sha256=' + hashlib.sha256((prior / 'red-unchecked.log').read_bytes()).hexdigest())
print('prior_red_executable_sha256=' + next(line.split('=', 1)[1] for line in meta.splitlines() if line.startswith('test_executable_sha256=')))
PY

printf 'run_started_utc=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$EVIDENCE/run-meta.txt"
printf 'runner_timeout_seconds=900\nrunner=%s\nsource_commit=db0c4604dd5d631a98423e5c2b1d0ef2bf006c12\nselector=%s\nfeatures=%s\nrustc=%s\ncargo=%s\nhost=%s\n' \
  "$ATTEMPT/inputs/run-x21-darwin-green-replay.sh" "$SELECTOR" "$FEATURES" \
  "$(rustc +1.77.2 --version --verbose)" "$(cargo +1.77.2 --version)" "$(uname -a)" >> "$EVIDENCE/run-meta.txt"
printf 'runtime_dir=%s\ncargo_home=%s/cargo-home\ncargo_target_dir=%s/cargo-target\narchive_sha256=%s\nmanifest_sha256=%s\ntest_overlay_sha256=%s\ninitial_lock_sha256=%s\nrunner_sha256=%s\nscoped_runner_sha256=%s\nscoped_runner_commit=%s\n' \
  "$RUNTIME" "$RUNTIME" "$RUNTIME" \
  "$(shasum -a 256 "$INPUT/rhai-source-attempt08.tar.gz" | awk '{print $1}')" \
  "$(shasum -a 256 "$INPUT/source-manifest-compact.json" | awk '{print $1}')" \
  "$(shasum -a 256 "$INPUT/test-overlay.diff" | awk '{print $1}')" \
  "$(shasum -a 256 "$INPUT/Cargo.lock.initial" | awk '{print $1}')" \
  "$(shasum -a 256 "$ATTEMPT/inputs/run-x21-darwin-green-replay.sh" | awk '{print $1}')" \
  "$(shasum -a 256 /Users/hoppworks/projects/agent-skills/tools/run_scoped.py | awk '{print $1}')" \
  "$(git -C /Users/hoppworks/projects/agent-skills rev-parse HEAD)" >> "$EVIDENCE/run-meta.txt"
[[ "$(shasum -a 256 "$INPUT/rhai-source-attempt08.tar.gz" | awk '{print $1}')" == "$EXPECTED_ARCHIVE" ]]
[[ "$(shasum -a 256 "$INPUT/source-manifest-compact.json" | awk '{print $1}')" == "$EXPECTED_MANIFEST" ]]
[[ "$(shasum -a 256 "$INPUT/test-overlay.diff" | awk '{print $1}')" == "$EXPECTED_OVERLAY" ]]
[[ "$(shasum -a 256 "$INPUT/Cargo.lock.initial" | awk '{print $1}')" == "$EXPECTED_LOCK" ]]

export CARGO_HOME="$RUNTIME/cargo-home"
export CARGO_TARGET_DIR="$RUNTIME/cargo-target"
export CARGO_INCREMENTAL=0
export PYTHONDONTWRITEBYTECODE=1

stage=source_extract
tar -xzf "$INPUT/rhai-source-attempt08.tar.gz" -C "$SOURCE"
python3 - "$INPUT/source-manifest-compact.json" "$SOURCE" "$EXPECTED_TEST" <<'PY'
import hashlib, json, pathlib, sys
manifest = json.loads(pathlib.Path(sys.argv[1]).read_text())
root = pathlib.Path(sys.argv[2])
errors = []
for entry in manifest['files']:
    path = root / entry['path']
    if not path.is_file():
        errors.append('missing:' + entry['path'])
        continue
    data = path.read_bytes()
    if len(data) != entry['bytes'] or hashlib.sha256(data).hexdigest() != entry['sha256']:
        errors.append('mismatch:' + entry['path'])
for entry in manifest.get('symlinks', []):
    path = root / entry['path']
    if not path.is_symlink() or path.readlink().as_posix() != entry['target']:
        errors.append('symlink:' + entry['path'])
if errors:
    print('\n'.join(errors), file=sys.stderr)
    raise SystemExit(1)
if manifest['source_commit'] != 'db0c4604dd5d631a98423e5c2b1d0ef2bf006c12':
    raise SystemExit('source commit mismatch')
if manifest['cargo_lock_sha256'] != '0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff':
    raise SystemExit('manifest lock mismatch')
test = root / 'tests/sys_process.rs'
if hashlib.sha256(test.read_bytes()).hexdigest() != sys.argv[3]:
    raise SystemExit('test source mismatch')
print(f"source_manifest_verified={len(manifest['files'])} files")
PY
cmp "$INPUT/Cargo.lock.initial" "$SOURCE/Cargo.lock"
cp "$SOURCE/Cargo.lock" "$EVIDENCE/Cargo.lock.initial"
cd "$SOURCE"
printf 'source_manifest_verified=439\nsource_test_sha256=%s\n' "$EXPECTED_TEST" >> "$EVIDENCE/run-meta.txt"

stage=compile_unchecked_green
cargo +1.77.2 test --locked --features "$FEATURES" --test sys_process --no-run --message-format=json \
  > "$EVIDENCE/cargo-artifacts.jsonl" 2> "$EVIDENCE/compile-stderr.log"
python3 - "$EVIDENCE/cargo-artifacts.jsonl" "$RUNTIME/cargo-target" "$EVIDENCE/test-executable.txt" <<'PY'
import json, os, pathlib, sys
artifacts = []
for line in pathlib.Path(sys.argv[1]).read_text().splitlines():
    try:
        item = json.loads(line)
    except json.JSONDecodeError:
        continue
    target = item.get('target') or {}
    executable = item.get('executable')
    if item.get('reason') == 'compiler-artifact' and target.get('name') == 'sys_process' and 'test' in target.get('kind', []) and executable:
        artifacts.append(pathlib.Path(executable).resolve())
if len(artifacts) != 1:
    raise SystemExit(f'expected exactly one sys_process test executable, got {len(artifacts)}')
binary = artifacts[0]
target = pathlib.Path(sys.argv[2]).resolve()
if os.path.commonpath([str(binary), str(target)]) != str(target):
    raise SystemExit('test executable escaped private target directory')
if not binary.is_file() or not os.access(binary, os.X_OK):
    raise SystemExit('test executable missing or not executable')
pathlib.Path(sys.argv[3]).write_text(str(binary) + '\n')
print('test_executable=' + str(binary))
PY
TEST_BIN=$(cat "$EVIDENCE/test-executable.txt")
TEST_BIN_SHA=$(shasum -a 256 "$TEST_BIN" | awk '{print $1}')
printf 'green_test_executable_sha256=%s\n' "$TEST_BIN_SHA" >> "$EVIDENCE/run-meta.txt"
cp "$SOURCE/Cargo.lock" "$EVIDENCE/Cargo.lock-unchecked.resolved"
cmp "$INPUT/Cargo.lock.initial" "$EVIDENCE/Cargo.lock-unchecked.resolved"
: > "$EVIDENCE/Cargo.lock-unchecked.diff"
printf 'profile.unchecked.features=%s\nprofile.unchecked.lock_sha256=%s\n' "$FEATURES" "$(shasum -a 256 "$EVIDENCE/Cargo.lock-unchecked.resolved" | awk '{print $1}')" >> "$EVIDENCE/run-meta.txt"

stage=green_unchecked
unset RHAI_X21_ZERO_CAP_WRONG_EXPECTATION
"$TEST_BIN" "$SELECTOR" --exact --nocapture > "$EVIDENCE/green-unchecked.log" 2>&1
python3 - "$EVIDENCE/green-unchecked.log" <<'PY'
import pathlib, re, sys
text = pathlib.Path(sys.argv[1]).read_text(errors='replace')
assert 'test result: ok. 1 passed; 0 failed;' in text, 'expected one-test pass summary absent'
for stream in ('none', 'stdout', 'stderr'):
    if not re.search(r'^x21_zero_cap stream=' + stream + r' child_pid=[0-9]+ child_absent=true$', text, re.M):
        raise SystemExit('missing child-reap readback for ' + stream)
print('green_result=one_passed_test\ngreen_child_reaped=none,stdout,stderr')
PY
[[ "$(shasum -a 256 "$TEST_BIN" | awk '{print $1}')" == "$TEST_BIN_SHA" ]]
printf 'profile.unchecked.green_exit=0\nprofile.unchecked.green_result=1_passed\nprofile.unchecked.green_child_reaped=none,stdout,stderr\nred_reused_from=attempts/10-darwin-rust177/evidence/red-unchecked.log\nred_green_same_source_lock_features_toolchain_assertion=true\nred_green_executable_sha_match=not_applicable_separate_clean_scopes\n' >> "$EVIDENCE/run-meta.txt"

stage=post_build_source_identity
python3 - "$INPUT/source-manifest-compact.json" "$SOURCE" <<'PY'
import hashlib, json, pathlib, sys
manifest = json.loads(pathlib.Path(sys.argv[1]).read_text())
root = pathlib.Path(sys.argv[2])
errors = []
for entry in manifest['files']:
    if entry['path'] == 'Cargo.lock':
        continue
    path = root / entry['path']
    digest = hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else 'missing'
    if digest != entry['sha256']:
        errors.append('changed:' + entry['path'] + ':' + digest)
if errors:
    print('\n'.join(errors), file=sys.stderr)
    raise SystemExit(1)
print(f"post_build_source_identity_preserved={len(manifest['files'])-1}")
PY
cmp "$INPUT/Cargo.lock.initial" "$SOURCE/Cargo.lock"
printf 'post_build_source_identity_preserved=438\n' >> "$EVIDENCE/run-meta.txt"
printf 'run_finished_utc=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$EVIDENCE/run-meta.txt"
shasum -a 256 "$EVIDENCE"/Cargo.lock* "$EVIDENCE"/*.jsonl "$EVIDENCE"/*.log "$EVIDENCE"/*.txt > "$EVIDENCE/logs-and-locks.sha256"
rm -f "$EVIDENCE/runner-failure.txt"
stage=complete
