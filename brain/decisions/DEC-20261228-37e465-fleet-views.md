# DEC-20261228-37e465 Fleet views

**Kind** Rule

**Status** active

**Who** The owner requested Orbit-inspired fleet views and mobile navigation. The agent kept the current desktop comparison and visual design.

**When** 2026-12-28

**What** Keep the comparison list as the default. Remember grid or list, favourite, tint and symbol in browser storage by machine, without saving reports or raw names. Show one panel at a time for memory holders, jobs, reservations and activity. On narrow screens separate the overview and fleet, with Jobs and More in the bottom bar.

**Why** A stable symbol identifies a machine as the fleet grows. A shared cell scale and aligned table still permit direct comparison. The overview keeps alerts accessible on phones.

**Where** `web/src/views/Machine.svelte`, `web/src/views/Machines.svelte`, `web/src/parts/MachineDetails.svelte`, `web/src/parts/Bar.svelte`, `web/src/parts/Tabs.svelte`, `web/src/parts/SearchField.svelte`, `web/src/lib/hub.svelte.ts`, `web/src/lib/look.ts#looks`, `web/src/app.css`

**Tests** `web/tests.test.ts`

**Evidence** [Orbit activity view](https://github.com/ashhart/Orbit/blob/b4d36d9b4cd3d9c25ebc5210c1107105687a2376/Orbit/Views/ActivityBoard.swift) and the agreed dashboard comparison.

**Revisit** When users need to share their preferences across browsers.
