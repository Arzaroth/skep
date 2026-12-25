# Transcript search

`skep search <words>` finds what was said to the coding agents on this machine. It lists
sessions, newest first, with the two best matches and the command that resumes each.

All words must be there. Words quoted together must follow each other. `--folder` and
`--since` narrow it, `--json` is for programs. The exit code is 1 when nothing is found.

## What is in the index

- Claude Code writes `~/.claude/projects`, Codex `~/.codex/sessions` and
  `~/.codex/archived_sessions`.
- The index has what the user and the agent said, and the commands that ran, each cut at
  1000 characters. Results of tools, thinking, summaries and reminders are left out.
- [Secrets](../../src/secrets.rs) are replaced by `[hidden]` before they are written.
  This goes by the names and shapes secrets usually have, so it can miss one that is
  written in a sentence.
- It stays in `$XDG_STATE_HOME/skep/search`, which only its user can open. Nothing is
  sent to the hub. Delete the folder to start again.
- Every search first reads what the transcripts gained. The first one reads them all and
  can take a minute or more. A transcript that is deleted leaves the index too.
- A transcript that cannot be read is named and left out. A folder that cannot be read
  stops the search, so that nothing is missed without a word.

## Projects kept apart

```toml
[search.apart]
work = ["~/work", "~/trees/work-*"]
```

A search from a folder under `work` only finds work, and one from any other folder never
does. `--in work` or `--in other` chooses another side. There is no search of both, and
the first line of the answer says which side it is about. Without this setting every
project is searched.

A project is the folder its session started in.

## Sources

- [src/transcripts.rs](../../src/transcripts.rs) `find`, `read`, `NOT_SAID`
- [src/search.rs](../../src/search.rs) `search`, `update`, `space_of`
- [src/settings.rs](../../src/settings.rs) `Search`
- [tests/cli/search.rs](../../tests/cli/search.rs)
