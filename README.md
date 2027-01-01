<img src="icon.svg" alt="" width="96">

# skep

Several coding agents on one machine all start their builds at once, and the
machine runs out of memory. skep shares the machines you own between them.

A skep is a woven straw beehive.

**Status** Early. Today it queues jobs on one machine and holds them to the memory
they asked for. See the [roadmap](ROADMAP.md).

## Install

```sh
# On a Mac, take skep-macos-aarch64 instead.
curl -fsSL "https://github.com/Arzaroth/skep/releases/latest/download/skep-linux-$(uname -m)" \
  -o ~/.local/bin/skep
chmod +x ~/.local/bin/skep
```

`skep --update` replaces it with the newest release and `skep --check-update` only
looks.

## Use

```console
$ skep machine
CPU   16 threads
RAM   12 GiB free of 64 GiB
Disk  347 GiB free
GPU   8 GiB free of 16 GiB (NVIDIA GeForce RTX 4080 SUPER)

$ skep fits --ram 9G --vram 6G
RAM: wants 9 GiB, 12 GiB free, 4 GiB kept back

$ skep run --ram 9G --max-wait 30m -- cargo build
skep: waiting for 9 GiB of RAM (12 GiB left after the jobs before it, 4 GiB kept back)
skep: running with at most 9 GiB of RAM, a process that goes over it is killed

$ skep queue
48213    running   12m  cargo in /home/me/app: 3.1 GiB used of 9 GiB of RAM
48377    waiting    3m  npm in /home/me/site: needs 6 GiB of RAM (6.1 GiB left after the jobs before it, 4 GiB kept back)
```

A small job may start before a large one that waits. After 10 minutes the large
one holds its place, unless its memory is held by something other than a job.

`skep reserve --for 2h` keeps the machine for you: running jobs finish and the rest
waits. Add `--ram`, `--vram` or `--cpus` to keep only a part. `skep release` ends it
early.

