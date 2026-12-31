# Fitting a job

[Detached jobs](remote.md#disconnecting-on-purpose) use the same local fit checks.

A job fits when each resource it asks for is free with the reserve on top.
A resource it does not ask for never blocks it, even when that one is full.

- RAM is `MemAvailable`, which counts caches the kernel can drop. A Mac is read
  [another way](mac.md#what-it-reads).
- GPU memory is the freest single card. A job cannot spread over two.
- Disk is what an unprivileged user can still write under `--path`.
- The reserve is 4 GiB of RAM, 512 MiB of GPU memory and a tenth of the disk, up to
  20 GiB, unless the settings say otherwise. A `disk` that is set applies to every
  disk as it is.

For [remote jobs](remote.md#which-machine), the hub checks project permissions
and the requested platform before comparing resources.
[Automatic placement](remote.md#automatic-placement) requires room now on
an idle worker, and skips even partial reservations.

On Jobs, the free RAM of a worker takes account of active reservations and RAM
promised to running jobs. A ready worker may still lack the room a particular job needs.

A machine without `nvidia-smi` has no GPU. If the tool is there and fails, or
prints something unreadable, the command fails with 2.

The answer describes one moment. Two callers can both be told that a job fits,
which is why [`skep run`](run.md) counts what it already admitted.

## Settings

The disk reserve still applies when [cleanup](storage.md#clean-up-from-the-page) is enabled. Only a new disk reading changes how much room a job can use.

`$XDG_CONFIG_HOME/skep/config.toml` is optional:

```toml
[keep_free]
ram = "4G"
vram = "512M"
disk = "20G"
```

The other settings are described with [what uses them](run.md). An unknown name or a size without a unit is an error, for `skep run` too.

## Reservation

`skep reserve --for 2h` keeps the whole machine for its owner. Running jobs finish
and waiting ones stay queued. With `--ram`, `--vram` or `--cpus` it keeps only that
much, on top of the reserve. It ends by itself, on `skep release` or when the
machine restarts. A new reservation replaces the one before.

The machine page can reserve everything or whole GiB and threads for one minute
to one week. The agent checks the reservation shown to the owner under the same
lock as a local change. A stale release cannot clear a different reservation.

The [AC requirement](remote.md) only affects incoming remote jobs.

The MCP tool `skep_machine` returns the machine reading for the current
directory. Use `skep fits` to check a particular job.

## Sources

- [src/room.blood](../../src/room.blood) `shortfalls`, `keep_free`
- [src/settings.blood](../../src/settings.blood) `Settings`, [src/reservation.blood](../../src/reservation.blood) `Reservation`
- [src/machine.blood](../../src/machine.blood) `memory`, `gpus`, `disks`
- [src/bytes.blood](../../src/bytes.blood)
- [src/cli.blood](../../src/cli.blood)
- [src/room_checks.blood](../../src/room_checks.blood), [src/machine_checks.blood](../../src/machine_checks.blood), [src/cli_checks.blood](../../src/cli_checks.blood)
