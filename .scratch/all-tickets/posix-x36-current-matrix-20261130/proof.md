# Current native POSIX X36 setup-failure matrix (2026-11-30)

Status: one independent combined Standards and Spec review **PASS** for sixteen
named selector/host/profile rows. This is partial X36 and Package B/C/F evidence.

## Exact accepted rows

The four native `--lib` selectors below passed on Darwin arm64/kernel 27.2.0
and Workhorse Linux x86_64/kernel 7.3.5, each with Rust/Cargo 1.77.2, under
`testing-environ,sys,net,f32_float` and
`testing-environ,sys,net,metadata,serde`:

- `managed_scope_setup_failure_never_executes_unmanaged_child`
- `managed_scope_partial_setup_failure_cleans_created_group`
- `managed_scope_fchdir_failure_cleans_created_group`
- `managed_scope_kernel_setpgid_denial_cleans_created_group`

Each selector registers the real SysPackage in a Rhai Engine and calls public
`run` and `spawn`. The first two seams inject EPERM before and after `setpgid`;
the other two reach real `fchdir` EBADF and kernel `setpgid` EPERM. The tests
assert the typed public setup error, no marker execution, retired launch
reservation, and PID/group absence. The separate Python observer parsed the
exact operation/failure-point and child PID receipts immediately after each
profile, then accepted only ESRCH for each PID and corresponding process
group. This yields eight child/group identities per host/profile, 32 in all.
Both profile commands per host passed six filtered unit tests, with zero
failures; the two other filtered tests are not claimed as X36 closure.

## Source and result binding

The corrected curated source archive from fork head
`bab7fe85525b7f6ab78771f2ce1a94c979d0895e` hashes to
`cc8c7f03e9c7f6f9fe4b5acd316ad8f17847c558cb76ff84f1d8480e433f2449`.
Both hosts used that exact archive and copied tracked `Cargo.sys-msrv.lock`
to their private `Cargo.lock`; each recorded lock and post-run lock hash is
`0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
`Cargo.toml` hashes to `62fc31d2eaf0d74aa9f631032606ded135ab910bbaf0ac09493427b975d47c81`
and the Unix source to
`d821d9543f919622eedd33a388f7fb5486afeca43852d3c1b35a7596ffec0f71`.
These match the current numeric and metadata integration source heads; the
current fork has no intervening product/build-input change.

The previously reviewed native X36 assertion controls are in
`darwin-x36-setup-20261025/`, `linux-x36-setup-sync-20261015/`, and
`linux-x36-setup-unchecked-20261025/`. The four selected tests and common
setup helper are unchanged from those accepted restored sources. Those REDs
calibrate assertion sensitivity only; the new profiles have no fresh
profile-specific RED and do not claim the old lock or production runtime.
The current native GREENs prove behavior under the new lock and runtime.

Original logs, commands, source archive, host/toolchain/manifest receipts,
all statuses, independent readbacks and per-host `SHA256SUMS` are retained in
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-current-x36-matrix/`.
The Workhorse folder is a checksum-verified mirror of the original remote
`/root/projects/rhai-dev-infra/verification-20261130-current-x36-matrix/`.
The combined read-only review and its prompt/status are in the local root.

## Preparation failure and resource closure

Both first attempts stopped in `build.rs` before product assertions because
the curated archive omitted its required `build.template`. They exited 101;
they are infrastructure failures, not expected test RED or product failure.
The corrected archive includes that template and the other statically
identified source/fixture inputs. Its preflight checks them before Cargo.
The two first-attempt logs and archives remain alongside corrected attempt02.

Each corrected host invocation used one owned absolute `TMPDIR` scope with a
1,800-second runner limit, three Cargo jobs, private `CARGO_HOME` and target
under `AGENT_RUNTIME_DIR`. The private Cargo cache was copied from shared
downloads before use; no shared cache was modified. Both corrected Cargo
statuses and runner statuses are zero. After proof export, both private
runtimes and exact empty owned scopes were removed. The independent observer
ran before each subsequent profile or scope cleanup. The external scoped
runner source itself is not copied into this packet; its invocation and
observed cleanup are recorded.

The sixteen named rows do not close X36 overall, Ticket 03, Package B/C/F,
Windows, other profiles/toolchains, integrated CI or release readiness.
