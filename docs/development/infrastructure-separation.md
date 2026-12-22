# Project and development infrastructure

Rhai builds and tests through Cargo. The public API, Rust integration tests,
their OS fixtures, Cargo manifests and GitHub Actions workflows stay in this
repository. See [the test commands](../../tests/README.md).

The former `tools/windows-scoped-runner/` tree was a Windows work-environment
custody and proof harness. It is not called by Cargo, build scripts, tests or CI.
Its C# monitor, PowerShell and Python controls were moved together as exact
originals to the local, unpublished `$HOME/projects/rhai-dev-infra/originals/`
tree. The former `docs/sys-handoff.md` and the prior agent-control `AGENTS.md`
were copied there as well. That destination's `manifest.json` maps each old path
to its copy and records a SHA-256 hash. Git history also retains these files.

The current `AGENTS.md` records only project test and compatibility constraints.
No Windows runner functionality is needed for ordinary contributors, so none
was ported into the project. The Rust `sys_process` fixture now creates its own
unique temporary root without an agent-provided runtime variable. Its bounded
controller and conservative cleanup checks remain part of the test.

The remaining Linux process regressions use the small
`tests/fixtures/sys_process_linux_child.sh` script through `/bin/sh`. Rust tests
read process identity and effects independently; the inherited-pipe fixture
checks write failure after reader closure through `/bin/dd`. Windows process
tests use the platform's PowerShell executable for a script argument case. No
project build, test or CI entry calls Python, C#, SSH or the former scoped runner.

Historical plans and accepted evidence under `.scratch` remain in place. Their
paths and hashes describe the source and environment used at the time; moving
the infrastructure originals does not change a prior result. The older
`docs/development/history/` files, including the former `sys` plan, are historical
records, including environment-specific instructions, and are not contributor
build requirements. Native release and feature-matrix acceptance is still a
separate decision.
