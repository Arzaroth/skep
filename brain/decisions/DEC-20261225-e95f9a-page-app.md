# DEC-20261225-e95f9a Page as an app

**Kind** Rule

**Status** active

**Supersedes** DEC-20261225-85640f

**Who** The maintainer asked for a proper framework and the feel of an application. The agent chose Svelte, the views and the way it is built.

**When** 2026-12-25

**What** The page lives in `web/` and is built by Vite. `build.rs` runs that build, so every cargo command puts a current page in the binary and no built file is committed. Its packages are pinned, their install scripts never run, and nothing of them runs beside the hub.

A machine shows its RAM as a honeycomb where every cell is the same amount, its other figures with their peak in the last hour, its jobs, and its highest use over an hour, a day, a week or a month. Honey stands for jobs and slate for everything else. Red marks what is wrong, always beside words that say so. A reported text is never turned into HTML. Old figures stay visible, faded, with their age.

**Why** A framework needs a build step, and this one adds it without changing the page. A honeycomb shows who holds the memory, which is what decides whether a job can start. Machines are trusted less than the page, so their names must stay text.

**Where** `web/**`, `build.rs`, `.gitignore`, `src/hub/mod.rs`, `icon.svg`, `.github/page.png`, `.mise.toml`, `.repo/test`, `.repo/lint`

**Tests** `web/tests.test.ts` covers the comb and the chart lines. `tests/cli/hub.rs` checks that the hub serves the page and every file it asks for.

**Evidence** The chart colours pass the colour-blindness and contrast checks on both backgrounds. The font is Familjen Grotesk under the SIL Open Font License, reduced to Latin letters.

**Revisit** When npm is unwelcome in the build of the binary.
