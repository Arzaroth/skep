use std::{
    collections::BTreeMap,
    ffi::OsStr,
    path::{Path, PathBuf},
    process::Command,
};

use rustix::process::{Pid, Signal, kill_process};

use crate::{
    bytes::Bytes,
    queue::{Disk, Job},
};

pub const TOOLS: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

#[derive(Debug, Clone, PartialEq)]
pub struct Process {
    pub pid: u32,
    pub parent: u32,
    pub started: u64,
    pub ram: Bytes,
    pub busy: f64,
    pub program: String,
}

fn ask(tools: &OsStr, words: &[&str], about: Option<&Path>) -> Result<String, String> {
    let output = Command::new(words[0])
        .args(&words[1..])
        .args(about)
        .env("PATH", tools)
        .env("LC_ALL", "C")
        .env("TZ", "UTC")
        .output()
        .map_err(|e| format!("{}: {e}", words[0]))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    Err(format!("{}: {}", words[0], said.trim()))
}

pub fn memory(tools: &OsStr) -> Result<(Bytes, Bytes), String> {
    let total = ask(tools, &["sysctl", "-n", "hw.memsize"], None)?;
    let total = total.trim().parse().map_err(|e| format!("sysctl: {e}"))?;
    let pages = ask(tools, &["vm_stat"], None)?;
    let free = free_pages(&pages).ok_or("vm_stat: cannot read the free memory")?;
    Ok((Bytes(total), free))
}

fn free_pages(text: &str) -> Option<Bytes> {
    let size = text.split_once("page size of ")?.1;
    let size: u64 = size.split(' ').next()?.parse().ok()?;
    let count = |name: &str| {
        let line = text.lines().find_map(|line| line.strip_prefix(name))?;
        let count = line.strip_prefix(':')?.trim().trim_end_matches('.');
        count.parse::<u64>().ok()
    };
    let free = count("Pages free")? + count("Pages purgeable")? + count("File-backed pages")?;
    Some(Bytes(free.saturating_mul(size)))
}

pub fn processes(tools: &OsStr) -> Result<Vec<Process>, String> {
    let mut words = vec!["ps", "-ax"];
    for column in [
        "pid=", "ppid=", "rss=", "%cpu=", "stat=", "lstart=", "comm=",
    ] {
        words.extend(["-o", column]);
    }
    let text = ask(tools, &words, None)?;
    Ok(text.lines().filter_map(parse_process).collect())
}

fn parse_process(line: &str) -> Option<Process> {
    let mut fields = line.split_whitespace();
    let pid = fields.next()?.parse().ok()?;
    let parent = fields.next()?.parse().ok()?;
    let ram = Bytes::kib(fields.next()?.parse().ok()?);
    let busy = fields.next()?.parse().ok()?;
    if fields.next()?.starts_with('Z') {
        return None;
    }
    let date: Vec<_> = fields.by_ref().take(5).collect();
    let started = date.join(" ").bytes().fold(7u64, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(byte.into())
    });
    Some(Process {
        pid,
        parent,
        started,
        ram,
        busy,
        program: fields.collect::<Vec<_>>().join(" "),
    })
}

pub fn started(all: &[Process], pid: u32) -> Option<u64> {
    let found = all.iter().find(|process| process.pid == pid);
    found.map(|process| process.started)
}

pub fn threads_busy(tools: &OsStr, threads: usize) -> Result<f64, String> {
    let busy: f64 = processes(tools)?.iter().map(|process| process.busy).sum();
    Ok((busy / 100.0 / threads.max(1) as f64).min(1.0))
}

pub fn mounts(tools: &OsStr, holding: Option<&Path>) -> Result<Vec<Disk>, String> {
    let text = ask(tools, &["df", "-kP"], holding)?;
    Ok(text.lines().filter_map(parse_disk).collect())
}

fn parse_disk(line: &str) -> Option<Disk> {
    let device = line.split_whitespace().next()?;
    let number = device.strip_prefix("/dev/disk")?;
    let end = number.find(|c: char| !c.is_ascii_digit());
    let container = &number[..end.unwrap_or(number.len())];
    let folder = line.split_once("% ")?.1.trim_start();
    Some(Disk {
        device: format!("/dev/disk{container}"),
        folder: PathBuf::from(folder),
    })
}

