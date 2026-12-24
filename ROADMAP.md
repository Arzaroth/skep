# Roadmap

The agreed backlog, in delivery order, with the decisions taken on each item.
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
- [ ] `skep reserve` keeps the machine, or part of it, for its owner.
- [ ] A skill that tells agents to run heavy commands through skep.
      _Open: whether a hook should also catch heavy commands that bypass it._

## M1 - Hub and page

- [ ] An agent on each machine reports to a hub by connecting out to it.
- [ ] One page: what needs attention, machines with their peaks, storage and
      the queue. Every figure shows its age.
- [ ] Remuda for accounts and routing, TokenGauge for tokens and quota forecast,
      Kiln for local models, each read on the machine it runs on.

## M2 - Jobs on other machines

- [ ] Send a job to a machine that fits it, pin it to one, bring results back.
      _Open: how the right commit and its caches reach the worker._
- [ ] macOS as a worker.

## M3 - Agents

- [ ] Compare each machine's agent instructions, configuration and skills with
      a baseline.
- [ ] Search the transcripts agents already write.

## Not planned

- Capturing traces in a proxy. Transcripts already hold the conversations, and
  a proxy that fails takes the models down with it.
- A file manager.
