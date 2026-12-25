use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{admission::Amounts, bytes::Bytes, mac, machine::Sources, store};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disk {
    pub device: String,
    pub folder: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub pid: u32,
    pub started: u64,
    pub ram: Bytes,
    pub vram: Bytes,
    #[serde(default, skip_serializing_if = "is_default")]
    pub disk: Bytes,
    #[serde(default, skip_serializing_if = "is_default")]
    pub disk_on: Option<Disk>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub cpus: usize,
    #[serde(default, skip_serializing_if = "is_default")]
    pub threads: Vec<usize>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub alone: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub card: Option<String>,
    pub running: bool,
    #[serde(default)]
    pub since: Option<u64>,
    #[serde(default = "unknown")]
    pub program: String,
    #[serde(default = "unknown")]
    pub folder: String,
    #[serde(default, skip_serializing_if = "is_default")]
    pub command: Option<u64>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub watcher: Option<(u32, u64)>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub ended: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub contained: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub left: Vec<(u32, u64)>,
    #[serde(flatten)]
    pub from_a_newer_skep: serde_json::Map<String, serde_json::Value>,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

fn unknown() -> String {
    "?".to_owned()
}

impl Job {
    pub fn unit(&self) -> String {
        format!("skep-{}-{}.scope", self.pid, self.started)
    }

    pub fn is(&self, other: &Self) -> bool {
        (self.pid, self.started) == (other.pid, other.started)
    }

    pub fn state(&self) -> &'static str {
        match (self.running, self.ended) {
            (true, true) => "ended",
            (true, false) => "running",
            _ => "waiting",
        }
    }

    pub fn wants(&self) -> Amounts {
        Amounts {
            ram: self.ram,
            vram: self.vram,
            disk: self.disk,
        }
    }
}

pub fn update<T>(
    sources: &Sources,
    change: impl FnOnce(&mut Vec<Job>) -> Result<T, String>,
) -> Result<T, String> {
    store::update(&folder(sources)?, "jobs", |jobs: &mut Vec<Job>| {
        let all = match &sources.mac {
            Some(tools) => Some(mac::processes(tools)?),
            None => None,
        };
        let lives = |(pid, at)| {
            let started = match &all {
                Some(all) => mac::started(all, pid),
                None => started(sources, pid),
            };
            started == Some(at)
        };
        jobs.retain_mut(|job| {
            job.ended = !lives((job.pid, job.started));
            !job.ended || job.watcher.is_some_and(lives)
        });
        change(jobs)
    })
}

pub fn folder(sources: &Sources) -> Result<PathBuf, String> {
    let runtime = sources.runtime.as_ref();
    Ok(runtime.ok_or("XDG_RUNTIME_DIR is not set")?.join("skep"))
}

pub fn started(sources: &Sources, pid: u32) -> Option<u64> {
    if let Some(tools) = &sources.mac {
        return mac::started(&mac::processes(tools).ok()?, pid);
    }
    let stat = fs::read_to_string(sources.processes.join(format!("{pid}/stat"))).ok()?;
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace();
    if fields.next()? == "Z" {
        return None;
    }
    fields.nth(18)?.parse().ok()
}

pub fn group(sources: &Sources, job: &Job) -> Option<PathBuf> {
    let pid = job.watcher.map_or(job.pid, |(pid, _)| pid);
    let groups = fs::read_to_string(sources.processes.join(format!("{pid}/cgroup"))).ok()?;
    let group = groups.lines().find_map(|line| line.strip_prefix("0::/"))?;
    group
        .ends_with(&job.unit())
        .then(|| sources.cgroups.join(group))
}

pub fn ram_used(sources: &Sources, job: &Job) -> Bytes {
    let group = group(sources, job);
    group
        .and_then(|group| memory_of(&group))
        .unwrap_or_default()
}

pub fn memory_of(group: &Path) -> Option<Bytes> {
    let stat = fs::read_to_string(group.join("memory.stat")).ok()?;
    Some(Bytes(field(&stat, "anon ")?).plus(Bytes(field(&stat, "shmem ")?)))
}

pub fn vram_used(sources: &Sources, job: &Job, processes: &[(u32, Bytes)]) -> Bytes {
    let unit = format!("/{}", job.unit());
    let inside = |pid| {
        let groups = sources.processes.join(format!("{pid}/cgroup"));
        fs::read_to_string(groups).is_ok_and(|text| text.contains(&unit))
    };
    processes
        .iter()
        .filter(|(pid, _)| inside(*pid))
        .fold(Bytes(0), |sum, (_, used)| sum.plus(*used))
}

