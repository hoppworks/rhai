# Exact environment fixture selection — 2026-11-29

Status: targeted native Darwin regression and all `sys_env` tests pass on the
candidate. An independent read-only review passed; its observation that the
negative test accepted any panic was corrected and the exact RED/GREEN pair
rerun afterward. The same reviewer rechecked the final test, source/lock
hashes, statuses and scope cleanup and reported PASS with no new findings.

The shared `run_env_fixture` helper previously treated a child test binary's
successful exit as proof that its `--exact` selector ran an assertion. A missing
selector exits successfully after running zero tests. This could silently
accept a misspelled environment contract test.

The new regression asks the helper to select a deliberately nonexistent test
and requires the specific missing-selector diagnostic.
On the original helper it failed at the intended assertion (Cargo status 101):
the helper had returned normally despite the child running zero tests. The
corrected helper creates an owned temporary marker path and passes it to the
child. The selected child writes the marker before running its Rhai assertions;
the parent requires the marker after successful child exit. A zero-test child
therefore fails with the exact selector and captured child output in the
diagnostic. The helper still builds the fixture environment in a child process;
the parent environment and current directory are untouched.

Native macOS 27.2.1, Rust/Cargo 1.77.2, source base `051890a8b`, pinned lock
SHA-256 `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys \
  --test sys_env test_env_fixture_rejects_missing_selector -- --exact --nocapture
# expected RED: status 101 on the original helper
cargo +1.77.2 test --locked --features testing-environ,sys \
  --test sys_env -- --nocapture
# restored GREEN: status 0, 9 passed, 0 failed
```

The final exact pair is retained under
`$HOME/projects/rhai-dev-infra/verification-20261129-env-fixture-selector-precise/`.
The first pair, which checked only for any panic in its negative test, remains
under `verification-20261129-env-fixture-selector/` as superseded historical
evidence. In the final pair, the RED test source was
`17ac864b7cbe5b7893d5711f6eb0eef98e0cd666e2a4761a626ab6155314998a`;
the GREEN helper source was
`ffd5f975a4f50fc9f6cd0da4eb2479ada9ce653c6b99ef1391fedf8c37b5d05d`.

Both final runs used independent owned source copies inside the reviewed POSIX scoped
runner, with 600 s deadlines, three Cargo jobs, and target/Cargo home confined
to the runtime. The RED and GREEN runner statuses were 0, both exact scopes
were removed, and the source/lock hashes and full logs remain locally and
unpublished under the final proof path above.
The GREEN run exercised the public Rhai Engine environment assertions against
real child-process variables. This is a test-harness soundness correction, not
native Linux/Windows or release-matrix acceptance.
