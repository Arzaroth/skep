use std::{
    fs::{self, File},
    io::ErrorKind,
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use crate::{
    admission::{Amounts, KEEP_FREE, Shortfall, shortfalls},
    bytes::Bytes,
    machine::{Sources, named},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub pid: u32,
    pub started: u64,
    pub ram: Bytes,
    pub vram: Bytes,
    pub running: bool,
    #[serde(default)]
    pub since: Option<u64>,
    #[serde(default = "unknown")]
    pub program: String,
    #[serde(default = "unknown")]
    pub folder: String,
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

    pub fn wants(&self) -> Amounts {
        Amounts {
            ram: self.ram,
            vram: self.vram,
            disk: Bytes(0),
        }
    }
}

pub fn short_for(
    job: &Job,
    jobs: &[Job],
    mut free: Amounts,
    used: impl Fn(&Job) -> Bytes,
) -> Vec<Shortfall> {
    for running in jobs.iter().filter(|other| other.running) {
        free.ram = free.ram.minus(running.ram.minus(used(running)));
        free.vram = free.vram.minus(running.vram);
    }
    let earlier = jobs.iter().take_while(|other| !other.is(job));
    for waiting in earlier.filter(|other| !other.running) {
        let short = shortfalls(waiting.wants(), free, KEEP_FREE);
        let holds = |resource| short.is_empty() || short.iter().any(|s| s.resource == resource);
        if holds("RAM") {
            free.ram = free.ram.minus(waiting.ram);
        }
        if holds("VRAM") {
            free.vram = free.vram.minus(waiting.vram);
        }
    }
    shortfalls(job.wants(), free, KEEP_FREE)
}

pub fn update<T>(
    sources: &Sources,
    change: impl FnOnce(&mut Vec<Job>) -> Result<T, String>,
) -> Result<T, String> {
    let folder = folder(sources)?;
    fs::create_dir_all(&folder).map_err(|e| named(&folder, e))?;
    let lock = folder.join("lock");
    let held = File::create(&lock).map_err(|e| named(&lock, e))?;
    held.lock().map_err(|e| named(&lock, e))?;

    let path = folder.join("jobs.json");
    let mut jobs: Vec<Job> = match fs::read(&path) {
        Ok(text) => serde_json::from_slice(&text).map_err(|e| named(&path, e.into()))?,
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(named(&path, error)),
    };
    jobs.retain(|job| started(sources, job.pid) == Some(job.started));
    let result = change(&mut jobs)?;

    let next = folder.join("jobs.next");
    fs::write(&next, serde_json::json!(jobs).to_string()).map_err(|e| named(&next, e))?;
    fs::rename(&next, &path).map_err(|e| named(&path, e))?;
    Ok(result)
}

fn folder(sources: &Sources) -> Result<PathBuf, String> {
    let runtime = sources.runtime.as_ref();
    Ok(runtime.ok_or("XDG_RUNTIME_DIR is not set")?.join("skep"))
}

pub fn started(sources: &Sources, pid: u32) -> Option<u64> {
    let stat = fs::read_to_string(sources.processes.join(format!("{pid}/stat"))).ok()?;
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace();
    if fields.next()? == "Z" {
        return None;
    }
    fields.nth(18)?.parse().ok()
}

pub fn ram_used(sources: &Sources, job: &Job) -> Bytes {
    let read = || {
        let groups = sources.processes.join(format!("{}/cgroup", job.pid));
        let groups = fs::read_to_string(groups).ok()?;
        let group = groups.lines().find_map(|line| line.strip_prefix("0::/"))?;
        if !group.ends_with(&job.unit()) {
            return None;
        }
        let stat = fs::read_to_string(sources.cgroups.join(group).join("memory.stat")).ok()?;
        let field = |name| {
            stat.lines()
                .find_map(|line| line.strip_prefix(name)?.trim().parse().ok())
                .map(Bytes)
        };
        Some(field("anon ")?.plus(field("shmem ")?))
    };
    read().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: Amounts = Amounts {
        ram: Bytes::gib(20),
        vram: Bytes::gib(10),
        disk: Bytes(0),
    };

    fn job(pid: u32, ram: u64, vram: u64) -> Job {
        Job {
            pid,
            started: 1,
            ram: Bytes::gib(ram),
            vram: Bytes::gib(vram),
            running: false,
            since: None,
            program: "make".into(),
            folder: "/work".into(),
        }
    }

    fn running(pid: u32, ram: u64, vram: u64) -> Job {
        Job {
            running: true,
            ..job(pid, ram, vram)
        }
    }

    fn short(jobs: &[Job], used: u64) -> Vec<&'static str> {
        let job = jobs.last().unwrap();
        short_for(job, jobs, FREE, |_| Bytes::gib(used))
            .iter()
            .map(|short| short.resource)
            .collect()
    }

    #[test]
    fn a_running_job_counts_at_the_size_it_asked_for() {
        assert!(short(&[job(2, 10, 0)], 0).is_empty());
        assert_eq!(short(&[running(1, 8, 0), job(2, 10, 0)], 0), ["RAM"]);
    }

    #[test]
    fn memory_a_running_job_already_uses_is_not_counted_twice() {
        assert!(short(&[running(1, 8, 0), job(2, 10, 0)], 6).is_empty());
        assert!(short(&[running(1, 8, 0), job(2, 10, 0)], 9).is_empty());
    }

    #[test]
    fn a_small_job_does_not_overtake_one_waiting_for_the_same_memory() {
        assert_eq!(short(&[job(1, 30, 0), job(2, 1, 0)], 0), ["RAM"]);
    }

    #[test]
    fn a_job_waiting_for_the_gpu_does_not_hold_up_the_others() {
        assert!(short(&[job(1, 12, 14), job(2, 10, 0)], 0).is_empty());
        assert_eq!(short(&[job(1, 12, 14), job(2, 10, 1)], 0), ["VRAM"]);
    }

    #[test]
    fn an_earlier_job_about_to_start_keeps_its_room() {
        assert_eq!(short(&[job(1, 10, 6), job(2, 10, 6)], 0), ["RAM", "VRAM"]);
    }

    #[test]
    fn a_later_job_never_holds_up_an_earlier_one() {
        let jobs = [job(1, 10, 0), job(2, 30, 0)];
        assert!(short_for(&jobs[0], &jobs, FREE, |_| Bytes(0)).is_empty());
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
        let all = [1, 2, 3, 4].map(|pid| job(pid, 1, 0));
        update(&sources, |jobs| {
            jobs.extend(all.clone());
            Ok(())
        })
        .unwrap();
        let left = update(&sources, |jobs| Ok(jobs.clone())).unwrap();
        assert_eq!(left, all[..1]);
    }

    #[test]
    fn a_refused_change_leaves_the_queue_alone() {
        let host = Host::new();
        host.process(1, "S", 1);
        let sources = host.sources();
        let refused: Result<(), _> = update(&sources, |jobs| {
            jobs.push(job(1, 1, 0));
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
        let job = job(7, 1, 0);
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
