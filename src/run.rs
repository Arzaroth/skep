use std::{
    env,
    ffi::OsString,
    path::Path,
    process::{self, Command},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use rustix::fs::{Access, access};
use serde::Serialize;

use crate::{
    admission::{Amounts, shortfalls},
    bytes::Bytes,
    kiln::Relief,
    mac,
    machine::{CARD, INSIDE_JOB, Sources, disk_of, gpus, largest, memory, vram_by_process},
    queue::{Job, ram_used, started, update, vram_used},
    room::{Reason, Room, Used, explain, threads, verdict},
    sandbox::Sandbox,
    settings::{KeepFree, kept, settings},
    sizes,
};

pub struct Request<'a> {
    pub ram: Bytes,
    pub vram: Bytes,
    pub disk: Bytes,
    pub path: &'a Path,
    pub cpus: usize,
    pub alone: bool,
    pub max_wait: Option<Duration>,
    pub command: &'a [OsString],
    pub sandbox: Option<&'a Sandbox>,
}

pub const RUN_FAILED: u8 = 125;

pub enum Start {
    Ready(Command),
    WaitedTooLong(String),
}

pub fn start(
    request: &Request,
    sources: &Sources,
    tell: &mut dyn FnMut(&str),
) -> Result<Start, String> {
    if sources.inside_job {
        return Ok(Start::Ready(command(request.command)));
    }
    if request.ram == Bytes(0) {
        return Err("--ram must be more than 0".into());
    }
    find(&request.command[0], &sources.path)?;
    let disk_on = (request.disk > Bytes(0))
        .then(|| disk_of(sources, request.path))
        .transpose()?;

    let pid = process::id();
    let mut job = Job {
        pid,
        started: started(sources, pid).ok_or("cannot read when this process started")?,
        ram: request.ram,
        vram: request.vram,
        disk: request.disk,
        disk_on,
        cpus: request.cpus,
        alone: request.alone,
        since: Some(now()),
        program: program(&request.command[0]),
        folder: env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        command: Some(fingerprint(request.command)),
        contained: request.sandbox.is_some(),
        ..Job::default()
    };
    refuse_the_impossible(&job, sources)?;
    match sizes::of(sources, &job) {
        Ok(size) => {
            if let Some(advice) = size.and_then(|size| size.advice(job.ram)) {
                tell(&advice);
            }
        }
        Err(error) => tell(&format!("no advice on the size: {error}")),
    }
    let settings = settings(sources)?;
    let mut relief = Relief::new(sources, &settings);
    update(sources, |jobs| {
        jobs.push(job.clone());
        Ok(())
    })?;

    let since = Instant::now();
    let mut told = Vec::new();
    loop {
        let reasons = update(sources, |jobs| admit(&mut job, jobs, sources))?;
        if reasons.is_empty() {
            break;
        }
        let reason = explain(&reasons);
        if request
            .max_wait
            .is_some_and(|limit| since.elapsed() >= limit)
        {
            update(sources, |jobs| {
                jobs.retain(|other| !other.is(&job));
                Ok(())
            })?;
            return Ok(Start::WaitedTooLong(format!(
                "gave up waiting for {reason}"
            )));
        }
        let kinds: Vec<_> = reasons.iter().map(Reason::kind).collect();
        if kinds != told {
            tell(&format!("waiting for {reason}"));
            told = kinds;
        }
        relief.look(&reasons, tell);
        thread::sleep(sources.poll);
    }
    let over = match &sources.mac {
        Some(_) => "it is killed when it goes over it",
        None => "a process that goes over it is killed",
    };
    tell(&format!("running with at most {} of RAM, {over}", job.ram));
    let words = match request.sandbox {
        None => request.command.to_vec(),
        Some(sandbox) => {
            let inside = sandbox.hold(sources, request.command)?;
            let words = std::iter::once(inside.get_program()).chain(inside.get_args());
            words.map(OsString::from).collect()
        }
    };
    Ok(Start::Ready(held(&job, &words, sources)))
}

fn fingerprint(words: &[OsString]) -> u64 {
    const FNV_START: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x100_0000_01b3;
    let bytes = words.iter().flat_map(|word| {
        let end = std::iter::once(&0);
        word.as_encoded_bytes().iter().chain(end)
    });
    bytes.fold(FNV_START, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
    })
}

fn find(word: &OsString, path: &OsString) -> Result<(), String> {
    let runs = |file: &Path| file.is_file() && access(file, Access::EXEC_OK).is_ok();
    let found = if word.as_encoded_bytes().contains(&b'/') {
        runs(Path::new(word))
    } else {
        env::split_paths(path).any(|folder| runs(&folder.join(word)))
    };
    let shown = word.to_string_lossy();
    found
        .then_some(())
        .ok_or_else(|| format!("`{shown}` is not a command that can run here"))
}

fn refuse_the_impossible(job: &Job, sources: &Sources) -> Result<(), String> {
    let here = sources.threads.len();
    if job.cpus > here {
        let wanted = threads(job.cpus);
        return Err(format!(
            "{wanted} never fit here, this machine has {here} for jobs"
        ));
    }
    let gpus = if job.vram > Bytes(0) {
        gpus(sources)?
    } else {
        Vec::new()
    };
    let disk = job.disk_on.as_ref();
    let disk = disk.map(|disk| (sources.space)(&disk.folder)).transpose()?;
    let total = Amounts {
        ram: memory(sources)?.0,
        vram: largest(&gpus, |gpu| gpu.vram_total),
        disk: disk.map_or(Bytes(0), |space| space.total),
    };
    let KeepFree { ram, vram, disk } = settings(sources)?.keep_free;
    let keep = Amounts { ram, vram, disk };
    match shortfalls(job.wants(), total, keep).first() {
        None => Ok(()),
        Some(short) => Err(format!(
            "{} of {} never fits here, a job can have {} at most",
            short.wanted,
            short.resource,
            short.free.minus(short.kept)
        )),
    }
}

