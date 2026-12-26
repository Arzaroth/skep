# DEC-20261223-d2598e Toolchain and checks

**Kind** Rule

**Status** active

**Who** The maintainer set the 98% line coverage floor and the shared baseline for every project. The agent chose the tool versions and the MIT licence. The maintainer chose the icon and confirmed the licence on 2026-12-24.

**When** 2026-12-23

**What** Pin Node and Blood in mise. The shared scripts use the Python of the machine, because the scanner job installs its tools without the project ones and fails on a pinned Python. `blood check` has to pass, while `blood lint` only advises. Hold line coverage at 98%. Report incomplete scans as warnings with the path and allow each scanner rule ten seconds per file. Compare the tests of the built program between both ends of a PR. Tell OCR to read `.blood` files, which it skips otherwise.

**Why** The same versions locally and in CI make a failure reproducible. The licence matches the other small tools of the maintainer.

**Where** `.mise.toml`, `.gitignore`, `LICENSE`, `icon.svg`, `.agents/skills/*`, `.claude/skills/brain/SKILL.md`, `.github/workflows/*`, `mise-tasks/*`, `.repo/*`, `.opencodereview/rule.json`

**Tests** `.repo/test` runs all tests on a development build. `.repo/blood` runs them on the static program with the real jobs, and enforces coverage with kcov, which comes from the system because mise has none. `.repo/real-job` runs real jobs under systemd in CI, since the tests use a synthetic machine. `.repo/lint` checks the page and the Blood sources. `.repo/scenario.py` builds the compared workload.

**Evidence** Shared repository baseline and the configuration for private projects.

**Revisit** When a tool version or a check gets in the way.
