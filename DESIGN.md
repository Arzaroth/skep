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

<!-- impeccable:design-map -->
Name: skep hub page
Colors: primary: honey light-dark(#f5b01a, #eaa31a); secondary: good light-dark(#1d7d4c, #55c98f); tertiary: ram light-dark(#c47a00, #d08b1c); neutral: ground light-dark(#ffffff, #181715) (+30 more in the sidecar)
Spacing: row 0.6rem, column 1.5rem, block 3rem, pair 2.5rem 4rem, side clamp(1rem, 3vw, 2.5rem)
Radius: mark 0.15rem, picked 0.2rem, code 0.25rem, round 0.375rem
North Star: "RAM is the comb"
Rules:
- The Honey Rule. In a comb, honey is only for jobs.
- The Words Rule. A colour that carries a meaning has its words beside it: a state has a name, a badge has the machine name.
Elevation:
- Selected choice: 0 1px 2px rgb(0 0 0 / 14%)
Don't:
- Don't put sections in cards or tiles.
- Don't add a shape that carries no reading.
- Don't use honey for the RAM of another program.
- Don't show a badge without the name of its machine.
- Don't fade the text of old figures with opacity.
Do:
- Do use the cell size of the fleet for every hexagon that stands for RAM.
- Do put the answer in a sentence under the title, with its figures at weight 600.
- Do align figures right in tables and keep them tabular.
- Do write a sentence for each empty, silent and failed state.
- Do give both a light and a dark value to a new colour.
- Do use `honey-ink` for honey text on the ground.
Components (14): Comb, Job cells, Navigation, Choice, Buttons and inputs, Tables and badges, Meter and chart, Button, Log in button, Bar, Tabs, Search field, Machine name, Meter
Map: web/src/app.css
Map: brain/decisions/DEC-20261226-1bd279-page-comb.md
Map: PRODUCT.md
Full: .impeccable/design-full.md (read a section when you need its detail)
