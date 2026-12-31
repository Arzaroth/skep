# Running a job

`skep run` waits until a command [fits](fits.md), then becomes that command. It
keeps its process number, output and exit code.

[Automatic placement](remote.md#automatic-placement) can send approved CPU
tasks to another machine before local admission. It starts off. Use `--local`
to keep a particular run here. A remote run follows the worker’s output and
returns its exit code.

## Waiting

While holding the queue lock, skep removes stale entries and applies the
requested change. The result owns its data so it can outlive the locked queue.

Jobs start in the order they arrived, as long as they fit:

- A running job counts at the size it asked for, less the RAM and GPU memory it
  already uses.
- An earlier job that fits and is about to start keeps its room.
- An earlier job that is short lets later ones pass for its first 10 minutes.
  Then it holds its place: later jobs that want what it is short of wait behind
  it, and their message names it.
- It never holds its place when it would not fit even with every running job
  ended. The memory is then held outside skep, and making others wait does not
  free it.

| Option | Meaning |
|---|---|
| `--ram` | required, and enforced |
| `--vram` | on one GPU. The job gets the one with the most room, through `CUDA_VISIBLE_DEVICES` |
| `--disk`, `--path` | counts in full on the disk of that folder until the job ends, above the [reserve](fits.md) of that disk |
| `--cpus` | the job is pinned to that many threads, apart from other jobs that ask. Tools that count processors see only those |
| `--local` | skip automatic placement, incompatible with `--on` |
| `--on` | [send a job](remote.md#which-machine) to a named worker or `any`, matching this OS and architecture unless overridden |
| `--alone` | starts when nothing else runs, and nothing starts beside it |

GPU memory and disk are waited for, not enforced. A job without `--cpus` may use
every thread.

While its owner keeps the machine, no job starts, see the
[reservation](fits.md#reservation).

## What holds the memory

A job that waits for RAM names what holds it outside skep, as `skep machine` does:
services and programs by their control group, containers by their largest program,
and folders kept in RAM such as `/tmp`. A file there also counts for whoever wrote
it, so the amounts overlap.

If a loaded model of Kiln holds enough, the job names it and says whether it is
idle or at work. Only the owner decides to unload it, by hand or once and for all:

```toml
[kiln]
unload_idle_after = "10m"
```

skep then unloads it when a job needs its memory and it was idle that long.

## Refusals

A size that could never fit is refused at once. A job that waits is a process
that waits, so stopping it takes it out of the queue. There is no daemon.

## Listing

`skep queue` prints one line per job in the order they arrived: process number,
state, time in that state, program, folder, then the RAM it uses or what it is
short of. `about to start` means the job fits and has not checked again yet.

The queue keeps the name of the program and never its arguments. Jobs left by an
older skep still load, with `?` for what it did not record.

When the owner cancels a waiting job, its next admission check refuses it.
The queue lock separates a cancellation from the start of a job. A stop checks
the process number, start time and running state. On Linux the agent checks
the scope before stopping it through systemd. On macOS the watcher ends its tree.

## Limits

The command runs in a systemd scope under `skep.slice` with the RAM it asked for
and no swap. A process that goes over it is killed with SIGKILL, and what it
belongs to sees that failure.

`SKEP_JOB` is set inside a job. A nested `skep run` starts its command directly,
within the outer limit.

A job from another machine is also held in a [sandbox](../decisions/DEC-20261225-af9d2c-sandbox.md)
that hides the files, processes and network of this one.

| Exit code | Meaning |
|---|---|
| 75 | waited longer than `--max-wait` |
| 125 | skep could not run the command |
| any other | the command's own, or 2 for a mistake in the options |

A command that does not exist is refused before the wait. On Linux, `run` needs systemd
254 or newer. A Mac has [limits of its own](mac.md#limits).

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

The skill also covers [agent handoff](setups.md). The MCP server reads
capacity and comparisons. Job execution still uses the normal queue.

The [skill](../../skills/skep/SKILL.md) is what makes agents use skep. Nothing
stops a command that bypasses it. Change the skill together with the options and
exit codes it describes.

## Sources

- [src/room.blood](../../src/room.blood) `verdict`
- [src/queue.blood](../../src/queue.blood) `update`
- [src/holders.blood](../../src/holders.blood) `holders`
- [src/kiln.blood](../../src/kiln.blood) `Relief`
- [src/sandbox.blood](../../src/sandbox.blood) `Sandbox`
- [src/run.blood](../../src/run.blood) `start`, `held`, `list`
- [src/cli.blood](../../src/cli.blood)
- [src/enter.blood](../../src/enter.blood) `enter`, `watch`, `follow`
- [src/sizes.blood](../../src/sizes.blood) `Size`, `project`
- [src/main.blood](../../src/main.blood)
- [src/run_checks.blood](../../src/run_checks.blood), [src/program_checks.blood](../../src/program_checks.blood), [src/cli_checks.blood](../../src/cli_checks.blood)
