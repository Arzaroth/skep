use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    admission::KEEP_FREE,
    bytes::Bytes,
    holders::holders,
    hub::jobs::Takes,
    machine::{Sources, disks, gpus, memory, threads_busy},
    room::explain,
    run::{list, now},
    settings::{reservation, settings},
    sizes::known,
    storage::{self, Storage},
    worker::takes,
};

const REMEMBERED: u64 = 24 * 3600;
const MOST_ENDED: usize = 100;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
    pub version: String,
    pub sent: u64,
    pub error: Option<String>,
    pub threads: usize,
    pub processor: f64,
    pub ram_total: Bytes,
    pub ram_free: Bytes,
    pub ram_kept: Bytes,
    pub disk_kept: Bytes,
    pub cards: Vec<Card>,
    pub disks: Vec<DiskSpace>,
    pub held: Vec<Held>,
    pub reserved: Option<Reserved>,
    pub jobs: Vec<Job>,
    pub ended: Vec<Ended>,
    pub tools: BTreeMap<String, Tool>,
    pub storage: Option<Storage>,
    pub takes: Option<Takes>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Card {
    pub name: String,
    pub total: Bytes,
    pub free: Bytes,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiskSpace {
    pub device: String,
    pub folder: String,
    pub total: Bytes,
    pub free: Bytes,
    pub kept: Option<Bytes>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Held {
    pub name: String,
    pub ram: Bytes,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reserved {
    pub until: u64,
    pub whole: bool,
    pub ram: Bytes,
    pub vram: Bytes,
    pub cpus: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Job {
    pub pid: u32,
    pub program: String,
    pub folder: String,
    pub state: String,
    pub since: Option<u64>,
    pub ram: Bytes,
    pub ram_used: Bytes,
    pub vram: Bytes,
    pub cpus: usize,
    pub why: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ended {
    pub program: String,
    pub project: String,
    pub command: u64,
    pub at: u64,
    pub seconds: u64,
    pub asked: Bytes,
    pub peak: Bytes,
    pub killed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tool {
    pub read_at: u64,
    pub error: Option<String>,
    pub value: Value,
}

pub fn report(sources: &Sources, tools: BTreeMap<String, Tool>) -> Report {
    read(sources, tools).unwrap_or_else(|error| Report {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        sent: now(),
        error: Some(error),
        ..Report::default()
    })
}

fn read(sources: &Sources, tools: BTreeMap<String, Tool>) -> Result<Report, String> {
    let (ram_total, ram_free) = memory(sources)?;
    let keep = settings(sources)?.keep_free;
    Ok(Report {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        sent: now(),
        error: None,
        threads: sources.threads.len(),
        processor: threads_busy(sources)?,
        ram_total,
        ram_free,
        ram_kept: keep.ram,
        disk_kept: keep.disk.unwrap_or(KEEP_FREE.disk),
        cards: cards(sources)?,
        disks: disks(sources)?
            .into_iter()
            .map(|(disk, space)| {
                let known = DiskSpace {
                    device: disk.device,
                    folder: disk.folder.display().to_string(),
                    ..DiskSpace::default()
                };
                match space {
                    Ok(space) => DiskSpace {
                        total: space.total,
                        free: space.free,
                        kept: Some(keep.disk_of(space.total)),
                        ..known
                    },
                    Err(error) => DiskSpace {
                        error: Some(error),
                        ..known
                    },
                }
            })
            .collect(),
        held: holders(sources)
            .into_iter()
            .map(|held| Held {
                name: held.name,
                ram: held.ram,
            })
            .collect(),
        reserved: reservation(sources)?.map(|kept| Reserved {
            until: kept.until,
            whole: kept.is_whole(),
            ram: kept.ram,
            vram: kept.vram,
            cpus: kept.cpus,
        }),
        jobs: jobs(sources)?,
        ended: ended(sources)?,
        tools,
        storage: Some(storage::last(sources)?).filter(|storage| storage.read_at > 0),
        takes: takes(sources)?,
    })
}

fn cards(sources: &Sources) -> Result<Vec<Card>, String> {
    let cards = gpus(sources)?.into_iter().map(|gpu| Card {
        name: gpu.name,
        total: gpu.vram_total,
        free: gpu.vram_free,
    });
    Ok(cards.collect())
}

fn jobs(sources: &Sources) -> Result<Vec<Job>, String> {
    let jobs = list(sources)?.into_iter().map(|listed| Job {
        pid: listed.job.pid,
        state: listed.job.state().to_owned(),
        since: listed.job.since,
        ram: listed.job.ram,
        ram_used: listed.ram_used,
        vram: listed.job.vram,
        cpus: listed.job.cpus,
        why: explain(&listed.waits_for),
        program: listed.job.program,
        folder: listed.job.folder,
    });
    Ok(jobs.collect())
}

fn ended(sources: &Sources) -> Result<Vec<Ended>, String> {
    let oldest = now().saturating_sub(REMEMBERED);
    let mut ended = Vec::new();
    for size in known(sources)? {
        let runs = size.runs.into_iter().filter(|run| run.ended >= oldest);
        ended.extend(runs.map(|run| Ended {
            program: size.program.clone(),
            project: size.project.display().to_string(),
            command: size.command,
            at: run.ended,
            seconds: run.seconds,
            asked: run.asked,
            peak: run.peak,
            killed: run.killed,
        }));
    }
    ended.sort_by_key(|run| std::cmp::Reverse(run.at));
    ended.truncate(MOST_ENDED);
    Ok(ended)
}
