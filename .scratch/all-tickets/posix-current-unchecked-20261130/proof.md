# Current-source POSIX combined `unchecked` — 2026-11-30

Status: accepted for the named current-source POSIX `unchecked` slice.
The independent combined [review](independent-review.md) found a Darwin
timeout-record wording issue; its focused [follow-up](followup-review.md)
accepted the narrowed claim without a rerun. Saved review SHA-256 values
are `db2640bda0417dc0f4592faf3d9612ec16438b39c8d80c57bc51a607598f94c1`
and `52d2b5979b9c07e97853c8d6c9ecdcc49463ca47daa16d250735d383992a48bf`.
The older combined `unchecked` evidence remains accepted at its original
source and lock. This package checks the current fork source and optional
lock on native Darwin and Linux; it does not claim Windows, every host
resource limit, all features, Ticket 03, A–F or release acceptance.

## Source, profile and controls

Both hosts used clean fork-main
`6c2ee565535b1d864f274aeacf2e785ba5dc26a7`, the same tracked archive
excluding `.scratch` (SHA-256
`37a59ef3e9b2c7695ceb3afa265ad6efdabeac2e9751fcc0d940a68bb1f81901`),
Rust/Cargo 1.77.2, and `testing-environ,sys,net,unchecked`. The private
`Cargo.lock` was copied from tracked `Cargo.sys-msrv.lock` (SHA-256
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`),
unchanged after all `--locked` commands. `Cargo.toml` SHA-256 was
`62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`.
No repository code, test, manifest or runner was modified for this package.

Each host used the existing exact public Engine tests as five sensitivity
controls, with only their environment-selected wrong expectations:

| Control | Actual OS/readback | Wrong expected result |
|---|---|---|
| Combined `sys`/`net` | Fresh host-file bytes `filesystem-payload` | `incorrect filesystem expectation` |
| Capped file read | `abc` under the host's 3-byte read cap | `wrong expectation` |
| TCP receive cap | EOF-driven peer `abc` yields `ab` under host cap 2 | `abc` |
| TCP widened-cap counterexample | Same peer yields `abc` with cap widened to 8 | Unchanged `ab` assertion |
| TCP Blob write | Independent peer bytes `[0, 255, 65]` | `[0, 254, 65]` |

All five per host returned Cargo 101 at the intended assertion and a
top-level `0 passed; 1 failed`. The widened-cap control rules out TCP
packet splitting as an explanation for the two-byte capped result. The
combined host-file control fails before its peer join, so it is a file
assertion control only; the restored combined test covers both file and TCP.

The restored ten-target command used the same private build scope:

```sh
cargo +1.77.2 test --locked --features testing-environ,sys,net,unchecked \
  --test sys_policy --test sys_env --test sys_fs --test combined_sys_net \
  --test net_connect --test net_listen --test net_reads --test net_writes \
  --test sys_process --test sys_process_report \
  -- --nocapture --test-threads=1
```

Cargo returned 0 on each host. Native Darwin arm64/kernel 27.2.0 passed
**159/0/2 ignored**; native LLLM Linux x86_64/kernel 7.3.5-ogc3.1.fc45
passed **166/0/3 ignored**. The fresh Engine/OS file and TCP readbacks,
negative file-read length, retained host caps under `unchecked`, real child
effects and bounded cleanup are present in the named tests. The public X30
parent also ran its isolated 200-call child despite the isolated test's
top-level ignore marker. Dedicated measurements remain separate. Nested
`FAILED` text in the GREEN process log comes from intentional child panic
controllers; the top-level process targets passed 52/0/2 and 60/0/3.

## Evidence and resource custody

- Darwin originals are at
  `/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-unchecked-darwin/`.
  Its 31 original files verify against `SHA256SUMS` (manifest SHA-256
  `194e1aa5ef8d18f7caf92e7b009ede68e687b11180e4846e410c45ab92150335`).
- LLLM originals were exported from
  `/home/Daniel/projects/rhai-dev-infra/verification-20261130-current-unchecked-linux-lllm/`
  to the same-named local directory. Its 27 original files verify against
  `SHA256SUMS` (manifest SHA-256
  `688defad79552499c5b87c43a51a6d52c3ef72e33905e4d08c098882ef69175a`).

Both external `tools/run_scoped.py` invocations exited 0, with unique
absolute `TMPDIR`s and private `CARGO_HOME` and target under
`AGENT_RUNTIME_DIR`. The Linux `launch.sh` records a 30-minute timeout;
the Darwin originals do not include its outer launch command, so this proof
does not independently establish that Darwin timeout parameter. The runners
removed private runtimes;
exact empty outer sessions were removed, then each recorded path was
independently checked absent in `post-cleanup-readback.txt` before the
original manifests were generated. Foreign work and VMs were untouched.
