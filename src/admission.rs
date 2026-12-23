use serde::Serialize;

use crate::{bytes::Bytes, machine::Machine};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Amounts {
    pub ram: Bytes,
    pub vram: Bytes,
    pub disk: Bytes,
}

pub const KEEP_FREE: Amounts = Amounts {
    ram: Bytes::gib(4),
    vram: Bytes::mib(512),
    disk: Bytes::gib(20),
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Shortfall {
    pub resource: &'static str,
    pub wanted: Bytes,
    pub free: Bytes,
    pub kept: Bytes,
}

pub fn shortfalls(job: Amounts, machine: &Machine, keep: Amounts) -> Vec<Shortfall> {
    [
        ("RAM", job.ram, machine.ram_free, keep.ram),
        ("VRAM", job.vram, machine.largest_free_vram(), keep.vram),
        ("disk", job.disk, machine.disk_free, keep.disk),
    ]
    .into_iter()
    .filter(|(_, wanted, free, kept)| *wanted > Bytes(0) && wanted.plus(*kept) > *free)
    .map(|(resource, wanted, free, kept)| Shortfall {
        resource,
        wanted,
        free,
        kept,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Gpu;

    fn machine() -> Machine {
        Machine {
            threads: 16,
            ram_total: Bytes::gib(64),
            ram_free: Bytes::gib(12),
            disk_free: Bytes::gib(100),
            gpus: vec![Gpu {
                name: "Card".into(),
                vram_total: Bytes::gib(16),
                vram_free: Bytes::gib(8),
            }],
        }
    }

    fn short(job: Amounts) -> Vec<&'static str> {
        shortfalls(job, &machine(), KEEP_FREE)
            .iter()
            .map(|short| short.resource)
            .collect()
    }

    #[test]
    fn a_job_may_use_everything_above_the_reserve() {
        let ram = |ram| Amounts {
            ram,
            ..Amounts::default()
        };
        assert!(short(ram(Bytes::gib(8))).is_empty());
        assert_eq!(short(ram(Bytes(Bytes::gib(8).0 + 1))), ["RAM"]);
    }

    #[test]
    fn names_every_resource_that_is_short() {
        let job = Amounts {
            ram: Bytes::gib(30),
            vram: Bytes::gib(12),
            disk: Bytes::gib(90),
        };
        assert_eq!(short(job), ["RAM", "VRAM", "disk"]);
    }

    #[test]
    fn a_resource_the_job_does_not_use_never_blocks_it() {
        let mut full = machine();
        full.ram_free = Bytes(0);
        full.gpus.clear();
        let job = Amounts {
            disk: Bytes::gib(1),
            ..Amounts::default()
        };
        assert!(shortfalls(job, &full, KEEP_FREE).is_empty());
    }

    #[test]
    fn an_absurd_size_is_refused() {
        let job = Amounts {
            ram: Bytes(u64::MAX),
            ..Amounts::default()
        };
        assert_eq!(short(job), ["RAM"]);
    }
}
