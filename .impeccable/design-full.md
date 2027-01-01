---
name: skep hub page
description: Shows what the machines of one owner are doing, with RAM drawn as a honeycomb.
colors:
  ground: "light-dark(#fcfcfe, #101520)"
  raised: "light-dark(#eef2f8, #1a2130)"
  ink: "light-dark(#131e30, #f3f6fe)"
  soft: "light-dark(#53637b, #a7b3c9)"
  edge: "light-dark(#dfe4ec, #293344)"
  honey: "light-dark(#f5a918, #ffb638)"
  honey-ink: "light-dark(#925008, #ffc05b)"
  bar-ink: "#1f1703"
  good: "light-dark(#08724f, #62dcb2)"
  alarm: "light-dark(#b33630, #ff9384)"
  held-1: "light-dark(#344560, #c2cfe3)"
  held-2: "light-dark(#495e7d, #9bacc5)"
  held-3: "light-dark(#62799b, #8798b0)"
  held-4: "light-dark(#8192ae, #7385a1)"
  other: "light-dark(#9caec6, #586b88)"
  free: "light-dark(#e0e6f0, #303c50)"
  ram: "light-dark(#a2660a, #ffc05b)"
  processor: "light-dark(#265fac, #81b5ff)"
  vram: "light-dark(#9547a1, #d79aec)"
  tint-1: "light-dark(#067362, #59d9c4)"
  tint-2: "light-dark(#a94412, #ff976e)"
  tint-3: "light-dark(#215da8, #88b6ff)"
  tint-4: "light-dark(#267134, #97dd88)"
  tint-5: "light-dark(#a53473, #ff9cce)"
  tint-6: "light-dark(#905007, #ffbd68)"
  tint-7: "light-dark(#6948a9, #b8a0fc)"
  tint-8: "light-dark(#ac323b, #ff8596)"
  panel: "color-mix(in srgb, var(--raised) 68%, var(--ground))"
  line: "color-mix(in srgb, var(--ink) 19%, var(--ground))"
  glint: "color-mix(in srgb, var(--honey) 13%, var(--ground))"
typography:
  login-name: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "2.5rem", fontWeight: 670, lineHeight: 1.2, letterSpacing: "-0.045em" }
  headline: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "clamp(1.7rem, 2.4vw, 2.1rem)", fontWeight: 670, lineHeight: 1.2, letterSpacing: "-0.045em" }
  name: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "1.47rem", fontWeight: 700, lineHeight: 1.45 }
  title: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "1.18rem", fontWeight: 650, lineHeight: 1.3 }
  body: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "1rem", fontWeight: 450, lineHeight: 1.45 }
  label: { fontFamily: "Red Hat Text, system-ui, sans-serif", fontSize: "0.87rem", fontWeight: 400, lineHeight: 1.45 }
  code: { fontFamily: "ui-monospace, monospace", fontSize: "0.9em", fontWeight: 400 }
rounded:
  mark: "0.15rem"
  picked: "0.2rem"
  code: "0.25rem"
  round: "0.55rem"
spacing:
  row: "0.85rem"
  column: "1.5rem"
  block: "3rem"
  pair: "2rem 4rem"
  side: "clamp(1rem, 3vw, 2.5rem)"
components:
  button: { backgroundColor: "{colors.raised}", textColor: "{colors.ink}", rounded: "{rounded.round}", padding: "0.35rem 0.8rem" }
  button-hover: { backgroundColor: "{colors.edge}" }
  button-active: { backgroundColor: "{colors.other}" }
  button-login: { backgroundColor: "{colors.honey}", textColor: "{colors.bar-ink}", rounded: "{rounded.round}", padding: "0.55rem 0.8rem" }
  nav-item: { textColor: "{colors.soft}", padding: "1.27rem 0.8rem" }
  nav-item-hover: { backgroundColor: "{colors.panel}" }
  nav-item-current: { textColor: "{colors.ink}" }
  search-field: { backgroundColor: "{colors.raised}", textColor: "{colors.ink}", rounded: "{rounded.round}", padding: "0.35rem 0.6rem 0.35rem 2.1rem" }
  tab: { textColor: "{colors.soft}", padding: "0.75rem 0.4rem" }
  tab-current: { textColor: "{colors.ink}" }
  choice: { backgroundColor: "{colors.raised}", rounded: "{rounded.round}", padding: "0.15rem" }
  choice-item: { textColor: "{colors.soft}", rounded: "{rounded.round}", padding: "0.28rem 0.75rem" }
  choice-item-current: { textColor: "{colors.ink}" }
  table-cell: { textColor: "{colors.ink}", padding: "0.85rem 1.5rem 0.85rem 0" }
  table-row-hover: { backgroundColor: "{colors.raised}" }
  meter: { height: "12px", width: "100%" }
---

# Design System: skep hub page

