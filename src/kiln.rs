use std::{
    collections::{BTreeMap, BTreeSet},
    process::Command,
    time::{Duration, Instant},
};

use serde::Deserialize;

use crate::{
    bytes::Bytes,
    holders::{Group, describe, groups, holders, is_inside},
    machine::{Sources, vram_by_process},
    room::Reason,
    settings::Settings,
};

const LOOK_EVERY: u32 = 10;
const ANSWER_WITHIN: &str = "20";
const NOT_FOUND: i32 = 127;
const TOO_LATE: i32 = 124;
const IDLE_SHARE: f64 = 0.05;

#[derive(Deserialize)]
struct Listed {
    models: Vec<Model>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct Model {
    id: String,
    runtime: String,
    #[serde(default)]
    loaded: Option<bool>,
}

struct Quiet {
    since: Instant,
    seen: Instant,
    processor_time: u64,
}

pub struct Relief<'a> {
    sources: &'a Sources,
    settings: &'a Settings,
    turns: u32,
    named_holders: bool,
    told: BTreeSet<(String, &'static str)>,
    quiet: BTreeMap<String, Quiet>,
}

impl<'a> Relief<'a> {
    pub fn new(sources: &'a Sources, settings: &'a Settings) -> Self {
        Self {
            sources,
            settings,
            turns: 0,
            named_holders: false,
            told: BTreeSet::new(),
            quiet: BTreeMap::new(),
        }
    }

    pub fn look(&mut self, reasons: &[Reason], tell: &mut dyn FnMut(&str)) {
        let Some((ram, vram)) = missing(reasons) else {
            return;
        };
        if ram > Bytes(0) && !self.named_holders {
            self.named_holders = true;
            let holders = holders(self.sources);
            if !holders.is_empty() {
                tell(&format!("RAM held outside skep: {}", describe(&holders)));
            }
        }
        let turn = self.turns;
        self.turns = turn.wrapping_add(1);
        if !turn.is_multiple_of(LOOK_EVERY) {
            return;
        }
        if let Err(error) = self.ask_kiln(ram, vram, tell) {
            let text = format!("cannot ask Kiln about its models: {error}");
            self.tell_once("", "error", &text, tell);
        }
    }

    fn ask_kiln(
        &mut self,
        ram: Bytes,
        vram: Bytes,
        tell: &mut dyn FnMut(&str),
    ) -> Result<(), String> {
        let models = loaded(self.sources)?;
        self.quiet
            .retain(|id, _| models.iter().any(|model| model.id == *id));
        if models.is_empty() {
            return Ok(());
        }
        let groups = groups(self.sources);
        let on_cards = if vram > Bytes(0) {
            vram_by_process(self.sources)?
        } else {
            Vec::new()
        };
        for model in models {
            let Some(group) = groups.iter().find(|group| is_inside(group, &model.runtime)) else {
                continue;
            };
            let cards = on_cards.iter().filter(|(pid, _)| group.pids.contains(pid));
            let on_card = cards.fold(Bytes(0), |sum, (_, used)| sum.plus(*used));
            if group.ram < ram || on_card < vram {
                continue;
            }
            let id = &model.id;
            let holds = format!("holding {} of RAM", group.ram);
            let after = self.settings.kiln.unload_idle_after;
            match (self.quiet_for(id, group), after) {
                (None, _) => return Ok(()),
                (Some(Duration::ZERO), _) => {
                    self.tell_once(id, "at work", &format!("{id} is at work, {holds}"), tell);
                    return Ok(());
                }
                (Some(quiet), Some(after)) if quiet >= after => {}
                (_, Some(_)) => {
                    let text = format!("{id} is idle, {holds}. It is unloaded soon");
                    self.tell_once(id, "idle", &text, tell);
                    return Ok(());
                }
                (_, None) => {
                    let free = format!("Its owner can free it with `kiln unload {id}`");
                    self.tell_once(id, "idle", &format!("{id} is idle, {holds}. {free}"), tell);
                    return Ok(());
                }
            }
            tell(&format!("unloading {id}, which was idle"));
            ask(self.sources, &["unload", id])?.ok_or("it is no longer installed")?;
            self.quiet.remove(id);
            return Ok(());
        }
        Ok(())
    }

    fn quiet_for(&mut self, id: &str, group: &Group) -> Option<Duration> {
        let now = Instant::now();
        let processor_time = group.processor_time()?;
        let fresh = Quiet {
            since: now,
            seen: now,
            processor_time,
        };
        let Some(quiet) = self.quiet.get_mut(id) else {
            self.quiet.insert(id.to_owned(), fresh);
            return None;
        };
        let worked = Duration::from_micros(processor_time.saturating_sub(quiet.processor_time));
        let restarted = processor_time < quiet.processor_time;
        if restarted || worked > now.duration_since(quiet.seen).mul_f64(IDLE_SHARE) {
            *quiet = fresh;
        }
        quiet.seen = now;
        quiet.processor_time = processor_time;
        Some(now.duration_since(quiet.since))
    }

    fn tell_once(
        &mut self,
        about: &str,
        kind: &'static str,
        text: &str,
        tell: &mut dyn FnMut(&str),
    ) {
        if self.told.insert((about.to_owned(), kind)) {
            tell(text);
        }
    }
}

fn missing(reasons: &[Reason]) -> Option<(Bytes, Bytes)> {
    let (mut ram, mut vram) = (Bytes(0), Bytes(0));
    for reason in reasons {
        let Reason::Short { short, .. } = reason else {
            return None;
        };
        let lacks = short.wanted.plus(short.kept).minus(short.free);
        match short.resource {
            "RAM" => ram = lacks,
            "VRAM" => vram = lacks,
            _ => return None,
        }
    }
    Some((ram, vram))
}

fn loaded(sources: &Sources) -> Result<Vec<Model>, String> {
    let Some(text) = ask(sources, &["list", "--json"])? else {
        return Ok(Vec::new());
    };
    let listed: Listed = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let models = listed.models.into_iter();
    Ok(models.filter(|model| model.loaded == Some(true)).collect())
}

fn ask(sources: &Sources, words: &[&str]) -> Result<Option<String>, String> {
    let output = Command::new("timeout")
        .arg(ANSWER_WITHIN)
        .arg(&sources.kiln)
        .args(words)
        .output()
        .map_err(|e| format!("timeout: {e}"))?;
    match output.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&output.stdout).into_owned())),
        Some(NOT_FOUND) => Ok(None),
        Some(TOO_LATE) => Err(format!("no answer within {ANSWER_WITHIN} seconds")),
        _ => {
            let said = String::from_utf8_lossy(&output.stderr);
            Err(format!("{} {}", output.status, said.trim()))
        }
    }
}
