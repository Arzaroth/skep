# DEC-20261229-6c1ac6 Setup comparisons

**Kind** Rule

**Status** active

**Who** The maintainer identified generated sync data and misleading setup changes. The agent chose scoped filters and order summaries.

**When** 2026-12-29

**What** Skip the generated Claude skills/synced directory, preserving ordinary files and independent skill roots, and two Pi UI keys. Apply the same exclusions to stored reports. Group same-name, proven links to a shared skill when both the links and skill are missing or extra. Summarize permutations of up to 128 complete Codex hook groups per event by baseline position.

**Why** Sync copies and UI state obscure installed differences. Ignored files may also be real independent installs. A hook order change can affect execution, and a larger or ambiguous comparison should retain its field differences.

**Where** `src/setups.blood#folder`, `src/drift.blood#summarize_hooks`, `web/src/lib/types.ts#SetupFile`, `web/src/lib/agents.ts#groupAliases`, `web/src/views/Agents.svelte`, `brain/impact.json`

**Tests** `src/setups_checks.blood#installed_changes`, `web/tests.test.ts`

**Evidence** The maintainer observed the same checkout with different Claude sync buckets, one shared skill repeated across agents and matching hook groups in reverse order.

**Revisit** When the sync path, shared skill layout or Codex hook format changes.
