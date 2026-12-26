# Roadmap

The agreed backlog, in delivery order, with the decisions taken on each item.
Small fixes and questions to settle first are in [TODO.md](TODO.md).
Vocabulary follows the [glossary](brain/glossary.md). The reasons are in the
[decision register](brain/decisions/README.md).

## M0 - One machine

- [x] Report free RAM, disk and GPU memory (`skep machine`).
- [x] Say whether a job fits above the reserve (`skep fits`).
- [x] `skep run --ram 8G --vram 12G -- <command>` waits for room, then runs.
      The command keeps its output and exit code. A longest wait can be set.
      Admitted jobs count at the size they asked for, since a job takes a while
      to reach it.
- [x] Hold a job to what it asked for with a systemd scope and `MemoryMax`.
- [x] `skep queue` lists what runs and what waits, with the reason.
- [x] A skill that tells agents to run heavy commands through skep.
- [x] `skep reserve` keeps the machine, or part of it, for its owner. Running
      jobs finish and waiting ones stay queued. A reservation ends on its own
      after a set time.
- [x] Let small jobs start while a large one waits. After 10 minutes the large
      one holds its place, unless ending jobs would not make room for it.
- [x] Say what holds the memory when a job waits: services, programs, containers
      and the files kept in RAM under `/tmp`.
- [x] Share the processor too (`--cpus`). Builds that fit in memory together each
      started one thread per core.
- [x] `skep run --alone` for benchmarks. It waits until no other job runs and
      holds back later ones until it ends.
- [x] Let a job ask for disk (`skep run --disk`).
- [x] Remember the most RAM each command used in a project and suggest a size
      (`skep sizes`).
- [x] Name an idle Kiln model when a job needs its memory, and unload it if the
      owner allows that in the settings.
- [x] A first release with ready-made binaries and `skep --update`.

## M1 - Hub and page

- [x] An agent on each machine reports to a hub by connecting out to it. The
      local queue keeps working when the hub is down.
- [x] The hub keeps the history of machines and jobs. It is served on a private
      network and asks for a login.
- [x] A first page that opens on what needs attention: a machine that stopped
      reporting, memory or disk below the reserve, a job that waits too long or
      was killed. Every figure shows its age.
- [x] Machines, each with its present use, its recent peak and its reservation.
- [x] Storage, with the reserve of each disk and the folders worth cleaning, such
      as build output and worktrees that were merged.
- [x] The queue of every machine, with what runs, what waits and why.
- [x] Remuda for accounts and routing, TokenGauge for tokens and quota forecast,
      Kiln for local models, each read on the machine it runs on. A tool that is
      missing or fails shows as such and does not hide the rest.
- [x] Send what needs attention as a notification.

## M2 - Jobs on other machines

- [x] Send a job to a machine that fits it, or pin it to one, and follow its
      output from where it was started.
- [x] Bring the right commit to the worker, uncommitted work included, and the
      results back. Build caches stay on the worker.
- [x] Limit what a job can reach on a machine that also serves something else:
      its files, network, processor and disk as well as its RAM.
- [x] Choose which projects a machine accepts, so that work and personal code
      stay apart.
- [x] macOS as a worker. It has no systemd, so skep watches the memory of a job
      itself.

## M3 - Agents

- [x] Compare each machine's agent instructions, configuration and skills with
      a baseline, for each coding agent. Show the difference and change nothing.
- [x] Search the transcripts agents already write. The index stays on the machine
      that holds them, secrets are hidden in results, and work and personal
      projects are searched apart.
- [x] Search all machines from the page. Each one has to allow it, and the hub
      keeps nothing.

## Not planned

- Capturing traces in a proxy. Transcripts already hold the conversations, and
  a proxy that fails takes the models down with it.
- A file manager.
- Accounts, token counts or model management. Remuda, TokenGauge and Kiln own
  them.
