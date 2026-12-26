# DEC-20261225-20efdb Search by git server

**Kind** Rule

**Status** active

**Who** The maintainer asked that no folder pointing at the git servers of their work is in the search. The agent chose to leave such messages out of the index, how the server is found and what happens when it is not known.

**When** 2026-12-25

**What** `[search] exclude` names git servers and folders. What was said in a project of such a server is not written to the index, judged by the folder of each message and every remote of its repository. When the folder is gone, the project it was a worktree of answers. When nothing does, the messages are left out, and each search says how many sessions that touches, unless `[search] keep` names the folder. Changing these settings builds the index again.

**Why** A list of folders has to be kept up by hand on each machine, and the first project missing from it is a leak. A project already says where it belongs through its remotes. Work that is only hidden from the answers would still be copied to the index. An agent can move between projects in one session, so the first folder of a session is not enough. A server that is not known is no proof that a project may be shown, so the mistake finds too little and says so.

**Where** `src/places.blood`, `src/search.blood`, `src/transcripts.blood`, `src/settings.blood`, `src/project.blood`, `src/act.blood`, `brain/impact.json`

**Tests** `src/search_checks.blood` makes repositories with remotes, worktrees that are gone and sessions that move between projects, looks for left out text in the index file and reads the server from each kind of address.

**Evidence** On the maintainer's machine, one in five of the folders sessions ran in was gone. With these rules 56 sessions, in 4,751 transcripts, had a message whose server could not be told. Reading every transcript again took a minute, as before, and a search 70 ms. Codex changed its folder within a session 66 times in 201 sessions.

**Revisit** When an agent writes the remote of every message, or when projects are told apart by more than their server.
