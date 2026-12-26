use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    str::FromStr,
    time::Duration,
};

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
    pub kiln: Kiln,
    pub hub: Hub,
    pub storage: Storage,
    pub jobs: Jobs,
    pub setups: Setups,
    pub search: Search,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Search {
    pub share: bool,
    pub apart: BTreeMap<String, Vec<String>>,
    pub exclude: Vec<String>,
    pub keep: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Setups {
    pub share: bool,
}

impl Default for Setups {
    fn default() -> Self {
        Self { share: true }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Jobs {
    pub projects: Vec<String>,
    pub read: Vec<PathBuf>,
    pub network: bool,
    #[serde(deserialize_with = "some_size")]
    pub ram: Option<Bytes>,
    pub cpus: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Storage {
    pub look_in: Vec<PathBuf>,
    #[serde(deserialize_with = "size")]
    pub at_least: Bytes,
}

impl Default for Storage {
    fn default() -> Self {
        let usual = ["~/repos", "~/projects", "~/src", "~/code"];
        Self {
            look_in: usual.map(PathBuf::from).to_vec(),
            at_least: Bytes::mib(256),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Hub {
    pub notify_url: Option<String>,
    pub page_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Kiln {
    #[serde(deserialize_with = "time")]
    pub unload_idle_after: Option<Duration>,
}

const SMALL_DISK_PART: u64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KeepFree {
    #[serde(deserialize_with = "size")]
    pub ram: Bytes,
    #[serde(deserialize_with = "size")]
    pub vram: Bytes,
    #[serde(deserialize_with = "some_size")]
    pub disk: Option<Bytes>,
}

impl KeepFree {
    pub fn disk_of(&self, total: Bytes) -> Bytes {
        let part = Bytes(total.0 / SMALL_DISK_PART);
        self.disk.unwrap_or(KEEP_FREE.disk.min(part))
    }

    pub fn amounts(&self, disk: Bytes) -> Amounts {
        Amounts {
            ram: self.ram,
            vram: self.vram,
            disk: self.disk_of(disk),
        }
    }
}

impl Default for KeepFree {
    fn default() -> Self {
        Self {
            ram: KEEP_FREE.ram,
            vram: KEEP_FREE.vram,
            disk: None,
        }
    }
}

fn size<'de, D: Deserializer<'de>>(from: D) -> Result<Bytes, D::Error> {
    Bytes::from_str(&String::deserialize(from)?).map_err(D::Error::custom)
}

fn some_size<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Bytes>, D::Error> {
    size(from).map(Some)
}

fn time<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Duration>, D::Error> {
    let time = duration(&String::deserialize(from)?);
    time.map(Some).map_err(D::Error::custom)
}

pub fn duration(text: &str) -> Result<Duration, String> {
    let units = [('s', 1), ('m', 60), ('h', 3600), ('d', 86400)];
    units
        .iter()
        .find_map(|(unit, seconds)| {
            let count: u64 = text.strip_suffix(*unit)?.parse().ok()?;
            count.checked_mul(*seconds).map(Duration::from_secs)
        })
        .ok_or_else(|| format!("`{text}` is not a duration, write it like 90s, 30m, 2h or 7d"))
}

pub fn at_home(sources: &Sources, path: &Path) -> PathBuf {
    match (path.strip_prefix("~/"), &sources.home) {
        (Ok(rest), Some(home)) => home.join(rest),
        _ => path.to_path_buf(),
    }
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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Kept {
    pub free: KeepFree,
    pub cpus: usize,
    pub closed_for: Option<u64>,
}

pub fn kept(sources: &Sources) -> Result<Kept, String> {
    let keep = settings(sources)?.keep_free;
    let reserved = reservation(sources)?;
    let part = reserved.unwrap_or_default();
    Ok(Kept {
        free: KeepFree {
            ram: keep.ram.plus(part.ram),
            vram: keep.vram.plus(part.vram),
            ..keep
        },
        cpus: part.cpus,
        closed_for: reserved
            .filter(Reservation::is_whole)
            .map(|kept| kept.left()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_disk_keeps_a_tenth_and_a_set_amount_is_kept_as_is() {
        let keep = KeepFree::default();
        assert_eq!(keep.disk_of(Bytes::gib(40)), Bytes::gib(4));
        assert_eq!(keep.disk_of(Bytes::gib(200)), Bytes::gib(20));
        assert_eq!(keep.disk_of(Bytes::gib(4000)), Bytes::gib(20));
        let set = KeepFree {
            disk: Some(Bytes::gib(50)),
            ..keep
        };
        assert_eq!(set.disk_of(Bytes::gib(40)), Bytes::gib(50));
    }
}
