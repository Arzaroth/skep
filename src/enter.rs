use std::{
    ffi::{OsStr, OsString},
    fs,
    path::PathBuf,
    process::{self, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use crate::{
    bytes::Bytes,
    mac::{Tree, processes},
    machine::{Sources, pin},
    queue::{Job, field, group, ram_used, started, update},
    run::{command, now},
    sizes::{Run, record},
};

const EVERY: Duration = Duration::from_millis(200);
const MOST_FAILURES: u32 = 50;
const WORTH_RECORDING: Duration = Duration::from_secs(2);

pub fn enter(
    sources: &Sources,
    threads: &[usize],
    words: &[OsString],
    tell: &mut dyn FnMut(&str),
) -> Command {
    if !threads.is_empty()
        && let Err(error) = pin(threads)
    {
        tell(&format!("cannot keep this job on its threads: {error}"));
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
    if let Some(tools) = &sources.mac {
        return follow_tree(sources, tools, &job);
    }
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
    keep(sources, &job, peak, killed, took.unwrap_or_default())
}

fn follow_tree(sources: &Sources, tools: &OsStr, job: &Job) -> Result<(), String> {
    let mut tree = Tree::new(job, process::id());
    let since = Instant::now();
    let (mut peak, mut killed, mut took) = (Bytes(0), false, None);
    let (mut left, mut failed) = (Vec::new(), 0);
    loop {
        let all = match processes(tools) {
            Ok(all) => all,
            Err(error) if failed == MOST_FAILURES => {
                tree.kill();
                return Err(error);
            }
            Err(_) => {
                failed += 1;
                thread::sleep(EVERY.min(sources.poll));
                continue;
            }
        };
        failed = 0;
        let ram = tree.grow(&all);
        peak = peak.max(ram);
        if tree.members().is_empty() {
            break;
        }
        let ended = !tree.members().contains(&(job.pid, job.started));
        killed |= ram > job.ram;
        if killed || (ended && job.contained) {
            tree.kill();
        }
        if ended {
            took = took.or_else(|| Some(since.elapsed()));
            let now = tree.members();
            let note = |jobs: &mut Vec<Job>| {
                for mine in jobs.iter_mut().filter(|other| other.is(job)) {
                    mine.left = now.to_vec();
                }
                Ok(())
            };
            if left != now && update(sources, note).is_ok() {
                left = now.to_vec();
            }
        }
        thread::sleep(EVERY.min(sources.poll));
    }
    let took = took.unwrap_or_else(|| since.elapsed());
    keep(sources, job, peak, killed, took)
}

fn keep(
    sources: &Sources,
    job: &Job,
    peak: Bytes,
    killed: bool,
    took: Duration,
) -> Result<(), String> {
    if !killed && (peak == Bytes(0) || took < WORTH_RECORDING.min(sources.poll * 2)) {
        return Ok(());
    }
    record(
        sources,
        job,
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
