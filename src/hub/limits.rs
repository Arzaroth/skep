use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{hub::days::Dated, report::Tool};

const AT_LEAST_EVERY: u64 = 3600;
const LEAST_CHANGE: f64 = 0.001;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Limit {
    pub at: u64,
    pub machine: String,
    pub account: String,
    pub window: String,
    pub used: f64,
}

impl Dated for Limit {
    fn at(&self) -> u64 {
        self.at
    }
}

impl Limit {
    fn is_of(&self, other: &Self) -> bool {
        (&self.machine, &self.account, &self.window)
            == (&other.machine, &other.account, &other.window)
    }
}

pub fn limits(machine: &str, tool: &Tool) -> Vec<Limit> {
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let mut limits = Vec::new();
    for row in list(&tool.value["rows"]) {
        for window in list(&row["overview"]) {
            let Some(used) = window["fraction"].as_f64() else {
                continue;
            };
            limits.push(Limit {
                at: tool.read_at,
                machine: machine.to_owned(),
                account: text(&row["label"]),
                window: text(&window["label"]),
                used,
            });
        }
    }
    limits
}

pub fn changed(last: &mut Vec<Limit>, read: Vec<Limit>) -> Vec<Limit> {
    let mut changed = Vec::new();
    for limit in read {
        let Some(known) = last.iter_mut().find(|known| known.is_of(&limit)) else {
            last.push(limit.clone());
            changed.push(limit);
            continue;
        };
        let is_old = limit.at >= known.at + AT_LEAST_EVERY;
        if is_old || (limit.used - known.used).abs() >= LEAST_CHANGE {
            known.clone_from(&limit);
            changed.push(limit);
        }
    }
    changed
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Reading {
    pub at: u64,
    pub used: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Course {
    pub machine: String,
    pub account: String,
    pub window: String,
    pub points: Vec<Reading>,
}

pub fn courses(limits: Vec<Limit>) -> Vec<Course> {
    let mut courses = BTreeMap::<_, Vec<_>>::new();
    for limit in limits {
        let of = (limit.machine, limit.account, limit.window);
        let (at, used) = (limit.at, limit.used);
        courses.entry(of).or_default().push(Reading { at, used });
    }
    let courses = courses.into_iter();
    let courses = courses.map(|((machine, account, window), points)| Course {
        machine,
        account,
        window,
        points,
    });
    courses.collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn read(at: u64, used: f64) -> Vec<Limit> {
        let tool = Tool {
            read_at: at,
            value: json!({ "rows": [{ "label": "Claude", "overview": [
                { "label": "Weekly", "fraction": used },
                { "label": "Login expired", "fraction": null },
            ] }] }),
            ..Tool::default()
        };
        limits("tower", &tool)
    }

    #[test]
    fn a_limit_is_kept_when_it_changes_and_once_an_hour() {
        let mut last = Vec::new();
        let mut kept = Vec::new();
        for (at, used) in [
            (10, 0.5),
            (70, 0.5),
            (130, 0.51),
            (3700, 0.51),
            (3730, 0.51),
        ] {
            kept.extend(changed(&mut last, read(at, used)));
        }
        let courses = courses(kept);
        assert_eq!(courses.len(), 1);
        assert_eq!(courses[0].account, "Claude");
        let points = courses[0].points.iter();
        let points: Vec<_> = points.map(|reading| (reading.at, reading.used)).collect();
        assert_eq!(points, [(10, 0.5), (130, 0.51), (3730, 0.51)]);
    }
}
