# DEC-20261229-9f624c Router diagnostics

**Kind** Rule

**Status** active

**Who** The maintainer requested actionable service warnings. The agent chose a closed set of causes and remedies.

**When** 2026-12-29

**What** Translate the Remuda serve check to known levels, causes, numeric versions and remedy categories. Show plain text on hover, keyboard focus or touch. Unknown checks or older agents get a fallback.

**Why** A warning alone hides a stale running service. Diagnostic text can contain sensitive data or unsolicited commands.

**Where** `src/inspect.blood#diagnosis`, `web/src/lib/inspect.ts#serviceDetails`, `web/src/parts/Details.svelte`, `web/src/views/Inspection.svelte`

**Tests** `src/activity_checks.blood#inspections_keep_settings_private`, `web/tests.test.ts`

**Evidence** Remuda doctor describes a version mismatch in the serve detail and recommends a service restart. At c207aa0 the agent kept only the level.

**Revisit** When Remuda exposes structured service causes or changes its wording.
