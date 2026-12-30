# Agent setups

One machine is the baseline. skep shows how the coding agents of the others are set up
differently: instructions, settings, skills, subagents and commands. Comparing leaves the files as they are.

In **Tools → Agents**, choose a machine that has sent a setup and press **Set baseline**.
The comparison changes immediately for this page and on the next read for other pages.
`skep hub baseline <machine>` also chooses it on the hub. `skep drift` lists the differences
of the machine it runs on, `--lines` what differs inside each file, and the page shows
a file inventory for the baseline and each reporting machine. Select a machine or
category to see individual files. Filter by agent or switch between all files
and changes. The two columns show the selected machine and the baseline.

When `~/.claude` (cc-plans) or `~/repos/skills` is a Git checkout, the page also
shows tracked changes or the branch position against the last fetched upstream.
The agent does no network fetch. It compares each skill in the checkout’s
`skills/` folder with its installed copy under `~/.agents/skills`. This check
is independent of the selected baseline. A machine without the checkout still
reports installed skills.

## Applying one preference

Choosing the baseline leaves the machines alone. With setup sharing and
[actions](hub.md) enabled, a separate confirmation applies one visible string
already present on both machines. Codex supports `model`, `model_reasoning_effort`,
`model_verbosity` and `personality`. Claude Code supports `model`, `effortLevel`
and `language`. OpenCode supports `model` and `small_model` in `opencode.json`.

The hub checks the comparison. The agent checks the original value, parses the
edit to verify only that key changed, then replaces the file privately. It
refuses links, hidden values, instructions, skills, hooks and arbitrary paths.

## What is compared

| Agent | Folder | Also |
|---|---|---|
| Claude Code | `~/.claude` | `mcpServers` of `~/.claude.json` |
| Codex | `~/.codex` | |
| OpenCode | `~/.config/opencode` | |
| Gemini | `~/.gemini` | |
| Pi | `~/.pi/agent` | |
| any | `~/.agents` | |

- Instructions are compared line by line.
- Settings are compared one by one. `projects`, `notice` and `tui` of a file are left out,
  since they belong to one machine. Pi also leaves out the top-level
  `lastChangelogVersion` and `radiusIntroShown` preferences.
- When the same Codex hook groups for an event change order, the comparison
  lists their new sequence by baseline position. Changed hook contents still
  show individual field differences.
- Skills, subagents, commands and hooks are compared file by file. One that links into
  `~/.agents` is compared by the link, so it does not count twice.
- Claude Code includes workflows, skill configuration, local settings, Codex
  hooks, circuit-breaker.js and the skill lock. Only the names and digests of
  locked skill revisions are compared. Installation dates are ignored.
- The [comparison rules](../decisions/DEC-20261229-6c1ac6-setup-comparisons.md)
  exclude Claude’s generated `skills/synced/` directory. Older reports are
  filtered by their sync marker. A regular file or a skill with a top-level
  `SKILL.md` named synced remains visible even if a sync marker remains.
  Other ignored directories such as an independent Impeccable install still count.
  When a shared skill is missing or extra, Changes lists its matching aliases
  together. Select an agent or All to inspect each link. Broken links stay visible.
- The home folder reads as `~`, so two machines with different users can match.
- A file that cannot be read is shown as such, and never as the same.

## What leaves a machine

`skep agent` looks once a minute and sends its setup when it changed. The hub keeps the
last one in `setups.json` until the machine is removed. A machine only gets its own
comparison back.

- The text of instructions, with [secrets](../../src/secrets.blood) replaced by `[hidden]`.
- The names of settings. Numbers and switches are sent as they are, and so are short texts
  that do not look secret. Everything under `env` and `headers`, under a name such as
  `token`, or that looks random is sent as eight digits of a checksum.
- Checkout states and the match status of skills in the local checkout.
- The names of the files of a skill with such digits, and never what is in them.

Whoever can read the files of the hub could check a guess of a weak secret against its
digits. Hiding goes by the names and shapes secrets usually have, so it can miss one. To send
nothing, set this in `config.toml`:

```toml
[setups]
share = false
```

## Sources

- [src/setups.blood](../../src/setups.blood) `agents`, `read`
- [src/drift.blood](../../src/drift.blood) `compare`, [page grouping](../../web/src/lib/agents.ts), [page tests](../../web/tests.test.ts)
- [src/secrets.blood](../../src/secrets.blood) `rules`
- [src/agent.blood](../../src/agent.blood) `share_setup`
- [src/hub.blood](../../src/hub.blood) `set_baseline`
- [src/drift_checks.blood](../../src/drift_checks.blood), [src/setups_checks.blood](../../src/setups_checks.blood)
