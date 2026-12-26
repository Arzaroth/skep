# skep

Shares the machines you own between the agents working on them. Start at
[the brain](brain/BRAIN.md). Use `mise run why -- <path-or-symbol>` before
changing a rule and record new ones in the
[decision register](brain/decisions/README.md) with `mise run decision new <slug>`.

## Rules

- A reading that fails is an error. Never report a machine as free because
  something could not be read.
- Releases ship the Blood version. Make a change of behaviour in both it and the
  Rust one.
- skep owns the queue and what it reads from the machine. Accounts belong to
  Remuda, token counts to TokenGauge and local models to Kiln. Read them, never
  copy their logic.
- Tests use a synthetic machine. They never depend on the host's memory or GPU.
- Transcripts and job commands can hold secrets. Keep them out of logs,
  fixtures and docs.

## Work

- `mise run check` while editing, `mise x -- .repo/test` for tests and the 98%
  line coverage floor, `mise x -- .repo/blood` for the Blood sources,
  `BASE_REF=origin/master mise run gate` on committed work,
  `mise run audit` for the full history.
- GitHub `Arzaroth/skep` is the source of truth. Forgejo pulls a read-only copy.
  Use the shared babysit-pr skill for each topic branch and merge its verified
  PR through GitHub. Never push directly to master. Keep branches within the [reviewer limits](.repo/reviewers.json).
- One local OCR review and at most one delta per PR. Keep fixing verified
  defects after that, especially High and Critical ones.
- Layer commits with the branch name in brackets and no attribution trailers.
- Update the brain pages in [impact.json](brain/impact.json) and
  [Unreleased](CHANGELOG.md) with the behaviour they describe.
- Releases follow the [release skill](.claude/skills/release/SKILL.md).
