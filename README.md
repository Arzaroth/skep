<img src="icon.svg" alt="" width="96">

# skep

Several coding agents on one machine all start their builds at once, and the
machine runs out of memory. skep shares the machines you own between them.

A skep is a woven straw beehive.

**Status** Early. Today it reports what one machine has free and says whether a
job would fit. The queue comes next. See the [roadmap](ROADMAP.md).

## Use

```console
$ skep machine
CPU   16 threads
RAM   12 GiB free of 64 GiB
Disk  347 GiB free
GPU   8 GiB free of 16 GiB (NVIDIA GeForce RTX 4080 SUPER)

$ skep fits --ram 9G --vram 6G
RAM: wants 9 GiB, 12 GiB free, 4 GiB kept back
```

`fits` exits with 0 when the job fits, 1 when it does not and 2 on an error.
Both commands take `--json`. Sizes are binary, so `8G` is 8 GiB.
`--path` picks the folder whose disk counts.

Linux only for now. NVIDIA cards are read through `nvidia-smi`.

## Develop

`mise install`, then `mise run check` and `mise x -- .repo/test`. Read
[AGENTS.md](AGENTS.md) before changing anything.

[MIT](LICENSE)
