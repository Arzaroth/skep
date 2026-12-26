# DEC-20261223-a4fa88 Shape and ownership

**Kind** ADR

**Status** active

**Who** The maintainer asked for a separate repository that may aggregate other tools through their APIs. The agent proposed the three roles and which subjects skep owns.

**When** 2026-12-23

**What** Build one binary with a command line, an agent per machine and a hub. skep owns the job queue, machine readings, storage, agent configuration checks and transcript search. It reads accounts from Remuda, tokens from TokenGauge and local models from Kiln. Agents connect out to the hub. Each machine keeps its own queue.

**Why** Several coding agents exhaust one machine by starting heavy work together, and no existing tool of the maintainer owns that problem. The other subjects already have an owner, so copying them would create two answers. Outgoing connections keep local tools on localhost, and a local queue survives a hub that is down.

**Where** `src/act.blood`, `src/main.blood`, `src/cli.blood`

**Tests** `src/cli_checks.blood` covers the command line. `src/agent_checks.blood` and `src/hub_checks.blood` cover the agent and the hub.

**Evidence** The maintainer accepted an aggregator on 2026-12-23. hostler 0.0.10 at 7c5d2bf was read as a possible queue. It serialises heavy work, and a search of its source found no memory limit, cgroup or GPU memory handling.

**Revisit** When a second machine takes jobs, or when hostler gains resource limits.

**Alternatives** Use hostler as the queue. Extend Remuda or TokenGauge. Build only a dashboard over existing tools. Capture traces in a proxy instead of reading transcripts.

**Consequences** skep depends on the output formats of three other tools and must tolerate a missing one. Moving the queue into the hub later would change how jobs behave when the hub is down.
