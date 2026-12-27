# DEC-20261227-930ff4 Fleet dashboard

**Kind** Rule

**Status** active

**Who** skep maintainers

**When** 2026-12-27

**What** Keep quota history with its reporting machine. Use TokenGauge forecasts only. Compare installed agent files and local checkout state separately. Only update named, installed tools with an explicit confirmation and a matching version.

**Why** A provider can use different logins on different machines. An installed file can differ from both the baseline and a Git checkout. An agent must check the version again before it runs a tool’s own updater.

**Where** `src/actions.blood`, `src/inspect.blood`, `src/drift.blood`, `src/hub.blood`, `src/setups.blood`, `web/src/**`

**Tests** `src/asked_checks.blood`, `src/hub_checks.blood`, `src/drift_checks.blood`, `src/setups_checks.blood`, `web/tests.test.ts`

**Evidence** The dashboard needs the quota plots, setup comparisons and updates available on the machines. The hub already has quota samples, authenticated actions and setup reports.

**Revisit** When providers expose per-login history or a tool changes its update command.
