# Changelog

## Unreleased

## 0.11.0 - 2027-01-01

- Show the detected device on machine badges. Pick a shared illustration or
  emblem in machine details, or choose **Automatic** to follow the hardware.

## 0.10.0 - 2027-01-01

- Refresh the hub across light and dark themes. See fleet RAM at a glance,
  recognise machines by their illustrated symbols and colours, and filter
  by ready workers, busy or silent machines. Press `/` to search conversations.
- Compare machines by group, role, platform and status. Sort the list and see
  processor history, running and waiting jobs, ready workers and RAM per job.
- Show T3 Code thread counts, temperatures, network type and the previous
  report time when available.

- Skip absent agents and platform-specific skills where they do not apply.
  Accept a difference, ignore a file or tool, or copy a scoped task for an agent.
- Read local drift, capacity and Remuda routing with `skep mcp` over stdio.
- Explain Router, show Remuda mesh routes and save optional console shortcuts locally.
- Show provider marks, animate charts with reduced-motion support and keep job buttons on one line.

- Build skep with Blood 0.0.28 and its matching regex and TOML packages.
  PR comparisons now use each revision's pinned compiler.
- Link on Linux with LLD 22.1.8, installed by mise, instead of the LLD of the machine.

## 0.9.0 - 2026-12-30

- Keep quota graphs stable when the newest report switches machines. Combine
  TokenGauge fleet history with hub readings for the same verified account.

- Choose workers for approved CPU tasks in Jobs → Workers → Placement. Rank them
  or prefer the most free RAM. Ordinary runs stay local until enabled. Use
  `--local` to skip automatic placement for one run.

- Show confirmed tool upgrades, release links and per-machine transitions before
  updating. **Read again** refreshes release checks.
- Explain Remuda service warnings in Router, including running and installed versions.
- Omit Claude sync state and Pi display preferences from agent comparisons.
  Group shared skill aliases and summarize reordered Codex hook groups.

- Compare `~/dotfiles` commits and working trees in Tools → Dotfiles. Fetch and
  fast-forward one machine or all eligible machines after confirmation.

## 0.8.0 - 2026-12-29

- Filter incoming projects or disable sending and receiving jobs from Jobs → Workers.
  The hub respects each worker’s local permissions.
- Show each machine’s OS and architecture. Remote runs match both by default.
  Override either with `--os` or `--arch`, or use `--platform any` for portable jobs.
  Update the hub and workers before senders. A matching job needs a platform
  report from the worker and confirmation from the hub before upload.

## 0.7.0 - 2026-12-28

- Switch between grid and list, save favourite machines and badges, and inspect jobs in place.
  Navigate from the bottom on phones and press `/` to search.

- Show power readings and uptime where available. Workers can require AC power for incoming jobs.

- Detach remote jobs for up to a day, attach from the sender or cancel by ID.

- Check quotas per account and keep stale readings from opening or clearing alerts.
  Notifications open the affected page.

- Add a machine from the dashboard with a ten-minute single-use setup command
  for Linux or macOS. Confirm extra permissions on the new machine.
- Update installed tools by machine or across the fleet, with per-machine progress.

- Plot remaining quota, usage, hourly drain and TokenGauge forecasts in Usage.
  Navigate the dashboard with a quieter header and compare machine totals across views.
- Browse installed agent files and compare settings side by side. Check cc-plans
  and skills against their last fetched upstream and compare installed skills with local sources.
- Update installed tools from Versions on machines with actions enabled. Versions
  now includes TailGauge and Veil.

- Track action progress across pages and choose Midnight for a darker header and workspace.

- Choose a theme in the top bar. Quotas explains missing TokenGauge readings
  even when a machine has reported its logins.
- Permanently delete one ignored output folder or clean, merged worktree from
  Storage or a machine. This also needs `allow_cleanup = true` under `[storage]`.

- Opt a machine into page controls with `allow_actions = true` under `[hub]`.
  Reserve resources, stop or cancel jobs, pause remote work, load or unload
  Kiln models and apply individual agent preferences from the baseline.

- Choose the setup baseline in Agents. Jobs shows which workers take a project and
  Storage shows how much room is left above each disk’s reserve.
- Browse packages by machine in Versions. Report-only machines can send inventories
  with `share_packages = true` under `[hub]`.
- Keep paging through ended jobs when a group ending in the same second spans the
  page limit at the end of a day.

- When `nvidia-smi` fails, the error gives its exit status in the same words as for other tools.
- The Rust version is gone from the repository. 0.6.0 is the last one that holds it.
- Models lists every downloaded Strata model, also when it is not loaded. This needs Kiln 1.10.0
  or newer on that machine.
- The page is redesigned. The menu is a bar at the top with six groups instead of a list of
  twelve pages on the left, and the search field is always there. The overview and the
  machines are one page. Maintenance is now called Versions.
- One hexagon is the same amount of RAM on every machine, so machines compare at a glance.
  Jobs are drawn in the same hexagons, and pointing at a job shows where it sits.
- The quotas page opens again when TokenGauge gives several quotas the same name. A page that
  fails no longer takes the menu with it.
- Jobs and Storage say when no machine could be read, instead of looking idle and clean.
- Jobs lists every job that ended in the last 30 days, and loads older ones as you scroll. It
  stopped at 100 for each machine before. Jobs that ended before this version only show in
  Activity, except those of the last day. The list says where some may be missing.
- Versions compares packages between the machines that share a package manager and lists those
  that differ. The list no longer closes while the page refreshes.

## 0.6.0 - 2026-12-26

