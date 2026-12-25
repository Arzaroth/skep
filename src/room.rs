use std::{collections::BTreeMap, fmt};

use serde::Serialize;

use crate::{
    admission::{Amounts, Shortfall, shortfalls},
    bytes::Bytes,
    machine::Space,
    queue::Job,
    settings::Kept,
};

pub const PASSABLE_SECONDS: u64 = 10 * 60;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Room {
    pub ram: Bytes,
    pub cards: BTreeMap<String, Bytes>,
    pub disks: BTreeMap<String, Space>,
    pub threads: usize,
    pub kept: Kept,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Used {
    pub ram: Bytes,
    pub vram: Bytes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Reason {
    Short {
        #[serde(flatten)]
        short: Shortfall,
        #[serde(skip_serializing_if = "Option::is_none")]
        behind: Option<u32>,
    },
    Threads {
        wanted: usize,
        free: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        behind: Option<u32>,
    },
    WantsAlone {
        jobs: Vec<u32>,
    },
    BehindAlone {
        job: u32,
    },
    Reserved {
        seconds: u64,
    },
}

impl Reason {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Short { short, .. } => short.resource,
            Self::Threads { .. } => "CPU",
            Self::WantsAlone { .. } => "wants alone",
            Self::BehindAlone { .. } => "behind alone",
            Self::Reserved { .. } => "reserved",
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = |behind: &Option<u32>| {
            behind.map_or(String::new(), |pid| {
                format!(", job {pid} waits for it first")
            })
        };
        match self {
            Self::Short { short, behind } => write!(
                f,
                "{} of {} ({} left after the jobs before it, {} kept back{})",
                short.wanted,
                short.resource,
                short.free,
                short.kept,
                place(behind)
            ),
            Self::Threads {
                wanted,
                free,
                behind,
            } => write!(
                f,
                "{} ({free} left after the jobs before it{})",
                threads(*wanted),
                place(behind)
            ),
            Self::WantsAlone { jobs } => {
                let jobs: Vec<_> = jobs.iter().map(u32::to_string).collect();
                write!(f, "the machine to itself (after {})", jobs.join(", "))
            }
            Self::BehindAlone { job } => write!(f, "job {job}, which runs alone, to end"),
            Self::Reserved { seconds } => {
                write!(f, "its owner, who keeps the machine for {}", left(*seconds))
            }
        }
    }
}

pub fn threads(count: usize) -> String {
    let s = if count == 1 { "" } else { "s" };
    format!("{count} processor thread{s}")
}

pub fn age(seconds: u64) -> String {
    let units = [(86400, 'd'), (3600, 'h'), (60, 'm')];
    let (size, unit) = units
        .into_iter()
        .find(|(size, _)| seconds >= *size)
        .unwrap_or((1, 's'));
    format!("{}{unit}", seconds / size)
}

pub fn left(seconds: u64) -> String {
    let minutes = seconds.div_ceil(60);
    match (minutes / 60, minutes % 60) {
        _ if seconds < 60 => format!("{seconds}s"),
        (0, minutes) => format!("{minutes}m"),
        (hours, 0) => format!("{hours}h"),
        (hours, minutes) => format!("{hours}h {minutes}m"),
    }
}

pub fn explain(reasons: &[Reason]) -> String {
    let reasons: Vec<_> = reasons.iter().map(Reason::to_string).collect();
    reasons.join(" and ")
}

#[derive(Clone, Default)]
struct Plan {
    room: Room,
    busy: Vec<u32>,
    alone: Option<u32>,
    held: BTreeMap<&'static str, u32>,
}

impl Plan {
    fn best_card(&self) -> Option<(&String, Bytes)> {
        let cards = self.room.cards.iter().map(|(card, free)| (card, *free));
        cards.max_by_key(|(_, free)| *free)
    }

    fn refuses(&self, job: &Job) -> Vec<Reason> {
        let mut reasons = Vec::new();
        if let Some(seconds) = self.room.kept.closed_for {
            reasons.push(Reason::Reserved { seconds });
        }
        if let Some(job) = self.alone {
            reasons.push(Reason::BehindAlone { job });
        } else if job.alone && !self.busy.is_empty() {
            reasons.push(Reason::WantsAlone {
                jobs: self.busy.clone(),
            });
        }
        let disk = job.disk_on.as_ref().map(|disk| self.disk(&disk.device));
        let disk = disk.unwrap_or_default();
        let free = Amounts {
            ram: self.room.ram,
            vram: self.best_card().map_or(Bytes(0), |(_, free)| free),
            disk: disk.free,
        };
        let shorts = shortfalls(job.wants(), free, self.room.kept.free.amounts(disk.total));
        reasons.extend(shorts.into_iter().map(|short| Reason::Short {
            behind: self.held.get(short.resource).copied(),
            short,
        }));
        if job.cpus > self.room.threads {
            reasons.push(Reason::Threads {
                wanted: job.cpus,
                free: self.room.threads,
                behind: self.held.get("CPU").copied(),
            });
        }
        reasons
    }

    fn disk(&self, device: &str) -> Space {
        self.room.disks.get(device).copied().unwrap_or_default()
    }

    fn take_disk(&mut self, job: &Job) {
        if let Some(disk) = &job.disk_on {
            let mut left = self.disk(&disk.device);
            left.free = left.free.minus(job.disk);
            self.room.disks.insert(disk.device.clone(), left);
        }
    }

    fn take_card(&mut self, amount: Bytes, card: Option<&String>) {
        for (name, free) in &mut self.room.cards {
            if card.is_none_or(|card| card == name) {
                *free = free.minus(amount);
            }
        }
    }

    fn run(&mut self, job: &Job, used: Used) {
        self.busy.push(job.pid);
        if job.alone {
            self.alone = Some(job.pid);
        }
        self.room.ram = self.room.ram.minus(job.ram.minus(used.ram));
        self.room.threads = self.room.threads.saturating_sub(job.cpus);
        self.take_disk(job);
        self.take_card(job.vram.minus(used.vram), job.card.as_ref());
    }

    fn give_back(&mut self, job: &Job, used: Used) {
        self.room.ram = self.room.ram.plus(used.ram);
        for (name, free) in &mut self.room.cards {
            if job.card.as_ref().is_none_or(|card| card == name) {
                *free = free.plus(used.vram);
            }
        }
    }

    fn start(&mut self, job: &Job) {
        let card = self.best_card().map(|(card, _)| card.clone());
        let job = Job {
            card,
            ..job.clone()
        };
        self.run(&job, Used::default());
    }

    fn hold(&mut self, job: &Job, reasons: &[Reason]) {
        for reason in reasons {
            match reason {
                Reason::WantsAlone { .. } => self.alone = Some(job.pid),
                Reason::BehindAlone { .. } | Reason::Reserved { .. } => {}
                Reason::Threads { .. } => {
                    self.room.threads = self.room.threads.saturating_sub(job.cpus);
                    self.held.entry("CPU").or_insert(job.pid);
                }
                Reason::Short { short, .. } => {
                    match short.resource {
                        "RAM" => self.room.ram = self.room.ram.minus(job.ram),
                        "VRAM" => {
                            let card = self.best_card().map(|(card, _)| card.clone());
                            self.take_card(job.vram, card.as_ref());
                        }
                        _ => self.take_disk(job),
                    }
                    self.held.entry(short.resource).or_insert(job.pid);
                }
            }
        }
    }
}

pub struct Verdict {
    pub reasons: Vec<Reason>,
    pub card: Option<String>,
}

pub fn verdict(
    job: &Job,
    jobs: &[Job],
    free: &Room,
    now: u64,
    used: impl Fn(&Job) -> Used,
) -> Verdict {
    let mut plan = Plan {
        room: free.clone(),
        ..Plan::default()
    };
    let mut once_jobs_end = plan.clone();
    for running in jobs.iter().filter(|other| other.running && !other.ended) {
        let used = used(running);
        plan.run(running, used);
        once_jobs_end.give_back(running, used);
    }
    let earlier = jobs.iter().take_while(|other| !other.is(job));
    for waiting in earlier.filter(|other| !other.running) {
        let reasons = plan.refuses(waiting);
        let waited = now.saturating_sub(waiting.since.unwrap_or(0));
        if reasons.is_empty() {
            plan.start(waiting);
        } else if waited >= PASSABLE_SECONDS && once_jobs_end.refuses(waiting).is_empty() {
            plan.hold(waiting, &reasons);
        }
    }
    Verdict {
        reasons: plan.refuses(job),
        card: plan
            .best_card()
            .filter(|_| job.vram > Bytes(0))
            .map(|(card, _)| card.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::Disk;

    const SSD: Space = Space {
        total: Bytes::gib(400),
        free: Bytes::gib(100),
    };

    fn room() -> Room {
        Room {
            ram: Bytes::gib(20),
            cards: [("a".into(), Bytes::gib(10))].into(),
            disks: [("ssd".into(), SSD)].into(),
            threads: 16,
            kept: Kept::default(),
        }
    }

    fn job(pid: u32, ram: u64, vram: u64) -> Job {
        Job {
            pid,
            started: 1,
            ram: Bytes::gib(ram),
            vram: Bytes::gib(vram),
            since: Some(0),
            ..Job::default()
        }
    }

    fn running(pid: u32, ram: u64, vram: u64) -> Job {
        Job {
            running: true,
            ..job(pid, ram, vram)
        }
    }

    fn short_at(now: u64, jobs: &[Job], used: u64) -> Vec<&'static str> {
        let used = |_: &Job| Used {
            ram: Bytes::gib(used),
            vram: Bytes(0),
        };
        names(&verdict(jobs.last().unwrap(), jobs, &room(), now, used))
    }

    fn names(verdict: &Verdict) -> Vec<&'static str> {
        verdict.reasons.iter().map(Reason::kind).collect()
    }

    fn short(jobs: &[Job], used: u64) -> Vec<&'static str> {
        short_at(PASSABLE_SECONDS, jobs, used)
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
    fn a_small_job_passes_a_stuck_one_until_that_one_has_waited_long() {
        let jobs = [running(1, 10, 0), job(2, 20, 0), job(3, 1, 0)];
        assert!(short_at(PASSABLE_SECONDS - 1, &jobs, 10).is_empty());
        assert_eq!(short_at(PASSABLE_SECONDS, &jobs, 10), ["RAM"]);
    }

    #[test]
    fn a_job_held_back_names_the_one_it_waits_behind() {
        let jobs = [running(1, 10, 0), job(2, 20, 0), job(3, 1, 0)];
        let used = |_: &Job| Used {
            ram: Bytes::gib(10),
            vram: Bytes(0),
        };
        let why = |job| explain(&verdict(job, &jobs, &room(), PASSABLE_SECONDS, used).reasons);
        assert_eq!(
            why(&jobs[1]),
            "20 GiB of RAM (20 GiB left after the jobs before it, 4 GiB kept back)"
        );
        assert_eq!(
            why(&jobs[2]),
            "1 GiB of RAM (0 KiB left after the jobs before it, 4 GiB kept back, \
             job 2 waits for it first)"
        );
    }

    #[test]
    fn a_job_of_unknown_age_holds_its_place() {
        let old = Job {
            since: None,
            ..job(2, 20, 0)
        };
        let jobs = [running(1, 10, 0), old, job(3, 1, 0)];
        assert_eq!(short_at(1_800_000_000, &jobs, 10), ["RAM"]);
    }

    #[test]
    fn a_job_that_no_ending_job_would_help_never_holds_the_others() {
        assert!(short(&[job(1, 30, 0), job(2, 1, 0)], 0).is_empty());
        let jobs = [running(1, 10, 0), job(2, 27, 0), job(3, 1, 0)];
        assert!(short(&jobs, 10).is_empty());
        let jobs = [running(1, 10, 0), job(2, 20, 14), job(3, 1, 0)];
        assert!(short(&jobs, 10).is_empty());
    }

    #[test]
    fn passing_never_takes_what_a_running_job_was_promised() {
        let jobs = [running(1, 15, 0), job(2, 14, 0), job(3, 2, 0)];
        assert_eq!(short_at(0, &jobs, 0), ["RAM"]);
    }

    #[test]
    fn a_job_waiting_for_the_gpu_does_not_hold_up_the_others() {
        let jobs = |vram| [running(1, 0, 6), job(2, 12, 8), job(3, 10, vram)];
        assert!(short(&jobs(0), 0).is_empty());
        assert_eq!(short(&jobs(1), 0), ["VRAM"]);
    }

    #[test]
    fn an_earlier_job_about_to_start_keeps_its_room() {
        assert_eq!(short(&[job(1, 10, 6), job(2, 10, 6)], 0), ["RAM", "VRAM"]);
    }

    #[test]
    fn a_later_job_never_holds_up_an_earlier_one() {
        let jobs = [job(1, 10, 0), job(2, 30, 0)];
        let verdict = verdict(&jobs[0], &jobs, &room(), 0, |_| Used::default());
        assert!(verdict.reasons.is_empty());
    }

    #[test]
    fn a_job_whose_command_ended_counts_only_what_it_still_uses() {
        let left = Job {
            ended: true,
            alone: true,
            ..running(1, 15, 0)
        };
        assert!(short(&[left, job(2, 14, 0)], 0).is_empty());
    }

    #[test]
    fn jobs_on_different_cards_do_not_share_their_memory() {
        let mut room = room();
        room.cards.insert("b".into(), Bytes::gib(9));
        let on_a = Job {
            card: Some("a".into()),
            ..running(1, 1, 8)
        };
        let of = |jobs: &[Job], room: &Room, vram| {
            let used = |_: &Job| Used {
                ram: Bytes(0),
                vram: Bytes::gib(vram),
            };
            let verdict = verdict(jobs.last().unwrap(), jobs, room, PASSABLE_SECONDS, used);
            (names(&verdict), verdict.card)
        };
        let jobs = [on_a.clone(), job(2, 1, 8)];
        assert_eq!(of(&jobs, &room, 0), (vec![], Some("b".into())));
        let unknown = [running(1, 1, 8), job(2, 1, 8)];
        assert_eq!(of(&unknown, &room, 0).0, ["VRAM"]);

        room.cards.insert("a".into(), Bytes::gib(8));
        let jobs = [on_a.clone(), job(2, 1, 8), job(3, 1, 7)];
        assert_eq!(of(&jobs, &room, 8), (vec![], Some("a".into())));
        room.cards.insert("b".into(), Bytes::gib(1));
        room.cards.insert("a".into(), Bytes::gib(2));
        let jobs = [on_a, job(2, 1, 9), job(3, 1, 1)];
        assert_eq!(of(&jobs, &room, 8).0, ["VRAM"]);
        assert_eq!(of(&[job(1, 1, 0)], &room, 0).1, None);
    }

    #[test]
    fn promised_disk_counts_on_its_own_disk_only() {
        let writes = |pid, disk, device: &str| Job {
            disk: Bytes::gib(disk),
            disk_on: Some(Disk {
                device: device.into(),
                folder: "/".into(),
            }),
            ..job(pid, 1, 0)
        };
        let first = Job {
            running: true,
            ..writes(1, 50, "ssd")
        };
        assert!(short(&[first.clone(), writes(2, 30, "ssd")], 0).is_empty());
        assert_eq!(short(&[first.clone(), writes(2, 31, "ssd")], 0), ["disk"]);
        assert_eq!(short(&[first, writes(2, 1, "usb")], 0), ["disk"]);
        let earlier = [writes(1, 60, "ssd"), writes(2, 30, "ssd")];
        assert_eq!(short(&earlier, 0), ["disk"]);
    }

    #[test]
    fn a_reserved_machine_starts_nothing_and_a_reserved_part_stays_free() {
        let mut room = room();
        let why = |room: &Room, ram| {
            let jobs = [job(1, ram, 0)];
            explain(&verdict(&jobs[0], &jobs, room, 0, |_| Used::default()).reasons)
        };
        room.kept.free.ram = Bytes::gib(10);
        assert_eq!(why(&room, 10), "");
        assert!(why(&room, 11).contains("10 GiB kept back"));
        room.kept.closed_for = Some(5400);
        assert_eq!(why(&room, 1), "its owner, who keeps the machine for 1h 30m");
    }

    #[test]
    fn time_left_is_rounded_up() {
        let shown = [59, 60, 61, 3599, 3600, 7199, 7261].map(left);
        assert_eq!(shown, ["59s", "1m", "2m", "1h", "1h", "2h", "2h 2m"]);
    }

    #[test]
    fn processor_threads_are_shared_out() {
        let on = |job: Job, cpus| Job { cpus, ..job };
        let first = on(running(1, 1, 0), 10);
        assert!(short(&[first.clone(), on(job(2, 1, 0), 6)], 0).is_empty());
        assert!(short(&[first.clone(), job(2, 1, 0)], 0).is_empty());
        let jobs = [first, on(job(2, 1, 0), 8), on(job(3, 1, 0), 1)];
        assert_eq!(short(&jobs[..2], 0), ["CPU"]);
        assert!(short_at(0, &jobs, 0).is_empty());
        assert_eq!(short(&jobs, 0), ["CPU"]);
        let said = explain(&verdict(&jobs[2], &jobs, &room(), 600, |_| Used::default()).reasons);
        assert_eq!(
            said,
            "1 processor thread (0 left after the jobs before it, job 2 waits for it first)"
        );
    }

    #[test]
    fn a_job_that_runs_alone_waits_for_the_others_and_holds_them() {
        let alone = |job: Job| Job { alone: true, ..job };
        let jobs = [running(1, 1, 0), alone(job(2, 1, 0)), job(3, 1, 0)];
        assert_eq!(short(&jobs[..2], 0), ["wants alone"]);
        assert!(short_at(0, &jobs, 0).is_empty());
        assert_eq!(short(&jobs, 0), ["behind alone"]);
        assert_eq!(
            short(&[alone(job(2, 1, 0)), job(3, 1, 0)], 0),
            ["behind alone"]
        );
        assert_eq!(
            short(&[alone(running(1, 1, 0)), job(3, 1, 0)], 0),
            ["behind alone"]
        );
        assert_eq!(
            short(&[job(1, 1, 0), alone(job(2, 1, 0))], 0),
            ["wants alone"]
        );
        let jobs = [alone(running(1, 1, 0)), job(2, 1, 0), job(3, 1, 0)];
        assert_eq!(short(&jobs, 0), ["behind alone"]);
        let said = |reason: Reason| reason.to_string();
        assert_eq!(
            said(Reason::WantsAlone { jobs: vec![4, 5] }),
            "the machine to itself (after 4, 5)"
        );
        assert_eq!(
            said(Reason::BehindAlone { job: 4 }),
            "job 4, which runs alone, to end"
        );
    }
}
