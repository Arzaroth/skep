# DEC-20261228-1fe820 Worker power

**Kind** Rule

**Status** active

**Who** The owner requested power reporting and optional battery-aware scheduling. The agent chose require_ac and how to represent missing readings.

**When** 2026-12-28

**What** Show the source, battery charge, uptime, battery power and total GPU draw when available. Skip remote workers with jobs.require_ac unless AC is confirmed. Check again on the worker before handing off to its queue.

**Why** An unplugged laptop can stay useful locally. Missing measurements cannot prove mains power. A GPU or battery reading is not whole-system wattage.

**Where** `src/power.blood#read`, `src/sources.blood`, `src/machine.blood`, `src/mac.blood`, `src/worker.blood`, `src/report.blood`, `src/settings.blood`, `src/hub_jobs.blood`, `web/src/lib/types.ts`, `web/src/lib/fleet.ts`, `web/src/lib/actions.svelte.ts`, `web/src/parts/Workers.svelte`, `web/src/views/Machine.svelte`, `brain/impact.json`

**Tests** `src/host_checks.blood`, `src/remote_checks.blood`, `src/mac_checks.blood`, `src/hub_jobs_checks.blood`, `web/tests.test.ts`

**Evidence** [Linux power supply class](https://docs.kernel.org/power/power_supply_class.html), the [fixed and programmable online values](https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-class-power) and the macOS pmset battery display.

**Revisit** When multiple system batteries need combined capacity or queued jobs must follow power changes.
