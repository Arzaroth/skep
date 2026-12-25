# DEC-20261225-17f8e2 Queue passing

**Kind** Rule

**Status** superseded

**Supersedes** DEC-20261224-a82998

**Who** The maintainer approved letting small jobs pass a stuck large one for 10 minutes. The agent added that a job holds its place only when ending jobs would make room for it. The storage and the counting of running jobs are unchanged.

**When** 2026-12-25

**What** Jobs start in the order they arrived when they fit. A running job takes what it asked for, less the RAM it already uses. An earlier waiting job that could start keeps its room. One that is short lets later jobs pass until it has waited 10 minutes. After that it holds them back, only for the resources it is short of, and only if it would fit once every running job has ended. A job of unknown age counts as having waited long. The queue is a file in the user's runtime folder, changed under a lock. A job exists as long as its process, identified by its number and start time.

**Why** Strict order let one large job stop every agent on the machine. Unlimited passing would starve it, so the time is limited. Memory held outside skep, such as a desktop or files in `/tmp`, does not come back because a small job waits, so holding the others back for it helps nobody. A job needs time to reach its size, so free memory alone admits too much. Without a daemon there is nothing to keep running, and a killed job leaves the queue on its own.

**Where** `src/lib.rs`, `src/queue.rs#short_for`, `src/queue.rs#holds_its_place`, `src/queue.rs#PASSABLE_SECONDS`, `src/queue.rs#update`, `src/queue.rs#started`, `src/run.rs#admit`

**Tests** `src/queue.rs` covers passing, its end, jobs that nothing would help, memory in use, dead jobs and an unreadable queue. `tests/cli.rs` covers waiting and passing from the command line.

**Evidence** On 2026-12-24 a job waiting for 6 GiB held back a job of 1 MiB for more than six minutes on a machine with 5.7 GiB available, most of the rest held outside skep.

**Revisit** When jobs regularly wait much longer than 10 minutes, or when GPU memory in use can be read per job. It counts in full until then, so two GPU jobs may wait for each other needlessly.