A job that waits names what holds the RAM. If that is an idle model loaded by
[Kiln](https://github.com/Arzaroth/Kiln), it gives the command to unload it, or does so
itself when `unload_idle_after` is set in `~/.config/skep/config.toml`.

`skep sizes` shows how much RAM past commands used and what to ask for next time.
`run` also says so when a size is far off.

`run` keeps the command's output and exit code. It exits with 75 when
`--max-wait` runs out and 125 when it cannot run the command. `--vram` waits for
GPU memory but does not limit it. `--cpus` gives the command its own processor
threads, `--disk` waits for disk space and `--alone` runs it with no other job.

`fits` exits with 0 when the job fits, 1 when it does not and 2 on an error.
`queue` names the program of a job and never its arguments, which can hold
secrets. `machine`, `fits`, `queue`, `sizes` and `storage` take `--json`. Sizes are binary, so `8G` is 8 GiB.
`--path` picks the folder whose disk counts.

On Linux, `run` needs systemd 254 or newer, and NVIDIA cards are read through `nvidia-smi`.
Macs with Apple silicon and macOS 15 or newer work too, with [weaker limits](brain/features/mac.md#limits).

## Disk space

`skep storage` lists build output, packages and worktrees whose work was merged, with
their size and when they were last used. It deletes nothing.

```console
$ skep storage
 17.9 GiB  Merged worktree, used 12d ago: /home/me/repos/app.worktrees/fix/login
  9.8 GiB  Rust build output, used 16h ago: /home/me/repos/app
```

It looks in `~/repos`, `~/projects`, `~/src` and `~/code`. Set `look_in` and `at_least`
under `[storage]` in `~/.config/skep/config.toml` to change that.

## Several machines

One machine serves the hub, the others report to it. It keeps 30 days of figures and
shows them on a page that opens on what needs attention.

The large comb shows how the fleet divides its RAM. In the rows below, a cell
stands for the same amount of RAM on every machine. Use the arrow in **List**
or **Details** in **Grid** to see memory use, jobs and recent activity,
customise a badge or pin a favourite. Open **Symbol** to choose an illustration
for all browsers or use **Automatic** to follow the detected hardware.
Colours and favourites stay in this browser. Press `/` to search.

![Fleet capacity and five machines with their RAM, CPU history, jobs and T3 threads](.github/page.png)

```sh
skep hub password                      # on the hub, once
skep hub add tower                     # prints the token of that machine
skep hub serve --listen 10.0.0.2:7077  # an address on your private network
```

```sh
skep join http://10.0.0.2:7077         # on tower, asks for the token
skep agent                             # reports every 10 seconds
```

From a signed-in hub, **Machines → Add machine** creates a single-use command
valid for ten minutes. Open the dashboard at an address the new machine can
reach. Run the command on that machine as the intended user and confirm the
permissions there. The command downloads a setup script from your hub, so use
a trusted HTTPS endpoint. It installs a user service for Linux with systemd
(x86_64 or aarch64) or macOS with Apple silicon. Keep the command private.

**Report only** is the default. Choose **Trusted** to exchange jobs and optionally
allow remote actions. [Setup details](brain/features/hub.md#add-a-machine) cover
existing installations, package reporting and cleanup.

The hub speaks plain HTTP, so keep it on a private network or put a proxy with TLS in
front. Add a machine that somebody else controls with `--only-reports`: its token can
neither read about the others nor send them jobs.

The theme selector beside search remembers System, Light, Dark, Midnight, Dusk or Grove in this browser.

### Control a machine from the page

Update both skep programs. On each trusted machine that should take actions,
set `allow_actions = true` under `[hub]` in its `config.toml`. This lets the hub
and its signed-in owner make the changes below. The agent checks the setting
on each request. A report-only token cannot take actions.

- **Machines**. Open a machine to reserve all of it or a number of GiB of RAM,
  GiB of GPU memory and processor threads. Change or release a reservation there.
- **Jobs**. Cancel a waiting job or stop a running one, including its processes.
  Unsaved work may be lost. In Workers, pause new remote jobs or resume them.
- **Storage**. Also enable `allow_cleanup = true` under `[storage]` on the machine.
  After the next scan, choose **Clean up** to permanently delete one ignored
  output folder or a clean, merged worktree. Worktrunk keeps the branch and
  removes the whole worktree, including ignored files. See [cleanup](brain/features/storage.md#clean-up-from-the-page).
- **Tools → Models**. Load or unload a model through Kiln. Select the Strata
  model in Kiln first. Unloading can interrupt an active client.
- **Tools → Agents**. The baseline is the latest setup reported by one machine.
  Selecting it changes only the comparison. Open a difference to apply one
  supported preference to another machine. Inspect installed instructions, skills,
  hooks and settings by agent. Changes groups shared skill aliases. Choose an
  agent to inspect its links and independent installs. Git status uses the last
  fetched upstream.
- **Tools → Dotfiles**. Compare `~/dotfiles` branches, commits, dirty state and
  ahead/behind counts against each machine’s last fetch. With actions enabled,
  confirm **Update machine** or **Update all** to fetch and fast-forward each
  eligible checkout from its own upstream. Dirty and diverged checkouts are
  skipped. [Update rules](brain/features/hub.md#dotfiles) cover unavailable machines.
- **Tools → Versions**. Each confirmed upgrade shows the installed version and
  the available release. Hover, focus or tap the change to open release notes.
  **Read again** forces fresh checks. Choose **Update** for one tool,
  **Update machine** for a row or **Update all** for the fleet. Review each
  transition and its side effects, then keep the tab open during updates.
  Older agents and report-only machines show installed versions only.
- **Tools → Router**. Hover, focus or tap a service warning to see its cause
  and suggested remedy when known. Skep never runs diagnostic suggestions.

Review the machine and change before confirming. Watch progress in the row or at the bottom of the page, even after switching views. The next report shows the
result, usually within ten seconds or about a minute for tools and setups.

### Keep skep running

To keep either one running, save this as `~/.config/systemd/user/skep-agent.service`
and run `systemctl --user enable --now skep-agent`. For the hub, change the command.

```ini
[Unit]
Description=skep agent

[Service]
Environment=PATH=%h/.local/bin:/usr/local/bin:/usr/bin
ExecStart=%h/.local/bin/skep agent
Restart=always
RestartSec=10

[Install]
WantedBy=default.target
```

On machines that have them, skep also shows the quotas of
[TokenGauge](https://github.com/Arzaroth/tokengauge), the logins of
[Remuda](https://github.com/Arzaroth/remuda) and the models of
[Kiln](https://github.com/Arzaroth/Kiln).

**Usage → Quotas** graphs remaining quota, use and hourly drain over six hours
to eight days. Point to a graph or use its arrow keys to inspect readings.
Machines reporting the same verified TokenGauge account contribute to one
history. Fleet samples fill gaps when a machine loses contact with the hub.
Without an account match the graph stays on the reporting machine.
Dashed lines show TokenGauge forecasts when available.

**Router** checks Remuda on each machine. Enter the address of its Remuda page
to open the proxy controls there. **Versions** compares tool versions and
shows which installed packages differ between machines, or finds one by name or version. Select a machine in Packages to browse its list.

For a machine that only reports, update the hub and agent, then set
`share_packages = true` under `[hub]` in the agent’s `config.toml`. It sends installed
versions and up to 5,000 packages once an hour. **Read again** shows the last upload.
The machine keeps its report-only token.

Open **Activity** to see jobs that ended, alerts that cleared, changes to agents and
skep upgrades. Its **Logs** tab asks the machines for recent Remuda and skep messages.
The hub keeps events for 30 days. It only holds log replies in memory.

The hub can send what needs attention to your phone through [ntfy](https://ntfy.sh),
once it has lasted a minute. Set where in `~/.config/skep/config.toml` on the hub, then
try it with `skep hub notify`. Messages name your machines and projects, so use a topic
nobody can guess, or your own server.

```toml
[hub]
notify_url = "https://ntfy.example.com/skep"
page_url = "https://skep.example.com"
```

### Find what was said to an agent

```console
$ skep search parser "last row" --since 30d
4d ago, Claude Code in ~/repos/app, 3 matches
  you: Why does the [parser] drop the [last row]?
  claude --resume 0f3c
```

It searches Claude Code and Codex sessions on this machine, with secrets hidden. The first
search reads them all. To keep work and personal projects apart, name one side:

```toml
[search.apart]
work = ["~/work"]
```

To search every machine from the page of the hub, allow it on each of them:

```toml
[search]
share = true
```

To leave projects out of the index altogether, name their git server or a folder:

```toml
[search]
exclude = ["git.example.com", "~/clients"]
```

### Compare how agents are set up

In **Tools → Agents**, choose a machine and press **Set baseline**. This changes the
comparison on the hub and in `skep drift`. The agent files stay as they are.
You can also do it from the command line.

```console
$ skep hub baseline tower   # on the hub, once

$ skep drift --lines        # on another machine
compared with tower, read 2m ago
Claude Code
  CLAUDE.md differs
      - - Run heavy commands through skep.
  skills/release is missing here
```

Use **Accept difference** for a particular file revision, **Ignore here** for
future revisions, or select an agent to ignore the whole tool on one machine.
**Comparison rules** lists saved exclusions and lets you restrict skill families
to a platform. Uninstalled tools are skipped automatically.

**Copy task for agent** prepares the selected differences for an agent on that
machine. Register `skep` with arguments `["mcp"]` as a stdio server there.
Its read-only tools are `skep_drift`, `skep_machine` and `skep_router`.
See [agent setups](brain/features/setups.md) for platform labels, access and
redaction limits. The Router page shows Remuda mesh routes when available.

### Run a job on another machine

```sh
skep run --on tower --ram 8G --bring target/release/app -- cargo build --release
skep run --on any --ram 8G -- cargo test
skep run --on any --os linux --arch x86_64 --ram 8G -- cargo build
skep run --on any --platform any --ram 1G -- make lint
```

Even a named worker must match the sender’s operating system and CPU architecture.
Override either with `--os linux` or `--os macos` and `--arch x86_64` or
`--arch aarch64`. Use `--platform any` only for portable jobs. Update the hub
and workers before relying on platform matching.

For a long remote run, add `--detach` and keep the ID it prints. On the same
machine, `skep attach <id>` replays the output and waits for the exit code.
Use `skep cancel <id>` to stop it. Detached jobs exclude `--bring`, expire
after 24 hours and do not survive a hub restart. See [remote jobs](brain/features/remote.md).

The project goes along as it is, with uncommitted changes and without ignored files. The
output comes back as it is written, then the exit code. The machine keeps its own copy, so
the next build there is warm.

A machine takes no job until you name projects in its `~/.config/skep/config.toml`:

```toml
[jobs]
# require_ac = true  # take new remote jobs only on confirmed AC power
projects = ["github.com/me/*"]        # named after their `origin`
read = ["~/.cargo/bin", "~/.rustup"]  # tools the jobs may read
network = true                        # off unless set
```

For [automatic placement](brain/features/remote.md#automatic-placement), open
**Jobs → Workers → Placement** on the sender. Select trusted workers in priority
order or choose the most free RAM. List exact Git origins and noninteractive
tasks that can run in the sandbox without returning files. Ordinary CPU runs
that match can use a ready worker. GPU requests stay local. This starts off.
Use `--local` to keep one run here. Explicit `--on` takes precedence. After
upload begins, a failed remote job is never retried locally.

On **Jobs → Workers → Settings**, choose all locally allowed projects, a narrower
list of Git origins, or **None** to send jobs only. **Disable job sharing** blocks
new jobs in both directions, including while the machine is offline. The hub
remembers the settings until you change them. Reporting and local work continue.
Report-only machines already have sharing disabled.

Jobs run in a sandbox. They do not see your files, keys, services or other processes, but
with `network` they reach everything that machine reaches. This needs `bubblewrap` on the
machine that runs the job.

## Coding agents

The [skep skill](skills/skep/SKILL.md) tells them which commands to run through
skep, how to choose a size and what to do when a job waits or is killed.

```sh
npx skills add Arzaroth/skep -s skep -g
```

## Develop

`mise install`, then `mise run check` and `mise x -- .repo/test`. Read
[AGENTS.md](AGENTS.md) before changing anything. To work on the page with live reload, run
`npm run dev` in `web/` with `SKEP_HUB` set to the address of a hub.

[MIT](LICENSE). The page uses Red Hat Text under the
[SIL Open Font License](web/public/red-hat-text-license.txt).
