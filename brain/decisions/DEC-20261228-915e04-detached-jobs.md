# DEC-20261228-915e04 Detached jobs

**Kind** ADR

**Status** active

**Who** The owner asked for opt-in detachable jobs. The agent chose the retention and file rules.

**When** 2026-12-28

**What** Only the sender can attach or cancel. Require the hub to acknowledge detach before uploading. Keep the existing worker timeout and ordinary sender timeout. Detached jobs expire 24 hours after upload even if read. The first completed attach asks the hub to forget the job.

**Why** The sender can sleep or disconnect without leaving unlimited work or retained output. A lost connection must never resubmit a job.

**Where** `src/remote.blood#detached`, `src/orders.blood`, `src/hub_jobs.blood`, `src/cli.blood`, `src/hub.blood`, `src/act.blood`

**Tests** `src/agent_checks.blood`, `src/cli_checks.blood`, `src/hub_jobs_checks.blood`, `src/remote_checks.blood`

**Evidence** The owner accepted the Orbit handoff idea. The hub already holds framed output for senders.

**Revisit** When disconnected jobs need to survive a hub restart or return files.

**Alternatives** A terminal multiplexer would need a separate login and bypass the hub protocol.

**Consequences** Output stays in the hub job directory until collected, cancelled, expired or cleared at hub startup. No new command store. Detached jobs cannot bring files back because a later attach may run in another project.
