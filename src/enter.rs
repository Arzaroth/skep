use std::{
    ffi::OsString,
    fs,
    path::PathBuf,
    process::{self, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use rustix::thread::{CpuSet, sched_setaffinity};

use crate::{
    bytes::Bytes,
    machine::Sources,
    queue::{Job, field, group, ram_used, started, update},
    run::{command, now},
    sizes::{Run, record},
};

const EVERY: Duration = Duration::from_millis(200);
const WORTH_RECORDING: Duration = Duration::from_secs(2);

pub fn enter(
    sources: &Sources,
    threads: &[usize],
    words: &[OsString],
    tell: &mut dyn FnMut(&str),
) -> Command {
    if !threads.is_empty() {
        let mut allowed = CpuSet::new();
        let known = threads.iter().filter(|thread| **thread < CpuSet::MAX_CPU);
        known.for_each(|thread| allowed.set(*thread));
        if let Err(error) = sched_setaffinity(None, &allowed) {
            tell(&format!("cannot keep this job on its threads: {error}"));
        }
    }
    let watched = quiet(sources)
        .args(["__watch", &process::id().to_string()])
        .status();
    if !watched.is_ok_and(|status| status.success()) {
        tell("cannot watch this job, its size will not be recorded");
    }
    command(words)
}

pub fn watch(sources: &Sources, pid: u32) -> Result<(), String> {
    let _ = rustix::process::setsid();
    let at = started(sources, pid).ok_or("cannot read when the job started")?;
    let wanted = |job: &Job| (job.pid, job.started) == (pid, at);
    let job = update(sources, |jobs| {
        let job = jobs.iter().find(|job| wanted(job)).cloned();
        job.ok_or_else(|| "the job is not in the queue".into())
    })?;
    let watcher = quiet(sources)
        .args(["__follow", &serde_json::json!(job).to_string()])
        .spawn()
        .map_err(|e| format!("cannot follow the job: {e}"))?
        .id();
    let since = started(sources, watcher).ok_or("cannot read when the watcher started")?;
    update(sources, |jobs| {
        for job in jobs.iter_mut().filter(|job| wanted(job)) {
            job.watcher = Some((watcher, since));
        }
        Ok(())
    })
}

pub fn follow(sources: &Sources, job: &str) -> Result<(), String> {
    let mut job: Job = serde_json::from_str(job).map_err(|e| e.to_string())?;
    let me = process::id();
    job.watcher = started(sources, me).map(|since| (me, since));
    let group = group(sources, &job);
    let lives = || started(sources, job.pid) == Some(job.started);
    let left = |folder: &PathBuf| {
        let members = fs::read_to_string(folder.join("cgroup.procs")).unwrap_or_default();
        members.lines().any(|pid| pid != me.to_string())
    };

    let since = Instant::now();
    let mut peak = ram_used(sources, &job);
    let mut took = None;
    loop {
        if !lives() {
            took = took.or_else(|| Some(since.elapsed()));
            if !group.as_ref().is_some_and(left) {
                break;
            }
        }
        thread::sleep(EVERY.min(sources.poll));
        peak = peak.max(ram_used(sources, &job));
    }

    let events = group.and_then(|folder| fs::read_to_string(folder.join("memory.events")).ok());
    let killed = events.is_some_and(|text| field(&text, "oom_kill ").unwrap_or(0) > 0);
    let took = took.unwrap_or_default();
    if !killed && (peak == Bytes(0) || took < WORTH_RECORDING.min(sources.poll * 2)) {
        return Ok(());
    }
    record(
        sources,
        &job,
        Run {
            peak,
            asked: job.ram,
            killed,
            seconds: took.as_secs(),
            ended: now(),
        },
    )
}

fn quiet(sources: &Sources) -> Command {
    let mut command = Command::new(&sources.program);
    command
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}
