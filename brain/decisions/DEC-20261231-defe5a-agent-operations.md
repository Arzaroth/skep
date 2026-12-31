# DEC-20261231-defe5a Agent operations

**Kind** ADR

**Status** active

**Who** The maintainer requested relevant drift, agent handoff, mesh visibility and consistent dashboard controls. The agent chose the matching rules, read-only tools and presentation.

**When** 2026-12-31

**What** Report CLI presence without launching agents. Only a confirmed absence skips comparison. Scope shared skills and aliases by platform family or an explicit prefix. Keep reversible file and tool rules at the hub. Bind acceptance to both readings and the baseline. Expose read-only MCP tools on stdio and copy only task scope. Read Remuda mesh status on loopback and send a limited summary. Store optional console origins in the browser. Use provider marks, unbroken action labels and motion-aware charts.

**Why** A missing tool should not generate configuration work. Intentional differences should stay visible to the owner without entering agent tasks. Login and routing authority belongs to Remuda.

**Where** `src/drift.blood#applicable`, `src/agent.blood#share_setup`, `src/hub.blood`, `src/sources.blood`, `src/main.blood`, `src/cli.blood`, `src/act.blood`, `src/mcp.blood#rpc`, `src/inspect.blood#mesh`, `src/web.blood`, `web/src/lib/agents.ts`, `web/src/lib/hub.svelte.ts`, `web/src/lib/inspect.ts`, `web/src/lib/types.ts`, `web/src/views/Agents.svelte`, `web/src/views/Inspection.svelte`, `web/src/views/Search.svelte`, `web/src/views/Quotas.svelte`, `web/src/views/Tokens.svelte`, `web/src/parts/Provider.svelte`, `web/src/parts/ActionButton.svelte`, `web/src/parts/ActionDialog.svelte`, `web/src/parts/Bars.svelte`, `web/src/parts/Limits.svelte`, `web/src/parts/QuotaGraph.svelte`, `web/src/parts/Ranks.svelte`, `web/src/app.css`, `brain/impact.json`, `skills/skep/SKILL.md`

**Tests** `src/agent_checks.blood`, `src/drift_checks.blood#machines_are_compared_with_the_baseline`, `src/program_checks.blood#the_program_reports_and_compares_through_the_hub`, `src/hub_checks.blood`, `src/activity_checks.blood#inspections_keep_settings_private`, `web/tests.test.ts`

**Evidence** Owner feedback on missing tools, platform-specific skills, ambiguous Router inputs, quota marks and job button wrapping. The Remuda 0.60 local console implements POST /api/mesh.

**Revisit** When agents publish installation or skill manifests, or Remuda exposes a dedicated status command.

**Alternatives** A browser filter would disagree with CLI output. Giving an agent the owner session would grant unrelated powers.

**Consequences** Older agents retain the original comparison until they send capabilities. An agent needs its own file access to repair drift. Mesh management still requires the local Remuda console.
