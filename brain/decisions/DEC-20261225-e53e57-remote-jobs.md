# DEC-20261225-e53e57 Remote jobs

**Kind** Rule

**Status** active

**Who** The maintainer asked for jobs on other machines, limits on what they reach and a choice of projects. The agent chose how the project travels, the sandbox and the limits.

**When** 2026-12-25

**What** `skep run --on` sends a job through the hub to a machine that takes its project. The project travels as a git pack that holds a commit of the uncommitted work too. The worker keeps one checkout and one home folder per project and runs the job through its own `skep run`, in the [sandbox](DEC-20261225-af9d2c-sandbox.md). A machine takes no project until its owner names it. Worker and sender both connect out to the hub. A side that stays silent for a minute ends the job.

**Why** Git sends only what is missing, keeps the dates of unchanged files and leaves ignored build output in place, so the second build is as fast as at home. The queue of the worker stays the only judge of its room.

**Where** `src/remote.blood`, `src/project.blood`, `src/worker.blood`, `src/hub_jobs.blood`, `src/hub.blood`, `src/auth.blood`, `src/agent.blood`, `src/report.blood`, `src/settings.blood`, `src/cli.blood`, `src/main.blood`, `src/act.blood`, `.github/workflows/ci.yml`, `brain/impact.json`

**Tests** `src/remote_checks.blood` runs a hub, a sender and a worker with a stand-in for the sandbox. `.repo/remote-job` does the same with real systemd scopes and bubblewrap. `src/hub_jobs_checks.blood`, `src/hub_checks.blood`, `src/program_checks.blood` and `src/docs_checks.blood`.

**Evidence** hostler was read again at 7c5d2bf on 2026-12-25, its newest commit. It still sets no limits. On the maintainer's machine a tiny job took 0.4 seconds from start to end through the hub. A copy of the git index with a new date hid an edit made in the second of the last commit, so the copy keeps the date.

**Revisit** When jobs of one project should run side by side on a machine, when results are too large to pass through the hub, or when a worker runs macOS.

**Alternatives** rsync of the folder, which needs a way in to the worker. Pushing to a branch on the git server, which would publish unfinished work.
