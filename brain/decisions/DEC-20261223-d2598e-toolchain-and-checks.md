# DEC-20261223-d2598e Toolchain and checks

**Kind** Rule

**Status** active

**Who** The maintainer set the 98% line coverage floor and the shared baseline for every project. The agent chose the tool versions and the MIT licence. The maintainer chose the icon and confirmed the licence on 2026-12-24.

**When** 2026-12-23

**What** Pin Rust, cargo-llvm-cov and Blood in mise. The shared scripts use the Python of the machine, because the scanner job installs its tools without the project ones and fails on a pinned Python. Forbid unsafe code. Treat lint warnings as errors and hold line coverage at 98%, for the Rust and for the Blood sources. Report incomplete scans as warnings with the path and allow each scanner rule ten seconds per file. Compare the command line tests between both ends of a PR. Tell OCR to read `.blood` files, which it skips otherwise.

**Why** The same versions locally and in CI make a failure reproducible. The licence matches the other small tools of the maintainer.

**Where** `.mise.toml`, `.gitignore`, `LICENSE`, `icon.svg`, `Cargo.toml`, `Cargo.lock`, `.agents/skills/*`, `.claude/skills/brain/SKILL.md`, `.github/workflows/*`, `mise-tasks/*`, `.repo/*`, `.opencodereview/rule.json`

**Tests** `.repo/test` enforces coverage. `.repo/blood` does so for Blood with kcov, which comes from the system because mise has none, and runs the program tests and the real jobs on the Blood program. `.repo/real-job` runs real jobs under systemd in CI, since the tests use a synthetic machine. `.repo/lint` checks format and lints. `.repo/scenario.py` builds the compared workload.

**Evidence** Shared repository baseline and the configuration for private projects.

**Revisit** When a tool version or a check gets in the way.
