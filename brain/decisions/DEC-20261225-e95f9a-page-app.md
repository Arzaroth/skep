# DEC-20261225-e95f9a Page as an app

**Kind** Rule

**Status** superseded

**Supersedes** DEC-20261225-85640f

**Who** The maintainer asked for a proper framework and the feel of an application. The agent chose Svelte, the views and the way it is built.

**When** 2026-12-25

**What** The page is a Svelte app in `web/`, checked with TypeScript and built by Vite. `build.rs` runs that build, so every cargo command puts a current page in the binary and no built file is committed. Its packages are pinned, their install scripts never run, and nothing of them runs beside the hub.

Each view has its own address: what needs attention with a summary of every machine, one machine, the quotas, the models and the agent setups. The hub answers those addresses with the app and refuses any other.

A machine shows its RAM as a honeycomb where every cell is the same amount, its other figures with their peak in the last hour, its jobs, and its highest use over an hour, a day, a week or a month. Honey stands for jobs and slate for everything else. Red marks what is wrong, always beside words that say so. A reported text is never turned into HTML. Old figures stay visible, faded, with their age.

**Why** One long page rebuilt every five seconds lost what was open, focused or pointed at unless each case was put back by hand. A framework updates only what changed. Svelte compiles to about 30 KB and needs no runtime of its own. Blood's own interface library draws on a canvas in the browser, which loses text selection, find in page and screen readers. A honeycomb shows who holds the memory, which is what decides whether a job can start. Machines are trusted less than the page, so their names must stay text.

**Where** `web/**`, `build.rs`, `.gitignore`, `src/hub/mod.rs`, `icon.svg`, `.github/page.png`, `.mise.toml`, `.repo/test`, `.repo/lint`

**Tests** `web/tests.test.ts` covers the comb, the chart lines, the addresses, the state of the tools, failed readings, a log out during a reading and the ban on HTML. The Svelte checker covers the types and accessibility warnings. `tests/cli/hub.rs` checks that the hub serves the app, every file it asks for and each view.

**Evidence** The chart colours pass the colour-blindness and contrast checks on both backgrounds. The font is Familjen Grotesk under the SIL Open Font License, reduced to Latin letters.

**Revisit** When npm is unwelcome in the build of the binary.
