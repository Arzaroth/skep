# DEC-20261226-1bd279 Page comb

**Kind** Rule

**Status** active

**Supersedes** DEC-20261225-b2edf4

**Who** The maintainer allowed a complete redesign that keeps the honeycomb, honey for jobs and the icon. The agent proposed the rest.

**When** 2026-12-26

**What** The page stays a Svelte app in `web/`, checked with TypeScript and built by Vite from `.repo/page`, which puts it in the binary, and no built file is committed. Its packages are pinned, their install scripts never run, and nothing of them runs beside the hub.

Every view has its own address, and the hub answers those addresses with the app and refuses any other. The [menu](DEC-20261226-86a5db-page-menu.md) has its own record.

One hexagon is the same amount of RAM on every machine, so the honeycombs of a fleet compare like bars. They fill from the left. A job is drawn in the same hexagons, filled for what it uses and outlined for what it asked for. Pointing at a job shows its hexagons, and the other way round. Honey stands for jobs and for skep itself, red for what is wrong, always beside words that say so.

A sentence under each title answers the question of the page. Below it come tables, without cards, tiles or shapes that carry no reading. A machine that could not be read is named and never counted, and a page that could read no machine says so instead of showing nothing. Old figures stay visible with their age, their bars faded and their text still readable. Every machine has a colour and a sign, never without its name. A reported text is never turned into HTML.

The comparison of agent setups also lists the agents each machine has, so that an agent absent everywhere but on the baseline is told apart from one that is the same.

**Why** The overview and the machines page showed the same machines twice, in tiles and rings that took more room than what they said. A honeycomb of its own scale per machine could not be compared with the next one. An empty fleet read as a clean and idle one.

**Where** `web/**`, `.repo/page`, `.gitignore`, `src/hub.blood`, `src/page.blood`, `src/setups.blood`, `src/drift.blood`, `icon.svg`, `.github/page.png`, `.impeccable/**`, `.mise.toml`, `.repo/test`, `.repo/lint`

**Tests** `web/tests.test.ts` covers the comb, the chart lines, the addresses, the state of machines, tools and agents, the totals, the order of disks, the looks, failed readings, a log out during a reading and the ban on HTML. The Svelte checker covers the types and accessibility warnings. `src/hub_checks.blood` checks that the hub serves the app, every file it asks for and each view. `src/drift_checks.blood`, `src/agent_checks.blood` and `src/setups_checks.blood` cover the agents of each machine.

**Evidence** The eight machine colours pass the colour-blindness checks for neighbours on both backgrounds, and the first three pass against each other. Text has a contrast of at least 4.5 to 1 on both. No page is wider than the screen from 320 to 1920 pixels.

**Revisit** When npm is unwelcome in the build of the binary or a fleet grows past a dozen machines.