fn admit(job: &mut Job, jobs: &mut [Job], sources: &Sources) -> Result<Vec<Reason>, String> {
    let (room, seen) = room(jobs, sources)?;
    let verdict = verdict(job, jobs, &room, now(), |other| used(sources, other, &seen));
    if verdict.reasons.is_empty() {
        let running = || jobs.iter().filter(|other| other.running && !other.ended);
        let taken: Vec<_> = running().flat_map(|other| other.threads.clone()).collect();
        let free = sources.threads.iter().filter(|n| !taken.contains(n));
        job.threads = free.take(job.cpus).copied().collect();
        job.card = verdict.card.filter(|_| !sources.card_chosen);
        job.running = true;
        job.since = Some(now());
        for mine in jobs.iter_mut().filter(|other| other.is(job)) {
            *mine = job.clone();
        }
    }
    Ok(verdict.reasons)
}

#[derive(Serialize)]
pub struct Listed {
    #[serde(flatten)]
    pub job: Job,
    pub ram_used: Bytes,
    pub waits_for: Vec<Reason>,
}

pub fn list(sources: &Sources) -> Result<Vec<Listed>, String> {
    update(sources, |jobs| {
        let (room, seen) = room(jobs, sources)?;
        let used = |other: &Job| used(sources, other, &seen);
        let listed = jobs.iter().map(|job| Listed {
            job: job.clone(),
            ram_used: used(job).ram,
            waits_for: if job.running {
                Vec::new()
            } else {
                verdict(job, jobs, &room, now(), used).reasons
            },
        });
        Ok(listed.collect())
    })
}

#[derive(Default)]
struct Seen {
    on_cards: Vec<(u32, Bytes)>,
    on_mac: Option<Vec<mac::Process>>,
}

fn used(sources: &Sources, job: &Job, seen: &Seen) -> Used {
    let watcher = job.watcher.map_or(0, |(pid, _)| pid);
    Used {
        ram: match &seen.on_mac {
            Some(all) => mac::Tree::new(job, watcher).grow(all),
            None => ram_used(sources, job),
        },
        vram: vram_used(sources, job, &seen.on_cards),
    }
}

fn room(jobs: &[Job], sources: &Sources) -> Result<(Room, Seen), String> {
    let kept = kept(sources)?;
    let mut room = Room {
        ram: memory(sources)?.1,
        threads: sources.threads.len().saturating_sub(kept.cpus),
        kept,
        ..Room::default()
    };
    let mut seen = Seen::default();
    if let Some(tools) = &sources.mac {
        seen.on_mac = Some(mac::processes(tools)?);
    }
    if jobs.iter().any(|job| job.vram > Bytes(0)) {
        let cards = gpus(sources)?.into_iter();
        room.cards = cards.map(|gpu| (gpu.id, gpu.vram_free)).collect();
        seen.on_cards = vram_by_process(sources)?;
    }
    for disk in jobs.iter().filter_map(|job| job.disk_on.as_ref()) {
        let free = (sources.space)(&disk.folder)?.free;
        room.disks.insert(disk.device.clone(), free);
    }
    Ok((room, seen))
}

pub fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs()
}

fn program(word: &OsString) -> String {
    let name = Path::new(word).file_name().unwrap_or(word);
    name.to_string_lossy().into_owned()
}

fn held(job: &Job, words: &[OsString], sources: &Sources) -> Command {
    if sources.mac.is_some() {
        let mut command = Command::new(&sources.program);
        command.args(["__enter", "--"]).args(words);
        command.env(INSIDE_JOB, job.unit());
        return command;
    }
    let mut command = Command::new(&sources.systemd_run);
    command
        .args(["--user", "--scope", "--quiet", "--collect"])
        .args(["--expand-environment=no", "--slice=skep.slice"])
        .arg(format!("--unit={}", job.unit()))
        .arg("--description=skep job")
        .arg(format!("--property=MemoryMax={}", job.ram.0))
        .args([
            "--property=MemorySwapMax=0",
            "--property=OOMPolicy=continue",
        ])
        .arg("--")
        .arg(&sources.program)
        .arg("__enter");
    if !job.threads.is_empty() {
        let threads: Vec<_> = job.threads.iter().map(usize::to_string).collect();
        command.arg("--threads").arg(threads.join(","));
    }
    command.arg("--").args(words).env(INSIDE_JOB, job.unit());
    if let Some(card) = &job.card {
        command.env(CARD, card);
    }
    command
}

pub fn command(words: &[OsString]) -> Command {
    let mut command = Command::new(&words[0]);
    command.args(&words[1..]);
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_keeps_its_fingerprint_across_versions() {
        let print = |words: &[&str]| fingerprint(&words.iter().map(Into::into).collect::<Vec<_>>());
        assert_eq!(print(&["make"]), 0xce2a_1ea5_04b1_77bd);
        assert_ne!(print(&["make", "ab"]), print(&["make", "a", "b"]));
    }
}
