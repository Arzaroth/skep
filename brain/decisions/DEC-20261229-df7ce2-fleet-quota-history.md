# DEC-20261229-df7ce2 Fleet quota history

**Kind** ADR

**Status** active

**Who** The maintainer asked for shared quota graphs. The agent chose how to match accounts and preserve older hub readings.

**When** 2026-12-30

**What** Match the active TokenGauge snapshot to the displayed provider and update time. Hash its provider and account digest together for a stable profile. Send that profile with current quotas and send matching current and closed window samples with Usage. Prefer the fleet file, fall back to local history and keep up to 20,000 points across eight days plus the preceding boundary reading per trail. Keep the hub's samples by machine and profile. Combine matching profiles on the graph. Use only the selected machine's untagged history for a row without a profile.

**Why** TokenGauge now publishes account-specific history. Selecting the newest machine for a whole graph dropped hours whenever one reporter was unavailable. Closed short sessions disappear from TokenGauge, so the hub still records readings.

**Where** `src/trails.blood#attach`, `src/readings.blood#gauges`, `src/limits.blood#since`, `web/src/lib/limits.ts#historyOf`, `web/src/lib/tools.ts#quotas`, `web/src/lib/types.ts`, `web/src/views/Quotas.svelte`, `brain/impact.json`

**Tests** `src/limits_checks.blood#fleet_trails`, `src/hub_checks.blood#a_machine_reports_until_the_hub_refuses_it`, `web/tests.test.ts`

**Evidence** TokenGauge records the first and last observation of an unchanged percentage in one window. The dashboard can show that interval without joining separate windows or assuming that different percentages changed evenly. A synthetic machine switch keeps the same readings through a reset.

**Revisit** When TokenGauge includes the account-specific samples in its public JSON output or changes the state format.

**Alternatives** Picking the longest machine history still loses observations unique to another machine. Joining by provider could combine unrelated accounts.

**Consequences** The hub can associate matching profiles across machines. Credentials and raw account digests stay local. The point budget limits the size added to each report. Old untagged readings cannot prove which account they describe.
