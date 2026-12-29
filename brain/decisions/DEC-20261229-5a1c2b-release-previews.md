# DEC-20261229-5a1c2b Release previews

**Kind** ADR

**Status** active

**Who** The maintainer requested a release preview before each update. The agent chose the time limits and compatibility rules.

**When** 2026-12-29

**What** Use fixed per-tool check commands on live inspections. Reuse successful results for 15 minutes by installed version and failures for one minute. Allow manual refresh. Limit each check to six seconds. Offer only validated, newer releases. Bind each upgrade to the saved preview by tool, versions and check time. Reject expired steps before dispatch and on the agent. Serialize upgrades with a nonblocking lock in the agent state folder, verify both releases, download the pinned Skep release to an exclusively created file and check the installed result.

**Why** Equal installed versions can both be old. A tool can also be current or externally managed. Opening Versions repeatedly should avoid needless network traffic, and a cached answer alone cannot authorize an installation.

**Where** `src/releases.blood#check`, `src/update.blood#number`, `src/update.blood#update`, `src/inspect.blood#versions`, `src/asked.blood#reply`, `src/actions.blood#perform`, `src/hub.blood#act`, `brain/impact.json`, `web/src/lib/inspect.ts#preview`, `web/src/lib/actions.svelte.ts#updateTargets`, `web/src/parts/Details.svelte`, `web/src/parts/ActionButton.svelte`, `web/src/parts/ActionDialog.svelte`, `web/src/parts/UpdateTools.svelte`, `web/src/views/Inspection.svelte`

**Tests** `src/asked_checks.blood#previews`, `web/tests.test.ts`

**Evidence** The maintainer saw fifteen updater offers for four upgrades. The installed-only reply at c207aa0 listed every numeric version as updatable. The six CLIs support --check-update with text or JSON replies.

**Revisit** When a tool supports pinning an exact release, changes output or reports another installation owner.

**Alternatives** Querying a common release feed would miss tool-specific platform and ownership checks. Comparing machines alone cannot detect an upgrade shared by every machine.

**Consequences** Older agents display installed versions only and reject the new action. Older pages cannot send blind updates through a new hub. External updaters select the latest release during installation. A change after final verification can install a different version, which fails the post-install check.
