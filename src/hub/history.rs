use serde::{Deserialize, Serialize};

use crate::{bytes::Bytes, hub::days::Dated, report::Report};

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

impl Dated for Sample {
    fn at(&self) -> u64 {
        self.at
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
