# Accepted Unix Child.wait decoded-output regression

Accepted 2026-10-08 after a combined independent review. This closes the named
no-primary decoded-expansion and committed-primary-cause cached-report scenarios
on native Darwin arm64 and Linux x86_64, Rust 1.77.2, in each of `sys`, `sys,sync`,
`sys,no_float`, and `sys,sync,no_float`. Verification adds `testing-environ`.

Public `Engine` runs `spawn` and bounded `Child.wait` against a real finite child.
For no-primary expansion, raw capture is below the Engine string limit, decoded
lossy text exceeds it, and the typed process error retains normal exit zero,
complete streams and exact raw bytes. For an already committed stdout overflow,
that primary cause survives later decoding. Cloned/repeated wait reports match.
Independent child-record readback and ESRCH establish reaping in every GREEN.

Each native/profile row has an intended assertion RED (exit 101, Some(0) versus
Some(1)) and freshly compiled restored GREEN (exit 0, selected test passed).
Separate same-line libtest status parsing is not required. Source, lock, profile,
compiler artifact and native environment bindings are in each `inputs.json`,
compiler/test logs and `result.json`. Darwin attempt03 and Linux use identical
archive, owned patch, test and lock hashes. Only the committed shared fixture is
included; the foreign dirty fixture is preserved outside the build.

See [combined review](attempt03/review.md), [Darwin results](attempt03/result.json),
[Linux results](linux/result.json) and their manifests/cleanup receipts. Runtime,
target/cache and exact owned empty outer scopes are absent on both machines;
original evidence was exported and independently hash-verified before retirement.

The historical three package-B preparation failures remain preserved. This turn's
attempt01 supplied a prohibited spawn timeout; attempt02 chose the wrong timed
wait overload. Neither reached the intended assertion or proves a product defect.
Their raw evidence and failure analyses remain beside accepted attempt03.

No production backend changed. Unchecked/no_index, Windows, other process
lifecycle criteria and overall A–F release acceptance remain open as mapped in
the canonical implementation plan. No unchanged accepted row needs a rerun.

## Current-source feature-profile reuse — 2026-11-30

Six further **named** public `Child.wait` rows are accepted at fork-main
`7a29d934c21d8f8e57d9bf5d1a8cdee9a232e473`, native Darwin arm64 and
Workhorse Linux x86_64, Rust/Cargo 1.77.2. On each host the exact profiles are
`testing-environ,sys,net,metadata,serde`,
`testing-environ,sys,net,f32_float,metadata,serde`, and
`testing-environ,sys,net,only_i32,no_float,metadata,serde`.
The current test body, from its doc comment through its closing brace, is
byte-identical to the added 71-line function in `attempt03/owned.patch`.
The historical `Some(0)` to `Some(1)` RED remains a sensitivity control for
the normal-exit assertion only; it stopped before the committed-primary branch
and is not a new per-profile RED.

Each current full `sys_process` target exited Cargo 0 with no failed or
filtered tests. Darwin totals were 61/0/2, 62/0/2 and 39/0/2; Linux totals
were 69/0/3, 70/0/3 and 39/0/2 in the profile order above. Every named test
logged both `primary_limit=false` and `primary_limit=true` after checking
the distinct cause, exact raw bytes, identical cloned/repeated reports,
child-written exit record and exact PID `ESRCH`. The raw byte lengths were
141/251 on Darwin and 137/242 on Linux. The fourth archived
`sync,metadata,serde,unchecked` profile cfg-excludes this selector and is
**not** counted.

The full-target originals, commands, host/toolchain, pre/post input hashes,
runner statuses and cleanup are in the Darwin
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-raw-zero-feature-matrix-darwin/`
and Workhorse
`/root/projects/rhai-dev-infra/verification-20261130-x21-raw-zero-feature-matrix-workhorse/`
folders; the latter has a hash-checked local mirror at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-x21-raw-zero-feature-matrix-linux-mirror/`.
Their manifest hashes are respectively
`e1ae3f17d0dd6ec259f2f510ba74df55795c95107904c400c33feac54b995012`
and `b345197cca6cedb2e8bce35e7abd00a6e81748d4a61ab75bac5ae847b643f612`.
The combined independent evidence-applicability review at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-child-wait-feature-reuse/independent-review.md`,
SHA-256 `fcd803950967df973529f7b7c6ce39b556e640df5fa1b136c77b32fd6e69ce57`,
returned Standards PASS / Spec PASS. It confirmed current selected source,
lock, real OS and old-control applicability. No build or test was repeated.
Secondary cleanup faults, unchecked, Windows, whole Package B and release
remain open.
