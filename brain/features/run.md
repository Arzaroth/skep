# Running a job

`skep run` waits until a command [fits](fits.md), then becomes that command. It
keeps its process number, output and exit code.

## Waiting

Jobs start in the order they arrived, with two adjustments:

- A running job counts at the size it asked for, less the RAM it already uses.
  GPU memory counts in full, since skep cannot tell which job uses it.
- An earlier job that is short of GPU memory holds back later jobs that want the
  GPU, and nobody else. The same goes for RAM.

A size that could never fit is refused at once. A job that waits is a process
that waits, so stopping it takes it out of the queue. There is no daemon.

## Listing

`skep queue` prints one line per job in the order they arrived: process number,
state, time in that state, program, folder, then the RAM it uses or what it is
short of. `about to start` means the job fits and has not checked again yet.

The queue keeps the name of the program and never its arguments. Jobs left by an
older skep still load, with `?` for what it did not record.

## Limits

The command runs in a systemd scope under `skep.slice` with the RAM it asked for
and no swap. A process that goes over it is killed with SIGKILL, and what it
belongs to sees that failure. GPU memory is not enforced.

`SKEP_JOB` is set inside a job. A nested `skep run` starts its command directly,
within the outer limit.

| Exit code | Meaning |
|---|---|
| 75 | waited longer than `--max-wait` |
| 125 | skep could not run the command |
| any other | the command's own, or 2 for a mistake in the options |

A missing command exits with 1, from systemd-run. It needs systemd 254 or newer.

## Coding agents

The [skill](../../skills/skep/SKILL.md) is what makes agents use skep. Nothing
stops a command that bypasses it. Change the skill together with the options and
exit codes it describes.

## Sources

- [src/queue.rs](../../src/queue.rs) `short_for`, `update`
- [src/run.rs](../../src/run.rs) `start`, `held`, `list`
- [src/cli.rs](../../src/cli.rs) `line`
- [src/main.rs](../../src/main.rs)
- [tests/cli.rs](../../tests/cli.rs)
