# Shape (Planned)

One binary with three roles. The agent reports but does not start jobs yet, and
the [hub](../features/hub.md) has no page yet, see [M1 and M2](../../ROADMAP.md).

- **Command line**: queues and runs a job, lists and reserves. The
  [queue](../features/run.md) is a file shared by the waiting commands, so it
  needs no agent.
- **Agent**, on each machine: reports its queue, starts jobs sent from elsewhere
  and reads local tools. It connects out to the hub, so those tools stay on
  localhost.
- **Hub**: keeps history, serves the page and picks a machine for a job. When it
  is down, each machine's own queue keeps working.

| Subject | Owner | Read through |
|---|---|---|
| Queue, machines, storage | skep | |
| Agent configuration, transcripts | skep | |
| Accounts and routing | Remuda | its local API |
| Tokens and quota forecast | TokenGauge | `tokengauge --json` |
| Local models | Kiln | `kiln list --json` |

## Sources

- [src/lib.rs](../../src/lib.rs)
- [src/store.rs](../../src/store.rs), the locked files shared by every skep
- [ROADMAP.md](../../ROADMAP.md)
