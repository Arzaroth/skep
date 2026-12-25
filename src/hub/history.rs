use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, ErrorKind, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{bytes::Bytes, machine::named, report::Report};

const DAY: u64 = 86400;
pub const DAYS_KEPT: u64 = 30;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sample {
    pub at: u64,
    pub machine: String,
    pub processor: f64,
    pub ram: f64,
    pub vram: f64,
    pub running: usize,
    pub waiting: usize,
}

impl Sample {
    pub fn of(machine: &str, at: u64, report: &Report) -> Self {
        let count = |state| report.jobs.iter().filter(|job| job.state == state).count();
        let cards = report.cards.iter().map(|card| used(card.total, card.free));
        Self {
            at,
            machine: machine.to_owned(),
            processor: rounded(report.processor),
            ram: rounded(used(report.ram_total, report.ram_free)),
            vram: rounded(cards.fold(0.0, f64::max)),
            running: count("running"),
            waiting: count("waiting"),
        }
    }

    fn raise(&mut self, other: &Self) {
        self.at = self.at.max(other.at);
        self.processor = self.processor.max(other.processor);
        self.ram = self.ram.max(other.ram);
        self.vram = self.vram.max(other.vram);
        self.running = self.running.max(other.running);
        self.waiting = self.waiting.max(other.waiting);
    }
}

fn used(total: Bytes, free: Bytes) -> f64 {
    if total == Bytes(0) {
        return 0.0;
    }
    total.minus(free).0 as f64 / total.0 as f64
}

fn rounded(share: f64) -> f64 {
    (share.clamp(0.0, 1.0) * 1000.0).round() / 1000.0
}

pub struct History {
    folder: PathBuf,
}

impl History {
    pub fn new(folder: &Path) -> Self {
        Self {
            folder: folder.join("history"),
        }
    }

    fn file(&self, day: u64) -> PathBuf {
        self.folder.join(format!("{day}.jsonl"))
    }

    pub fn add(&self, sample: &Sample) -> Result<(), String> {
        fs::create_dir_all(&self.folder).map_err(|e| named(&self.folder, e))?;
        let path = self.file(sample.at / DAY);
        let is_new = !path.exists();
        let mut line = serde_json::json!(sample).to_string();
        line.push('\n');
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| named(&path, e))?;
        file.write_all(line.as_bytes())
            .map_err(|e| named(&path, e))?;
        if is_new {
            self.forget_before((sample.at / DAY).saturating_sub(DAYS_KEPT));
        }
        Ok(())
    }

    fn forget_before(&self, oldest: u64) {
        for entry in fs::read_dir(&self.folder).into_iter().flatten().flatten() {
            let path = entry.path();
            let day = path
                .file_stem()
                .and_then(|day| day.to_str()?.parse::<u64>().ok());
            if day.is_some_and(|day| day < oldest) {
                let _ = fs::remove_file(path);
            }
        }
    }

    pub fn since(&self, start: u64, now: u64) -> Result<Vec<Sample>, String> {
        let mut samples = Vec::new();
        for day in start / DAY..=now / DAY {
            let path = self.file(day);
            let file = match fs::File::open(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(named(&path, error)),
            };
            for line in BufReader::new(file).lines() {
                let line = line.map_err(|e| named(&path, e))?;
                let sample = serde_json::from_str::<Sample>(&line).ok();
                samples.extend(sample.filter(|sample| (start..=now).contains(&sample.at)));
            }
        }
        Ok(samples)
    }
}

pub fn peaks(samples: &[Sample], start: u64, now: u64, points: u64) -> Vec<Option<Sample>> {
    let step = (now.saturating_sub(start) / points.max(1)).max(1);
    let mut peaks: Vec<Option<Sample>> = vec![None; points as usize];
    for sample in samples {
        let index = (sample.at.saturating_sub(start) / step).min(points.saturating_sub(1));
        if let Some(peak) = peaks.get_mut(index as usize) {
            peak.get_or_insert_with(|| sample.clone()).raise(sample);
        }
    }
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(at: u64, ram: f64) -> Sample {
        Sample {
            at,
            machine: "tower".into(),
            ram,
            ..Sample::default()
        }
    }

    #[test]
    fn keeps_thirty_days_and_skips_a_torn_line() {
        let dir = tempfile::tempdir().unwrap();
        let history = History::new(dir.path());
        assert!(history.since(0, DAY).unwrap().is_empty());
        history.add(&sample(5, 0.5)).unwrap();
        history.add(&sample(DAY + 5, 0.6)).unwrap();
        fs::write(history.file(2), "{\"at\": 1728").unwrap();
        history.add(&sample(2 * DAY + 5, 0.7)).unwrap();
        assert_eq!(history.since(6, 2 * DAY).unwrap(), [sample(DAY + 5, 0.6)]);

        history.add(&sample(32 * DAY, 0.8)).unwrap();
        let kept = history.since(0, 32 * DAY).unwrap();
        assert_eq!(kept.last().unwrap().at, 32 * DAY);
        assert!(!history.file(1).exists() && history.file(2).exists());
    }

    #[test]
    fn a_folder_that_cannot_be_used_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("file");
        fs::write(&file, "").unwrap();
        assert!(History::new(&file).add(&sample(5, 0.5)).is_err());
        assert!(History::new(&file).since(0, 9).is_err());
        let history = History::new(dir.path());
        fs::create_dir_all(history.file(0)).unwrap();
        assert!(history.add(&sample(5, 0.5)).is_err());
        assert!(history.since(0, 9).is_err());
    }

    #[test]
    fn a_report_becomes_shares_of_the_machine() {
        let report = Report {
            ram_total: Bytes::gib(4),
            ram_free: Bytes::gib(1),
            ..Report::default()
        };
        assert_eq!(Sample::of("tower", 5, &report), sample(5, 0.75));
        assert_eq!(Sample::of("tower", 5, &Report::default()), sample(5, 0.0));
    }

    #[test]
    fn a_peak_is_the_highest_value_of_its_step() {
        let samples = [
            sample(1, 0.2),
            sample(5, 0.9),
            sample(30, 0.4),
            sample(100, 0.1),
        ];
        let peaks = peaks(&samples, 0, 100, 10);
        let ram = |peak: &Option<Sample>| peak.as_ref().map(|peak| peak.ram);
        assert_eq!(ram(&peaks[0]), Some(0.9));
        assert_eq!(ram(&peaks[1]), None);
        assert_eq!(ram(&peaks[3]), Some(0.4));
        assert_eq!(ram(&peaks[9]), Some(0.1));
    }
}
