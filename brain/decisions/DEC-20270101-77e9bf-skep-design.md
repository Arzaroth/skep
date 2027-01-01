# DEC-20270101-77e9bf Skep design

**Kind** Rule

**Status** active

**Who** The maintainer chose the Machines prototype for the whole hub.

**When** 2027-01-01

**What** The hub uses a graphite or pale ground, honey for jobs and selected controls, and a consistent tint and symbol for each machine. Use one prominent reading or a compact strip of related figures above detailed tables. Keep names and status words alongside illustrations and colour.

The fleet illustration shows the share of physical RAM across current readable machines. Its 64 cells show use by jobs, outstanding promises, other use including reserves, and free capacity. Cap reported job use at physical use on that machine for this illustration. Expose amounts by touch and keyboard. Omit the illustration when reported totals cannot describe a physical share. The comparable machine and job rows retain the common byte scale in DEC-20261226-1bd279. Missing history leaves a gap in both line and fill.

**Why** The full set of filters competed with the values people check first. A summary with a stable size keeps those readings visible as machines join or go silent. The list still needs a common scale to compare their actual sizes.

**Where** `.github/page.png`, `README.md`, `.impeccable/design-full.md`, `DESIGN.md`, `web/src/app.css`, `web/src/lib/chart.ts`, `web/src/lib/comparison.ts`, `web/src/parts/Area.svelte`, `web/src/parts/Badge.svelte`, `web/src/parts/Bar.svelte`, `web/src/parts/Chart.svelte`, `web/src/parts/Device.svelte`, `web/src/parts/Fact.svelte`, `web/src/parts/Facts.svelte`, `web/src/parts/FleetMemory.svelte`, `web/src/parts/Icon.svelte`, `web/src/parts/Meter.svelte`, `web/src/parts/Name.svelte`, `web/src/parts/SearchField.svelte`, `web/src/parts/Vitals.svelte`, `web/src/views/Agents.svelte`, `web/src/views/Login.svelte`, `web/src/views/Machines.svelte`, `web/src/views/Quotas.svelte`, `web/src/views/Storage.svelte`

**Tests** `web/tests.test.ts` covers the fleet shares and gaps in processor history. The web check validates the components.

**Evidence** A synthetic fleet with running jobs, idle workers and an old report exercises both layouts. The comparison keeps its sorting controls in the filter menu where column headings no longer fit.

**Revisit** When a fleet needs more than one screen to compare its active workers or the summary needs to distinguish more kinds of memory.