pub fn field(text: &str, name: &str) -> Option<u64> {
    text.lines()
        .find_map(|line| line.strip_prefix(name)?.trim().parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(pid: u32) -> Job {
        Job {
            pid,
            started: 1,
            ram: Bytes::gib(1),
            ..Job::default()
        }
    }

    struct Host(tempfile::TempDir);

    impl Host {
        fn new() -> Self {
            Self(tempfile::tempdir().unwrap())
        }

        fn sources(&self) -> Sources {
            let path = |name| self.0.path().join(name);
            Sources {
                processes: path("proc"),
                cgroups: path("cgroup"),
                runtime: Some(path("run")),
                mac: None,
                ..Sources::default()
            }
        }

        fn write(&self, path: &str, text: &str) {
            let path = self.0.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn process(&self, pid: u32, state: &str, started: u64) {
            let zeros = "0 ".repeat(18);
            self.write(
                &format!("proc/{pid}/stat"),
                &format!("{pid} (a (b) c) {state} {zeros}{started} 0"),
            );
        }
    }

    #[test]
    fn forgets_jobs_whose_process_is_gone() {
        let host = Host::new();
        host.process(1, "S", 1);
        host.process(2, "Z", 1);
        host.process(3, "R", 99);
        let sources = host.sources();
        let all = [1, 2, 3, 4].map(job);
        update(&sources, |jobs| {
            jobs.extend(all.clone());
            Ok(())
        })
        .unwrap();
        let left = update(&sources, |jobs| Ok(jobs.clone())).unwrap();
        assert_eq!(left, all[..1]);
    }

    #[test]
    fn keeps_what_a_newer_skep_wrote_about_a_job() {
        let host = Host::new();
        host.process(1, "S", 1);
        let text = r#"[{"colour":{"r":1},"folder":"/","pid":1,"program":"make","ram":1,"running":true,"since":null,"started":1,"vram":0}]"#;
        host.write("run/skep/jobs.json", text);
        update(&host.sources(), |_| Ok(())).unwrap();
        let kept = fs::read_to_string(host.0.path().join("run/skep/jobs.json")).unwrap();
        assert_eq!(kept, text);
    }

    #[test]
    fn keeps_a_job_whose_command_ended_while_its_watcher_lives() {
        let host = Host::new();
        host.process(8, "S", 3);
        let left = Job {
            watcher: Some((8, 3)),
            ..job(7)
        };
        update(&host.sources(), |jobs| {
            jobs.push(left);
            Ok(())
        })
        .unwrap();
        assert!(update(&host.sources(), |jobs| Ok(jobs[0].ended)).unwrap());
    }

    #[test]
    fn a_refused_change_leaves_the_queue_alone() {
        let host = Host::new();
        host.process(1, "S", 1);
        let sources = host.sources();
        let refused: Result<(), _> = update(&sources, |jobs| {
            jobs.push(job(1));
            Err("no".into())
        });
        assert_eq!(refused, Err("no".into()));
        assert!(update(&sources, |jobs| Ok(jobs.is_empty())).unwrap());
    }

    #[test]
    fn an_unusable_queue_is_an_error_and_not_an_empty_one() {
        let host = Host::new();
        let error = |sources: &Sources| update(sources, |_| Ok(())).unwrap_err();
        host.write("run/skep/jobs.json", "[{");
        assert!(error(&host.sources()).contains("jobs.json"));

        fs::remove_file(host.0.path().join("run/skep/jobs.json")).unwrap();
        fs::create_dir(host.0.path().join("run/skep/jobs.json")).unwrap();
        assert!(error(&host.sources()).contains("jobs.json"));

        let homeless = Sources {
            runtime: None,
            ..host.sources()
        };
        assert_eq!(error(&homeless), "XDG_RUNTIME_DIR is not set");
    }

    #[test]
    fn reads_what_a_job_uses_from_its_own_group() {
        let host = Host::new();
        let sources = host.sources();
        let job = job(7);
        assert_eq!(ram_used(&sources, &job), Bytes(0));

        host.write("proc/7/cgroup", "0::/user/terminal.scope\n");
        host.write(
            "cgroup/user/terminal.scope/memory.stat",
            "anon 5\nshmem 1\n",
        );
        assert_eq!(ram_used(&sources, &job), Bytes(0));

        host.write("proc/7/cgroup", "0::/user/skep-7-1.scope\n");
        host.write(
            "cgroup/user/skep-7-1.scope/memory.stat",
            "anon 4096\nfile 9999\nanon_thp 77\nshmem 1024\n",
        );
        assert_eq!(ram_used(&sources, &job), Bytes(5120));
    }
}
