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
    admission::{Amounts, KEEP_FREE, Shortfall, shortfalls},
    bytes::Bytes,
    machine::{Gpu, INSIDE_JOB, Sources, gpus, largest, memory},
    queue::{Job, ram_used, short_for, started, update},
    sizes,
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
    find(&request.command[0], &sources.path)?;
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
        command: Some(fingerprint(request.command)),
        watcher: None,
        ended: false,
    };
    match sizes::of(sources, &job) {
        Ok(size) => {
            if let Some(advice) = size.and_then(|size| size.advice(job.ram)) {
                tell(&advice);
            }
        }
        Err(error) => tell(&format!("no advice on the size: {error}")),
    }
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
        .arg(&sources.program)
        .args(["__enter", "--"])
        .args(words)
        .env(INSIDE_JOB, job.unit());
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
