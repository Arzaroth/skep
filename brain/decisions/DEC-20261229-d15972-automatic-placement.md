# DEC-20261229-d15972 Automatic placement

**Kind** ADR

**Status** active

**Who** The owner requested machine preferences and load balancing in the dashboard. The agent chose opt-in rules per sender, exact project and task lists, idle workers and the fallback boundary.

**When** 2026-12-29

**What** The dashboard owner may allow ordinary CPU runs to move from one trusted sender to selected workers. Match exact Git projects and complete task words on the sender and again on the hub. Pick the first ready worker or the ready worker with the most free RAM. Remove affected rules atomically with machine registrations and reject edits opened before a removal. Keep explicit choices independent. Only offer an automatic job once. Allow local fallback before starting the upload.

**Why** A worker can take a project without being suitable for every task in it. The remote sandbox has separate files, no stdin and limited access to tools, services and the network. A lost upload response can mean a job already started.

**Where** `src/placement.blood#Placement`, `src/auth.blood#remove_machine`, `src/auth.blood#save_placement`, `src/hub.blood#dispatch`, `src/hub_jobs.blood#choose`, `src/remote.blood#automatic`, `src/project.blood#origin`, `src/act.blood#run`, `src/cli.blood#Run`, `web/src/lib/types.ts`, `web/src/lib/fleet.ts#placementRule`, `web/src/parts/Workers.svelte`, `web/src/parts/PlacementSettings.svelte`, `brain/impact.json`

**Tests** `src/hub_jobs_checks.blood#placement_rules`, `src/remote_checks.blood#automatic_placement_stops_falling_back_at_upload`, `src/remote_tests.blood`, `src/covered.blood`, `src/cli_checks.blood`, `web/tests.test.ts`, `.repo/remote-job`

**Evidence** At c207aa0 only an explicit worker request sent a snapshot. The hub's job becomes available once it has saved the code, before the sender knows whether the upload succeeded.

**Revisit** When workers advertise toolchains or the protocol can prove a job never started after an interrupted transfer.

**Alternatives** Inferring safety from size or program names would also move interactive or stateful tasks. Machine preferences in agent instructions would leave other callers with different behavior.

**Consequences** Linked senders consult the hub for eligible runs. A dashboard owner can authorize transferring uncommitted changes and Git history to the chosen workers. Rules live with registrations so a replacement machine cannot inherit permission to send or receive snapshots. A lost worker offer can time out. Jobs that need local artifacts require a local override or explicit result collection.
