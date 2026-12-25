# Hub

`skep hub serve` collects what the machines report. It listens on
`127.0.0.1:7077` unless `--listen` says otherwise. Put it on a private network, or
behind a proxy that adds TLS.

## Machines

`skep hub add <name>` prints a token once. On that machine, `skep join <url>` asks
for it, sends a first report and keeps the token in `$XDG_STATE_HOME/skep/link.json`,
readable by its owner only. `skep agent` then reports every 10 seconds. It
connects out and opens no port. When the hub is down, the agent keeps trying and the
queue of the machine works as before.

A report holds the readings of `skep machine`, the disks of 8 GiB or more, what
holds the RAM, the reservation, the queue, and the jobs that ended in the last 24
hours. It never holds the arguments of a job. A machine that cannot be read
reports why instead.

## Page

Everything but the login needs a session, which lasts 30 days. Setting the
password again ends them all. After five wrong passwords in a row the next try has
to wait, up to five minutes.

| Request | Answer |
|---|---|
| `POST /api/report` | takes a report, with the token of the machine |
| `POST /api/login`, `POST /api/logout` | starts and ends a session |
| `GET /api/state` | the last report of each machine, its peak in the last hour, and what needs attention |
| `GET /api/history?machine=&hours=` | the peaks of a machine over time |

## What needs attention

A machine that was silent for two minutes or cannot be read, RAM or a disk below its
reserve, a job that waited half an hour, and a job that was killed and did not
succeed since. A silent machine shows nothing else, because its figures are old.

## Files

`$XDG_STATE_HOME/skep/hub` holds `secrets.json` (hashes of the password, the
tokens and the sessions), `seen.json` (last reports, to start again with) and one
file of samples per day, deleted after 30 days.

## Sources

- [src/hub/mod.rs](../../src/hub/mod.rs) `Hub`, `serve`
- [src/hub/auth.rs](../../src/hub/auth.rs) `Auth`
- [src/hub/history.rs](../../src/hub/history.rs) `History`, `peaks`
- [src/hub/attention.rs](../../src/hub/attention.rs) `alerts`
- [src/agent.rs](../../src/agent.rs) `join`, `keep_reporting`
- [src/report.rs](../../src/report.rs) `report`
- [tests/cli/hub.rs](../../tests/cli/hub.rs)
