use std::{
    env,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use clap::{Parser, Subcommand};
use serde_json::json;

use crate::{
    admission::{Amounts, shortfalls},
    agent::{compared, join, keep_reporting, link, send, share_setup},
    bytes::Bytes,
    enter::{enter, follow, watch},
    holders::{self, holders},
    hub::{Hub, jobs::Order, notify::test, serve},
    machine::{Asked, Machine, Sources, named},
    remote::{self, Screen},
    room::{age, explain, left, threads},
    run::{Listed, RUN_FAILED, Request, Start, list, now, start},
    sandbox::Sandbox,
    search::{Answer, Question, Said, search},
    settings::{Reservation, duration, kept, reservation, reserve},
    setups::{self, Compared},
    sizes::{Size, known, runs},
    storage::{self, Place},
    tools::tools,
    update::{VERSION, newer, update},
};

#[derive(Parser)]
#[command(
    version,
    about,
    arg_required_else_help = true,
    args_conflicts_with_subcommands = true
)]
pub struct Cli {
    /// Say whether a newer version exists
    #[arg(long, conflicts_with = "update")]
    pub check_update: bool,
    /// Replace this program with the newest version
    #[arg(long)]
    pub update: bool,
    #[command(subcommand)]
    pub command: Option<Action>,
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
        /// Run on another machine, by name, or on `any` that has room
        #[arg(long, conflicts_with = "path")]
        on: Option<String>,
        /// Bring this file or folder back from the other machine
        #[arg(long, requires = "on")]
        bring: Vec<String>,
        #[arg(long, hide = true, value_parser = sandbox)]
        sandbox: Option<Sandbox>,
        #[arg(last = true, required = true)]
        command: Vec<OsString>,
    },
    /// List the jobs that run and wait on this machine
    Queue {
        #[arg(long)]
        json: bool,
    },
    /// Keep the machine, or part of it, for its owner
    Reserve {
        /// How long, like 90s, 30m or 2h
        #[arg(long = "for", value_parser = duration)]
        time: Duration,
        /// Keep only this much RAM free, on top of what always stays free
        #[arg(long, default_value = "0k", hide_default_value = true)]
        ram: Bytes,
        /// Keep only this much memory free on each GPU
        #[arg(long, default_value = "0k", hide_default_value = true)]
        vram: Bytes,
        /// Keep only this many processor threads
        #[arg(long, default_value_t = 0, hide_default_value = true)]
        cpus: usize,
    },
    /// Give a reserved machine back to the jobs
    Release,
    /// Show how much RAM past jobs used and what to ask for next time
    Sizes {
        #[arg(long)]
        json: bool,
    },
    /// Find build output and merged worktrees that take disk space
    Storage {
        /// Print exact bytes for programs
        #[arg(long)]
        json: bool,
    },
    /// Compare how agents are set up here with the baseline of the hub, changing nothing
    Drift {
        /// Show what differs inside each file
        #[arg(long)]
        lines: bool,
        #[arg(long)]
        json: bool,
    },
    /// Search what was said to coding agents on this machine
    Search {
        /// Words that must all be there. Quote words that belong together
        #[arg(required = true)]
        words: Vec<String>,
        /// Projects to search, by a name from `[search.apart]`, or `other`
        #[arg(long = "in")]
        space: Option<String>,
        /// Only projects in this folder
        #[arg(long)]
        folder: Option<PathBuf>,
        /// Only the last while, like 12h or 30d
        #[arg(long, value_parser = duration)]
        since: Option<Duration>,
        /// Sessions to show, newest first
        #[arg(long, default_value_t = 10)]
        most: usize,
        #[arg(long)]
        json: bool,
    },
    /// Serve the page that shows every machine
    Hub {
        #[command(subcommand)]
        command: HubAction,
    },
    /// Link this machine to a hub with the token `skep hub add` printed
    Join {
        /// Where the hub is, like http://hub.example:7077
        url: String,
    },
    /// Report this machine to its hub, until stopped
    Agent {
        /// Report once and stop
        #[arg(long)]
        once: bool,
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

#[derive(Subcommand)]
pub enum HubAction {
    /// Answer machines and browsers, until stopped
    Serve {
        /// Address and port to listen on
        #[arg(long, default_value = "127.0.0.1:7077")]
        listen: String,
    },
    /// Set the password of the page, which logs everyone out
    Password,
    /// Let a machine report and print its token
    Add {
        name: String,
        /// Take its reports, but show it nothing of the other machines and none of their jobs
        #[arg(long)]
        only_reports: bool,
    },
    /// Send a test notification to `notify_url`
    Notify,
    /// Compare the agents of every machine with those of this one
    Baseline { name: String },
    /// Refuse a machine from now on
    Remove { name: String },
}

fn sandbox(text: &str) -> Result<Sandbox, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

pub enum Outcome {
    Reply { text: String, code: u8 },
    Become(Command),
    Ended(u8),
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

const WAITED_TOO_LONG: u8 = 75;

pub fn run(cli: &Cli, sources: &Sources, tell: &mut dyn FnMut(&str)) -> Result<Outcome, Failure> {
    let Some(command) = &cli.command else {
        return Ok(renew(cli.update, sources)?);
    };
    match command {
        Action::Machine { path, json } => {
            let machine = Machine::read(sources, path)?;
            let reserved = reservation(sources)?;
            let text = if *json {
                let mut value = json!(machine);
                value["reserved"] = json!(reserved);
                value["held"] = json!(holders(sources));
                value.to_string()
            } else {
                let reserved = reserved.map(|kept| format!("\nKept  {}", owned(&kept)));
                let holders = holders(sources);
                let held = (!holders.is_empty())
                    .then(|| format!("\nHeld  {}", holders::describe(&holders)));
                describe(&machine) + &reserved.unwrap_or_default() + &held.unwrap_or_default()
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
            let kept = kept(sources)?;
            let machine = Machine::read(sources, path)?;
            let keep = kept.free.amounts(machine.disk_total);
            let short = shortfalls(job, machine.free(), keep);
            let fits = short.is_empty() && kept.closed_for.is_none();
            let text = if *json {
                json!({ "fits": fits, "short": short, "reserved_for": kept.closed_for }).to_string()
            } else if fits {
                "fits".to_owned()
            } else {
                let closed = kept
                    .closed_for
                    .map(|time| format!("its owner keeps the machine for {}", left(time)));
                let short = short.iter().map(|s| {
                    format!(
                        "{}: wants {}, {} free, {} kept back",
                        s.resource, s.wanted, s.free, s.kept
                    )
                });
                closed
                    .into_iter()
                    .chain(short)
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            Ok(Outcome::Reply {
                text,
                code: u8::from(!fits),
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
            on,
            bring,
            sandbox,
            command,
        } => {
            let failed = |code| move |text| Failure { text, code };
            if let Some(on) = on {
                let command = command.iter().map(|word| word.to_str().map(str::to_owned));
                let command: Option<Vec<_>> = command.collect();
                let order = Order {
                    on: on.clone(),
                    command: command.ok_or_else(|| "the command is not UTF-8".to_owned())?,
                    bring: bring.clone(),
                    ram: *ram,
                    vram: *vram,
                    disk: *disk,
                    cpus: *cpus,
                    alone: *alone,
                    max_wait: max_wait.map(|wait| wait.as_secs()),
                    ..Order::default()
                };
                let folder = env::current_dir().map_err(|e| e.to_string())?;
                let mut screen = Screen {
                    out: &mut io::stdout(),
                    err: &mut io::stderr(),
                };
                let code = remote::send(sources, &folder, order, &mut screen, tell);
                return Ok(Outcome::Ended(code.map_err(failed(RUN_FAILED))?));
            }
            let request = Request {
                ram: *ram,
                vram: *vram,
                disk: *disk,
                path,
                cpus: *cpus,
                alone: *alone,
                max_wait: *max_wait,
                command,
                sandbox: sandbox.as_ref(),
            };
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
        Action::Reserve {
            time,
            ram,
            vram,
            cpus,
        } => {
            let kept = Reservation {
                until: now().saturating_add(time.as_secs()),
                ram: *ram,
                vram: *vram,
                cpus: *cpus,
            };
            reserve(sources, Some(kept))?;
            Ok(Outcome::Reply {
                text: format!("kept {}", owned(&kept)),
                code: 0,
            })
        }
        Action::Release => {
            let kept = reservation(sources)?;
            reserve(sources, None)?;
            let text = kept.map_or("nothing was reserved", |_| "given back to the jobs");
            Ok(Outcome::Reply {
                text: text.to_owned(),
                code: 0,
            })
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
        Action::Storage { json } => {
            let found = storage::read(sources)?;
            if let Some(error) = found.error {
                return Err(error.into());
            }
            let text = if *json {
                json!(found.places).to_string()
            } else {
                describe_places(&found.places)
            };
            Ok(Outcome::Reply { text, code: 0 })
        }
        Action::Drift { lines, json } => {
            let compared = compared(sources)?;
            if *json {
                return Ok(said(json!(compared).to_string()));
            }
            Ok(said(drift(&compared, *lines)))
        }
        Action::Search {
            words,
            space,
            folder,
            since,
            most,
            json,
        } => {
            let named = |path: &PathBuf| fs::canonicalize(path).map_err(|e| named(path, e));
            let folder = folder.as_ref().map(named).transpose()?;
            let question = Question {
                words,
                space: space.as_deref(),
                folder: folder.as_deref(),
                since: since.map(|since| now().saturating_sub(since.as_secs())),
                most: *most,
            };
            let here = env::current_dir().unwrap_or_default();
            let answer = search(sources, &here, &question, tell)?;
            let text = if *json {
                json!(answer).to_string()
            } else {
                describe_found(&answer, sources)
            };
            let code = u8::from(answer.found.is_empty());
            Ok(Outcome::Reply { text, code })
        }
        Action::Hub { command } => Ok(hub(command, sources, tell)?),
        Action::Join { url } => {
            let token = (sources.secret)("Token of this machine", Asked::Once)?;
            join(sources, url, &token)?;
            Ok(said(format!(
                "linked to {url}, `skep agent` keeps reporting"
            )))
        }
        Action::Agent { once } => {
            if *once {
                let link = link(sources)?;
                send(sources, &link, &tools(sources))?;
                share_setup(sources, &link, &mut None)?;
                return Ok(said(format!("reported to {}", link.url)));
            }
            keep_reporting(sources, tell)?;
            Ok(silent(()))
        }
        Action::Enter { threads, command } => {
            Ok(Outcome::Become(enter(sources, threads, command, tell)))
        }
        Action::Watch { pid } => Ok(silent(watch(sources, *pid)?)),
        Action::Follow { job } => Ok(silent(follow(sources, job)?)),
    }
}

fn owned(kept: &Reservation) -> String {
    let mut parts = Vec::new();
    if kept.is_whole() {
        parts.push("the whole machine".to_owned());
    }
    if kept.ram > Bytes(0) {
        parts.push(format!("{} of RAM", kept.ram));
    }
    if kept.vram > Bytes(0) {
        parts.push(format!("{} of VRAM", kept.vram));
    }
    if kept.cpus > 0 {
        parts.push(threads(kept.cpus));
    }
    format!(
        "{} for its owner, for {}",
        parts.join(", "),
        left(kept.left())
    )
}

fn hub(
    command: &HubAction,
    sources: &Sources,
    tell: &mut dyn FnMut(&str),
) -> Result<Outcome, String> {
    let hub = Hub::open(sources)?;
    match command {
        HubAction::Serve { listen } => {
            if !hub.auth.has_password()? {
                return Err("set a password first with `skep hub password`".into());
            }
            serve(&hub, sources, listen, tell)?;
            Ok(silent(()))
        }
        HubAction::Password => {
            hub.auth
                .set_password(&(sources.secret)("New password", Asked::Twice)?)?;
            Ok(said("the password is set".into()))
        }
        HubAction::Notify => {
            test(sources)?;
            Ok(said("sent".into()))
        }
        HubAction::Add { name, only_reports } => {
            Ok(said(hub.auth.add_machine(name, *only_reports)?))
        }
        HubAction::Baseline { name } => {
            hub.set_baseline(name)?;
            Ok(said(format!("every machine is compared with {name}")))
        }
        HubAction::Remove { name } => {
            hub.auth.remove_machine(name)?;
            Ok(said(format!("{name} can no longer report")))
        }
    }
}

fn drift(compared: &Compared, lines: bool) -> String {
    let Some(baseline) = &compared.baseline else {
        return "no machine is the baseline, choose one on the hub with `skep hub baseline`".into();
    };
    let Some(at) = compared.baseline_at else {
        return format!("{baseline} is the baseline and has not sent its setup yet");
    };
    let Some(mine) = compared.machines.values().next() else {
        return "this machine is the baseline, or does not share its setup".into();
    };
    if mine.differences.is_empty() {
        return format!("the same as {baseline}");
    }
    let read = age(now().saturating_sub(at));
    let differences = setups::describe(&mine.differences, lines);
    format!("compared with {baseline}, read {read} ago\n{differences}")
}

fn describe_found(answer: &Answer, sources: &Sources) -> String {
    let within = answer.space.as_deref().map(|space| match space {
        "other" => "projects that are not kept apart".to_owned(),
        name => format!("{name} projects"),
    });
    if answer.found.is_empty() {
        let within = within.map_or(String::new(), |within| format!(" in {within}"));
        return format!("nothing was found{within}");
    }
    let home = sources.home.clone().unwrap_or_default();
    let mut lines: Vec<_> = within.iter().map(|one| format!("only {one}\n")).collect();
    for found in &answer.found {
        let age = age(now().saturating_sub(found.at));
        let folder = match Path::new(&found.folder).strip_prefix(&home) {
            Ok(rest) => format!("~/{}", rest.display()),
            Err(_) => found.folder.clone(),
        };
        let count = match found.matches {
            1 => "1 match".into(),
            count => format!("{count} matches"),
        };
        lines.push(
            format!("{age} ago, {} in {folder}, {count}", found.agent)
                .replace(char::is_control, "?"),
        );
        for Said { who, text } in &found.shown {
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let text = text.replace(char::is_control, "?");
            lines.push(format!("  {who}: {text}"));
        }
        let resume = found.resume().replace(char::is_control, "?");
        lines.push(format!("  {resume}\n"));
    }
    lines.join("\n").trim_end().to_owned()
}

fn describe_places(places: &[Place]) -> String {
    if places.is_empty() {
        return "nothing large to clean".into();
    }
    let lines = places.iter().map(|place| {
        let unused = age(now().saturating_sub(place.used));
        let size = place.size.to_string();
        let what = &place.what;
        format!("{size:>9}  {what}, used {unused} ago: {}", place.folder)
    });
    lines.collect::<Vec<_>>().join("\n")
}

fn said(text: String) -> Outcome {
    Outcome::Reply { text, code: 0 }
}

fn renew(replace: bool, sources: &Sources) -> Result<Outcome, String> {
    let text = match newer(sources)? {
        None => format!("skep {VERSION} is the newest version"),
        Some(version) if replace => {
            update(sources, &version)?;
            format!("updated from {VERSION} to {version}")
        }
        Some(version) => {
            format!("skep {version} is available, `skep --update` installs it over {VERSION}")
        }
    };
    Ok(Outcome::Reply { text, code: 0 })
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

fn line(listed: &Listed, now: u64) -> String {
    let job = &listed.job;
    let state = format!("{:<7}", job.state());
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
