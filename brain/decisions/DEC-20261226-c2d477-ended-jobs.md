# DEC-20261226-c2d477 Ended jobs

**Kind** Rule

**Status** active

**Who** The maintainer could not see more than 100 ended jobs and agreed to read them from the 30 days the hub keeps. The agent chose how they are kept and paged.

**When** 2026-12-26

**What** A report still holds the last 100 jobs that ended within a day, and at most the last 10 runs of each command. The hub writes each new one with its figures into the [events](DEC-20261226-f74c2e-activity.md) it keeps for 30 days. Jobs and the page of a machine read that history through `/api/ended`, 100 at a time from the newest. The jobs in the last reports are added, so a hub that recorded only sentences before still lists the last day.

A page is never cut between two jobs of the same second. `next` is the time to read on from, so jobs that end in the meantime move nothing.
When the page refreshes it asks again for all it listed of the last 25 hours, because a machine that was away can still report jobs that old.

When everything in a report is new, or ten new runs of one command are, more may have ended than the report could hold. The hub then records that jobs may be missing, and the list says so at that place.

**Why** Larger reports would be sent every ten seconds by every machine for a list that is read now and then.

**Where** `src/events.blood`, `src/hub.blood`, `src/report.blood`, `src/sizes.blood`, `src/covered.blood`, `src/activity_tests.blood`, `web/src/**`, `web/tests.test.ts`

**Tests** `src/activity_checks.blood#ended_jobs_are_read_a_page_at_a_time` covers the pages, the filters and the missing jobs. `web/tests.test.ts` covers how the newest page joins the older ones.

**Evidence** With 15,000 made-up jobs over 30 days, 4 MB of events, a page took about 5 milliseconds and the killed jobs of all 30 days 13. Reading on from page to page gave each job once.

**Revisit** When a machine often ends more jobs between two reports than one report holds.
