use std::{fs, io::ErrorKind, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, de::Error};

use crate::{
    admission::{Amounts, KEEP_FREE},
    bytes::Bytes,
    machine::{Sources, named},
    queue::folder,
    run::now,
    store,
};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub keep_free: KeepFree,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KeepFree {
    #[serde(deserialize_with = "size")]
    pub ram: Bytes,
    #[serde(deserialize_with = "size")]
    pub vram: Bytes,
    #[serde(deserialize_with = "size")]
    pub disk: Bytes,
}

impl Default for KeepFree {
    fn default() -> Self {
        Self {
            ram: KEEP_FREE.ram,
            vram: KEEP_FREE.vram,
            disk: KEEP_FREE.disk,
        }
    }
}

fn size<'de, D: Deserializer<'de>>(from: D) -> Result<Bytes, D::Error> {
    Bytes::from_str(&String::deserialize(from)?).map_err(D::Error::custom)
}

pub fn settings(sources: &Sources) -> Result<Settings, String> {
    let Some(path) = &sources.settings else {
        return Ok(Settings::default());
    };
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Settings::default()),
        Err(error) => Err(named(path, error)),
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reservation {
    pub until: u64,
    pub ram: Bytes,
    pub vram: Bytes,
    pub cpus: usize,
}

impl Reservation {
    pub fn is_whole(&self) -> bool {
        (self.ram, self.vram, self.cpus) == (Bytes(0), Bytes(0), 0)
    }

    pub fn left(&self) -> u64 {
        self.until.saturating_sub(now())
    }
}

pub fn reservation(sources: &Sources) -> Result<Option<Reservation>, String> {
    if sources.runtime.is_none() {
        return Ok(None);
    }
    let kept: Option<Reservation> = store::read(&folder(sources)?, "reservation")?;
    Ok(kept.filter(|kept| kept.left() > 0))
}

pub fn reserve(sources: &Sources, wanted: Option<Reservation>) -> Result<(), String> {
    store::update(&folder(sources)?, "reservation", |kept| {
        *kept = wanted;
        Ok(())
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    pub amounts: Amounts,
    pub cpus: usize,
    pub closed_for: Option<u64>,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            amounts: KEEP_FREE,
            cpus: 0,
            closed_for: None,
        }
    }
}

pub fn kept(sources: &Sources) -> Result<Kept, String> {
    let KeepFree { ram, vram, disk } = settings(sources)?.keep_free;
    let reserved = reservation(sources)?;
    let part = reserved.unwrap_or_default();
    Ok(Kept {
        amounts: Amounts {
            ram: ram.plus(part.ram),
            vram: vram.plus(part.vram),
            disk,
        },
        cpus: part.cpus,
        closed_for: reserved
            .filter(Reservation::is_whole)
            .map(|kept| kept.left()),
    })
}
