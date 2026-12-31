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
| Accounts and routing | Remuda | `remuda list --json`, `remuda log --json`, `remuda doctor --json` and public proxy settings |
| Tokens, quota history and forecast | TokenGauge | `tokengauge --json` and [account-specific window history](../decisions/DEC-20261229-df7ce2-fleet-quota-history.md) |
| Local models | Kiln | `kiln list --json` |

The binary is [written in Blood](../decisions/DEC-20261226-00a772-blood-only.md), from
the `.blood` files in `src/`, and runs on Linux and [on a Mac](../features/mac.md).
[Releases](../decisions/DEC-20261225-5410f5-distribution.md) hold a program for each.
The [compiler pin](../../.mise.toml) and the [locked packages](../../package.lock)
share a Blood release. PR comparisons build each revision with its own compiler.
On Linux the same file [pins the linker](../decisions/DEC-20261223-d2598e-toolchain-and-checks.md).

The [store](../../src/store.blood) reads an owned value under the file lock,
passes it to the update function and replaces the JSON file only on success.

For [remote jobs](../features/remote.md#which-machine), the sender chooses a
platform. The hub filters workers by platform and sharing rules. Each worker
checks its own platform and project permissions before execution. The hub holds
its state lock from reading sharing rules through job registration, so a change
can take effect before or after admission. The sender checks
[automatic placement](../features/remote.md#automatic-placement) before
sending job details. The hub checks the rule again under the same lock.

The hub can [keep a detached job](../features/remote.md#disconnecting-on-purpose) while the sender is offline.

The [MCP tools](../features/setups.md) run over standard input and output on
one machine. They reuse its readings and hub link. No new port is opened.

## Sources

- [src/main.blood](../../src/main.blood), where the program starts
- [src/act.blood](../../src/act.blood), what each command does
- [src/store.blood](../../src/store.blood), the locked files shared by every skep
- [ROADMAP.md](../../ROADMAP.md)
