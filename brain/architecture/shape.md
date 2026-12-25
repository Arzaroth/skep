# Shape

One binary with three roles.

- **Command line**: queues and runs a job, lists and reserves. The
  [queue](../features/run.md) is a file shared by the waiting commands, so it
  needs no agent.
- **Agent**, on each machine: reports its queue, starts
  [jobs sent from elsewhere](../features/remote.md) and reads local tools. It
  connects out to the hub, so those tools stay on localhost.
- **[Hub](../features/hub.md)**: keeps history, serves the page and picks a machine for a job. When it
  is down, each machine's own queue keeps working.

| Subject | Owner | Read through |
|---|---|---|
| Queue, machines, storage, [agent setups](../features/setups.md) | skep | |
| [Search in transcripts](../features/search.md) | skep | what Claude Code and Codex write |
| Accounts and routing | Remuda | `remuda list --json` |
| Tokens and quota forecast | TokenGauge | `tokengauge --json` |
| Local models | Kiln | `kiln list --json` |

The binary is written in Rust and is being
[rewritten in Blood](../decisions/DEC-20261225-a090fc-blood-port.md). Both are in
`src/`, one `.blood` file next to the `.rs` file it replaces. The Blood one has
`machine`, `fits`, `run`, `queue`, `reserve`, `release`, `sizes`, `storage`,
`search`, `join`, `agent` and `drift`, on Linux. It sends jobs to other machines and takes
theirs, through a hub of the Rust version. It is not released.

## Sources

- [src/lib.rs](../../src/lib.rs)
- [src/store.rs](../../src/store.rs), the locked files shared by every skep
- [src/main.blood](../../src/main.blood), where the Blood version starts
- [ROADMAP.md](../../ROADMAP.md)
