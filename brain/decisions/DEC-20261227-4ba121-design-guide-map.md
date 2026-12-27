# DEC-20261227-4ba121 Design guide map

**Kind** Rule

**Status** active

**Who** The owner asked to resolve the three Impeccable findings.

**When** 2026-12-27

**What** Keep the design tokens and a map in `DESIGN.md`, the complete guide in `.impeccable/design-full.md` and the matching breakpoints in `.impeccable/design.json`. Keep the existing comp-first default for showcase work. The hub itself stays code-first.

**Why** A short map keeps the full guide available without loading all its prose for every change.

**Where** `DESIGN.md`, `.impeccable/design-full.md`, `.impeccable/design.json`, `.impeccable/config.json`

**Tests** Impeccable Doctor checks the map and metadata against `web/src/app.css`.

**Evidence** The map saves 6,478 bytes and the version labels stack under 24rem in the page stylesheet.

**Revisit** When the page layout changes or a showcase needs another build path.
