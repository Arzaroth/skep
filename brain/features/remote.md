# Jobs on other machines

`skep run --on <machine> --ram 8G -- <command>` runs the command on another machine of
the [hub](hub.md) as if it ran here: same project, same folder, its output as it comes
and its exit code. `--on any` lets the hub choose. `--bring <path>` copies a file or
folder back when the command ends, also when it failed. Input is not passed on.

## Automatic placement

Ordinary runs default to local. In **Jobs → Workers → Placement** on the
**sending** machine, enable automatic CPU jobs. Add trusted workers and put
them in order, or choose **Most free RAM** to balance among them. Add exact
Git origins without credentials or a final `.git`, one per line. Case matters.
Enter the complete words after `--` for each approved task. Every task applies
to every listed project, including its subfolders and worktrees. Extra arguments
do not match. The lists are saved on the hub. Never put secrets in them.

Only approve noninteractive builds and tests that can run in the
[worker sandbox](#what-a-job-can-reach). Verify the toolchain and dependencies
on each worker with an explicit run first. Git history, new files and edits
travel with the job. Ignored files, environment, input and access to local
services do not travel. Output and the exit code come back. Generated files
stay on the worker. Use `--local` for local artifacts or `--on` with `--bring`
to request files. Both explicit placement options bypass the rule.

A positive VRAM or disk request, `--path`, `--alone`, redirected input other
than the null device, nested jobs and worker sandboxes stay local. Task words
can use ASCII letters, digits and `._-:`. Paths, empty words, shell expressions
and a single dash cannot match. A linked sender asks for its own rule with a
two-second timeout before preparing a snapshot. An old or unreachable hub,
a project that cannot be sent or a lack of ready workers leaves the job local.

The hub rechecks the rule at admission, excludes the sender and applies the
[ordinary restrictions](#which-machine). A worker must fit the job now and
have no active reservation, queue entries or pending assignments. Its local
queue still has the final say. Once code upload starts, any error is returned
to the caller. There is no local retry, even after a lost response. Automatic
jobs are offered only once to prevent duplicate execution.

## Which machine

Both named workers and `--on any` default to the sender’s OS and CPU architecture.
Use `--os linux` or `--os macos` and `--arch aarch64` or `--arch x86_64` to
choose a different target. An omitted dimension still matches the sender.
`--platform any` clears both checks and cannot be combined with either flag.
These options require `--on`. Matching does not check libraries, toolchains or CPU features.

Upgrade the hub and agents first. A constrained job skips workers without a
platform report. Its sender requires the hub to confirm the check before upload.
The worker checks again before taking the job. Older senders and explicitly
portable jobs have no platform constraint.

The hub looks at the last report of each machine. It drops those that do not take jobs
of this project, stopped reporting, or could never fit the job, and says why when none is
left. Among the others it prefers one that has room now and no waiting job, then the one
with the most free RAM. The [queue](run.md) of that machine still decides when the job
starts.

Under **Jobs → Workers → Settings**, limit incoming projects on the hub or choose
**None** to allow only outgoing jobs. A list is matched against the project’s Git
origin, ignoring case. A trailing `*` matches a prefix. Both the hub list and the
machine’s current list must match. **Disable job sharing** blocks new submissions
from the machine and excludes it from all new assignments. The hub keeps the
previous list for when sharing resumes. Job admission checks the requested
project against each list separately. These controls need a dashboard session
and work offline. Report-only machines cannot exchange jobs.

The Workers section pauses or resumes a worker without changing its project
list. The agent remembers the pause in `paused.json` in its state folder. The
hub excludes paused workers and the agent checks again after a pending poll.
Accepted work and local jobs continue.

## The project

Only a git project with a remote named `origin` can be sent. The address of `origin`
without its login names the project, such as `github.com/Arzaroth/skep`.

The sender makes a commit of the folder as it is, with changed and new files and without
ignored ones, and leaves its own index and branches alone. No branch
points to that commit, so git removes it later. Only the history the worker
lacks is sent. The worker keeps one checkout per project, so ignored files such as
`target` and `node_modules` stay for the next job, and unchanged files keep their dates.
In it, `HEAD` is the commit of the sender and its changes show as uncommitted. Jobs of one
project take turns on a machine. Submodules and Git LFS files are not sent.

## What a machine takes

A machine takes no job until its `config.toml` names projects:

```toml
[jobs]
require_ac = true
projects = ["github.com/Arzaroth/*"]
read = ["~/.cargo/bin", "~/.rustup"]
network = true
ram = "16G"
cpus = 8
```

With optional `require_ac = true`, the hub skips a worker on battery or without
confirmed AC. The worker checks power again before handing a job to its queue.
Unplugging does not interrupt work already queued or running.

The worker checks these itself and does not rely on the hub.

## What a job can reach

A job runs through `skep run`, so its RAM and processor threads are limited in the same
way, even when the agent itself was started by a job. Bubblewrap hides the rest of the machine, and a Mac uses
[its own sandbox](mac.md#jobs-from-other-machines):

- It sees `/usr` and `/etc`, the folders in `read`, its checkout, and a home folder of its
  own that is kept between the jobs of a project. Only the last two can be written, and
  the `.git` folder of the checkout cannot.
- It has no network, unless `network` is set. With it, the job reaches everything this
  machine reaches, its local services included.
- It sees only its own processes and no variable of the agent but `PATH`, `HOME`, the user
  and the language. The user's services and keys are out of reach.
- It gets the GPUs only when it asks for `--vram`.
- It is stopped when the disk falls below what the machine [keeps free](fits.md) on it.

## The results

They are unpacked beside the project and moved in, file by file, so what is already in a
folder stays unless it has the same name. Nothing is written through a link, since a worker
could plant one that leads out of the project. A `.git` file or folder never comes back,
so `--bring .` leaves the history, index and settings of the sender alone.

## Disconnecting on purpose

With `--on`, add `--detach` to print the job ID after upload and return.
Only one upload can write the job’s code at a time. An upload that expires before the hub accepts it returns an error.
From the submitting machine, `skep attach <id>` replays output from the start,
follows the same execution and returns its exit code. Interrupting attach leaves
the job available. Finishing attach requests cleanup. `skep cancel <id>` discards
the output and stops the job on the next worker contact. Detached jobs cannot
use `--bring`. The hub must support detaching and keeps the job for at most
24 hours from upload, even across repeated reads. A hub restart loses the job.

## When something goes away

For explicit placement, a machine that took a job and gives no sign of it for ten seconds is offered it again, since
its agent may have restarted in between.

The hub drops an ordinary job a minute after its sender or its worker went silent, and the worker then
stops the command. A hub that starts again has forgotten its jobs. The code, the output
and the results stay on the hub only until the sender has them.

| Request | From | Answer |
|---|---|---|
| `POST /api/jobs` | sender | the machine chosen and the commits it knows |
| `POST`, `GET /api/jobs/<id>/code` | sender, worker | a git pack |
| `GET /api/work` | worker | the next job, after 20 seconds at most |
| `POST`, `GET /api/jobs/<id>/log` | worker, sender | the output, then the exit code |
| `POST`, `GET /api/jobs/<id>/files` | worker, sender | the results |
| `POST /api/jobs/<id>/cancel` | sender | cancels a detached job |
| `POST /api/jobs/<id>/stop` | sender | forgets the job |

Each needs the token of a machine, and a job is open to its two machines only.

## Sources

- [Automatic placement](../decisions/DEC-20261229-d15972-automatic-placement.md)
- [src/placement.blood](../../src/placement.blood) `Placement`, [src/remote.blood](../../src/remote.blood) `automatic`

- [Worker platforms and sharing](../decisions/DEC-20261229-724a89-worker-platforms.md)
- [src/orders.blood](../../src/orders.blood) `Platform`, [src/hub.blood](../../src/hub.blood) `dispatch`
- [src/hub_jobs_checks.blood](../../src/hub_jobs_checks.blood)

- [src/remote.blood](../../src/remote.blood) `send`
- [src/project.blood](../../src/project.blood) `snapshot`, `pack`, `unpack`, `identity`
- [src/hub_jobs.blood](../../src/hub_jobs.blood) `Jobs`, `choose`
- [src/worker.blood](../../src/worker.blood) `keep_working`, `takes`
- [src/sandbox.blood](../../src/sandbox.blood) `Sandbox`
- [src/remote_checks.blood](../../src/remote_checks.blood)
- [.repo/remote-job](../../.repo/remote-job), real jobs in a real sandbox
