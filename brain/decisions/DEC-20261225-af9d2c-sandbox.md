# DEC-20261225-af9d2c Sandbox

**Kind** Rule

**Status** active

**Who** The maintainer asked to limit what a job from another machine can reach. The agent chose bubblewrap and what stays visible.

**When** 2026-12-25

**What** `skep run` can hold a job in bubblewrap, for jobs that come from another machine. The job sees `/usr` and `/etc`, folders its owner names, its checkout, and a home folder of its own mounted where the real one is. It can write to the last two only, and never to the `.git` folder of the checkout. It has its own processes, a few harmless variables, no network and no GPU unless each is allowed. The option is hidden, since it is a building block and not a promise.

**Why** A job is code from elsewhere on a machine that also holds keys and serves other things, so it sees what it needs and nothing else. A private home folder keeps package caches without showing the real one, and tools find it at the usual path. `.git` cannot be written, because skep later runs git there outside the sandbox and would obey its hooks and settings. Variables are allowed by name, since an agent started from a shell can carry any secret.

**Where** `src/sandbox.blood`, `src/run.blood`, `src/machine.blood`, `src/cli.blood`, `src/main.blood`, `src/act.blood`

**Tests** `src/remote_checks.blood` covers the mounts and the command that is started. `.repo/remote-job` runs real sandboxed jobs.

**Evidence** Tried on Linux 7.3 with bubblewrap 0.13.1. A job saw an empty home, four processes, no session bus and no `/run`. It could not write to `/usr` or move `.git`. An earlier version removed four variables by name and passed on the cloud keys of the shell. A job killed for memory in the sandbox still ends with 137.

**Revisit** When a job needs a tool that lives outside `/usr` and the named folders, or on a machine without bubblewrap.

**Alternatives** `systemd-run --user` with service settings, which leaves other processes of the user visible before systemd 257. A container image per project, which has to be built and kept up to date.
