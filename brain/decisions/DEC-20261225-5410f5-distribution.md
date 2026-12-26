# DEC-20261225-5410f5 Distribution

**Kind** Rule

**Status** active

**Who** The maintainer asked for the whole roadmap, which lists a first release with ready-made binaries and `skep --update`, like Remuda and TokenGauge. The agent chose the targets, the checks and curl. The maintainer decided on 2026-12-25 to ship the [Blood version](DEC-20261225-a090fc-blood-port.md).

**When** 2026-12-25

**What** A tag `vX.Y.Z` on master builds one static binary for Linux on x86_64 and one on arm64, and one for Macs with Apple silicon, all from the Blood sources, for any 64-bit processor of the platform, tests each on its own hardware and publishes them on GitHub with their checksums and the matching part of the changelog. The tag now starts the build on GitHub directly ([hosting](DEC-20261226-30b2bf-github-primary.md)). A pull request that touches the release files rehearses all of it without publishing. `skep --update` replaces the running program after comparing the checksum. It uses `curl`.

**Why** A static binary runs on any distribution. The free runners are on GitHub, and people look for releases there. A tag cannot be moved, so the release must not be the first run of a changed workflow. A checksum from the same place catches a broken download, not a stolen account. Every system skep runs on has `curl`, which spares a TLS stack in the program. The program that is published is the very file the tests ran. Blood builds for recent processors unless told otherwise, Ubuntu 26.04 does the same with its C library, and one of the maintainer's machines has an older one, on which such a program crashes at once. The Mac binary is only signed for its own machine, and `curl` does not mark what it downloads, so it starts without a warning. Blood needs macOS 15. Intel Macs are left out until someone has one.

**Where** `.github/workflows/release.yml`, `.repo/notes`, `.repo/blood`, `src/update.rs`, `src/update.blood`, `src/hub/auth.rs`, `.claude/skills/release/SKILL.md`

**Tests** `tests/cli.rs` covers a newer, older, broken and unreachable release. The workflow checks the version and that the binaries are static.

**Evidence** Remuda and TokenGauge publish the same way.

**Revisit** When a distribution package is wanted, or a Mac app that needs a signature.
