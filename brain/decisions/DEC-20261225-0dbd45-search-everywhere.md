# DEC-20261225-0dbd45 Search everywhere

**Kind** Rule

**Status** active

**Who** The maintainer asked for a search across the machines on the page. The agent chose how machines are asked, that each has to allow it, and what comes back.

**When** 2026-12-25

**What** The hub holds a list of questions. Every agent waits for the next one, as it does for jobs, and answers once. The page shows each answer when it arrives, and says why a machine gave none. A machine that only reports is never asked.

A machine answers a search only with `share = true` under `[search]`. It searches its own index, so projects left out stay out and secrets are hidden as in `skep search`. Projects kept apart are searched one side at a time. The answer holds the matching passages, never a whole message or the path of a transcript. The hub keeps it in memory for five minutes, for logged in browsers only, and writes none of it.

A question names what it asks for in a field of its own. An older agent says that it does not know one, so later questions need no new way to ask.

**Why** Conversations are more private than figures, so an update must not start to pass them on. Asking the machines costs a second and leaves every transcript where it was said. An index on the hub would answer sooner but hold them all in one place.

**Where** `src/asked.rs`, `src/hub/asked.rs`, `src/hub/mod.rs`, `src/agent.rs`, `src/search.rs`, `src/settings.rs`, `src/lib.rs`, `src/asked.blood`, `src/hub_asked.blood`, `src/hub_jobs.blood`, `src/hub.blood`, `src/agent.blood`, `src/search.blood`, `src/settings.blood`, `src/sql.blood`, `src/act.blood`, `src/page.blood`, `src/covered.blood`, `web/src/**`

**Tests** `tests/cli/search.rs` asks a machine that shares, one that does not and one that is too old. `src/hub/asked.rs`, `src/asked_checks.blood` and `src/asked_tests.blood` cover questions asked once, late answers and strangers. `web/tests.test.ts` covers answers that come one by one and a log out during a search.

**Evidence** On the machine of the maintainer an answer took 1.7 seconds with an index of 5000 transcripts, most of it to read what was new.

**Revisit** When a machine should share one side of its projects and not the other.

**Alternatives** Sharing by default, like the [agent setups](../features/setups.md), which hold no conversations.