The values live in [app.css](../web/src/app.css). Names above match its custom properties, and
`light-dark()` gives the light value, then the dark one. The reasons are in the
[design decision](../brain/decisions/DEC-20270101-77e9bf-skep-design.md), the words in [PRODUCT.md](../PRODUCT.md).

## Overview

**Creative North Star: "RAM is the comb"**

RAM is drawn in hexagons, and one hexagon is the same amount of RAM on every machine. A longer comb is
a machine with more RAM. A job is drawn in the same hexagons.

The illustration above the fleet shows its share of RAM. Keep the 64 cells
distinct from the scale in machine rows. The number beside it is the free
capacity from current, readable machines.

## Colors

- Use the pale or graphite ground for both navigation and content. Follow the system by default. Keep the explicit Light, Dark, Midnight, Dusk and Grove choices.
- Use honey for jobs, the selected section and primary actions. Use `honey-ink` for text and icons on the ground.
- Pair `alarm` with the reason for a failure, low reading or silent machine. Pair `good` with the ready state.
- Keep a machine’s chosen tint on its name, badge, history and disk. Use `ram`, `processor` and `vram` for readings of one machine.
- Use the four `held` shades for the largest other programs. Use `other` and `free` for the balance and the free space. Keep reserves outlined in machine rows.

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

- The page is at most 90rem wide with `side` at both edges. The content of the bar lines up with it.
- Order: bar, tabs, title and answer, current state, then history.
- The fleet comparison fills the width. Below it, Machines has a side column of 18rem with a 3rem gap for "Needs a look" and quotas. Other pages use the full width.
- One machine sets its comb beside its facts, 3 to 2. Tokens puts three rankings side by side.
- Sections are 3rem apart. Table cells are 0.85rem high in padding and 1.5rem apart. Figures align right.
- Under 74rem the side column joins the flow, with "Needs a look" first when it has something.
- Under 70rem machine rows carry their own labels. Under 62rem the bar takes two rows and side by side parts stack.
- Under 48rem a table row becomes a stacked entry, with labels taken from the column heads where needed. Tabs and filters scroll sideways.

## Elevation & Depth

Reserve depth for the fleet comb, machine illustrations and dialogs. A subtle change from `ground` to `panel` groups related readings.

### Shadow Vocabulary
- **Selected choice** (`box-shadow: 0 1px 2px rgb(0 0 0 / 14%)`): the pressed button of a choice.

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
- Machines uses 3 rows, or 4 when the largest machine has more than 72 cells. All machine rows share one scale. One machine uses 4 rows, drawn larger.
- Pointing at a part fades the others to 25% and marks its row in `raised`. Pointing at a running job does the same from the table.

### Job cells
- Two rows of small hexagons, filled for RAM used and outlined for RAM asked, then the figures.
- Honey while running, outlined in `soft` while waiting, `held-3` once ended, `alarm` if killed.

### Navigation
- **Bar:** six groups. Underline the active section in honey. Search, theme and log out sit on the right.
- **Tabs:** the pages of a group, or the machines. The current tab has `ink` text and a 2px line over the hairline.

### Choice
- Buttons in a `raised` track, one pressed. Used for a period, a measure or a filter. A count follows in small text.

### Buttons and inputs
- Use `raised` for secondary buttons, honey for the primary action, and a visible edge for fields.
- Keep a 2px focus outline. The navigation bar draws it inside each control.

### Tables and badges
- Use small, quiet column headings and hairline row borders. Keep tabular figures aligned.
- Small badges carry the machine sign in its tint. At larger sizes illustrate the device and show custom symbols on the tower. Keep the name alongside.

### Meter and chart
- A meter is a 6px bar in a 12px space. A 2px `ink` mark shows a second value. Low turns the fill to `alarm`.
- Lines are 2px on three hairlines, with labels on the right and the period below. Bars are stacked with a gap in `ground`.

### States and motion
- Empty is a sentence in `soft`. Failed is a sentence in `alarm` that gives the reason.
- A silent machine keeps its last figures: text in `soft`, combs and meters at 50%, its name in `ink`, and its age.
- A lost hub shows a notice on 12% `alarm` above the last figures.
- Respect reduced motion for transitions and chart reveals. Shade up to three lines, leaving every missing interval blank.

## Do's and Don'ts

### Do:
- **Do** keep a common byte scale in machine and job rows and label the proportional fleet view.
- **Do** lead with one reading, a short strip of related figures or a sentence.
- **Do** align figures right in tables and keep them tabular.
- **Do** write a sentence for each empty, silent and failed state.
- **Do** give both a light and a dark value to a new colour.
- **Do** use `honey-ink` for honey text on the ground.

### Don't:
- **Don't** wrap every section in a card. Use a title, a table and hairlines.
- **Don't** add a shape that carries no reading.
- **Don't** use honey for the RAM of another program.
- **Don't** show a badge without the name of its machine.
- **Don't** fade the text of old figures with opacity. Use `soft`.
