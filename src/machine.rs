use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    fs,
    io::{self, BufRead, BufReader, Error, ErrorKind, IsTerminal, Read},
    os::fd::AsFd,
    path::{Path, PathBuf},
    process::Command,
    thread::{available_parallelism, sleep},
    time::Duration,
};

use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
#[cfg(target_os = "linux")]
use rustix::thread::{CpuSet, sched_getaffinity, sched_setaffinity};
use serde::Serialize;

use crate::{admission::Amounts, bytes::Bytes, mac, queue::Disk};

const SMALLEST_DISK: Bytes = Bytes::gib(8);
pub const CARD: &str = "CUDA_VISIBLE_DEVICES";
pub const INSIDE_JOB: &str = "SKEP_JOB";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Machine {
    pub threads: usize,
    pub ram_total: Bytes,
    pub ram_free: Bytes,
    pub disk_total: Bytes,
    pub disk_free: Bytes,
    pub gpus: Vec<Gpu>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gpu {
    pub id: String,
    pub name: String,
    pub vram_total: Bytes,
    pub vram_free: Bytes,
}

#[derive(Clone)]
pub struct Sources {
    pub mac: Option<OsString>,
    pub meminfo: PathBuf,
    pub nvidia_smi: PathBuf,
    pub systemd_run: PathBuf,
    pub bwrap: PathBuf,
    pub kiln: PathBuf,
    pub remuda: PathBuf,
    pub tokengauge: PathBuf,
    pub curl: PathBuf,
    pub bin: PathBuf,
    pub journalctl: PathBuf,
    pub processes: PathBuf,
    pub cgroups: PathBuf,
    pub runtime: Option<PathBuf>,
    pub state: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub settings: Option<PathBuf>,
    pub program: PathBuf,
    pub path: OsString,
    pub inside_job: bool,
    pub poll: Duration,
    pub mounts: PathBuf,
    pub space: fn(&Path) -> Result<Space, String>,
    pub threads: Vec<usize>,
    pub card_chosen: bool,
    pub secret: fn(&str, Asked) -> Result<String, String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Space {
    pub total: Bytes,
    pub free: Bytes,
}

impl Default for Sources {
    fn default() -> Self {
        let state = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/state")));
        Self {
            mac: cfg!(target_os = "macos").then(|| mac::TOOLS.into()),
            meminfo: "/proc/meminfo".into(),
            nvidia_smi: "nvidia-smi".into(),
            systemd_run: "systemd-run".into(),
            bwrap: "bwrap".into(),
            kiln: "kiln".into(),
            remuda: "remuda".into(),
            tokengauge: "tokengauge".into(),
            curl: "curl".into(),
            bin: PathBuf::new(),
            journalctl: "journalctl".into(),
            processes: "/proc".into(),
            cgroups: "/sys/fs/cgroup".into(),
            runtime: if cfg!(target_os = "macos") {
                state.as_ref().map(|state| state.join("skep/run"))
            } else {
                runtime()
            },
            state,
            home: env::var_os("HOME").map(PathBuf::from),
            settings: env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".config")))
                .map(|folder| folder.join("skep/config.toml")),
            program: env::current_exe().unwrap_or_else(|_| "skep".into()),
            path: env::var_os("PATH").unwrap_or_default(),
            mounts: "/proc/self/mountinfo".into(),
            space,
            threads: threads(),
            card_chosen: env::var_os(CARD).is_some(),
            secret,
            inside_job: env::var_os(INSIDE_JOB).is_some(),
            poll: Duration::from_secs(1),
        }
    }
}

fn runtime() -> Option<PathBuf> {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            let folder = format!("/run/user/{}", rustix::process::getuid().as_raw());
            Some(folder.into()).filter(|folder: &PathBuf| folder.is_dir())
        })
}

impl Sources {
    pub fn keeps(&self, name: &str) -> Result<PathBuf, String> {
        let state = self.state.as_ref();
        let state = state.ok_or("neither XDG_STATE_HOME nor HOME is set")?;
        Ok(state.join("skep").join(name))
    }
}

