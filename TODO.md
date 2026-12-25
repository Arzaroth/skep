# TODO

Small, concrete work: fixes, checks and questions to settle before a roadmap item
starts. Features go in the [roadmap](ROADMAP.md). Delete an entry when it is
done.

## Settle first

- [ ] Reserve: whether the 4 GiB of RAM, 512 MiB of GPU memory and 20 GiB of disk
      suit every machine or need a setting. Settle it with `skep reserve`, which
      changes the same amounts.
- [ ] Hook: whether one should catch heavy commands that bypass skep. First
      count in real transcripts how often agents skip the skill.
- [ ] Swap: whether a machine that already swaps heavily should admit jobs.
      Linux can report free memory while everything on it crawls. Compare
      `/proc/pressure/memory` with how jobs behave.
- [ ] Other queues: look at hostler again before M2. It had no memory limits
      when skep started.

## Fixes

- [ ] Read AMD and Intel GPUs once a machine needs it.

## Checks

- [ ] Run a real job under systemd in CI. The limit, the kill and the exit codes
      are only checked by hand today.
- [ ] Parse every `skep` command shown in the README and the skill, so that an
      option cannot change without them.
- [ ] After a week of use, see which sizes agents ask for and how often they end
      with 75 or 137, then adjust the skill.
