---
version: 1
slug: "web-src-app-svelte"
primary_target: "web/src/App.svelte"
related_targets: []
---

# skep hub page

Scope: every view of the hub page (Machines, one machine, Jobs, Storage, Quotas, Tokens, Agents, Models, Router, Versions, Activity, Search, Log in). Mode: Operate. Audience: the owner of a few machines who runs coding agents on them. Job: see in seconds what is free, what is waiting and why, and what needs a look. Proof: live reports only, no invented figures. Constraints: Svelte 5, fixed file names served by the skep program, one woff2, light and dark, 320 px and up.

Pinned by the user: a top bar with 6 groups instead of the menu on the left; keep the RAM honeycomb, honey for jobs and the icon. Everything else could change.

SEED REFERENCE: seed:9d9e0428ef121ba9

THESIS: RAM is the comb. One hexagon is the same amount of RAM on every machine, so the fleet reads as a bar chart made of cells, and a job is drawn in the same cells it occupies.

OWN-WORLD: a solid honey bar with a black block on the current section, over a plain white or near-black ground. Honey belongs to jobs, warm greys to other programs, red to trouble. Red Hat Text, one size of table, hairlines, no cards, no tiles.

STORY: a sentence under each title answers the page's question, then the table proves it, then the history.

FIRST VIEWPORT: the fleet table with a comb per machine at one scale, free RAM, processor, GPU memory and disk, beside "Needs a look".

FORM: tables and lists at full width, 18 rem side column on Machines only. On phones a table row becomes a stacked entry and the bar becomes two rows. Signature interaction: pointing at a job lights its cells in the comb, and pointing at cells lights the job.

FINISH: no decoration that carries no reading. Every empty, silent and failed state says what happened.