impl Machine {
    pub fn read(sources: &Sources, disk: &Path) -> Result<Self, String> {
        let (ram_total, ram_free) = memory(sources)?;
        let space = (sources.space)(disk)?;
        Ok(Self {
            threads: available_parallelism().map_or(1, Into::into),
            ram_total,
            ram_free,
            disk_total: space.total,
            disk_free: space.free,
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

fn space(folder: &Path) -> Result<Space, String> {
    let space = rustix::fs::statvfs(folder).map_err(|e| named(folder, e.into()))?;
    let bytes = |blocks: u64| Bytes(blocks.saturating_mul(space.f_frsize));
    Ok(Space {
        total: bytes(space.f_blocks),
        free: bytes(space.f_bavail),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Once,
    Twice,
}

fn secret(question: &str, asked: Asked) -> Result<String, String> {
    let ask = |question| answer(question, io::stdin()).map_err(|e| e.to_string());
    let first = ask(question)?;
    if asked == Asked::Twice && io::stdin().is_terminal() && ask("The same again")? != first {
        return Err("the two answers differ".into());
    }
    Ok(first)
}

fn answer(question: &str, input: impl AsFd + Read) -> Result<String, Error> {
    let before = tcgetattr(&input).ok();
    if let Some(before) = &before {
        eprint!("{question}: ");
        let mut quiet = before.clone();
        quiet.local_modes.remove(LocalModes::ECHO);
        tcsetattr(&input, OptionalActions::Now, &quiet)?;
    }
    let mut input = BufReader::new(input);
    let mut line = String::new();
    let read = input.read_line(&mut line);
    if let Some(before) = &before {
        let _ = tcsetattr(input.get_ref(), OptionalActions::Now, before);
        eprintln!();
    }
    read?;
    Ok(line.trim_end_matches(['\r', '\n']).to_owned())
}

#[cfg(target_os = "linux")]
pub fn pin(threads: &[usize]) -> Result<(), String> {
    let mut allowed = CpuSet::new();
    let known = threads.iter().filter(|thread| **thread < CpuSet::MAX_CPU);
    known.for_each(|thread| allowed.set(*thread));
    sched_setaffinity(None, &allowed).map_err(|e| e.to_string())
}

#[cfg(not(target_os = "linux"))]
pub fn pin(_: &[usize]) -> Result<(), String> {
    Err("this system cannot do that".into())
}

#[cfg(not(target_os = "linux"))]
fn threads() -> Vec<usize> {
    (0..available_parallelism().map_or(1, Into::into)).collect()
}

#[cfg(target_os = "linux")]
fn threads() -> Vec<usize> {
    let allowed = sched_getaffinity(None);
    let allowed = allowed.map(|set| (0..CpuSet::MAX_CPU).filter(|n| set.is_set(*n)).collect());
    allowed.unwrap_or_else(|_| (0..available_parallelism().map_or(1, Into::into)).collect())
}

pub fn threads_busy(sources: &Sources) -> Result<f64, String> {
    if let Some(tools) = &sources.mac {
        return mac::threads_busy(tools, sources.threads.len());
    }
    let path = sources.processes.join("stat");
    let read = || {
        let text = fs::read_to_string(&path).map_err(|e| named(&path, e))?;
        parse_busy(&text).ok_or_else(|| format!("{}: no processor times", path.display()))
    };
    let before = read()?;
    sleep(sources.poll / 4);
    Ok(share(before, read()?))
}

fn share(before: (u64, u64), after: (u64, u64)) -> f64 {
    let busy = after.0.saturating_sub(before.0) as f64;
    busy / after.1.saturating_sub(before.1).max(1) as f64
}

fn parse_busy(text: &str) -> Option<(u64, u64)> {
    let line = text.lines().next()?.strip_prefix("cpu ")?;
    let times: Vec<u64> = line
        .split_whitespace()
        .take(8)
        .map(|time| time.parse().ok())
        .collect::<Option<_>>()?;
    let all: u64 = times.iter().sum();
    let idle = times.get(3)? + times.get(4)?;
    Some((all - idle, all))
}

pub type ReadDisk = (Disk, Result<Space, String>);

pub fn disks(sources: &Sources) -> Result<Vec<ReadDisk>, String> {
    let mounts: Vec<Disk> = match &sources.mac {
        Some(tools) => mac::mounts(tools, None)?,
        None => {
            let text = fs::read_to_string(&sources.mounts);
            let text = text.map_err(|e| named(&sources.mounts, e))?;
            text.lines().filter_map(parse_mount).collect()
        }
    };
    let mut found: BTreeMap<String, Disk> = BTreeMap::new();
    let mounts = mounts.into_iter();
    for mount in mounts.filter(|mount| mount.device.starts_with("/dev/")) {
        let shorter =
            |known: &Disk| mount.folder.as_os_str().len() < known.folder.as_os_str().len();
        if found.get(&mount.device).is_none_or(shorter) {
            found.insert(mount.device.clone(), mount);
        }
    }
    let read = found.into_values().map(|disk| {
        let space = (sources.space)(&disk.folder);
        (disk, space)
    });
    let is_large = |space: &Result<Space, String>| {
        space
            .as_ref()
            .map_or(true, |space| space.total >= SMALLEST_DISK)
    };
    Ok(read.filter(|(_, space)| is_large(space)).collect())
}

pub fn disk_of(sources: &Sources, folder: &Path) -> Result<Disk, String> {
    let folder = fs::canonicalize(folder).map_err(|e| named(folder, e))?;
    let nowhere = || format!("{}: no disk holds it", folder.display());
    if let Some(tools) = &sources.mac {
        let disk = mac::mounts(tools, Some(&folder))?.into_iter().next();
        return disk.ok_or_else(nowhere);
    }
    let text = fs::read_to_string(&sources.mounts).map_err(|e| named(&sources.mounts, e))?;
    let mounts = text.lines().filter_map(parse_mount);
    mounts
        .filter(|mount| folder.starts_with(&mount.folder))
        .max_by_key(|mount| mount.folder.components().count())
        .ok_or_else(nowhere)
}

pub fn ram_folders(sources: &Sources) -> Vec<(PathBuf, Bytes)> {
    let text = fs::read_to_string(&sources.mounts).unwrap_or_default();
    let in_ram = text.lines().filter(|line| line.contains(" - tmpfs "));
    in_ram
        .filter_map(parse_mount)
        .filter_map(|mount| {
            let space = (sources.space)(&mount.folder).ok()?;
            Some((mount.folder, space.total.minus(space.free)))
        })
        .collect()
}

fn parse_mount(line: &str) -> Option<Disk> {
    let (left, right) = line.split_once(" - ")?;
    let folder = left.split(' ').nth(4)?;
    let folder = [
        ("\\040", " "),
        ("\\011", "\t"),
        ("\\012", "\n"),
        ("\\134", "\\"),
    ]
    .iter()
    .fold(folder.to_owned(), |text, (code, char)| {
        text.replace(code, char)
    });
    let source = right.split(' ').nth(1)?;
    Some(Disk {
        device: if source.starts_with('/') {
            source.to_owned()
        } else {
            folder.clone()
        },
        folder: folder.into(),
    })
}

pub fn largest(gpus: &[Gpu], amount: impl Fn(&Gpu) -> Bytes) -> Bytes {
    gpus.iter().map(amount).max().unwrap_or_default()
}

pub fn named(path: &Path, error: Error) -> String {
    format!("{}: {error}", path.display())
}

pub fn memory(sources: &Sources) -> Result<(Bytes, Bytes), String> {
    if let Some(tools) = &sources.mac {
        return mac::memory(tools);
    }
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
    let unreadable = |line| format!("{}: cannot read `{line}`", program.display());
    ask_nvidia(sources, "--query-gpu=memory.total,memory.free,uuid,name")?
        .lines()
        .map(|line| parse_gpu(line).ok_or_else(|| unreadable(line)))
        .collect()
}

pub fn vram_by_process(sources: &Sources) -> Result<Vec<(u32, Bytes)>, String> {
    let text = ask_nvidia(sources, "--query-compute-apps=pid,used_memory")?;
    let parse = |line: &str| {
        let (pid, used) = line.split_once(',')?;
        Some((pid.parse().ok()?, Bytes::mib(used.trim().parse().ok()?)))
    };
    Ok(text.lines().filter_map(parse).collect())
}

fn ask_nvidia(sources: &Sources, query: &str) -> Result<String, String> {
    let program = &sources.nvidia_smi;
    let failed = |why: String| format!("{}: {why}", program.display());
    let output = Command::new(program)
        .args([query, "--format=csv,noheader,nounits"])
        .output();
    match output {
        Ok(output) if output.status.success() => {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        }
        Ok(output) => Err(failed(output.status.to_string())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(failed(error.to_string())),
    }
}

fn parse_gpu(line: &str) -> Option<Gpu> {
    let mut fields = line.splitn(4, ',').map(str::trim);
    let vram_total = Bytes::mib(fields.next()?.parse().ok()?);
    let vram_free = Bytes::mib(fields.next()?.parse().ok()?);
    Some(Gpu {
        id: fields.next()?.to_owned(),
        name: fields.next()?.to_owned(),
        vram_total,
        vram_free,
    })
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};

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
        let gpu = parse_gpu("16376, 543, GPU-1, Card, 16 GB").unwrap();
        assert_eq!(gpu.name, "Card, 16 GB");
        assert_eq!(gpu.vram_free, Bytes::mib(543));
    }

    #[test]
    fn refuses_a_gpu_without_readable_memory() {
        assert_eq!(parse_gpu("[N/A], [N/A], GPU-1, Card"), None);
        assert_eq!(parse_gpu("16376, 543, GPU-1"), None);
    }

    #[test]
    fn a_job_uses_one_card_so_free_memory_is_not_added_up() {
        let card = |free| Gpu {
            id: "GPU-1".into(),
            name: "Card".into(),
            vram_total: Bytes::gib(16),
            vram_free: Bytes::gib(free),
        };
        let cards = [card(3), card(9), card(5)];
        assert_eq!(largest(&cards, |gpu| gpu.vram_free), Bytes::gib(9));
        assert_eq!(largest(&[], |gpu| gpu.vram_free), Bytes(0));
    }

    #[test]
    fn a_secret_is_not_shown_while_it_is_typed() {
        let screen = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
        grantpt(&screen).unwrap();
        unlockpt(&screen).unwrap();
        let name = ptsname(&screen, Vec::new()).unwrap();
        let keyboard = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(name.to_str().unwrap())
            .unwrap();
        let shows = |keyboard: &fs::File| {
            let modes = tcgetattr(keyboard).unwrap().local_modes;
            modes.contains(LocalModes::ECHO)
        };
        let typed = keyboard.try_clone().unwrap();
        let asking = std::thread::spawn(move || answer("Password", typed).unwrap());
        while shows(&keyboard) {
            sleep(Duration::from_millis(1));
        }
        fs::File::from(screen.try_clone().unwrap())
            .write_all(b"hush\n")
            .unwrap();
        assert_eq!(asking.join().unwrap(), "hush");
        assert!(shows(&keyboard));
    }

    #[test]
    fn processor_time_spent_waiting_for_a_disk_is_idle() {
        assert_eq!(
            parse_busy("cpu  10 1 5 70 14 0 0 0 9 9\ncpu0 1"),
            Some((16, 100))
        );
        assert_eq!(parse_busy("cpu  1 2 x 4 5"), None);
        assert_eq!(parse_busy("cpu  1 2"), None);
        assert_eq!(parse_busy("intr 5"), None);
        assert_eq!(share((16, 100), (46, 140)), 0.75);
        assert_eq!(share((16, 100), (16, 100)), 0.0);
    }

    #[test]
    fn a_disk_that_cannot_be_found_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let mut sources = Sources {
            mac: None,
            mounts: dir.path().join("mounts"),
            ..Sources::default()
        };
        let why =
            |sources: &Sources, folder: &str| disk_of(sources, Path::new(folder)).unwrap_err();
        assert!(why(&sources, "/").contains("/mounts: "));
        assert!(disks(&sources).unwrap_err().contains("/mounts: "));
        fs::write(&sources.mounts, "").unwrap();
        assert_eq!(why(&sources, "/"), "/: no disk holds it");
        assert!(why(&sources, "/nonexistent").contains("/nonexistent: "));
        sources.state = None;
        assert!(sources.keeps("hub").unwrap_err().contains("HOME"));
    }

    #[test]
    fn a_disk_is_named_after_its_shortest_folder() {
        let dir = tempfile::tempdir().unwrap();
        let mounts = dir.path().join("mounts");
        fs::write(
            &mounts,
            "1 0 0:1 / /home rw - btrfs /dev/sda rw\n\
             1 0 0:1 / / rw - btrfs /dev/sda rw\n\
             1 0 0:1 / /boot rw - vfat /dev/sdb rw\n\
             1 0 0:1 / /data rw - ext4 /dev/sdc rw\n\
             1 0 0:1 / /tmp rw - tmpfs tmpfs rw\n",
        )
        .unwrap();
        let sources = Sources {
            mac: None,
            mounts,
            space: |folder| match folder.to_str() {
                Some("/data") => Err("denied".into()),
                Some("/boot") => Ok(Space {
                    total: Bytes::gib(1),
                    free: Bytes::gib(1),
                }),
                _ => Ok(Space {
                    total: Bytes::gib(100),
                    free: Bytes::gib(5),
                }),
            },
            ..Sources::default()
        };
        let disks = disks(&sources).unwrap();
        let shown = disks
            .iter()
            .map(|(disk, space)| (disk.folder.to_str().unwrap(), space.is_ok()));
        assert_eq!(shown.collect::<Vec<_>>(), [("/", true), ("/data", false)]);
    }

    #[test]
    fn subvolumes_of_one_device_are_one_disk() {
        let disk = |line| {
            let disk = parse_mount(line).unwrap();
            (disk.device, disk.folder.to_string_lossy().into_owned())
        };
        assert_eq!(
            disk("30 1 0:26 /@home /my\\040home rw shared:2 - btrfs /dev/mapper/root rw"),
            ("/dev/mapper/root".into(), "/my home".into())
        );
        assert_eq!(
            disk("31 1 0:27 / /tmp rw - tmpfs tmpfs rw"),
            ("/tmp".into(), "/tmp".into())
        );
        assert_eq!(parse_mount("nonsense"), None);
    }
}
