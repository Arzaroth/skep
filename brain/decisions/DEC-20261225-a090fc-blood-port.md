# DEC-20261225-a090fc Blood port

**Kind** Rule

**Status** active

**Who** The maintainer asked for skep to be rewritten in Blood on 2026-12-25. The agent chose the order, the file names and how both versions are compared.

**When** 2026-12-25

**What** Rewrite skep in Blood, the language of `anomalyco/blood`, next to the Rust version. The Rust program stays the one that ships until the Blood one passes the same command line tests. Both use the same files, so either can run on a machine and jobs of both wait for each other. A check is a plain function in `*_checks.blood`, called by a test and by `src/covered.blood`, which measures line coverage. A command that Blood does not have yet is an error, never an empty answer. The program that is tested is static, as [releases](DEC-20261225-5410f5-distribution.md) need.

**Why** Two versions that share the queue can be compared on a real machine and swapped without losing a job. Blood tests carry no line information, so coverage needs a program. TOML and regular expressions come from packages of Blood's own repository, pinned by commit and hash in `package.lock`. Blood's own SQLite package has no `snippet`, `rank` or temporary tables, which search needs, so the C source that `Cargo.lock` pins is linked through a small C file. Its HTTP server holds a whole request in memory, and a project sent to another machine can be 4 GiB, so the hub reads requests itself. Blood has nothing to put files in a program, so a script writes the built page as base64 in a source file that git ignores.

**Where** `package.blood`, `package.lock`, `src/*.blood`, `c/*.c`, `.repo/sqlite`, `.repo/page`

**Tests** `src/*_checks.blood`, `src/*_tests.blood` and `tests/cli.rs`, whose program tests run the Blood program when SKEP_PROGRAM names it. `.repo/mac-job` runs real jobs with both versions on a Mac. CI runs `.repo/blood` on x86_64 and, without the coverage, on arm64.

**Evidence** Blood 0.0.22. On 20,000 random queues both versions gave the same 70,054 verdicts. On the 785 files of the TOML conformance suite both read the same values. On 20,000 damaged copies they differ on 13: numbers too large for a decimal, line breaks inside quoted texts, and four files that Blood refuses and Rust accepts. On 800,000 made-up texts both versions hid the same secrets. On 5,000 pairs of made-up homes they listed the same differences, except for 2 times written without seconds. Rust also reads some decimals of 17 digits slightly wrong. From 905 real transcripts, 2.4 GiB, both made the same index of 87,964 messages, and 225 searches of one index gave the same answers. Real jobs of each version waited for the other under systemd. Hubs of both versions, started on copies of one folder, gave the same answers to about 55 requests, except for the words of two errors, and machines of each version ran jobs through the hub of the other. On 2026-12-25 the Blood version passed `.repo/mac-job` on macOS 26 in CI.

**Revisit** When Blood can replace the Rust program, or if a new Blood release breaks it.
