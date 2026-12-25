# DEC-20261224-a82998 Queue order

**Kind** Rule

**Status** superseded

**Who** The maintainer approved starting on `skep run`, with admitted jobs counted at the size they asked for. The agent chose the ordering and the storage.

**When** 2026-12-24

**What** Jobs start in the order they arrived. A running job takes what it asked for, less the RAM it already uses. An earlier waiting job that could start keeps its room. One that is short holds back later jobs only for the resource it is short of. The queue is a file in the user's runtime folder, changed under a lock. A job exists as long as its process, identified by its number and start time.

**Why** A job needs time to reach its size, so free memory alone admits too much. Letting small jobs overtake would starve a large one. A model server can hold the GPU for hours, and ordinary builds should not wait for it. Without a daemon there is nothing to keep running, and a killed job leaves the queue on its own.

**Where** `src/lib.rs`, `src/queue.rs#short_for`, `src/queue.rs#update`, `src/queue.rs#started`, `src/run.rs#admit`

**Tests** `src/queue.rs` covers the order, memory in use, dead jobs and an unreadable queue. `tests/cli.rs` covers waiting and an earlier GPU job.

**Evidence** On 2026-12-24 two real jobs that did not fit together ran one after the other, and a killed waiting job left the queue.

**Revisit** When GPU memory in use can be read per job. It counts in full until then, so two GPU jobs may wait for each other needlessly.
