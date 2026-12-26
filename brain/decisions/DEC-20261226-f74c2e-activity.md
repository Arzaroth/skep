# DEC-20261226-f74c2e Activity

**Kind** ADR

**Status** active

**Who** The maintainer asked for history and logs on the page. The agent chose the events, retention, log sources and limits.

**When** 2026-12-26

**What** The hub records its starts, changes of skep version or agent setup, ended jobs and the end of alerts that lasted a minute. It remembers an alert through a gap in reporting. It keeps daily files for 30 days and shows the latest 500 events for the requested period, excluding machines since removed.

A signed-in browser can ask for recent skep journal entries on Linux and Remuda logs wherever installed. The page asks for 100 lines per source, the agent allows up to 200. It filters secrets and email addresses locally. Log requests use the same in-memory exchange as searches. Each question goes to machines allowed to answer, with each source failure shown separately. A log request does not read transcripts.

**Why** Short jobs and resolved alerts disappear from live reports. Keeping their summaries lets the owner look back without copying logs to disk on the hub.

**Where** `src/hub/events.rs`, `src/hub/attention.rs`, `src/hub/mod.rs`, `src/asked.rs`, `src/log.rs`, `src/machine.rs`, `src/lib.rs`, `src/events.blood`, `src/attention.blood`, `src/hub.blood`, `src/asked.blood`, `src/log.blood`, `src/sources.blood`, `src/report.blood`, `src/page.blood`, `src/covered.blood`, `web/src/**`

**Tests** `tests/cli.rs`, `tests/cli/activity.rs`, `tests/cli/hub.rs`, `tests/cli/search.rs`, `src/activity_tests.blood`, `src/activity_checks.blood`, `src/asked_checks.blood`, `src/host_checks.blood` and `web/tests.test.ts` cover retention, permissions, redaction, ordering and late replies.

**Evidence** Reports already carry ended jobs without arguments. Remuda provides dated events through `remuda log --json`. Its messages and account names can include email addresses.

**Revisit** If other people need access to the page, separate access to logs from the rest of the dashboard.

**Alternatives** Streaming whole journals would collect unrelated messages and require much more space. Reading only live reports loses resolved alerts.

**Consequences** History starts when the hub is upgraded. Logs require a connected agent and depend on what the agent's user can read.
