use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::{self, File, OpenOptions, TryLockError},
    io::{Read, Seek, SeekFrom, Write},
    os::unix::process::ExitStatusExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering::SeqCst},
    },
    thread,
    time::{Duration, Instant},
};

use rustix::process::nice;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    agent::{Link, call},
    bytes::Bytes,
    hub::{
        REPORT_EVERY,
        jobs::{End, Kind, MOST_CHUNK, Order, Takes, frame},
    },
    machine::{Sources, Space, named},
    project::{accepts, below, is_project, unpack},
    run::RUN_FAILED,
    sandbox::Sandbox,
    settings::{at_home, settings},
    store,
    web::{Failed, Send, Wait},
};

const LESS_URGENT: i32 = 10;
const BEAT: u32 = 5;
const STEP: Duration = Duration::from_millis(200);
const GIVE_UP_AFTER: u32 = 60;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Known {
    project: String,
    commits: Vec<String>,
}

fn places(sources: &Sources) -> Result<PathBuf, String> {
    sources.keeps("work")
}

pub fn takes(sources: &Sources) -> Result<Option<Takes>, String> {
    let jobs = settings(sources)?.jobs;
    if jobs.projects.is_empty() {
        return Ok(None);
    }
    let mut known = BTreeMap::new();
    let places = fs::read_dir(places(sources)?);
    for place in places.into_iter().flatten().flatten() {
        let text = fs::read(place.path().join("known.json")).unwrap_or_default();
        if let Ok(Known { project, commits }) = serde_json::from_slice(&text)
            && accepts(&jobs.projects, &project)
        {
            known.insert(project, commits);
        }
    }
    Ok(Some(Takes {
        projects: jobs.projects,
        ram: jobs.ram,
        cpus: jobs.cpus,
        known,
    }))
}

pub fn keep_working(sources: &Sources, link: &Link) {
    loop {
        let is_open = settings(sources).is_ok_and(|all| !all.jobs.projects.is_empty());
        match is_open.then(|| next(sources, link)) {
            Some(Ok(Some(order))) => {
                let (sources, link) = (sources.clone(), link.clone());
                thread::spawn(move || work(&sources, &link, &order));
            }
            Some(Ok(None)) => {}
            Some(Err(_)) | None => thread::sleep(sources.poll * REPORT_EVERY as u32),
        }
    }
}

pub fn next(sources: &Sources, link: &Link) -> Result<Option<Order>, String> {
    let answer = call(
        sources,
        link,
        "/api/work",
        Send::Nothing,
        None,
        Wait::Seconds(40),
    )?;
    serde_json::from_slice(&answer).map_err(|e| e.to_string())
}

pub fn work(sources: &Sources, link: &Link, order: &Order) {
    let project = &order.snapshot.project;
    let from = &order.from;
    if !is_project(project) || order.id.contains(['/', '.']) {
        return eprintln!("skep: the hub sent a job that cannot be read");
    }
    eprintln!("skep: job of {project} from {from}");
    let place = places(sources).map(|places| places.join(project.replace('/', "~")));
    let carried_out = place.and_then(|place| {
        let folder = place.join("jobs").join(&order.id);
        store::make_folder(&folder)?;
        let ended = Output::open(sources, link, order, &folder).map(|output| {
            thread::scope(|scope| {
                scope.spawn(|| output.keep_sending());
                let end = Task {
                    sources,
                    link,
                    order,
                    place: &place,
                    folder: &folder,
                    output: &output,
                };
                let end = end.carry_out().unwrap_or_else(|error| End {
                    code: RUN_FAILED,
                    error: Some(error),
                    files: false,
                });
                output.end(&end);
            });
        });
        let _ = fs::remove_dir_all(&folder);
        ended
    });
    if let Err(error) = carried_out {
        eprintln!("skep: {error}");
    }
}

struct Output<'a> {
    sources: &'a Sources,
    link: &'a Link,
    id: &'a str,
    path: PathBuf,
    file: Mutex<File>,
    ended: AtomicBool,
    stopped: AtomicBool,
}

impl<'a> Output<'a> {
    fn open(
        sources: &'a Sources,
        link: &'a Link,
        order: &'a Order,
        folder: &Path,
    ) -> Result<Self, String> {
        let path = folder.join("log");
        let file = OpenOptions::new().create(true).append(true).open(&path);
        Ok(Self {
            sources,
            link,
            id: &order.id,
            file: Mutex::new(file.map_err(|e| named(&path, e))?),
            path,
            ended: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
        })
    }

