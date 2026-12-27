---
name: skep hub page
description: Shows what the machines of one owner are doing, with RAM drawn as a honeycomb.
colors:
  ground: "light-dark(#ffffff, #181715)"
  raised: "light-dark(#f3f2ef, #252320)"
  ink: "light-dark(#1c1a16, #f1eee7)"
  soft: "light-dark(#66625a, #aaa498)"
  edge: "light-dark(#e2dfd9, #35322d)"
  honey: "light-dark(#f5b01a, #eaa31a)"
  honey-ink: "light-dark(#835300, #f0b13a)"
  bar: "light-dark(#f8b826, #d99412)"
  bar-ink: "#1f1703"
  bar-field: "light-dark(#fdd674, #eeb450)"
  bar-hover: "light-dark(#e9a50f, #c6840a)"
  good: "light-dark(#1d7d4c, #55c98f)"
  alarm: "light-dark(#c4252b, #ff7a78)"
  held-1: "light-dark(#35312a, #cfc9bb)"
  held-2: "light-dark(#575248, #aea89a)"
  held-3: "light-dark(#777165, #8f897c)"
  held-4: "light-dark(#969084, #736e63)"
  other: "light-dark(#bab5aa, #676257)"
  free: "light-dark(#e9e6df, #36322c)"
  ram: "light-dark(#c47a00, #d08b1c)"
  processor: "light-dark(#2f6fdc, #5b8def)"
  vram: "light-dark(#a8479b, #c264b4)"
  tint-1: "light-dark(#00a586, #00a888)"
  tint-2: "light-dark(#e8622a, #e76624)"
  tint-3: "light-dark(#257de0, #338ced)"
  tint-4: "light-dark(#008a17, #0aac23)"
  tint-5: "light-dark(#ee7fac, #e24d8b)"
  tint-6: "light-dark(#d99400, #d28e05)"
  tint-7: "light-dark(#6a4ce2, #9887ef)"
  tint-8: "light-dark(#ec4647, #eb6263)"
  segment: "light-dark(#ffffff, #3d3932)"
  bar-placeholder: "#5a4306"
  login-hover: "#43360f"
  white: "#ffffff"
typography:
  login-name: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "2rem", fontWeight: 700, lineHeight: 1.2, letterSpacing: "-0.01em" }
  headline: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "1.6rem", fontWeight: 600, lineHeight: 1.2, letterSpacing: "-0.01em" }
  name: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "1.25rem", fontWeight: 700, lineHeight: 1.45 }
  title: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "1.13rem", fontWeight: 600, lineHeight: 1.3 }
  body: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "1rem", fontWeight: 400, lineHeight: 1.45 }
  label: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "0.87rem", fontWeight: 400, lineHeight: 1.45 }
  code: { fontFamily: "ui-monospace, monospace", fontSize: "0.9em", fontWeight: 400 }
rounded:
  mark: "0.15rem"
  picked: "0.2rem"
  code: "0.25rem"
  round: "0.375rem"
spacing:
  row: "0.6rem"
  column: "1.5rem"
  block: "3rem"
  pair: "2.5rem 4rem"
  side: "clamp(1rem, 3vw, 2.5rem)"
components:
  button: { backgroundColor: "{colors.raised}", textColor: "{colors.ink}", rounded: "{rounded.round}", padding: "0.35rem 0.8rem" }
  button-hover: { backgroundColor: "{colors.edge}" }
  button-active: { backgroundColor: "{colors.other}" }
  button-login: { backgroundColor: "{colors.bar-ink}", textColor: "{colors.white}", rounded: "{rounded.round}", padding: "0.55rem 0.8rem" }
  button-login-hover: { backgroundColor: "{colors.login-hover}" }
  nav-item: { textColor: "{colors.bar-ink}", padding: "0.95rem" }
  nav-item-hover: { backgroundColor: "{colors.bar-hover}" }
  nav-item-current: { backgroundColor: "{colors.bar-ink}", textColor: "{colors.bar}" }
  search-field: { backgroundColor: "{colors.bar-field}", textColor: "{colors.bar-ink}", rounded: "{rounded.round}", padding: "0.35rem 0.6rem 0.35rem 2.1rem" }
  tab: { textColor: "{colors.soft}", padding: "0.75rem 0.4rem" }
  tab-current: { textColor: "{colors.ink}" }
  choice: { backgroundColor: "{colors.raised}", rounded: "{rounded.round}", padding: "0.15rem" }
  choice-item: { textColor: "{colors.soft}", rounded: "{rounded.round}", padding: "0.2rem 0.7rem" }
  choice-item-current: { backgroundColor: "{colors.segment}", textColor: "{colors.ink}" }
  table-cell: { textColor: "{colors.ink}", padding: "0.6rem 1.5rem 0.6rem 0" }
  table-row-hover: { backgroundColor: "{colors.raised}" }
  meter: { height: "12px", width: "100%" }
