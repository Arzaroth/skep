# DEC-20261226-86a5db Page menu

**Kind** Rule

**Status** active

**Who** The maintainer disliked the menu on the left, its place and its content. They chose a bar at the top with six groups.

**When** 2026-12-26

**What** The menu is a bar at the top with six groups: Machines, Jobs, Storage, Usage, Tools and Activity. A group that holds several pages shows them as tabs under the bar, and Machines has a tab for each machine. What agents were told is searched from a field in the bar. Every page is in exactly one group, except the search. A page that fails says so and leaves the menu working.

**Why** The menu gave twelve pages the same weight and took a column of 13rem on wide screens. One bad reading of the quotas emptied the whole page.

**Where** `web/**`, `web/src/lib/route.ts#SECTIONS`, `.repo/page`, `src/page.blood`

**Tests** `web/tests.test.ts` covers the addresses, their groups and repeated quota names. `src/hub_checks.blood` checks that the hub serves every file the app asks for.

**Evidence** All six groups fit on a screen 390 pixels wide. The font is Red Hat Text under the SIL Open Font License, reduced to Latin letters.

**Revisit** When a seventh group is needed.
