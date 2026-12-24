use std::{ffi::OsString, path::PathBuf, process::Command, time::Duration};

use clap::{Parser, Subcommand};
use serde_json::json;

use crate::{
    admission::{Amounts, KEEP_FREE, shortfalls},
    bytes::Bytes,
    machine::{Machine, Sources},
    run::{Listed, Request, Start, explain, list, now, start},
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
            max_wait,
            command,
        } => {
            let request = Request {
                ram: *ram,
                vram: *vram,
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
    }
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
    let state = if job.running { "running" } else { "waiting" };
    let detail = if job.running {
        let mut detail = format!("{} used of {} of RAM", listed.ram_used, job.ram);
        if job.vram > Bytes(0) {
            detail += &format!(", {} of VRAM", job.vram);
        }
        detail
    } else if listed.short.is_empty() {
        "about to start".to_owned()
    } else {
        format!("needs {}", explain(&listed.short))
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