---

# Design System: skep hub page

The values live in [app.css](web/src/app.css). Names above match its custom properties, and
`light-dark()` gives the light value, then the dark one. The reasons are in the
[decision record](brain/decisions/DEC-20261226-1bd279-page-comb.md), the words in [PRODUCT.md](PRODUCT.md).

## Overview

**Creative North Star: "RAM is the comb"**

RAM is drawn in hexagons, and one hexagon is the same amount of RAM on every machine. A longer comb is
a machine with more RAM. A job is drawn in the same hexagons.

The rest of the page stays plain: a honey bar at the top, a white or near-black ground, tables with
hairlines, one font. The page follows the light or dark theme of the system.

**Key Characteristics:**
- A solid honey bar with a black block on the current section.
- Combs that compare like bars.
- Tables and lists straight on the ground, separated by 1px lines.
- A sentence under the page title that gives the answer first.
- Old figures kept, faded and dated.

## Colors

Honey for skep and its jobs, warm greys for everything else, red for trouble.

### Primary
- **Honey** (`honey`): cells of running jobs, the outline of RAM promised to them, the dot of a busy or reserved machine. Also text selection, search matches at 45% and the browser accent.
- **Honey bar** (`bar`, `bar-ink`, `bar-field`, `bar-hover`): the top bar and the log in page only. `bar-ink` is the same in both themes.
- **Honey ink** (`honey-ink`): honey as text, for reservations, versions that differ and alert icons.

### Secondary
- **Alarm** (`alarm`): killed, silent, failed or low. Text, dots, cells and meter fills.
- **Good** (`good`): dots of ready and ended states, added lines in a comparison.

### Tertiary
- **Series** (`ram`, `processor`, `vram`): the three load lines of one machine.
- **Tints** (`tint-1` to `tint-8`): machines, given in alphabetical order, on badges and lines. Models, accounts and quotas use the same eight in charts that are not split by machine.

### Neutral
- **Ground, ink, soft, edge** (`ground`, `ink`, `soft`, `edge`): page, text, secondary text, hairlines.
- **Raised** (`raised`): buttons, code, the track of a choice, the pointed row.
- **Held** (`held-1` to `held-4`): the biggest other programs, strongest first. `held-2` also fills plain meters, `held-3` the cells of ended jobs.
- **Other and free** (`other`, `free`): the rest of the used RAM, and RAM free for jobs. `free` is also the track of a meter.

### Named Rules
**The Honey Rule.** In a comb, honey is only for jobs. Other programs are grey.

**The Words Rule.** A colour that carries a meaning has its words beside it: a state has a name, a badge has the machine name.

## Typography

**Body Font:** Red Hat Text, one variable file with weights 400 to 700, then system-ui. Code uses ui-monospace.

The root size is 93.75%, so 1rem is 15px at the browser default. All figures are tabular.

### Hierarchy
- **Login name** (`login-name`): the name on the log in page.
- **Headline** (`headline`): the page title, 1.45rem under 48rem.
- **Name** (`name`): the name skep in the bar.
- **Title** (`title`): a section. A third level is body size at weight 600.
- **Body** (`body`): text and table cells. Weight 500 for the bar, tabs and paths, 600 for names and figures.
- **Label** (`label`): table heads, keys, axes and notes, in `soft`. State lines on Machines use 0.93rem.

Measure: the answer under a title stops at 88ch, search results at 80ch.

## Layout

