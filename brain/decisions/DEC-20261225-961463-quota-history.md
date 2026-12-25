# DEC-20261225-961463 Quota history

**Kind** Rule

**Status** active

**Who** The maintainer asked for charts of token use and for quotas over time with when each runs out. The agent chose what is kept and what each page shows.

**When** 2026-12-25

**What** Token use is TokenGauge's. The agent passes on its days by model and by machine, its totals of the last 30 days and its series of 30 days, 90 days and 12 months, from the same run that reads the quotas. The hub keeps only the newest of these, leaves them out of `/api/state` and answers them on `/api/usage`, because they are ten times larger than the rest and only one page shows them. An account that several machines report is counted once, from the machine that knows the most use.

TokenGauge does not keep how full a quota was, so the hub does: one line for each quota when it changed by a tenth of a percent or after an hour, in one file per day, deleted after 30 days. A gap of more than two hours stays a gap on the page.

The forecast on the quotas page is the sentence of TokenGauge. skep computes none.

**Why** A quota is shared by all machines, so only the hub sees it whole. Writing changes only keeps a day to a few kilobytes. A second forecast next to the one of TokenGauge would disagree with it sooner or later.

**Where** `src/tools.rs`, `src/readings.blood`, `src/hub/mod.rs`, `src/hub/days.rs`, `src/hub/history.rs`, `src/hub/limits.rs`, `src/hub.blood`, `src/days.blood`, `src/history.blood`, `src/limits.blood`, `src/attention.blood`, `src/page.blood`, `src/covered.blood`, `web/src/**`

**Tests** `tests/cli/hub.rs` reports fake use and reads it back, and checks that the state leaves it out. `src/limits_checks.blood`, `src/hub_checks.blood` and `src/hub_tests.blood` cover what is recorded. `web/tests.test.ts` covers the sums, the split by model, machine and account, the comparison of full days, gaps and the forecast.

**Evidence** On the machine of the maintainer the use of four accounts takes one extra field in a run that already happened, and the sums of the page match those TokenGauge prints for 30 days.

**Revisit** When TokenGauge keeps the history of quotas, or prints its forecast as fields and not as a sentence.