- The page is a dashboard. The overview adds up all machines and shows their load and services,
  and there are new pages for the machines side by side, one queue for all of them, their
  storage and their agents. Each machine has its own colour and sign.
- RAM details stay visible as the pointer crosses the space between hexagons.
- A tokens page shows what TokenGauge counts by day or month, as tokens or cost, split by
  model, machine and account.
- The quotas page shows how full each quota was over the last 8 days, and TokenGauge's
  forecast of when it runs out.
- The agents page shows each agent on each machine, and `skep drift --json` lists the agents
  a machine has. `/setups` now opens `/agents`.
- The page searches what was said to the agents of every machine at once. A machine only
  answers with `share = true` under `[search]` in its `config.toml`. The hub writes nothing
  of it down.
- Router shows Remuda service health and proxy settings. Maintenance compares tool
  versions and finds installed packages across the machines.
- Activity shows ended jobs, resolved alerts, changes to agents and skep versions,
  and recent Remuda and skep logs. The menu moves to the side on wide screens.
- The page of a machine no longer stays empty when one folder holds two kinds of build output.

## 0.5.0 - 2026-12-26

- skep is now written in [Blood](https://github.com/anomalyco/blood) instead of Rust. The
  commands and the files are the same, and machines and hubs of both versions work
  together. The program is a third smaller, and `skep storage` is faster.
- On a Mac skep now needs macOS 15.
- Messages about wrong options are worded differently. The exit codes are the same.
- The overview explains the colours of the hexagons and how much RAM one stands for. Pointing
  at some shows what they are and their size.
- The filled part of a bar no longer sits above its track in Chromium browsers.

## 0.4.0 - 2026-12-25

- An agent started from inside a job, like a shell under `skep run`, ran the jobs of other
  machines without their sandbox and their limits. They now always have both.
- `skep run --on ... --bring .` replaced files in the `.git` folder of the project with those
  of the other machine. A `.git` file or folder is now never brought back.
- `skep search` shows `?` for a control character in the name of a folder or a session, so that
  it cannot change what the terminal shows.
- The page is now an app: every machine, the quotas, the models and the agent setups have
  their own view and address, and what is open or pointed at stays so while figures change.
  Building skep from source needs npm.
- The quotas on the page also show an account that has no figure, with the reason, like a
  login that expired. It was left out before.
- A disk keeps a tenth of its size free, and 20 GiB at most, instead of 20 GiB whatever its
  size. Small partitions no longer show as almost full, and accept jobs that fit. A `disk`
  set in `[keep_free]` applies as before.
- A secret in quotes that holds an escaped quote is hidden whole in search results and agent
  setups. What followed the escaped quote used to stay readable.
- A job sent just after the agent of the other machine restarted now runs. It used to end
  after a minute with "stopped answering".

## 0.3.0 - 2026-12-25

- `[search] exclude` leaves projects out of the search by the git server they use, like
  `git.example.com`, or by folder. Nothing said there is written to the index.
- `skep hub add --only-reports` adds a machine that somebody else controls. Its token can
  neither read about the others nor send them jobs.

## 0.2.0 - 2026-12-25

- `skep run --on <machine>` runs a job on another machine of the hub, with the project as
  it is here and the output as it comes. `--on any` picks one, `--bring` copies results
  back.
- A machine takes jobs only of the projects its owner names, and runs them in a sandbox
  without network by default.
- `skep drift` and the page show how the instructions, settings and skills of the coding
  agents differ between machines. `skep hub baseline` chooses the machine to compare with.
- `skep search` finds what was said to Claude Code and Codex on this machine, with secrets
  hidden. Work and personal projects can be kept apart.
- skep runs on Macs with Apple silicon, for local jobs and jobs from other machines. A
  job is killed when it goes over its RAM.
- `skep storage` finds build output, packages and merged worktrees that take disk space.
  The page shows them for each machine.
- `skep hub` collects what every machine reports and keeps 30 days of it. Machines
  link to it with `skep join` and report with `skep agent`.
- The hub serves a page that opens on what needs attention. It draws the RAM of each
  machine as a honeycomb and shows its jobs, disks, GPUs and highest use.
- The page shows the quotas of TokenGauge, the logins of Remuda and the models of
  Kiln, for the machines that have them.
- The hub sends what needs attention to `notify_url`, for ntfy. `skep hub notify` sends
  a test.
- The skill says where the `skep` program comes from.

## 0.1.0 - 2026-12-25

- `skep machine` reports free RAM, disk and GPU memory.
- `skep run` waits until a command fits, then runs it with that much RAM at most.
- Small jobs may start before a large one that waits, for its first 10 minutes.
- `skep sizes` shows how much RAM past jobs used and what to ask for. `skep run`
  says when a job asks for far too much, or for a size that got it killed.
- `skep run` refuses a command that does not exist before it waits.
- `skep run` also shares processor threads (`--cpus`) and disk (`--disk`), picks the
  GPU with the most room, and can run a job with nothing beside it (`--alone`).
- `skep reserve` keeps the machine, or part of it, for its owner for a set time.
  `skep release` gives it back.
- The amounts that always stay free can be set in `config.toml`.
- `skep machine` and waiting jobs name what holds the RAM outside skep.
- A waiting job names a loaded Kiln model that is in its way. With
  `unload_idle_after` set, skep unloads it once idle.
- `skep queue` lists the jobs that run and wait, with what each waits for.
- A skill tells coding agents to run heavy commands through skep.
- `skep fits` says whether a job fits above the reserve, and what is short.
- `skep --update` installs the newest release. Binaries are static, for Linux on
  x86_64 and arm64.