- The page is at most 86rem wide with `side` at both edges. The content of the bar lines up with it.
- Order: bar, tabs, title and answer, current state, then history.
- Machines has a side column of 18rem with a 3rem gap for "Needs a look" and quotas. Other pages use the full width.
- One machine sets its comb beside its facts, 3 to 2. Tokens puts three rankings side by side.
- Sections are 3rem apart. Table cells are 0.6rem high in padding and 1.5rem apart. Figures align right.
- Under 74rem the side column joins the flow, with "Needs a look" first when it has something.
- Under 62rem the bar takes two rows and side by side parts stack.
- Under 48rem a table row becomes a stacked entry, with labels taken from the column heads where needed. Tabs and filters scroll sideways.

## Elevation & Depth

The page is flat. Depth is the step from `ground` to `raised`.

### Shadow Vocabulary
- **Selected choice** (`box-shadow: 0 1px 2px rgb(0 0 0 / 14%)`): the pressed button of a choice. It is the only raised element.

## Shapes

- The pointy-top hexagon is the shape of RAM cells, key marks and machine badges.
- Controls, notices and code blocks have softly rounded corners (`round`). Inline code uses `code`.
- Rows are separated by a 1px line in `edge`, above each row. Rows have no side borders.
- State dots are circles of 0.5rem. A hollow dot is a job that waits, a machine that never reported or an agent that is not set up.
- Icons are line drawings, 1.15rem wide, stroke 1.8, round ends.

## Components

### Comb
- A cell is 1 GiB, doubled until the largest machine has at most 96 cells. The page says how much a cell is.
- Cells fill column by column from the left: jobs, promised, held, other, free, kept.
- Filled cells are in use or free for jobs. Outlined cells are promised to jobs (`honey`) or stay free (`other`).
- Machines uses 3 rows, or 4 when the largest machine has more than 72 cells. All combs there have one scale. One machine uses 4 rows, drawn larger.
- Pointing at a part fades the others to 25% and marks its row in `raised`. Pointing at a running job does the same from the table.

### Job cells
- Two rows of small hexagons, filled for RAM used and outlined for RAM asked, then the figures.
- Honey while running, outlined in `soft` while waiting, `held-3` once ended, `alarm` if killed.

### Navigation
- **Bar:** six groups. The current one is a `bar-ink` block with `bar` text. The search field and Log out are on the right.
- **Tabs:** the pages of a group, or the machines. The current tab has `ink` text and a 2px line over the hairline.

### Choice
- Buttons in a `raised` track, one pressed. Used for a period, a measure or a filter. A count follows in small text.

### Buttons and inputs
- No visible border. Hover goes to `edge`, press to `other`, disabled text to `soft`.
- The log in button is `bar-ink` with white text on honey, and its field is white in both themes.
- Focus is a 2px outline in `ink`, 2px outside. In the bar it is `bar-ink`, 3px inside, and `bar` on the current section.

### Tables and badges
- Table heads are small and `soft`, without a fill. A row turns `raised` when pointed at, except on phones.
- A badge is a hexagon in the tint of the machine with a white line sign, 1.5rem, or 2.1rem beside a title. The name follows.

### Meter and chart
- A meter is a 6px bar in a 12px space. A 2px `ink` mark shows a second value. Low turns the fill to `alarm`.
- Lines are 2px on three hairlines, with labels on the right and the period below. Bars are stacked with a gap in `ground`.

### States and motion
- Empty is a sentence in `soft`. Failed is a sentence in `alarm` that gives the reason.
- A silent machine keeps its last figures: text in `soft`, combs and meters at 50%, its name in `ink`, and its age.
- A lost hub shows a notice on 12% `alarm` above the last figures.
- Only hover and pointing move: background, colour or opacity over 0.15s. Reduced motion turns it off.

## Do's and Don'ts

### Do:
- **Do** use the cell size of the fleet for every hexagon that stands for RAM.
- **Do** put the answer in a sentence under the title, with its figures at weight 600.
- **Do** align figures right in tables and keep them tabular.
- **Do** write a sentence for each empty, silent and failed state.
- **Do** give both a light and a dark value to a new colour.
- **Do** use `honey-ink` for honey text on the ground.

### Don't:
- **Don't** put sections in cards or tiles. Use a title, a table and hairlines.
- **Don't** add a shape that carries no reading.
- **Don't** use honey for the RAM of another program.
- **Don't** show a badge without the name of its machine.
- **Don't** fade the text of old figures with opacity. Use `soft`.
