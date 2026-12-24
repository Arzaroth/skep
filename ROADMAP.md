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
- [ ] `skep reserve` keeps the machine, or part of it, for its owner. Running
      jobs finish and waiting ones stay queued. A reservation ends on its own
      after a set time, so that a forgotten one does not block the agents.
- [ ] Let small jobs start while a large one waits for memory that will not come
      back soon. Today one waiting job holds back every later job that needs the
      same resource, whatever its size.
      _Open: how long a large job may be passed before it holds its place._
- [ ] Say what holds the memory when a job waits: the largest processes, and the
      files kept in RAM under `/tmp`.
- [ ] Share the processor too. Builds that fit in memory together each start one
      thread per core.
- [ ] `skep run --alone` for benchmarks. It waits until no other job runs and
      holds back later ones until it ends.
- [ ] Let a job ask for disk. `skep fits` already checks it, `skep run` does not.
- [ ] Remember the most RAM each program used in a folder and suggest a size.
      _Open: who records the end, since skep has become the command by then._
- [ ] Ask Kiln to unload an idle model when a job needs its memory.
      _Open: whether an agent may trigger that, or only the owner._
- [ ] A first release with ready-made binaries and `skep --update`, like Remuda
      and TokenGauge.

## M1 - Hub and page

- [ ] An agent on each machine reports to a hub by connecting out to it. The
      local queue keeps working when the hub is down.
- [ ] The hub keeps the history of machines and jobs. It is served on a private
      network and asks for a login.
- [ ] A first page that opens on what needs attention: a machine that stopped
      reporting, memory or disk below the reserve, a job that waits too long or
      was killed. Every figure shows its age.
- [ ] Machines, each with its present use, its recent peak and its reservation.
- [ ] Storage, with the reserve of each disk and the folders worth cleaning, such
      as build output and worktrees that were merged.
- [ ] The queue of every machine, with what runs, what waits and why.
- [ ] Remuda for accounts and routing, TokenGauge for tokens and quota forecast,
      Kiln for local models, each read on the machine it runs on. A tool that is
      missing or fails shows as such and does not hide the rest.
- [ ] Send what needs attention as a notification.

## M2 - Jobs on other machines

- [ ] Send a job to a machine that fits it, or pin it to one, and follow its
      output from where it was started.
- [ ] Bring the right commit to the worker and the results back.
      _Open: how uncommitted changes and build caches get there._
- [ ] Limit what a job can reach on a machine that also serves something else:
      its files, network, processor and disk as well as its RAM.
- [ ] Choose which projects a machine accepts, so that work and personal code
      stay apart.
- [ ] macOS as a worker. It has no systemd, so limits need another way.

## M3 - Agents

- [ ] Compare each machine's agent instructions, configuration and skills with
      a baseline, for each coding agent. Show the difference and change nothing.
- [ ] Search the transcripts agents already write. The index stays on the machine
      that holds them, secrets are hidden in results, and work and personal
      projects are searched apart.

## Not planned

- Capturing traces in a proxy. Transcripts already hold the conversations, and
  a proxy that fails takes the models down with it.
- A file manager.
- Accounts, token counts or model management. Remuda, TokenGauge and Kiln own
  them.
