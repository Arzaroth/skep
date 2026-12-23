# DEC-20261223-27f89e Job reserve

**Kind** Rule

**Status** active

**Who** The maintainer asked for a queue that suits one busy workstation. The agent chose the amounts, the units and the failure handling.

**When** 2026-12-23

**What** A job fits when each resource it asks for is free with a reserve on top of 4 GiB of RAM, 512 MiB of GPU memory and 20 GiB of disk. RAM counts what the kernel can reclaim. GPU memory is the freest single card. A resource the job does not ask for never blocks it. A missing nvidia-smi means no GPU, and any other failed reading is an error. Sizes need a unit and are binary.

**Why** The desktop has to stay usable while jobs run. Adding cards up would admit a job that fits on none of them. Treating a failed reading as free memory would admit work onto a full machine. A bare number could mean bytes or gigabytes.

**Where** `src/admission.rs#KEEP_FREE`, `src/admission.rs#shortfalls`, `src/machine.rs#largest_free_vram`, `src/machine.rs#gpus`, `src/machine.rs#parse_meminfo`, `src/bytes.rs#from_str`, `tests/cli.rs`

**Tests** `src/admission.rs` covers the exact limit and unused resources. `src/machine.rs` covers several cards and unreadable output. `src/bytes.rs` covers refused sizes. `tests/cli.rs` covers exit codes and broken readings.

**Evidence** The amounts are agent defaults and have not been tuned against real jobs.

**Revisit** When `skep run` has admitted real jobs, or a machine needs its own reserve.
