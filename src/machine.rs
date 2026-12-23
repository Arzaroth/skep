use std::{
    fs,
    io::{Error, ErrorKind},
    path::{Path, PathBuf},
    process::Command,
};

use serde::Serialize;

use crate::bytes::Bytes;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Machine {
    pub threads: usize,
    pub ram_total: Bytes,
    pub ram_free: Bytes,
    pub disk_free: Bytes,
    pub gpus: Vec<Gpu>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gpu {
    pub name: String,
    pub vram_total: Bytes,
    pub vram_free: Bytes,
}

pub struct Sources {
    pub meminfo: PathBuf,
    pub nvidia_smi: PathBuf,
}

impl Default for Sources {
    fn default() -> Self {
        Self {
            meminfo: "/proc/meminfo".into(),
            nvidia_smi: "nvidia-smi".into(),
        }
    }
}

impl Machine {
    pub fn read(sources: &Sources, disk: &Path) -> Result<Self, String> {
        let named = |path: &Path, error: Error| format!("{}: {error}", path.display());
        let meminfo =
            fs::read_to_string(&sources.meminfo).map_err(|e| named(&sources.meminfo, e))?;
        let (ram_total, ram_free) = parse_meminfo(&meminfo)
            .ok_or_else(|| format!("{}: no memory totals", sources.meminfo.display()))?;
        let space = rustix::fs::statvfs(disk).map_err(|e| named(disk, e.into()))?;
        Ok(Self {
            threads: std::thread::available_parallelism().map_or(1, Into::into),
            ram_total,
            ram_free,
            disk_free: Bytes(space.f_bavail.saturating_mul(space.f_frsize)),
            gpus: gpus(&sources.nvidia_smi)?,
        })
    }

    pub fn largest_free_vram(&self) -> Bytes {
        self.gpus
            .iter()
            .map(|gpu| gpu.vram_free)
            .max()
            .unwrap_or_default()
    }
}

fn parse_meminfo(text: &str) -> Option<(Bytes, Bytes)> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|value| value.trim().strip_suffix(" kB")?.parse().ok())
            .map(Bytes::kib)
    };
    Some((field("MemTotal")?, field("MemAvailable")?))
}

fn gpus(program: &Path) -> Result<Vec<Gpu>, String> {
    let failed = |why: String| format!("{}: {why}", program.display());
    let output = Command::new(program)
        .args([
            "--query-gpu=memory.total,memory.free,name",
            "--format=csv,noheader,nounits",
        ])
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(failed(error.to_string())),
    };
    if !output.status.success() {
        return Err(failed(output.status.to_string()));
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| parse_gpu(line).ok_or_else(|| failed(format!("cannot read `{line}`"))))
        .collect()
}

fn parse_gpu(line: &str) -> Option<Gpu> {
    let mut fields = line.splitn(3, ',').map(str::trim);
    let vram_total = Bytes::mib(fields.next()?.parse().ok()?);
    let vram_free = Bytes::mib(fields.next()?.parse().ok()?);
    Some(Gpu {
        name: fields.next()?.to_owned(),
        vram_total,
        vram_free,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_reclaimable_memory_as_free() {
        let text = "MemTotal:       64000000 kB\nMemFree:          100000 kB\nMemAvailable:    2900000 kB\n";
        assert_eq!(
            parse_meminfo(text),
            Some((Bytes::kib(64_000_000), Bytes::kib(2_900_000)))
        );
    }

    #[test]
    fn refuses_incomplete_memory_totals() {
        assert_eq!(parse_meminfo("MemTotal: 64 kB\n"), None);
        assert_eq!(parse_meminfo("MemTotal: 64\nMemAvailable: 2 kB\n"), None);
    }

    #[test]
    fn keeps_commas_in_a_gpu_name() {
        let gpu = parse_gpu("16376, 543, Card, 16 GB").unwrap();
        assert_eq!(gpu.name, "Card, 16 GB");
        assert_eq!(gpu.vram_free, Bytes::mib(543));
    }

    #[test]
    fn refuses_a_gpu_without_readable_memory() {
        assert_eq!(parse_gpu("[N/A], [N/A], Card"), None);
        assert_eq!(parse_gpu("16376, 543"), None);
    }

    #[test]
    fn a_job_uses_one_card_so_free_memory_is_not_added_up() {
        let card = |free| Gpu {
            name: "Card".into(),
            vram_total: Bytes::gib(16),
            vram_free: Bytes::gib(free),
        };
        let mut machine = Machine {
            threads: 1,
            ram_total: Bytes(0),
            ram_free: Bytes(0),
            disk_free: Bytes(0),
            gpus: vec![card(3), card(9), card(5)],
        };
        assert_eq!(machine.largest_free_vram(), Bytes::gib(9));
        machine.gpus.clear();
        assert_eq!(machine.largest_free_vram(), Bytes(0));
    }
}
