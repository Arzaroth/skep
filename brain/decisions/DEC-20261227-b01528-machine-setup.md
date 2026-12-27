# DEC-20261227-b01528 Machine setup

**Kind** Rule

**Status** active

**Who** skep maintainers

**When** 2026-12-27

**What** Issue one machine invitation at a time per name. Expire it after ten minutes and consume it under the hub lock. Confirm local permissions on the target. For bulk updates, keep one active action per machine.

**Why** The owner can pair a new machine without a hub shell. The permanent token stays out of the dashboard. Separate update queues keep a failure on one machine from blocking others.

**Where** `src/auth.blood`, `src/hub.blood`, `src/page.blood`, `.repo/page`, `web/public/setup.sh`, `web/src/**`

**Tests** `src/hub_checks.blood`, `web/tests.test.ts`

**Evidence** Setup used to require a terminal on the hub and a second one on the agent. Versions already verifies individual updater requests against the installed version.

**Revisit** When the hub can persist work queues or the agent gains native service installation.
