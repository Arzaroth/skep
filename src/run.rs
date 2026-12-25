use std::{
    env,
    ffi::OsString,
    path::Path,
    process::{self, Command},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;

use crate::{
    admission::{Amounts, KEEP_FREE, Shortfall, shortfalls},
    bytes::Bytes,
    machine::{Gpu, INSIDE_JOB, Sources, gpus, largest, memory},
    queue::{Job, ram_used, short_for, started, update},
};

pub struct Request<'a> {
    pub ram: Bytes,
    pub vram: Bytes,
    pub max_wait: Option<Duration>,
    pub command: &'a [OsString],
}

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
    refuse_the_impossible(request, sources)?;

    let pid = process::id();
    let job = Job {
        pid,
        started: started(sources, pid).ok_or("cannot read when this process started")?,
        ram: request.ram,
        vram: request.vram,
        running: false,
        since: Some(now()),
        program: program(&request.command[0]),
        folder: env::current_dir()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
    };
    update(sources, |jobs| {
        jobs.push(job.clone());
        Ok(())
    })?;

    let since = Instant::now();
    let mut told = Vec::new();
    loop {
        let short = update(sources, |jobs| admit(&job, jobs, sources))?;
        if short.is_empty() {
            break;
        }
        let reason = explain(&short);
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
        let resources: Vec<_> = short.iter().map(|short| short.resource).collect();
        if resources != told {
            tell(&format!("waiting for {reason}"));
            told = resources;
        }
        thread::sleep(sources.poll);
    }
    tell(&format!(
        "running with at most {} of RAM, a process that goes over it is killed",
        job.ram
    ));
    Ok(Start::Ready(held(&job, request.command, sources)))
}

fn refuse_the_impossible(request: &Request, sources: &Sources) -> Result<(), String> {
    let total = Amounts {
        ram: memory(sources)?.0,
        vram: vram(sources, request.vram > Bytes(0), |gpu| gpu.vram_total)?,
        disk: Bytes(0),
    };
    let wants = Amounts {
        ram: request.ram,
        vram: request.vram,
        disk: Bytes(0),
    };
    match shortfalls(wants, total, KEEP_FREE).first() {
        None => Ok(()),
        Some(short) => Err(format!(
            "{} of {} never fits here, a job can have {} at most",
            short.wanted,
            short.resource,
            short.free.minus(short.kept)
        )),
    }
}

fn admit(job: &Job, jobs: &mut [Job], sources: &Sources) -> Result<Vec<Shortfall>, String> {
    let free = free(jobs, sources)?;
    let short = short_for(job, jobs, free, now(), |other| ram_used(sources, other));
    if short.is_empty() {
        for mine in jobs.iter_mut().filter(|other| other.is(job)) {
            mine.running = true;
            mine.since = Some(now());
        }
    }
    Ok(short)
}

#[derive(Serialize)]
pub struct Listed {
    #[serde(flatten)]
    pub job: Job,
    pub ram_used: Bytes,
    pub short: Vec<Shortfall>,
}

pub fn list(sources: &Sources) -> Result<Vec<Listed>, String> {
    update(sources, |jobs| {
        let free = free(jobs, sources)?;
        let listed = jobs.iter().map(|job| {
            let used = |other: &Job| ram_used(sources, other);
            Listed {
                job: job.clone(),
                ram_used: used(job),
                short: if job.running {
                    Vec::new()
                } else {
                    short_for(job, jobs, free, now(), used)
                },
            }
        });
        Ok(listed.collect())
    })
}

pub fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.unwrap_or_default().as_secs()
}

fn program(word: &OsString) -> String {
    let name = Path::new(word).file_name().unwrap_or(word);
    name.to_string_lossy().into_owned()
}

fn free(jobs: &[Job], sources: &Sources) -> Result<Amounts, String> {
    let needed = jobs.iter().any(|job| job.vram > Bytes(0));
    Ok(Amounts {
        ram: memory(sources)?.1,
        vram: vram(sources, needed, |gpu| gpu.vram_free)?,
        disk: Bytes(0),
    })
}

fn vram(sources: &Sources, needed: bool, amount: fn(&Gpu) -> Bytes) -> Result<Bytes, String> {
    if needed {
        Ok(largest(&gpus(sources)?, amount))
    } else {
        Ok(Bytes(0))
    }
}

pub fn explain(short: &[Shortfall]) -> String {
    short
        .iter()
        .map(|s| {
            format!(
                "{} of {} ({} left after the jobs before it, {} kept back)",
                s.wanted, s.resource, s.free, s.kept
            )
        })
        .collect::<Vec<_>>()
        .join(" and ")
}

fn held(job: &Job, words: &[OsString], sources: &Sources) -> Command {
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
        .args(words)
        .env(INSIDE_JOB, job.unit());
    command
}

fn command(words: &[OsString]) -> Command {
    let mut command = Command::new(&words[0]);
    command.args(&words[1..]);
    command
}
