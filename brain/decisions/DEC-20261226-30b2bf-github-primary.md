# DEC-20261226-30b2bf Github primary

**Kind** ADR

**Status** active

**Supersedes** DEC-20261224-2e7be2

**Who** The maintainer chose GitHub as primary and retained Arzaroth ownership.

**When** 2026-12-26

**What** Open a ready PR for each topic branch and merge through GitHub after verification. Publish release tags on GitHub from the verified integration. Forgejo pulls a read-only copy every eight hours. Use local OCR with one initial review and at most one delta.

**Why** Keeping reviews and merges on GitHub prevents a push mirror from overwriting merged changes. A delayed backup can sync independently of CI and release publication.

**Where** `AGENTS.md`, `.claude/skills/release/SKILL.md`, `.github/workflows/ci.yml`

**Tests** `mise-tasks/gate` validates the committed branch. Verify the merged commit on GitHub and compare the refs after Forgejo syncs.

**Evidence** On 2026-12-26 the branch and tag refs matched at cutover and the Forgejo push mirror was retired.

**Revisit** If repository ownership or the review host changes.

**Alternatives** Keeping Forgejo writable requires coordinating merges on two hosts.

**Consequences** Push topic branches and authorized release tags to GitHub origin. Keep Forgejo Actions off.
