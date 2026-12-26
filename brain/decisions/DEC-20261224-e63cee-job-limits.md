# DEC-20261224-e63cee Job limits

**Kind** Rule

**Status** active

**Who** The maintainer accepted a roadmap where a systemd scope with `MemoryMax` holds each job. The agent chose the options and the exit codes.

**When** 2026-12-24

**What** `skep run` requires a RAM size and becomes the command inside a systemd scope limited to that size, without swap. A process that goes over it is killed and the rest of the job continues. The scope never carries the command in its description. A command started by a job runs inside it, without queueing again. `skep run` exits with 75 when it waited too long and 125 on its own errors. If systemd is missing the command does not run.

**Why** A size nobody enforces is a guess that can still exhaust the machine. Swapping would slow everything else down. Killing the whole job hides which part failed. systemd logs descriptions, and a command can hold secrets. A job that queued behind itself would never finish. The command keeps its own exit codes, so skep needs ones that commands rarely use.

**Where** `src/run.blood#held`, `src/run.blood#start`, `src/main.blood`, `src/cli.blood`

**Tests** `src/cli_checks.blood` and `src/run_checks.blood` cover the options, the refusals, nested commands and exit codes. `.repo/real-job` runs jobs under systemd.

**Evidence** On 2026-12-24, with systemd 262, a process asking for 200 MiB in a 64 MiB job was killed and its shell carried on. The journal held no command.

**Revisit** When a job needs a limit on GPU memory, disk or threads.
