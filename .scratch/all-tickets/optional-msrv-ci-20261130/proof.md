# Optional `sys`/`net` MSRV CI entry

The repository build workflow now defines a three-OS Rust 1.77.2 library
compiler gate for `testing-environ,sys,net`. It copies the tracked
`Cargo.sys-msrv.lock` and runs `cargo +1.77.2 check --locked ... --lib`.
It uses hosted runner `rustup`, Bash and Cargo, with no project-specific
runner, VM or additional language runtime. This is CI configuration only;
GitHub Actions was not enabled or dispatched, and the job has no recorded
hosted execution. Native release acceptance remains separate.

## Static and local evidence

- Fork-main base: `aec1d7a22faeb679524fd03d5d6a23ae412f1b3b` plus
  `.github/workflows/build.yml`, SHA-256
  `db7c7e1db4287c4995fce28d234c6dc7086ffd2df17dae46b015ccf3ae632c91`.
  The optional lock SHA-256 is
  `0b18f344792b1ee3fb22de5da918c4bec0b911c3d6a5f12800879d1848adceff`.
- YAML readback confirms three labels (`ubuntu-latest`, `macos-latest`,
  `windows-latest`), installation of the minimal 1.77.2 toolchain, exact
  optional-lock copy and the locked Cargo command.
- `actionlint` reports 25 inherited warnings both before and after the edit:
  old `actions-rs` actions elsewhere in the workflow and an existing
  `if: false`. Suppressing only those inherited categories yields exit 0 on
  the edited workflow. The new job does not add an `actionlint` diagnostic.
- The prior [Cargo proof](../optional-msrv-lock-20261130/proof.md) executes
  the same locked library check natively on Darwin and cross-target for
  Windows, both exit 0, and a six-target native Darwin contributor test
  command passed 86 tests. Cross-target compilation is not native Windows
  behavior.

The official [GitHub runner-image inventory](https://github.com/actions/runner-images/blob/main/README.md)
currently maps the three `-latest` labels to hosted images whose
[Ubuntu](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md),
[macOS arm64](https://github.com/actions/runner-images/blob/main/images/macos/macos-26-arm64-Readme.md),
and [Windows](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md)
inventories list Rustup. The [Rustup documentation](https://rust-lang.github.io/rustup/concepts/profiles.html)
describes the minimal profile as containing rustc, Cargo and the standard
library. Hosted labels and images can change; an actual Actions run is still
required before claiming the new CI job passed.

Raw baseline/current `actionlint` output, parsed job shape and source hashes
remain local and unpublished at
`/Users/hoppworks/projects/rhai-dev-infra/verification-20261130-optional-msrv-ci/`.
The inherited old-action warnings are recorded, not silently counted as a
green whole-workflow result.

An independent combined Standards/Spec review found no new issue in this CI
entry. It checked the hosted-image assumptions, the three-label job shape,
identical inherited diagnostics, local source/lock checks and the explicit
unverified Hosted-run boundary.
