use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    hub::Seen,
    report::{Ended, Report},
    room::age,
};

pub const SILENT_AFTER: u64 = 120;
const UNHEARD: &str = "silent";
const UNREAD: &str = "error";
const KILLED: &str = "killed ";
const WAITS: &str = "wait ";
const WAITS_TOO_LONG: u64 = 30 * 60;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alert {
    pub key: String,
    pub machine: String,
    pub title: String,
    pub detail: String,
    pub since: u64,
    pub is_urgent: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Known {
    pub since: u64,
    pub told: bool,
    pub machine: String,
    pub title: String,
}

pub fn date(alerts: &mut [Alert], known: &mut BTreeMap<String, Known>, now: u64) -> Vec<Known> {
    let hides = |alert: &Alert| {
        [UNHEARD, UNREAD]
            .iter()
            .any(|kind| alert.key == format!("{}/{kind}", alert.machine))
    };
    let hidden: Vec<_> = alerts
        .iter()
        .filter(|alert| hides(alert))
        .map(|alert| alert.machine.clone())
        .collect();
    let mut over = Vec::new();
    known.retain(|key, known| {
        let lasts = alerts.iter().any(|alert| alert.key == *key) || hidden.contains(&known.machine);
        if !lasts && !is_once(key) {
            over.push(known.clone());
        }
        lasts
    });
    for alert in alerts.iter_mut() {
        let known = known.entry(alert.key.clone()).or_insert(Known {
            since: now,
            machine: alert.machine.clone(),
            title: alert.title.clone(),
            ..Known::default()
        });
        if alert.since == 0 {
            alert.since = known.since;
        }
    }
    alerts.sort_by_key(|alert| (!alert.is_urgent, std::cmp::Reverse(alert.since)));
    over
}

fn is_once(key: &str) -> bool {
    let kind = key.split_once('/').map_or("", |(_, kind)| kind);
    kind.starts_with(KILLED) || kind.starts_with(WAITS)
}

pub fn alerts(seen: &BTreeMap<String, Seen>, now: u64) -> Vec<Alert> {
    let mut alerts = Vec::new();
    for (machine, seen) in seen {
        let mut add = |kind: &str, is_urgent, since, title: String, detail: String| {
            alerts.push(Alert {
                key: format!("{machine}/{kind}"),
                machine: machine.clone(),
                title,
                detail,
                since,
                is_urgent,
            });
        };
        if now.saturating_sub(seen.at) > SILENT_AFTER {
            let title = format!("{machine} stopped reporting");
            let detail = "Its last figures are shown until it is back.".to_owned();
            add(UNHEARD, true, seen.at, title, detail);
            continue;
        }
        let report = &seen.report;
        if let Some(error) = &report.error {
            let title = format!("{machine} cannot be read");
            add(UNREAD, true, 0, title, error.clone());
            continue;
        }
        if report.ram_free < report.ram_kept {
            let title = format!("{machine} is short of memory");
            let detail = format!(
                "{} free, {} should stay free",
                report.ram_free, report.ram_kept
            );
            add("ram", true, 0, title, detail);
        }
        for disk in &report.disks {
            if let Some(error) = &disk.error {
                let title = format!("{} cannot be read on {machine}", disk.folder);
                add(
                    &format!("disk {}", disk.device),
                    true,
                    0,
                    title,
                    error.clone(),
                );
                continue;
            }
            if disk.free >= disk.kept.unwrap_or(report.disk_kept) {
                continue;
            }
            let title = format!("{} is almost full on {machine}", disk.folder);
            let detail = format!("{} free of {}", disk.free, disk.total);
            add(&format!("disk {}", disk.device), true, 0, title, detail);
        }
        for job in report.jobs.iter().filter(|job| job.state == "waiting") {
            let since = job.since.unwrap_or(now);
            let waited = now.saturating_sub(since);
            if waited >= WAITS_TOO_LONG {
                let title = format!("{} has waited {} on {machine}", job.program, age(waited));
                let detail = format!("{}: needs {}", job.folder, job.why);
                add(
                    &format!("wait {} {since}", job.pid),
                    false,
                    since,
                    title,
                    detail,
                );
            }
        }
        for run in killed(report) {
            let title = format!("{} was killed on {machine}", run.program);
            let detail = format!("{}: it needed more than {}", run.project, run.asked);
            add(
                &format!("killed {} {}", run.command, run.project),
                false,
                run.at,
                title,
                detail,
            );
        }
        for (name, tool) in &report.tools {
            if let Some(error) = &tool.error {
                let title = format!("{name} fails on {machine}");
                add(&format!("tool {name}"), false, 0, title, error.clone());
            }
        }
    }
    alerts.extend(used_up(seen));
    alerts
}

fn used_up(seen: &BTreeMap<String, Seen>) -> Vec<Alert> {
    let tools = seen
        .values()
        .filter_map(|seen| seen.report.tools.get("TokenGauge"));
    let newest = tools
        .filter(|tool| tool.error.is_none() && !tool.value.is_null())
        .max_by_key(|tool| tool.read_at);
    let Some(newest) = newest else {
        return Vec::new();
    };
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let mut alerts = Vec::new();
    for row in list(&newest.value["rows"]) {
        let provider = text(&row["label"]);
        let windows = list(&row["overview"]).into_iter();
        for window in windows.filter(|window| window["fraction"].as_f64() >= Some(1.0)) {
            let label = text(&window["label"]);
            alerts.push(Alert {
                key: format!("quota {provider} {label}"),
                title: format!("{provider} has no quota left"),
                detail: format!("{label}, resets in {}", text(&window["reset"])),
                ..Alert::default()
            });
        }
    }
    alerts
}

fn killed(report: &Report) -> Vec<&Ended> {
    let is_same = |a: &Ended, b: &Ended| (a.command, &a.project) == (b.command, &b.project);
    let newest = report.ended.iter().filter(|run| {
        !report
            .ended
            .iter()
            .any(|other| is_same(run, other) && other.at > run.at)
    });
    newest.filter(|run| run.killed).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{
        bytes::Bytes,
        report::{DiskSpace, Job, Tool},
    };

    fn titles(report: Report, now: u64) -> Vec<String> {
        let seen = BTreeMap::from([("tower".to_owned(), Seen { at: 10_000, report })]);
        let mut found = alerts(&seen, now);
        date(&mut found, &mut BTreeMap::new(), now);
        found.into_iter().map(|alert| alert.title).collect()
    }

    fn run(at: u64, killed: bool) -> Ended {
        Ended {
            program: "cargo".into(),
            at,
            killed,
            ..Ended::default()
        }
    }

    #[test]
    fn a_healthy_machine_needs_nothing() {
        let report = Report {
            ram_free: Bytes::gib(5),
            ram_kept: Bytes::gib(4),
            jobs: vec![Job {
                state: "waiting".into(),
                since: Some(9_000),
                ..Job::default()
            }],
            ended: vec![run(5, true), run(9, false)],
            ..Report::default()
        };
        assert!(titles(report, 10_000).is_empty());
    }

    #[test]
    fn a_disk_is_almost_full_below_its_own_reserve() {
        let disk = |folder: &str, free, kept| DiskSpace {
            folder: folder.into(),
            free: Bytes::gib(free),
            kept,
            ..DiskSpace::default()
        };
        let report = Report {
            disk_kept: Bytes::gib(20),
            disks: vec![
                disk("/usr", 2, Some(Bytes::gib(1))),
                disk("/opt", 3, Some(Bytes::gib(4))),
                disk("/from-an-older-skep", 19, None),
            ],
            ..Report::default()
        };
        assert_eq!(
            titles(report, 10_000),
            [
                "/opt is almost full on tower",
                "/from-an-older-skep is almost full on tower"
            ]
        );
    }

    #[test]
    fn the_worst_comes_first() {
        let report = Report {
            ram_free: Bytes::gib(3),
            ram_kept: Bytes::gib(4),
            disk_kept: Bytes::gib(20),
            disks: vec![DiskSpace {
                folder: "/".into(),
                free: Bytes::gib(19),
                ..DiskSpace::default()
            }],
            jobs: vec![Job {
                program: "make".into(),
                state: "waiting".into(),
                since: Some(2_000),
                ..Job::default()
            }],
            ended: vec![run(5, false), run(9, true)],
            tools: BTreeMap::from([(
                "Kiln".into(),
                Tool {
                    error: Some("no answer".into()),
                    ..Tool::default()
                },
            )]),
            ..Report::default()
        };
        assert_eq!(
            titles(report, 10_000),
            [
                "tower is short of memory",
                "/ is almost full on tower",
                "Kiln fails on tower",
                "make has waited 2h on tower",
                "cargo was killed on tower",
            ]
        );
    }

    #[test]
    fn what_cannot_be_read_is_not_shown_as_fine() {
        let report = Report {
            error: Some("nvidia-smi: exit status: 9".into()),
            ..Report::default()
        };
        assert_eq!(titles(report, 10_000), ["tower cannot be read"]);
        let report = Report {
            disks: vec![DiskSpace {
                folder: "/data".into(),
                error: Some("denied".into()),
                ..DiskSpace::default()
            }],
            ..Report::default()
        };
        assert_eq!(titles(report, 10_000), ["/data cannot be read on tower"]);
    }

    #[test]
    fn a_machine_without_the_tool_does_not_hide_a_used_up_quota() {
        let tool = |read_at, value| Seen {
            at: 10_000,
            report: Report {
                tools: BTreeMap::from([(
                    "TokenGauge".to_owned(),
                    Tool {
                        read_at,
                        value,
                        ..Tool::default()
                    },
                )]),
                ..Report::default()
            },
        };
        let rows = json!({"rows": [{"label": "Codex", "overview": [
            {"label": "Weekly", "fraction": 1.0, "reset": "2d"}, {"fraction": null}]}]});
        let seen = BTreeMap::from([
            ("mini".to_owned(), tool(9_999, Value::Null)),
            ("tower".to_owned(), tool(9_990, rows)),
        ]);
        let alerts = alerts(&seen, 10_000);
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].detail, "Weekly, resets in 2d");
    }

    #[test]
    fn what_is_over_is_handed_back_once_the_machine_is_heard() {
        let alert = |kind: &str| Alert {
            key: format!("tower/{kind}"),
            machine: "tower".into(),
            title: kind.into(),
            ..Alert::default()
        };
        let mut known = BTreeMap::new();
        let mut next = |alerts: &[&str], now| {
            let mut alerts: Vec<_> = alerts.iter().map(|kind| alert(kind)).collect();
            let over = date(&mut alerts, &mut known, now);
            let over = over.into_iter().map(|known| (known.title, known.since));
            over.collect::<Vec<_>>()
        };
        assert!(next(&["ram", "killed 1", "wait 2"], 5).is_empty());
        assert!(next(&["silent"], 6).is_empty());
        assert!(next(&["ram"], 7).contains(&("silent".to_owned(), 6)));
        assert_eq!(next(&[], 8), [("ram".to_owned(), 5)]);
        assert!(next(&[], 9).is_empty());
    }

    #[test]
    fn a_silent_machine_says_only_that() {
        let report = Report {
            ram_kept: Bytes::gib(4),
            ..Report::default()
        };
        assert_eq!(titles(report, 10_121), ["tower stopped reporting"]);
    }
}