    fn write(&self, kind: Kind, bytes: &[u8]) {
        let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        if file.write_all(&frame(kind, bytes)).is_err() {
            self.stopped.store(true, SeqCst);
        }
    }

    fn end(&self, end: &End) {
        self.write(Kind::End, json!(end).to_string().as_bytes());
        self.ended.store(true, SeqCst);
    }

    fn is_stopped(&self) -> bool {
        self.stopped.load(SeqCst)
    }

    fn copy(&self, kind: Kind, mut from: impl Read) {
        let mut bytes = vec![0; 64 << 10];
        while let Ok(size @ 1..) = from.read(&mut bytes) {
            self.write(kind, &bytes[..size]);
        }
    }

    fn keep_sending(&self) {
        let mut at = 0;
        let mut heard = Instant::now();
        let mut beat = Instant::now();
        loop {
            let ended = self.ended.load(SeqCst);
            let chunk = self.read(at).unwrap_or_default();
            let is_last = ended && (chunk.len() as u64) < MOST_CHUNK;
            if chunk.is_empty() && !is_last && beat.elapsed() < self.sources.poll * BEAT {
                thread::sleep(STEP.min(self.sources.poll));
                continue;
            }
            match self.send(at, &chunk, is_last) {
                Ok(()) if is_last => return,
                Ok(()) => {
                    at += chunk.len() as u64;
                    heard = Instant::now();
                    beat = heard;
                }
                Err(Failed::Lost(_)) if heard.elapsed() < self.sources.poll * GIVE_UP_AFTER => {
                    thread::sleep(self.sources.poll);
                }
                Err(_) => return self.stopped.store(true, SeqCst),
            }
        }
    }

    fn read(&self, at: u64) -> std::io::Result<Vec<u8>> {
        let mut chunk = Vec::new();
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(at))?;
        file.take(MOST_CHUNK).read_to_end(&mut chunk)?;
        Ok(chunk)
    }

    fn send(&self, at: u64, chunk: &[u8], is_last: bool) -> Result<(), Failed> {
        let path = self.path.with_extension("part");
        store::write(&path, chunk).map_err(Failed::Lost)?;
        let end = if is_last { "&end=1" } else { "" };
        let to = format!("/api/jobs/{}/log?at={at}{end}", self.id);
        let send = Send::File(&path);
        call(self.sources, self.link, &to, send, None, Wait::Seconds(30)).map(|_| ())
    }
}

struct Task<'a> {
    sources: &'a Sources,
    link: &'a Link,
    order: &'a Order,
    place: &'a Path,
    folder: &'a Path,
    output: &'a Output<'a>,
}

