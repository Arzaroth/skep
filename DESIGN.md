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

<!-- impeccable:design-map -->
Name: skep hub page
Colors: honey light-dark(#f5a918, #ffb638), good light-dark(#08724f, #62dcb2), ram light-dark(#a2660a, #ffc05b), ground light-dark(#fcfcfe, #101520)
Spacing: row 0.85rem, column 1.5rem, block 3rem, pair 2rem 4rem, side clamp(1rem, 3vw, 2.5rem)
Radius: mark 0.15rem, picked 0.2rem, code 0.25rem, round 0.55rem
North Star: "RAM is the comb"
Rules:
- The Honey Rule. In a comb, honey is only for jobs.
- The Words Rule. A colour that carries a meaning has its words beside it: a state has a name, a badge has the machine name.
Elevation:
- Selected choice: 0 1px 2px rgb(0 0 0 / 14%)
Don't:
- Don't wrap every section in a card.
- Don't add a shape that carries no reading.
- Don't use honey for the RAM of another program.
- Don't show a badge without the name of its machine.
- Don't fade the text of old figures with opacity.
Do:
- Do keep a common byte scale in machine and job rows and label the proportional fleet view.
- Do lead with one reading, a short strip of related figures or a sentence.
- Do align figures right in tables and keep them tabular.
- Do write a sentence for each empty, silent and failed state.
- Do give both a light and a dark value to a new colour.
- Do use `honey-ink` for honey text on the ground.
Components (14): Comb, Job cells, Navigation, Choice, Buttons and inputs, Tables and badges, Meter and chart, Button, Log in button, Bar, Tabs, Search field, Machine name, Meter
Map: web/src/app.css
Map: brain/decisions/DEC-20261226-1bd279-page-comb.md
Map: brain/decisions/DEC-20270101-77e9bf-skep-design.md
Map: PRODUCT.md
Full: .impeccable/design-full.md (read a section when you need its detail)
