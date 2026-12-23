# Shape (Planned)

One binary with three roles. Only the command line exists, see
[M0 to M2](../../ROADMAP.md).

- **Command line**: submits, lists and reserves.
- **Agent**, on each machine: owns that machine's queue, runs its jobs and reads
  local tools. It connects out to the hub, so those tools stay on localhost.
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
- [ROADMAP.md](../../ROADMAP.md)
