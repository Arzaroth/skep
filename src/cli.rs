use std::{ffi::OsString, path::PathBuf, process::Command, time::Duration};

use clap::{Parser, Subcommand};
use serde_json::json;

use crate::{
    admission::{Amounts, KEEP_FREE, shortfalls},
    bytes::Bytes,
    enter::{enter, follow, watch},
    machine::{Machine, Sources},
    room::{explain, threads},
    run::{Listed, Request, Start, list, now, start},
    sizes::{Size, known, runs},
};

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Action,
}

#[derive(Subcommand)]
pub enum Action {
    /// Show what this machine has free
    Machine {
        /// Folder whose disk to measure
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Say whether a job would fit now, exiting with 1 when it would not
    Fits {
        #[arg(long, default_value = "0k")]
        ram: Bytes,
        /// Memory needed on a single GPU
        #[arg(long, default_value = "0k")]
        vram: Bytes,
        #[arg(long, default_value = "0k")]
        disk: Bytes,
        /// Folder the job writes to
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Wait until a command fits, then run it with that much memory at most
    Run {
        #[arg(long)]
        ram: Bytes,
        /// Memory needed on a single GPU
        #[arg(long, default_value = "0k")]
        vram: Bytes,
        /// Disk the command will fill
        #[arg(long, default_value = "0k")]
        disk: Bytes,
        /// Folder it fills
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Processor threads to use, kept apart from the jobs that also ask for some
        #[arg(long, default_value_t = 0, hide_default_value = true)]
        cpus: usize,
        /// Run with no other job beside it, for a measurement
        #[arg(long)]
        alone: bool,
        /// Give up with 75 after this long, like 90s, 30m or 2h
        #[arg(long, value_parser = duration)]
        max_wait: Option<Duration>,
        #[arg(last = true, required = true)]
        command: Vec<OsString>,
    },
    /// List the jobs that run and wait on this machine
    Queue {
        #[arg(long)]
        json: bool,
    },
    /// Show how much RAM past jobs used and what to ask for next time
    Sizes {
        #[arg(long)]
        json: bool,
    },
    #[command(name = "__enter", hide = true)]
    Enter {
        #[arg(long, value_delimiter = ',')]
        threads: Vec<usize>,
        #[arg(last = true, required = true)]
        command: Vec<OsString>,
    },
    #[command(name = "__watch", hide = true)]
    Watch { pid: u32 },
    #[command(name = "__follow", hide = true)]
    Follow { job: String },
}

pub enum Outcome {
    Reply { text: String, code: u8 },
    Become(Command),
}

pub struct Failure {
    pub text: String,
    pub code: u8,
}

impl From<String> for Failure {
    fn from(text: String) -> Self {
        Self { text, code: 2 }
    }
}

pub const RUN_FAILED: u8 = 125;
const WAITED_TOO_LONG: u8 = 75;

pub fn run(cli: &Cli, sources: &Sources, tell: &mut dyn FnMut(&str)) -> Result<Outcome, Failure> {
    match &cli.command {
        Action::Machine { path, json } => {
            let machine = Machine::read(sources, path)?;
            let text = if *json {
                json!(machine).to_string()
            } else {
                describe(&machine)
            };
            Ok(Outcome::Reply { text, code: 0 })
        }
        Action::Fits {
            ram,
            vram,
            disk,
            path,
            json,
        } => {
            let job = Amounts {
                ram: *ram,
                vram: *vram,
                disk: *disk,
            };
            let short = shortfalls(job, Machine::read(sources, path)?.free(), KEEP_FREE);
            let text = if *json {
                json!({ "fits": short.is_empty(), "short": short }).to_string()
            } else if short.is_empty() {
                "fits".to_owned()
            } else {
                short
                    .iter()
                    .map(|s| {
                        format!(
                            "{}: wants {}, {} free, {} kept back",
                            s.resource, s.wanted, s.free, s.kept
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            Ok(Outcome::Reply {
                text,
                code: u8::from(!short.is_empty()),
            })
        }
        Action::Run {
            ram,
            vram,
            disk,
            path,
            cpus,
            alone,
            max_wait,
            command,
        } => {
            let request = Request {
                ram: *ram,
                vram: *vram,
                disk: *disk,
                path,
                cpus: *cpus,
                alone: *alone,
                max_wait: *max_wait,
                command,
            };
            let failed = |code| move |text| Failure { text, code };
            match start(&request, sources, tell).map_err(failed(RUN_FAILED))? {
                Start::Ready(command) => Ok(Outcome::Become(command)),
                Start::WaitedTooLong(reason) => Err(failed(WAITED_TOO_LONG)(reason)),
            }
        }
        Action::Queue { json } => {
            let jobs = list(sources)?;
            let text = if *json {
                json!(jobs).to_string()
            } else if jobs.is_empty() {
                "nothing runs or waits".to_owned()
            } else {
                let now = now();
                let lines: Vec<_> = jobs.iter().map(|job| line(job, now)).collect();
                lines.join("\n")
            };
            Ok(Outcome::Reply { text, code: 0 })
        }
        Action::Sizes { json } => {
            let sizes = known(sources)?;
            let text = if *json {
                let row = |size: &Size| json!({ "size": size, "suggestion": size.suggestion() });
                json!(sizes.iter().map(row).collect::<Vec<_>>()).to_string()
            } else if sizes.is_empty() {
                "no job has ended yet".to_owned()
            } else {
                let now = now();
                let lines: Vec<_> = sizes.iter().map(|size| usual(size, now)).collect();
                lines.join("\n")
            };
            Ok(Outcome::Reply { text, code: 0 })
        }
        Action::Enter { threads, command } => {
            Ok(Outcome::Become(enter(sources, threads, command, tell)))
        }
        Action::Watch { pid } => Ok(silent(watch(sources, *pid)?)),
        Action::Follow { job } => Ok(silent(follow(sources, job)?)),
    }
}

fn silent((): ()) -> Outcome {
    Outcome::Reply {
        text: String::new(),
        code: 0,
    }
}

fn usual(size: &Size, now: u64) -> String {
    let ended = size.runs.first().map_or(now, |run| run.ended);
    let killed = size
        .killed_at()
        .map_or(String::new(), |at| format!(", killed at {at}"));
    let place = format!("{} in {}", size.program, size.project.display());
    format!(
        "{:>4} ago  {}: {} at most in {}{killed}, try --ram {}",
        age(now.saturating_sub(ended)),
        place.replace(char::is_control, "?"),
        size.peak(),
        runs(size.runs.len()),
        size.suggestion().as_option()
    )
}

fn duration(text: &str) -> Result<Duration, String> {
    let units = [('s', 1), ('m', 60), ('h', 3600)];
    units
        .iter()
        .find_map(|(unit, seconds)| {
            let count: u64 = text.strip_suffix(*unit)?.parse().ok()?;
            count.checked_mul(*seconds).map(Duration::from_secs)
        })
        .ok_or_else(|| format!("`{text}` is not a duration, write it like 90s, 30m or 2h"))
}

fn line(listed: &Listed, now: u64) -> String {
    let job = &listed.job;
    let state = match (job.running, job.ended) {
        (true, true) => "ended  ",
        (true, false) => "running",
        _ => "waiting",
    };
    let detail = if job.ended {
        format!("{} still used by what it left running", listed.ram_used)
    } else if job.running {
        let mut detail = format!("{} used of {} of RAM", listed.ram_used, job.ram);
        if job.vram > Bytes(0) {
            detail += &format!(", {} of VRAM", job.vram);
        }
        if job.disk > Bytes(0) {
            detail += &format!(", {} of disk", job.disk);
        }
        if job.cpus > 0 {
            detail += &format!(", {}", threads(job.cpus));
        }
        if job.alone {
            detail += ", alone";
        }
        detail
    } else if listed.waits_for.is_empty() {
        "about to start".to_owned()
    } else {
        format!("needs {}", explain(&listed.waits_for))
    };
    let place = format!("{} in {}", job.program, job.folder).replace(char::is_control, "?");
    let age = job
        .since
        .map_or("?".to_owned(), |since| age(now.saturating_sub(since)));
    format!("{:<8} {state}  {age:>4}  {place}: {detail}", job.pid)
}

fn age(seconds: u64) -> String {
    let units = [(86400, 'd'), (3600, 'h'), (60, 'm')];
    let (size, unit) = units
        .into_iter()
        .find(|(size, _)| seconds >= *size)
        .unwrap_or((1, 's'));
    format!("{}{unit}", seconds / size)
}

fn describe(machine: &Machine) -> String {
    let mut lines = vec![
        format!("CPU   {} threads", machine.threads),
        format!("RAM   {} free of {}", machine.ram_free, machine.ram_total),
        format!("Disk  {} free", machine.disk_free),
    ];
    lines.extend(machine.gpus.iter().map(|gpu| {
        format!(
            "GPU   {} free of {} ({})",
            gpu.vram_free, gpu.vram_total, gpu.name
        )
    }));
    lines.join("\n")
}
