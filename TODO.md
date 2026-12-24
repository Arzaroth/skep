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

- [ ] A waiting job can read `0 KiB left after the jobs before it`, which looks
      like a full machine. Name the job that holds the place.
- [ ] `skep run` waits for room before it finds out that the command does not
      exist, then exits with 1 from systemd-run. Check first and exit with 125.
- [ ] GPU memory of a running job counts in full on top of what it already uses.
      Read use per process with `nvidia-smi --query-compute-apps` and match it to
      the job.
- [ ] With several GPUs a job is admitted on the freest one, and the command may
      pick another. Tell it which card to use.
- [ ] A job leaves the queue when its first process ends, even if it left others
      running in its scope. Follow the scope.
- [ ] Every waiting job runs `nvidia-smi` each second with the queue locked.
      Measure it with ten waiting jobs.
- [ ] Read AMD and Intel GPUs once a machine needs it.

## Checks

- [ ] Run a real job under systemd in CI. The limit, the kill and the exit codes
      are only checked by hand today.
- [ ] Parse every `skep` command shown in the README and the skill, so that an
      option cannot change without them.
- [ ] After a week of use, see which sizes agents ask for and how often they end
      with 75 or 137, then adjust the skill.
