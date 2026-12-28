# DEC-20261228-ac7fc4 Alert context

**Kind** Rule

**Status** active

**Who** The owner requested fresh per-account alerts and notification links. The agent chose the two-minute horizon.

**When** 2026-12-28

**What** Use the newest TokenGauge row per account with machine name breaking ties. A stale row, a future or expired reading, or a missing figure cannot open or resolve a quota alert. Remember the last full timestamp so older or simultaneous readings cannot resolve an alert. A full window wins over duplicates. Link disk, quota and job alerts to their pages and others to the machine.

**Why** Tools refresh once a minute. Two minutes allows a missed cycle. An unrelated account or lost reading says nothing about recovery.

**Where** `src/attention.blood#used_up`, `src/attention.blood#destination`, `src/hub.blood`, `web/src/lib/tools.ts`, `web/src/parts/Limits.svelte`, `web/src/views/Quotas.svelte`

**Tests** `src/hub_checks.blood`, `web/tests.test.ts`

**Evidence** The owner accepted the Orbit comparison. The agent reports cached tool readings more often than it samples them.

**Revisit** When the tool sampling period changes.
