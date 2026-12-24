use serde::Serialize;

use crate::bytes::Bytes;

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

pub fn shortfalls(job: Amounts, free: Amounts, keep: Amounts) -> Vec<Shortfall> {
    [
        ("RAM", job.ram, free.ram, keep.ram),
        ("VRAM", job.vram, free.vram, keep.vram),
        ("disk", job.disk, free.disk, keep.disk),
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

    const FREE: Amounts = Amounts {
        ram: Bytes::gib(12),
        vram: Bytes::gib(8),
        disk: Bytes::gib(100),
    };

    fn short(job: Amounts) -> Vec<&'static str> {
        shortfalls(job, FREE, KEEP_FREE)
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
        let full = Amounts {
            disk: Bytes::gib(100),
            ..Amounts::default()
        };
        let job = Amounts {
            disk: Bytes::gib(1),
            ..Amounts::default()
        };
        assert!(shortfalls(job, full, KEEP_FREE).is_empty());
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
