# DEC-20261223-8fc560 Release bump files

**Kind** Rule

**Status** active

**Who** The agent applied the shared release convention.

**When** 2026-12-23

**What** A version bump edits Cargo.toml, Cargo.lock and the version in `src/act.blood`. The release commit cites this record.

**Why** A bump changes no rule, yet the branch check asks for a reason for each file.

**Where** `Cargo.toml`, `Cargo.lock`, `src/act.blood`, `.claude/skills/release/SKILL.md`

**Tests** `.repo/decisions.py` rejects a release commit whose files no record explains. `tests/cli.rs` compares the version each program says with Cargo.toml.

**Evidence** The release section of the shared decision guide.

**Revisit** When another file carries the version.
