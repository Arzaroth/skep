# DEC-20261225-b2edf4 Page dashboard

**Kind** Rule

**Status** active

**Supersedes** DEC-20261225-e95f9a

**Who** The maintainer asked for a page that shows as much as Columbia, the fleet dashboard that started skep, in the look the agent proposed. The agent chose the pages and what each holds.

**When** 2026-12-26

**What** The page stays a Svelte app in `web/`, checked with TypeScript and built by Vite from `build.rs`, so every cargo command puts a current page in the binary and no built file is committed. Its packages are pinned, their install scripts never run, and nothing of them runs beside the hub.

Pages are cut by question and not by machine: everything that needs a look, the machines side by side, one queue for all of them, their storage, the quotas, the models and the agents. Each has its own address, and the hub answers those addresses with the app and refuses any other. Figures of several machines are never added up without saying how many machines could be read.

Every machine has a colour and a sign of its own, from its name and its place in the list, used wherever it is shown and never without its name. Honey stands for jobs in a honeycomb and for the page that is open. Red marks what is wrong, always beside words that say so. The RAM of a machine is a honeycomb where every cell is the same amount. A reported text is never turned into HTML. Old figures stay visible, faded, with their age.

The comparison of agent setups also lists the agents each machine has, so that an agent absent everywhere but on the baseline is told apart from one that is the same.

**Why** The first page held the data but showed one machine at a time in long lists, so comparing machines or finding which one is full took several clicks. Columns that line up answer that at once. Colours alone fail for colour-blind readers and past eight machines, hence the signs and the names.

**Where** `web/**`, `build.rs`, `.gitignore`, `src/hub/mod.rs`, `src/page.blood`, `src/setups.rs`, `src/drift.blood`, `icon.svg`, `.github/page.png`, `.mise.toml`, `.repo/test`, `.repo/lint`

**Tests** `web/tests.test.ts` covers the comb, the chart lines, the addresses, the state of machines, tools and agents, the totals, the order of disks, the looks, failed readings, a log out during a reading and the ban on HTML. The Svelte checker covers the types and accessibility warnings. `tests/cli/hub.rs` checks that the hub serves the app, every file it asks for and each view. `src/drift_checks.blood`, `src/agent_checks.blood` and `tests/cli/setups.rs` cover the agents of each machine.

**Evidence** The eight machine colours pass the colour-blindness checks for neighbours on both backgrounds, and the first three pass against each other. The font is Familjen Grotesk under the SIL Open Font License, reduced to Latin letters.

**Revisit** When npm is unwelcome in the build of the binary, or a fleet grows past a dozen machines.
