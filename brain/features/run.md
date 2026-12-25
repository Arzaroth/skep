# Running a job

`skep run` waits until a command [fits](fits.md), then becomes that command. It
keeps its process number, output and exit code.

## Waiting

Jobs start in the order they arrived, as long as they fit:

- A running job counts at the size it asked for, less the RAM it already uses.
  GPU memory counts in full, since skep cannot tell which job uses it.
- An earlier job that fits and is about to start keeps its room.
- An earlier job that is short lets later ones pass for its first 10 minutes.
  Then it holds its place: later jobs that want the RAM or GPU memory it is short
  of wait behind it.
- It never holds its place when it would not fit even with every running job
  ended. The memory is then held outside skep, and making others wait does not
  free it.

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

A command that does not exist is refused before the wait. `run` needs systemd 254
or newer.

## End and sizes

A watcher stays in the scope beside the command. It records the most RAM the job
used, and whether something in it was killed, in `$XDG_STATE_HOME/skep/sizes.json`.
Jobs shorter than two seconds are left out.

`skep sizes` lists them with a size to ask for: a quarter above the highest peak,
or half as much again after a kill. `skep run` says so when a job asks for twice
that, or for a size at which the same command was killed. The same command means
the same words in the same project, whichever worktree it runs in.

A command that ends may leave processes behind, such as a build daemon. The queue
shows the job as `ended` until they stop, and counts only the RAM they use.

## Coding agents

The [skill](../../skills/skep/SKILL.md) is what makes agents use skep. Nothing
stops a command that bypasses it. Change the skill together with the options and
exit codes it describes.

## Sources

- [src/queue.rs](../../src/queue.rs) `short_for`, `holds_its_place`, `update`
- [src/run.rs](../../src/run.rs) `start`, `held`, `list`
- [src/cli.rs](../../src/cli.rs) `line`
- [src/enter.rs](../../src/enter.rs) `enter`, `watch`, `follow`
- [src/sizes.rs](../../src/sizes.rs) `Size`, `project`
- [src/main.rs](../../src/main.rs)
- [tests/cli.rs](../../tests/cli.rs)
