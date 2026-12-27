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
- [Secrets](../../src/secrets.blood) are replaced by `[hidden]` before they are written.
  This goes by the names and shapes secrets usually have, so it can miss one that is
  written in a sentence.
- It stays in `$XDG_STATE_HOME/skep/search`, which only its user can open. The index
  is never sent anywhere. Delete the folder to start again.
- Every search first reads what the transcripts gained. The first one reads them all and
  can take a minute or more. A transcript that is deleted leaves the index too.
- A transcript that cannot be read is named and left out. A folder that cannot be read
  stops the search, so that nothing is missed without a word.

## All machines at once

The page of the hub searches every machine that has this in its `config.toml`:

```toml
[search]
share = true
```

Each one searches its own index and [answers with the matching passages](../decisions/DEC-20261225-0dbd45-search-everywhere.md).
The hub keeps them in memory for five minutes and never writes them down. Without the
setting a machine only says that it does not share.

The hub accepts one question per request to `/api/ask`. A request that combines a
search with a log query returns HTTP 400 before the hub contacts any machine.

The same connection carries [actions](hub.md) to one machine. The search
endpoint rejects any question containing an action.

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

## Projects left out

```toml
[search]
exclude = ["git.example.com", "~/clients"]
keep = ["~/repos/old"]
```

`exclude` takes git servers and folders. Nothing said in a project of such a server is
written to the index. This goes by the folder of each message, so a session that moves
between projects is there in part.

- The server is the host name in any remote of the repository around the folder, as
  `git remote -v` prints it. An alias from the SSH settings has to be named too. A folder
  that is in no repository is searched, even when it holds repositories of that server:
  name it as a folder.
- The remote that Codex writes in a session counts as well.
- For a folder that is gone, the project it was a worktree of answers: `app` for
  `app.worktrees/fix` and `app.fix`, or the repository around it.
- When nothing tells the server, the messages are left out and every search says how many
  sessions that touches. `keep` names folders to search in that case.

A change of these settings makes the next search read every transcript again.

## Sources

- [src/transcripts.blood](../../src/transcripts.blood) `find`, `read`
- [src/places.blood](../../src/places.blood) `Places`, `remotes`, `stood_for`
- [src/search.blood](../../src/search.blood) `search`, `update`, `space_of`
- [src/asked.blood](../../src/asked.blood) `keep_answering`, [src/hub_asked.blood](../../src/hub_asked.blood) `Asked`
- [src/settings.blood](../../src/settings.blood) `Search`
- [src/search_checks.blood](../../src/search_checks.blood)
