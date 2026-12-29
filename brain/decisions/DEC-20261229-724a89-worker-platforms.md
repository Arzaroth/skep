# DEC-20261229-724a89 Worker platforms

**Kind** ADR

**Status** active

**Who** The maintainer requested dashboard project selection, a full opt-out and platform matching. The agent chose hub-side restrictions bounded by local permissions and an explicit compatibility check before upload.

**When** 2026-12-29

**What** The hub stores a sharing rule by machine name and holds the same state lock for rule changes and job admission. It intersects incoming project patterns with local permissions, or disables all new submissions and assignments. A session, confirmation header and matching prior rule are required. Report-only access is immutable here. New senders default to their OS and architecture, allow either to be overridden, and require a matching report and hub acknowledgement unless the user chooses `--platform any`. Workers verify constrained orders themselves.

**Why** A dashboard owner needs to exclude an offline machine without granting remote execution or changing unrelated permissions. Native builds can produce unusable binaries on another platform even when every resource fits.

**Where** `src/store.blood#lock`, `src/hub.blood#dispatch`, `src/hub.blood#change_sharing`, `src/hub_jobs.blood#suits`, `src/orders.blood#check_platform`, `src/cli.blood#Run`, `src/act.blood#run`, `src/remote.blood#send`, `src/report.blood#report`, `src/worker.blood#carry_out`, `web/src/lib/types.ts`, `web/src/lib/fleet.ts#platformName`, `web/src/parts/Workers.svelte`, `web/src/parts/SharingSettings.svelte`, `web/src/views/Machine.svelte`, `brain/impact.json`, `skills/skep/SKILL.md`

**Tests** `src/cli_checks.blood`, `src/hub_jobs_checks.blood#sharing_rules`, `src/remote_checks.blood`, `.repo/remote-job`, `web/tests.test.ts`

**Evidence** At 484eb51, worker pause required a reachable agent with actions enabled. Selection checked resources and project permissions without OS or architecture.

**Revisit** When adding platforms, CPU feature requirements or a mechanism to delegate wider local access.

**Alternatives** Editing the agent configuration would require a live connection and could grant execution rights. Inferring portability from the command cannot tell which binaries the job produces.

**Consequences** Accepted jobs continue and local work is unchanged. Rules survive hub restarts and reuse of a machine name. A damaged rules file prevents new dispatch. Update hub and workers before senders. Legacy requests keep their unconstrained behavior. An old hub cannot confirm compatibility, so constrained senders stop before uploading.
