# DEC-20261224-00a4ee Queue listing

**Kind** Rule

**Status** active

**Who** The maintainer approved `skep queue`, listing what runs and what waits with the reason. The agent chose what a line shows and how older entries load.

**When** 2026-12-24

**What** The queue records the program name, the folder and the time a job entered its state. It never records arguments. A field added to a queued job has a default, and a job is recognised by its process number and start time alone.

**Why** Someone looking at the queue has to know which job is which, and arguments can hold secrets. An upgrade replaces the binary while jobs are queued. Without defaults one entry from the older version makes every later command fail.

**Where** `src/queue.rs#Job`, `src/run.rs#list`, `src/run.rs#program`, `src/cli.rs#line`

**Tests** `tests/cli.rs` covers the listing, hidden arguments, entries from an older version and an older version rewriting the queue.

**Evidence** On 2026-12-24 an entry left by the previous build made the first draft of `skep queue` fail on a real machine.

**Revisit** When jobs can be sent to other machines, since the folder then needs the machine beside it.
