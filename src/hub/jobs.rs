use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write, copy},
    path::{Path, PathBuf},
    sync::{Condvar, Mutex, MutexGuard},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{Answer, Ask, Seen, auth::name_at_random};
use crate::{
    admission::{Amounts, shortfalls},
    bytes::Bytes,
    machine::named,
    project::{Snapshot, accepts},
    report::{Card, Report},
    room::threads,
    run::{RUN_FAILED, now},
    store,
};

pub const ANYWHERE: &str = "any";
pub const MOST_CHUNK: u64 = 1 << 20;
const MOST_LOG: u64 = 256 << 20;
const MOST_FILE: u64 = 4 << 30;
const MOST_ORDER: u64 = 256 << 10;
const WAIT: u32 = 20;
const LOOK_AGAIN: u32 = 5;
const UNHEARD: u32 = 10;
const SILENT: u32 = 60;
const SLOWEST_SEND: u32 = 3600;
const FRESH: u64 = 45;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Order {
    pub id: String,
    pub from: String,
    pub on: String,
    pub snapshot: Snapshot,
    pub command: Vec<String>,
    pub bring: Vec<String>,
    pub ram: Bytes,
    pub vram: Bytes,
    pub disk: Bytes,
    pub cpus: usize,
    pub alone: bool,
    pub max_wait: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Takes {
    pub projects: Vec<String>,
    pub ram: Option<Bytes>,
    pub cpus: Option<usize>,
    pub known: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Out = 1,
    Err = 2,
    End = 3,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct End {
    pub code: u8,
    pub error: Option<String>,
    pub files: bool,
}

pub fn frame(kind: Kind, bytes: &[u8]) -> Vec<u8> {
    let size = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
    let mut frame = vec![kind as u8];
    frame.extend(size.to_be_bytes());
    frame.extend(bytes);
    frame
}

pub fn next_frame(from: &mut Vec<u8>) -> Option<(u8, Vec<u8>)> {
    let size: [u8; 4] = from.get(1..5)?.try_into().ok()?;
    let end = 5 + u32::from_be_bytes(size) as usize;
    let bytes = from.get(5..end)?.to_vec();
    let kind = from[0];
    from.drain(..end);
    Some((kind, bytes))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Sending,
    Ready,
    Taken,
    Ended,
}

struct Kept {
    order: Order,
    stage: Stage,
    size: u64,
    sender: Instant,
    worker: Instant,
    offered: Option<Instant>,
}

impl Kept {
    fn heard(&mut self) {
        self.worker = Instant::now();
        self.offered = None;
    }
}

pub struct Jobs {
    folder: PathBuf,
    kept: Mutex<BTreeMap<String, Kept>>,
    changed: Condvar,
    second: Duration,
    most_log: u64,
}

type Answered = Result<Answer, String>;
type SeenNow<'a> = dyn Fn() -> Result<BTreeMap<String, Seen>, String> + 'a;

impl Jobs {
    pub fn new(folder: &Path, second: Duration) -> Self {
        Self {
            folder: folder.join("jobs"),
            kept: Mutex::new(BTreeMap::new()),
            changed: Condvar::new(),
            second,
            most_log: MOST_LOG,
        }
    }

    pub fn forget_all(&self) -> Result<(), String> {
        if self.folder.exists() {
            fs::remove_dir_all(&self.folder).map_err(|e| named(&self.folder, e))?;
        }
        Ok(())
    }

    fn file(&self, id: &str, name: &str) -> PathBuf {
        self.folder.join(id).join(name)
    }

    fn kept(&self) -> MutexGuard<'_, BTreeMap<String, Kept>> {
        let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        self.sweep(&mut kept);
        kept
    }

    fn sweep(&self, kept: &mut BTreeMap<String, Kept>) {
        for (id, job) in kept.iter_mut() {
            let is_open = matches!(job.stage, Stage::Ready | Stage::Taken);
            if is_open && job.worker.elapsed() > self.second * SILENT {
                self.end(id, job, format!("{} stopped answering", job.order.on));
            }
        }
        kept.retain(|id, job| {
            let most = match job.stage {
                Stage::Sending => SLOWEST_SEND,
                _ => SILENT,
            };
            let is_kept = job.sender.elapsed() <= self.second * most;
            if !is_kept {
                let _ = fs::remove_dir_all(self.folder.join(id));
            }
            is_kept
        });
    }

    fn end(&self, id: &str, job: &mut Kept, why: String) {
        let end = End {
            code: RUN_FAILED,
            error: Some(why),
            files: false,
        };
        let bytes = frame(Kind::End, json!(end).to_string().as_bytes());
        if let Ok(size) = append(&self.file(id, "log"), &bytes) {
            job.size = size;
        }
        job.stage = Stage::Ended;
    }

    fn until<T>(
        &self,
        mut look: impl FnMut(&mut BTreeMap<String, Kept>) -> Option<T>,
    ) -> Option<T> {
        let since = Instant::now();
        let mut kept = self.kept();
        loop {
            if let Some(found) = look(&mut kept) {
                return Some(found);
            }
            let left = (self.second * WAIT).checked_sub(since.elapsed())?;
            let left = left.min(self.second * LOOK_AGAIN);
            let waited = self.changed.wait_timeout(kept, left);
            kept = waited.unwrap_or_else(|e| e.into_inner()).0;
            self.sweep(&mut kept);
        }
    }

    pub fn answer(
        &self,
        machine: &str,
        ask: &Ask,
        body: &mut dyn Read,
        seen: &SeenNow,
    ) -> Answered {
        let path = ask.path.strip_prefix("/api/").unwrap_or_default();
        let words: Vec<_> = path.split('/').collect();
        match (ask.method.as_str(), &words[..]) {
            ("POST", ["jobs"]) => self.open(machine, body, seen),
            ("GET", ["work"]) => self.work(machine),
            ("POST", ["jobs", id, "code"]) => self.take_code(machine, id, body),
            ("GET", ["jobs", id, "code"]) => self.give_code(machine, id),
            ("POST", ["jobs", id, "log"]) => self.take_log(machine, id, ask, body),
            ("GET", ["jobs", id, "log"]) => self.give_log(machine, id, ask),
            ("POST", ["jobs", id, "files"]) => self.take_files(machine, id, body),
            ("GET", ["jobs", id, "files"]) => {
                self.give(id, "files", |job| job.order.from == machine)
            }
            ("POST", ["jobs", id, "stop"]) => self.stop(machine, id),
            _ => Ok(Answer::refused(404, "there is nothing here")),
        }
    }

    fn open(&self, machine: &str, body: &mut dyn Read, seen: &SeenNow) -> Answered {
        let order: Result<Order, _> = serde_json::from_reader(body.take(MOST_ORDER));
        let mut order = match order {
            Ok(order) => order,
            Err(error) => return Ok(Answer::refused(400, &error.to_string())),
        };
        let seen = seen()?;
        let on = match choose(&order, &seen, now()) {
            Ok(on) => on,
            Err(why) => return Ok(Answer::refused(409, &why)),
        };
        let takes = seen[&on].report.takes.clone().unwrap_or_default();
        let known = takes.known.get(&order.snapshot.project);
        let id = name_at_random()?;
        let folder = self.folder.join(&id);
        store::make_folder(&folder)?;
        let answer = json!({ "id": id, "machine": on, "known": known });
        order.id.clone_from(&id);
        order.from = machine.to_owned();
        order.on = on;
        let job = Kept {
            order,
            stage: Stage::Sending,
            size: 0,
            sender: Instant::now(),
            worker: Instant::now(),
            offered: None,
        };
        self.kept().insert(id, job);
        Ok(Answer::json(200, &answer))
    }

    fn work(&self, machine: &str) -> Answered {
        let is_lost = |job: &Kept| {
            let offered = job.offered.filter(|_| job.stage == Stage::Taken);
            offered.is_some_and(|at| at.elapsed() > self.second * UNHEARD)
        };
        let order = self.until(|kept| {
            let mut mine = kept.values_mut().filter(|job| job.order.on == machine);
            let job = mine.find(|job| job.stage == Stage::Ready || is_lost(job))?;
            if job.stage == Stage::Ready {
                job.stage = Stage::Taken;
                job.worker = Instant::now();
            }
            job.offered = Some(Instant::now());
            Some(job.order.clone())
        });
        Ok(Answer::json(200, &json!(order)))
    }

    fn take_code(&self, machine: &str, id: &str, body: &mut dyn Read) -> Answered {
        let is_mine = |job: &Kept| job.order.from == machine && job.stage == Stage::Sending;
        if !self.kept().get(id).is_some_and(is_mine) {
            return Ok(gone());
        }
        if let Some(refused) = save(body, &self.file(id, "code"), MOST_FILE)? {
            return Ok(refused);
        }
        if let Some(job) = self.kept().get_mut(id) {
            job.stage = Stage::Ready;
            job.sender = Instant::now();
            job.worker = Instant::now();
        }
        self.changed.notify_all();
        Ok(done())
    }

    fn take_log(&self, machine: &str, id: &str, ask: &Ask, body: &mut dyn Read) -> Answered {
        let mut bytes = Vec::new();
        let read = body.take(MOST_CHUNK + 1).read_to_end(&mut bytes);
        if !read.is_ok_and(|size| size as u64 <= MOST_CHUNK) {
            return Ok(Answer::refused(400, "cannot read this output"));
        }
        let mut kept = self.kept();
        let is_mine = |job: &&mut Kept| job.order.on == machine && job.stage == Stage::Taken;
        let Some(job) = kept.get_mut(id).filter(is_mine) else {
            return Ok(gone());
        };
        job.heard();
        let at = ask.number("at").unwrap_or(job.size);
        if at.saturating_add(bytes.len() as u64) > job.size {
            if at != job.size {
                return Ok(Answer::refused(409, "a part of the output is missing"));
            }
            if job.size > self.most_log {
                self.end(id, job, "stopped, its output is too long".into());
                self.changed.notify_all();
                return Ok(Answer::refused(413, "the output is too long"));
            }
            job.size = append(&self.file(id, "log"), &bytes)?;
        }
        if ask.number("end").is_some() {
            job.stage = Stage::Ended;
        }
        drop(kept);
        self.changed.notify_all();
        Ok(done())
    }

    fn give_log(&self, machine: &str, id: &str, ask: &Ask) -> Answered {
        let from = ask.number("from").unwrap_or(0);
        let look = |kept: &mut BTreeMap<String, Kept>| {
            let Some(job) = kept.get_mut(id).filter(|job| job.order.from == machine) else {
                return Some(None);
            };
            job.sender = Instant::now();
            (job.size > from).then_some(Some(()))
        };
        match self.until(look) {
            Some(None) => return Ok(gone()),
            None => return Ok(Answer::bytes(Vec::new())),
            Some(Some(())) => {}
        }
        let path = self.file(id, "log");
        let mut bytes = Vec::new();
        let read = File::open(&path).and_then(|mut file| {
            file.seek(SeekFrom::Start(from))?;
            file.take(MOST_CHUNK).read_to_end(&mut bytes)
        });
        read.map_err(|e| named(&path, e))?;
        Ok(Answer::bytes(bytes))
    }

    fn take_files(&self, machine: &str, id: &str, body: &mut dyn Read) -> Answered {
        let is_mine = |job: &Kept| job.order.on == machine && job.stage == Stage::Taken;
        if !self.kept().get(id).is_some_and(is_mine) {
            return Ok(gone());
        }
        let refused = save(body, &self.file(id, "files"), MOST_FILE)?;
        Ok(refused.unwrap_or_else(done))
    }

    fn give_code(&self, machine: &str, id: &str) -> Answered {
        let is_mine = |job: &&mut Kept| job.order.on == machine;
        if let Some(job) = self.kept().get_mut(id).filter(is_mine) {
            job.heard();
        }
        self.give(id, "code", |job| job.order.on == machine)
    }

    fn give(&self, id: &str, name: &str, is_mine: impl Fn(&Kept) -> bool) -> Answered {
        if !self.kept().get(id).is_some_and(is_mine) {
            return Ok(gone());
        }
        let path = self.file(id, name);
        let mut answer = Answer::bytes(Vec::new());
        answer.file = Some(store::open(&path)?);
        Ok(answer)
    }

    fn stop(&self, machine: &str, id: &str) -> Answered {
        let mut kept = self.kept();
        if kept.get(id).is_some_and(|job| job.order.from == machine) {
            kept.remove(id);
            let _ = fs::remove_dir_all(self.folder.join(id));
        }
        Ok(done())
    }
}

fn done() -> Answer {
    Answer::json(200, &json!({}))
}

fn gone() -> Answer {
    Answer::refused(404, "the hub no longer has this job")
}

fn append(path: &Path, bytes: &[u8]) -> Result<u64, String> {
    let file = OpenOptions::new().create(true).append(true).open(path);
    let size = file.and_then(|mut file| {
        file.write_all(bytes)?;
        Ok(file.metadata()?.len())
    });
    size.map_err(|e| named(path, e))
}

fn save(body: &mut dyn Read, path: &Path, most: u64) -> Result<Option<Answer>, String> {
    let mut file = store::create(path)?;
    let size = copy(&mut body.take(most + 1), &mut file).map_err(|e| named(path, e))?;
    Ok((size > most).then(|| Answer::refused(413, "this is too large to send")))
}

fn choose(order: &Order, seen: &BTreeMap<String, Seen>, now: u64) -> Result<String, String> {
    let wanted = |name: &&String| order.on == ANYWHERE || order.on == **name;
    let names: Vec<_> = seen.keys().filter(wanted).collect();
    if names.is_empty() {
        return Err(format!("the hub knows no machine named {}", order.on));
    }
    let mut able = Vec::new();
    let mut refused = Vec::new();
    for name in names {
        match suits(order, &seen[name], now) {
            Ok(room) => able.push((room, name)),
            Err(why) => refused.push(format!("{name} {why}")),
        }
    }
    let best = able.into_iter().max_by_key(|(room, _)| *room);
    best.map(|(_, name)| name.clone())
        .ok_or_else(|| refused.join(", "))
}

fn suits(order: &Order, seen: &Seen, now: u64) -> Result<(bool, Bytes), String> {
    let report = &seen.report;
    let project = &order.snapshot.project;
    let Some(takes) = &report.takes else {
        return Err("takes no jobs".into());
    };
    if now.saturating_sub(seen.at) > FRESH {
        return Err("stopped reporting".into());
    }
    if let Some(error) = &report.error {
        return Err(format!("fails to read itself: {error}"));
    }
    if !accepts(&takes.projects, project) {
        return Err(format!("does not take jobs of {project}"));
    }
    let most = report.threads.min(takes.cpus.unwrap_or(usize::MAX));
    if order.cpus > most {
        return Err(format!("gives a job {} at most", threads(most)));
    }
    if let Some(most) = takes.ram.filter(|most| order.ram > *most) {
        return Err(format!("gives a job {most} of RAM at most"));
    }
    let keep = Amounts {
        ram: report.ram_kept,
        ..Amounts::default()
    };
    let room = |ram, card: fn(&Card) -> Bytes| Amounts {
        ram,
        vram: report.cards.iter().map(card).max().unwrap_or(Bytes(0)),
        disk: Bytes(0),
    };
    let wants = Amounts {
        ram: order.ram,
        vram: order.vram,
        disk: Bytes(0),
    };
    let total = room(report.ram_total, |card| card.total);
    if let Some(short) = shortfalls(wants, total, keep).first() {
        let has = short.free.minus(short.kept);
        return Err(format!("has {has} of {} for jobs", short.resource));
    }
    let free = room(report.ram_free, |card| card.free);
    let fits = shortfalls(wants, free, keep).is_empty() && !is_waiting(report);
    Ok((fits, report.ram_free))
}

fn is_waiting(report: &Report) -> bool {
    report.jobs.iter().any(|job| job.state == "waiting")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Job;

    const PROJECT: &str = "example.com/me/app";

    fn machine(free: u64) -> Seen {
        Seen {
            at: 1000,
            report: Report {
                threads: 8,
                ram_total: Bytes::gib(32),
                ram_free: Bytes::gib(free),
                ram_kept: Bytes::gib(4),
                takes: Some(Takes {
                    projects: vec!["*".into()],
                    ..Takes::default()
                }),
                ..Report::default()
            },
        }
    }

    fn choice(change: impl Fn(&mut Order, &mut Seen)) -> Result<String, String> {
        let (mut order, mut small) = (Order::default(), machine(8));
        order.on = ANYWHERE.into();
        order.ram = Bytes::gib(2);
        order.snapshot.project = PROJECT.into();
        change(&mut order, &mut small);
        let seen = [("large", machine(20)), ("small", small)];
        choose(
            &order,
            &seen.map(|(name, seen)| (name.to_owned(), seen)).into(),
            1010,
        )
    }

    #[test]
    fn the_machine_with_the_most_room_is_chosen() {
        assert_eq!(choice(|_, _| {}).unwrap(), "large");
        assert_eq!(
            choice(|order, _| order.on = "small".into()).unwrap(),
            "small"
        );
        let busy = |_: &mut Order, small: &mut Seen| {
            small.report.ram_free = Bytes::gib(30);
            small.report.jobs = vec![Job {
                state: "waiting".into(),
                ..Job::default()
            }];
        };
        assert_eq!(choice(busy).unwrap(), "large");
        let full = |order: &mut Order, small: &mut Seen| {
            order.ram = Bytes::gib(25);
            small.report.ram_free = Bytes::gib(21);
        };
        assert_eq!(choice(full).unwrap(), "small", "it waits there");
    }

    #[test]
    fn a_machine_that_cannot_take_the_job_says_why() {
        let why = |change: fn(&mut Order, &mut Seen)| {
            let both = |order: &mut Order, small: &mut Seen| {
                order.on = "small".into();
                change(order, small);
            };
            choice(both).unwrap_err()
        };
        assert_eq!(why(|_, small| small.at = 900), "small stopped reporting");
        assert_eq!(
            why(|order, _| order.cpus = 9),
            "small gives a job 8 processor threads at most"
        );
        assert_eq!(
            why(|order, _| order.vram = Bytes(1)),
            "small has 0 KiB of VRAM for jobs"
        );
        assert_eq!(
            why(|order, _| order.ram = Bytes::gib(29)),
            "small has 28 GiB of RAM for jobs"
        );
        assert_eq!(
            why(|_, small| small.report.takes = Some(Takes::default())),
            "small does not take jobs of example.com/me/app"
        );
        assert_eq!(
            why(|_, small| small.report.error = Some("no meminfo".into())),
            "small fails to read itself: no meminfo"
        );
    }

    fn kept(stage: Stage) -> Kept {
        Kept {
            order: Order {
                on: "small".into(),
                from: "me".into(),
                ..Order::default()
            },
            stage,
            size: 0,
            sender: Instant::now(),
            worker: Instant::now(),
            offered: None,
        }
    }

    #[test]
    fn a_hub_that_cannot_use_its_folder_says_so() {
        let folder = tempfile::tempdir().unwrap();
        let jobs = Jobs::new(folder.path(), Duration::from_secs(1));
        store::write(&jobs.folder, "").unwrap();
        let told = |stage, method: &str, path: &str, body: &str| {
            jobs.kept().insert("7".into(), kept(stage));
            if method == "GET" {
                jobs.kept().get_mut("7").unwrap().size = 9;
            }
            let ask = Ask {
                method: method.into(),
                path: format!("/api/{path}"),
                ..Ask::default()
            };
            let who = if stage == Stage::Sending {
                "me"
            } else {
                "small"
            };
            let seen = || {
                Ok([(
                    "small".to_owned(),
                    Seen {
                        at: now(),
                        ..machine(8)
                    },
                )]
                .into())
            };
            let error = jobs
                .answer(who, &ask, &mut body.as_bytes(), &seen)
                .unwrap_err();
            assert!(error.contains("/jobs"), "{error}");
        };
        let order = Order {
            on: ANYWHERE.into(),
            ..Order::default()
        };
        told(Stage::Sending, "POST", "jobs", &json!(order).to_string());
        told(Stage::Sending, "POST", "jobs/7/code", "x");
        told(Stage::Sending, "GET", "jobs/7/log", "");
        told(Stage::Taken, "GET", "jobs/7/code", "");
        told(Stage::Taken, "POST", "jobs/7/log", "x");
        told(Stage::Taken, "POST", "jobs/7/files", "x");
        assert!(jobs.forget_all().unwrap_err().contains("/jobs"));
    }

    #[test]
    fn endless_output_ends_the_job() {
        let folder = tempfile::tempdir().unwrap();
        let mut jobs = Jobs::new(folder.path(), Duration::from_secs(1));
        jobs.most_log = 2;
        store::make_folder(&jobs.folder.join("7")).unwrap();
        jobs.kept().insert("7".into(), kept(Stage::Taken));
        let say = || {
            let ask = Ask::default();
            jobs.take_log("small", "7", &ask, &mut &b"four"[..])
                .unwrap()
                .status
        };
        assert_eq!((say(), say(), say()), (200, 413, 404));
        let log = jobs.give_log("me", "7", &Ask::default()).unwrap().body;
        assert!(String::from_utf8_lossy(&log).contains("its output is too long"));
    }

    #[test]
    fn a_file_over_the_limit_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("files");
        let status = |most| {
            let refused = save(&mut &b"four"[..], &path, most).unwrap();
            refused.map(|answer| answer.status)
        };
        assert_eq!((status(4), status(3)), (None, Some(413)));
        let nowhere = folder.path().join("missing/files");
        assert!(save(&mut &b""[..], &nowhere, 1).is_err());
    }

    #[test]
    fn output_is_read_in_whole_pieces() {
        let mut bytes = frame(Kind::Out, b"one");
        bytes.extend(frame(Kind::Err, b""));
        let last = frame(Kind::End, b"three");
        bytes.extend(&last[..7]);
        assert_eq!(next_frame(&mut bytes), Some((1, b"one".to_vec())));
        assert_eq!(next_frame(&mut bytes), Some((2, Vec::new())));
        assert_eq!(next_frame(&mut bytes), None);
        bytes.extend(&last[7..]);
        assert_eq!(next_frame(&mut bytes), Some((3, b"three".to_vec())));
    }
}