pub fn programs(tools: &OsStr) -> BTreeMap<String, Bytes> {
    let all = processes(tools).unwrap_or_default();
    let mut found: BTreeMap<String, Bytes> = BTreeMap::new();
    for process in all {
        let mut parts = process.program.split('/');
        let app = parts.clone().find_map(|part| part.strip_suffix(".app"));
        let name = app.or_else(|| parts.next_back()).unwrap_or_default();
        let sum = found.entry(name.to_owned()).or_default();
        *sum = sum.plus(process.ram);
    }
    found
}

pub struct Tree {
    members: Vec<(u32, u64)>,
    but: u32,
}

impl Tree {
    pub fn new(job: &Job, but: u32) -> Self {
        Self {
            members: std::iter::once((job.pid, job.started))
                .chain(job.left.iter().copied())
                .collect(),
            but,
        }
    }

    pub fn grow(&mut self, all: &[Process]) -> Bytes {
        let key = |process: &Process| (process.pid, process.started);
        self.members
            .retain(|member| all.iter().any(|process| key(process) == *member));
        loop {
            let is_new = |process: &&Process| {
                process.pid != self.but
                    && !self.members.contains(&key(process))
                    && self.members.iter().any(|(pid, _)| *pid == process.parent)
            };
            let new: Vec<_> = all.iter().filter(is_new).map(key).collect();
            if new.is_empty() {
                break;
            }
            self.members.extend(new);
        }
        let mine = all
            .iter()
            .filter(|process| self.members.contains(&key(process)));
        mine.fold(Bytes(0), |sum, process| sum.plus(process.ram))
    }

    pub fn members(&self) -> &[(u32, u64)] {
        &self.members
    }

    pub fn kill(&self) {
        for (pid, _) in &self.members {
            if let Some(pid) = i32::try_from(*pid).ok().and_then(Pid::from_raw) {
                let _ = kill_process(pid, Signal::KILL);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VM_STAT: &str = "Mach Virtual Memory Statistics: (page size of 16384 bytes)
Pages free:                               65536.
Pages active:                            400000.
Pages speculative:                         1000.
Pages purgeable:                          65536.
\"Translation faults\":                 123456789.
File-backed pages:                       131072.
";

    #[test]
    fn memory_kept_for_files_counts_as_free() {
        assert_eq!(free_pages(VM_STAT), Some(Bytes::gib(4)));
        assert_eq!(free_pages("Pages free: 1."), None);
    }

    #[test]
    fn a_process_is_known_by_its_start() {
        let line = "  501   1  20480   3.5 Ss   Thu Dec 25 03:24:17 2026     /Applications/A b.app/Contents/MacOS/A b";
        let process = parse_process(line).unwrap();
        assert_eq!((process.pid, process.parent), (501, 1));
        assert_eq!(process.ram, Bytes::mib(20));
        assert!(process.program.ends_with("/A b"));
        let later = parse_process(&line.replace(":17 ", ":18 ")).unwrap();
        assert_ne!(process.started, later.started);
        assert!(parse_process(&line.replace("Ss", "Z ")).is_none());
        assert!(parse_process("").is_none());
    }

    #[test]
    fn volumes_of_one_container_are_one_disk() {
        let line =
            "/dev/disk3s1s1    971350180  10485760 500000000     3%    /System/Volumes/My Data";
        let disk = parse_disk(line).unwrap();
        assert_eq!(disk.device, "/dev/disk3");
        assert_eq!(disk.folder, Path::new("/System/Volumes/My Data"));
        assert!(parse_disk("devfs  200  200  0  100%  /dev").is_none());
    }

    #[test]
    fn a_job_keeps_the_processes_it_started() {
        let process = |pid, parent| Process {
            pid,
            parent,
            started: 1,
            ram: Bytes(10),
            busy: 0.0,
            program: String::new(),
        };
        let job = Job {
            pid: 5,
            started: 1,
            ..Job::default()
        };
        let mut tree = Tree::new(&job, 9);
        let all = [
            process(1, 0),
            process(5, 1),
            process(7, 6),
            process(6, 5),
            process(9, 5),
        ];
        assert_eq!(tree.grow(&all), Bytes(30), "without the watcher");
        let left = [process(1, 0), process(7, 1), process(8, 1)];
        assert_eq!(tree.grow(&left), Bytes(10), "7 stays after its parents");
        assert_eq!(tree.members(), [(7, 1)]);
        assert_eq!(tree.grow(&[]), Bytes(0));
        assert!(tree.members().is_empty());
    }
}