impl Task<'_> {
    fn carry_out(&self) -> Result<End, String> {
        let Order {
            snapshot, bring, ..
        } = self.order;
        let jobs = settings(self.sources)?.jobs;
        let project = &snapshot.project;
        if !accepts(&jobs.projects, project) {
            return Err(format!("this machine does not take jobs of {project}"));
        }
        if let Some(most) = jobs.ram.filter(|most| self.order.ram > *most) {
            return Err(format!("this machine gives a job {most} of RAM at most"));
        }
        let bring: Result<Vec<_>, _> = bring.iter().map(|path| below(path)).collect();
        let bring = bring?;

        let lock = self.place.join("lock");
        let lock = store::create(&lock)?;
        self.take_turn(&lock)?;
        let name = project.rsplit('/').next().unwrap_or(project);
        let sandbox = Sandbox {
            code: self.place.join("code").join(name),
            folder: below(&snapshot.folder)?,
            home: self.place.join("home"),
            read: jobs
                .read
                .iter()
                .map(|path| at_home(self.sources, path))
                .collect(),
            network: jobs.network,
            gpu: self.order.vram > Bytes(0),
        };
        store::make_folder(&sandbox.home)?;
        self.fetch(&sandbox.code)?;

        let most = jobs.cpus.unwrap_or(usize::MAX);
        let cpus = match self.order.cpus {
            0 if jobs.cpus.is_some() => most.min(self.sources.threads.len()),
            asked => asked.min(most),
        };
        let code = self.run(&sandbox, cpus)?;
        if bring.is_empty() {
            return Ok(End {
                code,
                ..End::default()
            });
        }
        let is_whole = self.give_back(&sandbox, &bring)?;
        Ok(End {
            code: if code == 0 && !is_whole {
                RUN_FAILED
            } else {
                code
            },
            error: (!is_whole).then(|| "not everything could be brought back".into()),
            files: true,
        })
    }

    fn take_turn(&self, lock: &File) -> Result<(), String> {
        let mut told = false;
        loop {
            match lock.try_lock() {
                Ok(()) => return Ok(()),
                Err(TryLockError::Error(error)) => return Err(error.to_string()),
                Err(TryLockError::WouldBlock) => {}
            }
            if self.output.is_stopped() {
                return Err("stopped".into());
            }
            if !told {
                let on = &self.order.on;
                let text = format!("skep: waiting for another job of this project on {on}\n");
                self.output.write(Kind::Err, text.as_bytes());
                told = true;
            }
            thread::sleep(STEP.min(self.sources.poll));
        }
    }

    fn fetch(&self, code: &Path) -> Result<(), String> {
        let pack = self.folder.join("code");
        let from = format!("/api/jobs/{}/code", self.order.id);
        call(
            self.sources,
            self.link,
            &from,
            Send::Nothing,
            Some(&pack),
            Wait::WhileItMoves,
        )?;
        let known = self.place.join("known.json");
        let _ = fs::remove_file(&known);
        let snapshot = &self.order.snapshot;
        unpack(code, &pack, snapshot)?;
        let _ = fs::remove_file(&pack);
        let commits = Known {
            project: snapshot.project.clone(),
            commits: vec![snapshot.head.clone(), snapshot.files.clone()],
        };
        store::write(&known, json!(commits).to_string())
    }

    fn run(&self, sandbox: &Sandbox, cpus: usize) -> Result<u8, String> {
        let order = self.order;
        let folder = sandbox.code.join(&sandbox.folder);
        let mut command = Command::new(&self.sources.program);
        command
            .current_dir(&folder)
            .args(["run", "--ram", &order.ram.as_option()])
            .args(["--vram", &order.vram.as_option()])
            .args(["--disk", &order.disk.as_option()])
            .args(["--cpus", &cpus.to_string()])
            .args(["--sandbox", &json!(sandbox).to_string()]);
        if order.alone {
            command.arg("--alone");
        }
        if let Some(wait) = order.max_wait {
            command.arg("--max-wait").arg(format!("{wait}s"));
        }
        command
            .arg("--")
            .args(&order.command)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let _ = nice(LESS_URGENT);
        let mut child = command
            .spawn()
            .map_err(|e| named(&self.sources.program, e))?;
        let (out, err) = (child.stdout.take(), child.stderr.take());
        thread::scope(|scope| {
            scope.spawn(|| out.map(|out| self.output.copy(Kind::Out, out)));
            scope.spawn(|| err.map(|err| self.output.copy(Kind::Err, err)));
            let ended = self.follow(&mut child, &sandbox.code);
            if ended.is_err() {
                let _ = child.kill();
                let _ = child.wait();
            }
            ended
        })
    }

    fn follow(&self, child: &mut Child, code: &Path) -> Result<u8, String> {
        let keep = settings(self.sources)?.keep_free;
        loop {
            if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                let signal = status.signal().map_or(0, |signal| 128 + signal);
                let code = status.code().unwrap_or(signal);
                return Ok(u8::try_from(code).unwrap_or(RUN_FAILED));
            }
            if self.output.is_stopped() {
                return Err("stopped".into());
            }
            let Space { total, free } = (self.sources.space)(code)?;
            let keep = keep.disk_of(total);
            if free < keep {
                return Err(format!(
                    "stopped, only {free} of disk is left and {keep} is kept free"
                ));
            }
            thread::sleep(STEP.min(self.sources.poll));
        }
    }

    fn give_back(&self, sandbox: &Sandbox, bring: &[PathBuf]) -> Result<bool, String> {
        let sandbox = Sandbox {
            network: false,
            gpu: false,
            ..sandbox.clone()
        };
        let path = self.folder.join("files");
        let file = store::create(&path)?;
        let mut words: Vec<OsString> = ["tar", "-czf", "-", "--exclude=.git", "--"]
            .map(OsString::from)
            .to_vec();
        words.extend(bring.iter().map(OsString::from));
        let mut pack = sandbox.hold(self.sources, &words)?;
        let program = PathBuf::from(pack.get_program());
        let packed = pack
            .current_dir(sandbox.code.join(&sandbox.folder))
            .env("COPYFILE_DISABLE", "1")
            .stdin(Stdio::null())
            .stdout(file)
            .stderr(Stdio::piped())
            .spawn()
            .and_then(Child::wait_with_output);
        let packed = packed.map_err(|e| named(&program, e))?;
        self.output.write(Kind::Err, &packed.stderr);
        let to = format!("/api/jobs/{}/files", self.order.id);
        call(
            self.sources,
            self.link,
            &to,
            Send::File(&path),
            None,
            Wait::WhileItMoves,
        )?;
        Ok(packed.status.success())
    }
}
