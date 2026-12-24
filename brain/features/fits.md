# Fitting a job

A job fits when each resource it asks for is free with the reserve on top.
A resource it does not ask for never blocks it, even when that one is full.

- RAM is `MemAvailable`, which counts caches the kernel can drop.
- GPU memory is the freest single card. A job cannot spread over two.
- Disk is what an unprivileged user can still write under `--path`.
- The reserve is 4 GiB of RAM, 512 MiB of GPU memory and 20 GiB of disk.

A machine without `nvidia-smi` has no GPU. If the tool is there and fails, or
prints something unreadable, the command fails with 2.

The answer describes one moment. Two callers can both be told that a job fits,
which is why [`skep run`](run.md) counts what it already admitted.

## Sources

- [src/admission.rs](../../src/admission.rs) `shortfalls`, `KEEP_FREE`
- [src/machine.rs](../../src/machine.rs) `Machine::read`
- [src/bytes.rs](../../src/bytes.rs)
- [src/cli.rs](../../src/cli.rs)
- [tests/cli.rs](../../tests/cli.rs)
