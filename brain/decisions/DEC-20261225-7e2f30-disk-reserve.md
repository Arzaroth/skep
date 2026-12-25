# DEC-20261225-7e2f30 Disk reserve

**Kind** Rule

**Status** active

**Who** The maintainer asked for the false disk alerts to be fixed. The agent chose a tenth.

**When** 2026-12-25

**What** The disk reserve is a tenth of the disk, and 20 GiB at most. An amount set in `config.toml` applies to every disk as it is. `skep fits`, `skep run`, jobs from other machines, the alerts and the page all use the same amount. A machine reports it for each disk as `kept`. The hub falls back to `disk_kept` for a machine whose skep is older and does not send it.

**Why** 20 GiB on every disk told that partitions of 45 GiB with 18 GiB free were almost full, and refused jobs that fit. A disk of 200 GiB or more keeps the amount it had.

**Where** `src/settings.rs#disk_of`, `src/admission.rs#KEEP_FREE`, `src/report.rs`, `src/room.rs`, `src/run.rs`, `src/worker.rs`, `src/machine.rs`, `src/cli.rs`, `src/hub/attention.rs`, `web/src/lib/types.ts`, `web/src/parts/Facts.svelte`, `tests/cli.rs`, `tests/cli/hub.rs`

**Tests** `src/settings.rs` covers small, large and set amounts. `src/hub/attention.rs` covers a disk above its reserve, one below and one from an older skep. `tests/cli.rs` covers a job on a small disk and a set amount, and `tests/cli/hub.rs` the amount in a report.

**Evidence** On 2026-12-25 the hub showed three alerts for one server: 2.3 of 9.1 GiB, 20 of 45.5 GiB and 18.2 of 45.5 GiB free.

**Revisit** When a small disk fills up before its alert is of any use, or when one disk needs its own amount.

**Alternatives** An amount per folder in `config.toml` needs every owner of a small partition to find and set it. A lower flat amount warns too late on large disks.

**Consequences** `disk_kept` stays in the report for hubs that are older than the machine. Jobs may use more of a disk under 200 GiB than before.
