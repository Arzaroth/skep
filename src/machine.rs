use std::{
    env,
    ffi::OsString,
    fs,
    io::{Error, ErrorKind},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use serde::Serialize;

use crate::{admission::Amounts, bytes::Bytes};

pub const INSIDE_JOB: &str = "SKEP_JOB";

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
    pub systemd_run: PathBuf,
    pub processes: PathBuf,
    pub cgroups: PathBuf,
    pub runtime: Option<PathBuf>,
    pub state: Option<PathBuf>,
    pub program: PathBuf,
    pub path: OsString,
    pub inside_job: bool,
    pub poll: Duration,
}

impl Default for Sources {
    fn default() -> Self {
        Self {
            meminfo: "/proc/meminfo".into(),
            nvidia_smi: "nvidia-smi".into(),
            systemd_run: "systemd-run".into(),
            processes: "/proc".into(),
            cgroups: "/sys/fs/cgroup".into(),
            runtime: env::var_os("XDG_RUNTIME_DIR").map(Into::into),
            state: env::var_os("XDG_STATE_HOME")
                .map(PathBuf::from)
                .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/state"))),
            program: env::current_exe().unwrap_or_else(|_| "skep".into()),
            path: env::var_os("PATH").unwrap_or_default(),
            inside_job: env::var_os(INSIDE_JOB).is_some(),
            poll: Duration::from_secs(1),
        }
    }
}

impl Machine {
    pub fn read(sources: &Sources, disk: &Path) -> Result<Self, String> {
        let (ram_total, ram_free) = memory(sources)?;
        let space = rustix::fs::statvfs(disk).map_err(|e| named(disk, e.into()))?;
        Ok(Self {
            threads: std::thread::available_parallelism().map_or(1, Into::into),
            ram_total,
            ram_free,
            disk_free: Bytes(space.f_bavail.saturating_mul(space.f_frsize)),
            gpus: gpus(sources)?,
        })
    }

    pub fn free(&self) -> Amounts {
        Amounts {
            ram: self.ram_free,
            vram: largest(&self.gpus, |gpu| gpu.vram_free),
            disk: self.disk_free,
        }
    }
}

pub fn largest(gpus: &[Gpu], amount: impl Fn(&Gpu) -> Bytes) -> Bytes {
    gpus.iter().map(amount).max().unwrap_or_default()
}

pub fn named(path: &Path, error: Error) -> String {
    format!("{}: {error}", path.display())
}

pub fn memory(sources: &Sources) -> Result<(Bytes, Bytes), String> {
    let text = fs::read_to_string(&sources.meminfo).map_err(|e| named(&sources.meminfo, e))?;
    parse_meminfo(&text).ok_or_else(|| format!("{}: no memory totals", sources.meminfo.display()))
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

pub fn gpus(sources: &Sources) -> Result<Vec<Gpu>, String> {
    let program = &sources.nvidia_smi;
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
        let cards = [card(3), card(9), card(5)];
        assert_eq!(largest(&cards, |gpu| gpu.vram_free), Bytes::gib(9));
        assert_eq!(largest(&[], |gpu| gpu.vram_free), Bytes(0));
    }
}
