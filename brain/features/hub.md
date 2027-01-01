# Hub

`skep hub serve` collects what the machines report. It listens on
`127.0.0.1:7077` unless `--listen` says otherwise. Put it on a private network, or
behind a proxy that adds TLS.

The hub expires [detached jobs](remote.md#disconnecting-on-purpose) even when no machines are polling.

The machine page shows power source, charge, uptime and battery and NVIDIA GPU
watts when reported. AC requirements affect only incoming jobs. Controls
remain available with a fresh report. Stale workers show the report age first. Neither wattage measures the entire computer. Linux uses
[power supplies](../../src/power.blood) and omits combined figures for multiple batteries.

## Job placement

**Jobs → Workers → Placement** controls [automatic placement](remote.md#automatic-placement)
from each trusted sender. The dashboard reads settings with the machine state.
Saving requires a session, `X-Skep-Action: placement` and the previous settings
at `POST /api/placement`. The hub stores rules with the machine registrations.
Removing a sender or a preferred worker clears every rule that names it.
The hub rejects saves from dialogs opened before a removal. Reopen the dialog to select a replacement. Disabling sharing suspends placement.
A trusted machine can read its own rule at `GET /api/jobs/placement` and request
placement with `POST /api/jobs/automatic`. Reports and activity omit task arguments.

## Machines

`skep hub add <name>` prints a token once. On that machine, `skep join <url>` asks
for it, sends a first report and keeps the token in `$XDG_STATE_HOME/skep/link.json`,
readable by its owner only. `skep agent` then reports every 10 seconds. It
connects out and opens no port. When the hub is down, the agent keeps trying and the
queue of the machine works as before.

The machine details and Workers table show the reported OS and CPU architecture.
Older agents show an unknown platform. [Remote jobs](remote.md#which-machine)
check both values unless the sender opts out.

A report holds the readings of `skep machine`, the disks of 8 GiB or more, what
holds the RAM, the reservation, the queue, and the jobs that ended in the last 24
hours. It never holds the arguments of a job. Once a
minute it also reads Remuda, TokenGauge and Kiln, and keeps only the fields the page
needs, so no email address or token leaves the machine. The models Strata has on the disk
but does not run come from [a slower question](../decisions/DEC-20261226-5a33da-strata-models.md)
that is asked once an hour. Every six hours it looks for
[folders worth cleaning](storage.md). It also says which
projects the machine takes jobs of. How its [agents are set up](setups.md) is sent apart,
when it changes. A machine that cannot be read
reports why instead.

A token made with `skep hub add <name> --only-reports` suits a machine that others
control. It sends reports and its own setup. The hub refuses it the comparison with the
baseline and all jobs, to send or to take. Its figures are only as honest as its owner.

## Add a machine

On **Machines**, choose **Add machine**, name the machine and select the system
and access level. **Report only** can opt into package reporting. **Trusted** can
opt into actions and, separately, permanent cleanup. The installer asks the local
user to confirm each additional permission.

The hub issues a random code valid for ten minutes. It stores a digest alongside
the name and access level. A new code for that name replaces the previous one.
Changing the hub password invalidates all invitations. Redeeming a code consumes
it and creates the machine under the same lock. The installer passes the returned
token to `skep join` on standard input. The first report appears on Machines
before service installation finishes. Check the terminal for service status.

Use the hub’s reachable HTTPS address. The command contains a temporary secret
and runs a script from the hub. On plain HTTP the script and credentials can be
intercepted, so HTTP dashboards show manual instructions instead. Run the command as the user who will run Skep. It uses an existing
`~/.local/bin/skep` or verifies the release download against SHA256SUMS.
Linux uses a systemd user unit and macOS uses a LaunchAgent on Apple silicon.
Use the manual instructions for custom XDG directories. The installer keeps
existing links, service files and configuration. Configure extra permissions
manually when a config already exists. Releases through 0.6.0 support basic
pairing only. If enrollment has succeeded but joining fails, the terminal shows
where the private recovery token is saved.

## Page

The [fleet summary](../decisions/DEC-20270101-77e9bf-skep-design.md) shows
how much RAM is free for jobs across machines with recent, readable reports.
The large comb divides that physical RAM into 64 proportional cells. Honey
shows what jobs use, outlined honey shows outstanding promises, and the
remaining cells show other use and reserves, or free space. If job readings
overlap, the illustration caps them at each machine’s physical use.
Select **Fleet RAM by share** to read the four amounts. If a machine lacks a
usable total or reports more free RAM than its total, the breakdown says it
is unavailable. The comparison and queue stay visible.
The rows below use a common number of bytes per cell.

Open the arrow in **List** or **Details** in **Grid** to inspect other memory
use, jobs, reservations and recent activity. Open **Symbol** to choose an
[illustration or emblem](../decisions/DEC-20270101-87beba-device-icons.md)
for this machine across browsers. **Automatic** clears the hub choice.
The agent checks hardware once at startup and includes only the device
category in each report. If detection fails or an older agent has no category,
the browser uses its saved symbol or assigns one based on the machine name.
Earlier local symbols are never uploaded.

VM / VPS covers virtual machines regardless of who hosts them. Choose NAS
or GPU workstation yourself when you want to show how a machine is used.
The signed-in owner changes the symbol with `POST /api/symbol` and
`X-Skep-Action: symbol`. The hub rejects stale edits and forgets the choice
when the machine is removed. A new report cannot overwrite the choice.

Choose a colour or mark a machine as a favourite to place it first. These
preferences, roles and groups stay in this browser. Saved choices survive
logout and are shared by users of that browser profile.
If storage is full, the page keeps edits in memory until a later edit saves them or you leave.

On phones the bottom bar opens Overview, Machines, Jobs and More.
Search is also in the header. Press `/` outside a field to focus it.

The page is a Svelte app, built into the binary. The bar at the top holds
[six groups](../decisions/DEC-20261226-86a5db-page-menu.md) and the search field. Machines,
Usage and Tools hold several pages, shown as tabs. Each view has its own address:

| Address | Shows |
|---|---|
| `/` | the RAM that is free for jobs, every machine side by side, what needs a look, the jobs, the quotas and the load. on small screens `/machines` shows the comparison separately |
| `/machines/<name>` | one machine: memory, processor, disks, load, jobs and what is worth cleaning |
| `/jobs` | workers by availability and the projects they take, the jobs of all machines, what they asked for and use, why some wait, and those that ended in the last 30 days |
| `/storage` | the space used by each machine, its disks by fullness, space above reserve or name, and what is worth cleaning |
| `/tokens` | tokens and their cost by day or month, split by model, machine and account |
| `/quotas` | each quota with its forecast, and how full it was over the last 8 days |
| `/models` | the local models of all machines |
| `/router` | Remuda service health, active logins and proxy settings |
| `/dotfiles` | branch, commit, local changes and upstream position of each machine’s `~/dotfiles` |
| `/maintenance` | shown as **Versions**: version differences and searchable installed packages on each machine |
| `/activity` | ended jobs, resolved alerts, setup and version changes, hub starts and recent logs |
| `/search` | what was said to the agents of every machine that [shares it](search.md) |
| `/agents` | the [agent setups](setups.md) of all machines. `/setups` opens it too |

The theme control beside search follows the system by default. Light, Dark,
Midnight, Dusk and Grove override it for this browser. Quotas explains when TokenGauge
has no readings, even if Remuda already knows the accounts. Quotas plots
remaining or used capacity and hourly drain. The newest provider reading
supplies the current figure and forecast. Select 6 hours, 24 hours, 3 days or 8 days.

The agent checks the active provider and update time in TokenGauge's
`tokengauge-usage.json` under `$XDG_STATE_HOME/tokengauge` (by default
`~/.local/state/tokengauge`). It uses the matching account's current and
closed samples from `tokengauge-window-fleet.json`, falling back to
`tokengauge-window-history.json` if the fleet file is unavailable.
The agent sends a hashed profile and numeric samples. The raw account
digest and credential stay on the machine.

[Quota history](../decisions/DEC-20261229-df7ce2-fleet-quota-history.md)
combines samples from machines reporting the same profile and window.
The hub's own tagged readings keep short sessions visible after a reset.
TokenGauge records both ends of a flat stretch within a single window.
Untagged readings, including those from older agents, stay machine-specific
and appear only when the current reading has no verified profile.

The dashed line uses TokenGauge’s forecast. Drain excludes resets and gaps
longer than two hours. Remuda identifies active logins separately.

Each machine has a colour and a sign, always shown with its name. The mark on a
disk is the point where the space to keep starts, and on a quota where an even pace would be.
A machine that cannot be read is left out of the totals and named. When none can be read,
the page says so.

The RAM of a machine is a [honeycomb](../decisions/DEC-20261226-1bd279-page-comb.md). A cell is 1 GiB, or a larger power of two when the
largest machine would need more than 96 cells, and the same on all machines. Cells fill from
the left by jobs, then by what else holds memory. Outlined cells were asked for by jobs but
not used yet, or stay free. Jobs are drawn in the same cells. Pointing at a job shows its
cells, and pointing at cells shows their job. Under the machines, `/` explains the
colours. The gaps between cells belong to the
nearest cell, so moving across the honeycomb keeps the details visible. The page reads the hub every
5 seconds while it is visible and marks a machine whose figures are over a minute old as silent.

Figures and machine names need a session, which lasts 30 days. Setting the
password again ends them all. After five wrong passwords in a row the next try has
to wait, up to five minutes. The page hides everything at a log out, and says when the
hub did not confirm it, because the session may then still be open.

| Request | Answer |
|---|---|
| `POST /api/sharing` | saves job sharing settings after checking the session, confirmation header and previous value |
| `POST /api/inventory` | takes an inventory with a report-only token |
| `POST /api/invite` | creates a setup code for a signed-in owner with the invite confirmation header |
| `POST /api/enroll` | exchanges the single-use code for a machine token |
| `POST /api/baseline` | sets the comparison baseline for a logged-in owner and returns the new comparison |
| `POST /api/report` | takes a report, with the token of the machine |
| `POST /api/login`, `POST /api/logout` | starts and ends a session |
| `POST`, `GET /api/ask` | asks all machines, and tells what they answered so far |
| `GET`, `POST /api/asked` | gives a machine the next question, and takes its answer |
| `/api/jobs`, `/api/work` | carry [jobs to other machines](remote.md) |
| `GET /api/state` | the last report of each machine, its peak in the last hour, and what needs attention |
| `GET /api/history?machine=&hours=` | the peaks of a machine over time |
| `GET /api/ended?before=&since=&machine=&killed=1` | [ended jobs](../decisions/DEC-20261226-c2d477-ended-jobs.md) with their figures, 100 at a time from the newest or all since a time, and `next` to read on |
| `GET /api/activity?days=` | the newest 500 events in the last 1 to 30 days, and how many were left out |
| `GET /api/usage?days=` | the token use each machine reported, and how full the quotas were |
| `POST`, `GET /api/setup` | takes the [setup](setups.md) of a machine, tells it how it differs |
| `POST /api/drift-rule` | signed-in owner adds or removes a comparison rule with the drift-rule confirmation header |
| `GET /api/setups` | how every machine differs |

## Comparing machines

Set a role or group under **Details**. These names follow the same browser
preferences as colours and favourites. Groups can fold away. **All**, **Ready workers**,
**Busy** and **Silent** show counts for the whole fleet. The search and filter
button opens the other statuses, grouping, sorting and **Reset**. Search matches
names, roles, groups and platforms. Status and platform filters narrow the
comparison. **Idle** follows machine status. **Ready worker** applies the
stricter checks for taking remote jobs, excluding paused and local-only machines.
The header, alerts and queue still cover the whole fleet.
The group totals cover just the matching machines with readable, recent reports.

Choose a heading in List to sort, then choose it again to reverse the order.
Use the filter menu on narrower screens and in Grid. RAM sorts by total size, Jobs by
queue size including running jobs, and GPU memory and System disk by free space.
Old and missing figures come last. Favourites come first until you choose a sort.
The small processor graphs use the interval selected under **Load**, from 0 to
100 percent. Both the line and shading break where no reading was available.
Press `/` outside a field or dialog to focus conversation search.

The header uses the same ready workers as **Jobs**. The largest RAM figure
for one job is the most any ready worker can offer after its reserve, promises
and per-job limit. Project, platform and other requirements still apply.

## Optional readings

On Linux the agent reads the hottest first CPU sensor across coretemp,
k10temp and zenpower devices, and the hottest NVIDIA card if every card
reports its temperature. Network type describes the default IPv4 route on
Linux or the default interface on macOS. A virtual interface can be unknown.
The previous report time includes the HTTP request and the hub's response.
It is absent on first contact and after a failed request.

T3 counts come from a read-only query on the local T3 Code v2 database
at `~/.t3/userdata/statev2.sqlite`. Each unarchived, undeleted thread counts
once. A waiting run or pending request takes precedence over queued, preparing,
starting and running work. These are stored states, which may outlive the T3
server. Only the two counts travel. They are separate from skep jobs.
A missing, busy or incompatible database gives no counts. **Details** shows
unavailable readings. None of these readings affects job placement.

## Actions

Confirming returns to the row. The page tracks one pending action per machine,
shows the elapsed time and keeps a cleanup row visible until the answer arrives.
Switching views keeps the request in progress. Logging out or reloading stops
the browser tracking it. It does not cancel the action. A confirmation may
arrive before the updated machine reading.

[Storage cleanup](storage.md#clean-up-from-the-page) also requires the machine owner to enable deletion.

A signed-in owner confirms one change with `POST /api/action` and
`X-Skep-Action: control`. The hub asks only the selected machine, using its
latest report. A report over 45 seconds old, a report-only token or a failed
reading cannot enable a change. The agent checks `[hub] allow_actions` locally.
It is off by default. An unclaimed request expires after 30 seconds. A claimed
request can take up to three minutes. The browser reads the reply from
`GET /api/ask` and never retries a write. Closing the dialog leaves it running.

[Actions](../../src/actions.blood) use the local reservation, queue and worker.
For Models, the agent checks the current ID and state in Kiln before asking
it to load or unload. A Strata model seen only on disk needs selection in Kiln.

## Activity

The hub keeps [events](../decisions/DEC-20261226-f74c2e-activity.md) in daily files under
`events/` for 30 days. Filter by machine or kind, including jobs killed for memory.
An alert appears when it ends if it lasted at least a minute. A machine that falls silent
keeps its earlier alerts until it reports again. If an event cannot be saved, the hub
logs the failure and continues accepting reports and setups and showing live alerts.

Opening Logs asks agents for up to 100 lines each from Remuda and, on Linux, the
skep journal. Each agent filters secrets and email addresses. Machines that only report
are excluded. The hub holds replies in memory for up to five minutes. Logging out clears
the page, including replies still on the way.

## Dotfiles

**Tools → Dotfiles** asks each agent for its local Git status when opened and on
**Read again**. It shows the branch, short commit ID (hover for the full ID),
working tree and ahead/behind counts against the last fetched upstream. Dirty
includes staged, unstaged and untracked files. Filenames, file contents, remote
URLs and command output stay on the machine. A missing checkout, unreadable
status or unavailable machine appears in its own row. Report-only machines
cannot answer this question.

With [actions enabled](#actions), **Update machine** or **Update all** lists the
eligible machines, commits and branches for confirmation. Each machine follows
its own configured remote branch. A clean checkout matching the last fetch may
still have changes to fetch. Dirty or diverged checkouts, detached
heads and branches without a known upstream cannot update. The agent checks the branch, upstream,
commit and working tree again before and after fetching. Only a fast-forward is
allowed. It leaves local commits intact and refuses to overwrite ignored files.
No installation script runs. Keep the tab open for queued machines. The page
reads status again after the batch, including failures.

See the [dotfiles decision](../decisions/DEC-20261229-b3bcb6-dotfiles.md).

## Router and Versions

Both pages [ask the machines](../decisions/DEC-20261226-11675a-operations.md) on opening
and on **Read again**. A silent machine or failed check is labelled. Router shows the
Remuda service check separately from the proxy settings. Optional console shortcuts are
stored per machine in browser storage. A loopback link opens the browser's
machine. Remuda requires local access to administer peers.

For a running service the agent asks Remuda 0.60's loopback console for its
mesh using the private runtime URL and a three-second timeout. The hub receives
the ordered destination names, fallback conditions, incoming grant count and
each peer's name, latency, providers, formats and streaming capability.
Keys, URLs, raw errors and logs stay local. Missing readings remain unknown.
The active logins show local state and cannot identify the account used for
a forwarded request.

Provider marks identify known services across quota, usage, login, search and
setup views. History draws on entry and compatible lines and bars transition
on refresh unless reduced motion is requested. Job actions keep a single line.

Hover, focus or tap a service badge for [diagnostic details](../decisions/DEC-20261229-9f624c-router-diagnostics.md).
The agent recognizes selected causes and remedies in Remuda’s `serve` check,
including running and installed versions. Only the known categories and numeric
versions travel. Unknown details remain unavailable. Suggestions are text only.

Versions compares installed skep, Remuda, TokenGauge, Kiln, TailGauge and Veil.
Machines can match and still need upgrades. An arrow shows a newer release.
Hover, focus or tap the change for its release link. **Read again** bypasses
the [release cache](../decisions/DEC-20261229-5a1c2b-release-previews.md).
Agents run each installed tool’s `--check-update` with six seconds per check
and force a live check for TailGauge. They cache results by installed version
in `$XDG_STATE_HOME/skep/releases.json` for 15 minutes, retrying failures after
a minute. Older agents and hourly inventories supply installed versions only.
Failed, unsupported, stale, unknown and separately managed results allow no action.

With controls enabled, **Update** selects one tool, **Update machine** selects
eligible upgrades in one row and **Update all** groups eligible rows. Review
each transition. Veil restarts the shell, Kiln updates its installed widget,
TailGauge and TokenGauge refresh installed frontends and Remuda syncs its
services. TokenGauge may restart its daemon. Restart running skep services
separately. Each queued upgrade carries the check time. The page and hub reject
expired checks. The agent requires the same fresh, saved preview, checks
permissions and rechecks both versions. Only one upgrade can run per agent state
folder at a time. For skep it downloads the exact approved
version and verifies the checksum. Other tools select their latest release with
`--update` under a 150 second timeout. If the result differs, verification fails
and that machine’s queue stops. The page reads versions after confirmed updates.

The page starts up to four queues per batch. Each sends one request at a time,
checks availability before continuing and stops on failure. Switching views keeps
progress visible. Closing the tab or logging out drops unsent requests. A running
updater can still finish.

For system packages the agent checks pacman,
dpkg-query, rpm and Homebrew in order. The first installed one supplies the list.
A machine sends its first 5,000 packages. The page lists those whose versions differ between
machines that share a package manager, and finds any other by name or version.
Choose one machine in Packages to browse its list, even if it is the only one with that
package manager. The page never updates packages.

An agent that only reports can send the same inventory separately. On that machine set
`share_packages = true` under `[hub]` in `config.toml`. The agent sends it on its next
minute check and then hourly. `skep agent --once` sends it immediately. Versions shows
when the hub received it. The hub uses it for two hours at most, while the machine
still reports. Restarting the hub or replacing the token leaves it waiting for the
next upload. A failed read replaces the previous list with the error.

Jobs shows a worker as unavailable after 45 seconds without a report, the same limit
as for sending it a job. A machine that only reports counts as local only. An idle
worker with free RAM and no reservation is ready. A busy one may still fit a job.

**Jobs → Workers → Settings** can narrow the reported project list, stop all
incoming jobs, or disable new jobs in both directions. The hub stores the rule
by machine name in `sharing.json` in its state folder. The dashboard can change
this rule while the agent is unavailable, even without remote actions enabled.
It cannot grant local permissions or change a report-only token. Pause and
resume are separate actions on the worker. Existing jobs can finish. Changes in
worker availability leave the editor open with unsaved edits intact.

## What needs attention

- A machine that was silent for two minutes, or cannot be read. A silent one shows
  nothing else, because its figures are old.
- RAM or a disk below its [reserve](fits.md), which each machine reports for each disk.
- A job that waited half an hour, or was killed and did not succeed since.
- A tool that fails, or a quota that is used up.

Quota alerts use the newest reading per account. A missing window, an old reading
(over two minutes), or a stale TokenGauge row cannot start or resolve an alert.
Only a reading newer than the last full reading can resolve a quota alert.
For alerts stored without a reading time the hub uses their start time.
The page keeps old figures marked as old.

With `notify_url` set under `[hub]` in `config.toml`, each of them is sent once it has
lasted a minute, and only once. `page_url` links to Storage, Jobs, Quotas or the affected machine. A failed attempt is
repeated every 10 seconds and printed once.

## Files

`$XDG_STATE_HOME/skep/hub` holds `secrets.json` (hashes of the password, the
tokens and the sessions), `seen.json` (last reports, to start again with),
`attention.json` (what was notified), `setups.json` (agent setups), and one file per day of
samples and one of [quotas](../decisions/DEC-20261225-961463-quota-history.md), deleted
after 30 days.

## Sources

- [Device detection](../../src/device.blood) and the [symbol picker](../../web/src/parts/SymbolPicker.svelte)
- [Machine readings](../../src/vitals.blood), [report tests](../../src/agent_checks.blood),
  [comparison](../../web/src/lib/comparison.ts) and [machine list](../../web/src/views/Machines.svelte)

- [Sharing settings](../../web/src/parts/SharingSettings.svelte) and [Workers](../../web/src/parts/Workers.svelte)
- [Dispatch tests](../../src/hub_jobs_checks.blood)

- [Dotfiles](../../src/dotfiles.blood), [Git checks](../../src/dotfiles_checks.blood) and [page tests](../../web/tests.test.ts)
- [src/inspect.blood](../../src/inspect.blood), [release checks](../../src/releases.blood), [action tests](../../src/asked_checks.blood)
- [web/src/views/Inspection.svelte](../../web/src/views/Inspection.svelte)
- [src/events.blood](../../src/events.blood)
- [src/log.blood](../../src/log.blood)
- [web/src/views/Activity.svelte](../../web/src/views/Activity.svelte), [src/activity_checks.blood](../../src/activity_checks.blood)
- [src/hub.blood](../../src/hub.blood) `Hub`, `serve`
- [src/auth.blood](../../src/auth.blood) `log_in`
- [src/history.blood](../../src/history.blood) `Sample`, `peaks`
- [src/limits.blood](../../src/limits.blood) `Limit`, `changed`
- [src/attention.blood](../../src/attention.blood) `alerts`, `send`
- [web/src/App.svelte](../../web/src/App.svelte)
- [web/src/lib/hub.svelte.ts](../../web/src/lib/hub.svelte.ts) `hub`
- [web/src/lib/route.ts](../../web/src/lib/route.ts) `SECTIONS`
- [web/src/lib/comb.ts](../../web/src/lib/comb.ts) `parts`, `share`, `places`
- [.repo/page](../../.repo/page), which builds the page
- [src/agent.blood](../../src/agent.blood) `join`, `keep_reporting`
- [src/tools.blood](../../src/tools.blood) `ask`
- [src/report.blood](../../src/report.blood) `report`
- [src/hub_checks.blood](../../src/hub_checks.blood)
