# DEC-20261225-5410f5 Distribution

**Kind** Rule

**Status** active

**Who** The maintainer asked for the whole roadmap, which lists a first release with ready-made binaries and `skep --update`, like Remuda and TokenGauge. The agent chose the targets, the checks and curl.

**When** 2026-12-25

**What** A tag `vX.Y.Z` on master builds one static binary for Linux on x86_64 and one on arm64, tests both on their own hardware and publishes them on GitHub with their checksums and the matching part of the changelog. The tag is pushed to Forgejo, and its mirror starts the build. A pull request that touches the release files rehearses all of it without publishing. `skep --update` replaces the running program after comparing the checksum. It uses `curl` and `sha256sum`.

**Why** A static binary runs on any distribution. The free runners are on GitHub, and people look for releases there. A tag cannot be moved, so the release must not be the first run of a changed workflow. A checksum from the same place catches a broken download, not a stolen account. Every Linux with systemd has both tools, which spares a TLS stack in the program.

**Where** `.github/workflows/release.yml`, `.repo/notes`, `src/update.rs`, `.claude/skills/release/SKILL.md`

**Tests** `tests/cli.rs` covers a newer, older, broken and unreachable release. The workflow checks the version and that the binaries are static.

**Evidence** Remuda and TokenGauge publish the same way.

**Revisit** When macOS can run jobs, or when a distribution package is wanted.
