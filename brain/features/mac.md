# On a Mac

A Mac queues, reports and takes jobs like a Linux machine. It has no systemd, control
groups or bubblewrap, so skep reads and limits it in other ways.

## What it reads

The agent reads power source and charge from `pmset -g batt` and uptime from
`kern.boottime`. Missing power information cannot satisfy `jobs.require_ac`.

| Subject | On Linux | On a Mac |
|---|---|---|
| Device illustration | virtualization, board model and chassis type | `hw.model` and the internal battery in `pmset -g batt` |
| Free RAM | `MemAvailable` | free, purgeable and file-backed pages of `vm_stat` |
| Processes | `/proc` | `ps`, read once each time the queue is |
| Processor use | `/proc/stat` | the recent use `ps` gives each process, added up |
| Disks | mounts | `df`, with the volumes of one APFS container as one disk |
| What holds the RAM | control groups | processes, added up by application |

The device illustration is optional. If the agent cannot identify the model,
the [hub](hub.md) can still show a chosen symbol. The model stays on the Mac.

The tools are taken from the folders of the system and never from `PATH`. One that fails
is an error, so jobs that run are never forgotten because `ps` did not answer.

The queue is in `$XDG_STATE_HOME/skep/run`, because `TMPDIR` can differ between two
shells and would give each its own queue.

A Mac has no GPU memory of its own, so `--vram` never fits there. Ask for RAM instead.

Storage cleanup checks every mount listed by `mount`, including network
shares. A partial or unreadable list blocks deletion.

## Limits

The watcher adds up the memory of the command and all it started, five times a second.
When that goes over the RAM asked for, it kills all of them, and `skep run` ends with
137. A job whose memory cannot be read for ten seconds is killed too.

This is weaker than the [limit on Linux](run.md#limits):

- A job can go over for a fraction of a second.
- Memory the system has compressed is not counted.
- `--cpus` keeps a share in the queue, but the job is not pinned and sees every thread.
- A process that lets go of its parent before the watcher saw it is not counted.

## Jobs from other machines

`sandbox-exec` holds them, with the same rules as [on Linux](remote.md#what-a-job-can-reach)
except that:

- The checkout and the home folder stay where they are on the disk. `HOME` and `TMPDIR`
  point into the second, with links to the folders in `read` that are below the real home.
- `/opt`, the command line tools and Xcode can be read too.
- With `network = true`, the `curl` of macOS only knows the certificates in
  `/etc/ssl/cert.pem`, not those of the keychain. It refuses the few sites that need more.
- Names, sizes and dates of files outside can be seen, but not what is in files or folders.
- What a job leaves running is killed when its command ends.

Apple marks `sandbox-exec` as deprecated, but still ships it.

## Sources

- [src/device.blood](../../src/device.blood) `detect`
- [src/mac.blood](../../src/mac.blood) `Tree`, `memory`, `mounts`
- [src/enter.blood](../../src/enter.blood) `follow_tree`
- [src/sandbox.blood](../../src/sandbox.blood) `MAC_RULES`
- [src/mac_checks.blood](../../src/mac_checks.blood)
- [.repo/mac-job](../../.repo/mac-job), run on a Mac by CI
