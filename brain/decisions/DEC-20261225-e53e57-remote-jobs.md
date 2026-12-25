# DEC-20261225-e53e57 Remote jobs

**Kind** Rule

**Status** active

**Who** The maintainer asked for jobs on other machines, limits on what they reach and a choice of projects. The agent chose how the project travels, the sandbox and the limits.

**When** 2026-12-25

**What** `skep run --on` sends a job through the hub to a machine that takes its project. The project travels as a git pack that holds a commit of the uncommitted work too. The worker keeps one checkout and one home folder per project and runs the job through its own `skep run`, in the [sandbox](DEC-20261225-af9d2c-sandbox.md). A machine takes no project until its owner names it. Worker and sender both connect out to the hub. A side that stays silent for a minute ends the job.

**Why** Git sends only what is missing, keeps the dates of unchanged files and leaves ignored build output in place, so the second build is as fast as at home. The queue of the worker stays the only judge of its room.

**Where** `src/remote.rs`, `src/project.rs`, `src/worker.rs`, `src/hub/jobs.rs`, `src/hub/mod.rs`, `src/hub/auth.rs`, `src/agent.rs`, `src/report.rs`, `src/settings.rs`, `src/cli.rs`, `src/main.rs`, `src/lib.rs`, `.github/workflows/ci.yml`, `brain/impact.json`

**Tests** `tests/cli/remote.rs` runs a hub, a sender and a worker with a stand-in for the sandbox. `.repo/remote-job` does the same with real systemd scopes and bubblewrap. `tests/cli.rs`, `tests/cli/hub.rs`, `tests/docs.rs`.

**Evidence** hostler was read again at 7c5d2bf on 2026-12-25, its newest commit. It still sets no limits. On the maintainer's machine a tiny job took 0.4 seconds from start to end through the hub. A copy of the git index with a new date hid an edit made in the second of the last commit, so the copy keeps the date.

**Revisit** When jobs of one project should run side by side on a machine, when results are too large to pass through the hub, or when a worker runs macOS.

**Alternatives** rsync of the folder, which needs a way in to the worker. Pushing to a branch on the git server, which would publish unfinished work.
