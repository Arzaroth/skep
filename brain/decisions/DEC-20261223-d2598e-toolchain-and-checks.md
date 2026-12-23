# DEC-20261223-d2598e Toolchain and checks

**Kind** Rule

**Status** active

**Who** The maintainer set the 98% line coverage floor and the shared baseline for every project. The agent chose the tool versions and the MIT licence. The maintainer has not reviewed the licence or the icon.

**When** 2026-12-23

**What** Pin Python, Rust and cargo-llvm-cov in mise. Forbid unsafe code. Treat lint warnings as errors and hold line coverage at 98%. Run CI on the private runner of the organisation and the shared checks on hosted runners. Report incomplete scans as warnings with the path and allow each scanner rule ten seconds per file. Compare the command line tests between both ends of a PR.

**Why** The same versions locally and in CI make a failure reproducible. A private repository only runs code from its own members, so the private runner is acceptable and keeps the build cache close. The licence matches the other Rust tools of the organisation.

**Where** `.mise.toml`, `.gitignore`, `LICENSE`, `icon.svg`, `Cargo.toml`, `Cargo.lock`, `.agents/skills/*`, `.claude/skills/brain/SKILL.md`, `.github/workflows/*`, `mise-tasks/*`, `.repo/*`

**Tests** `.repo/test` enforces coverage. `.repo/lint` checks format and lints. `.repo/scenario.py` builds the compared workload.

**Evidence** Shared repository baseline and the configuration for private projects.

**Revisit** Before the repository becomes public. The private runner must not serve a public repository.
