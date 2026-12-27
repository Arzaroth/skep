# DEC-20261227-f2e272 Fleet actions

**Kind** Rule

**Status** active

**Who** The owner asked for machine, job, worker, Kiln and setup controls. The agent chose local permission and the supported settings.

**When** 2026-12-27

**What** A machine with a full token can opt into actions with `allow_actions = true` under `[hub]`. A signed-in owner confirms one named action for one machine. The agent rechecks permission and the target before acting. A worker pause lasts across restarts. A setup comparison alone never writes a file.

**Why** Reporting should not grant remote control after an upgrade. Machines already wait for questions from the hub. Using that connection needs no new port. A skill checksum or a hidden value cannot supply the original file. Only selected visible preferences can be applied.

**Where** `src/actions.blood`, `src/asked.blood`, `src/hub.blood`, `src/hub_jobs.blood`, `src/hub_asked.blood`, `src/enter.blood`, `src/job.blood`, `src/run.blood`, `src/report.blood`, `src/readings.blood`, `src/worker.blood`, `src/settings.blood`, `src/setups.blood`, `web/src/**`

**Tests** `src/asked_checks.blood`, `src/asked_tests.blood`, `src/covered.blood` and `web/tests.test.ts` cover target selection, permissions, changes and stale requests.

**Evidence** The synthetic worker rejected a job whose start time differed and a release that no longer matched. A settings edit left the same value in a different section untouched.

**Revisit** When more than one person can sign into a hub or agents support importing preferences directly.
