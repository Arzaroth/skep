use std::path::PathBuf;

use clap::{Parser, Subcommand};
use serde_json::json;

use crate::{
    admission::{Amounts, KEEP_FREE, shortfalls},
    bytes::Bytes,
    machine::{Machine, Sources},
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
}

pub struct Reply {
    pub text: String,
    pub code: u8,
}

pub fn run(cli: &Cli, sources: &Sources) -> Result<Reply, String> {
    match &cli.command {
        Action::Machine { path, json } => {
            let machine = Machine::read(sources, path)?;
            let text = if *json {
                json!(machine).to_string()
            } else {
                describe(&machine)
            };
            Ok(Reply { text, code: 0 })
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
            Ok(Reply {
                text,
                code: u8::from(!short.is_empty()),
            })
        }
    }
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
