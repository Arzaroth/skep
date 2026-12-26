use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Seen, attention::Known, days::Dated};
use crate::{
    report::Report,
    room::{age, left},
    setups::{Item, Setup},
};

const LASTS: u64 = 60;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub at: u64,
    pub machine: String,
    pub kind: String,
    pub title: String,
    pub project: String,
    pub detail: String,
}

impl Dated for Event {
    fn at(&self) -> u64 {
        self.at
    }
}

pub fn started(now: u64) -> Event {
    Event {
        at: now,
        kind: "skep".into(),
        title: "The hub started".into(),
        detail: format!("skep {}", env!("CARGO_PKG_VERSION")),
        ..Event::default()
    }
}

pub fn over(known: Vec<Known>, now: u64) -> Vec<Event> {
    let lasted = |known: &Known| now.saturating_sub(known.since);
    let known = known
        .into_iter()
        .filter(|known| !known.title.is_empty() && lasted(known) >= LASTS);
    let event = |known: Known| Event {
        at: now,
        machine: known.machine.clone(),
        kind: "alert".into(),
        detail: format!("over after {}", age(lasted(&known))),
        title: known.title,
        ..Event::default()
    };
    known.map(event).collect()
}

pub fn of_report(machine: &str, before: Option<&Seen>, now: u64, report: &Report) -> Vec<Event> {
    let before = before.map(|before| &before.report);
    let is_new = |run: &&crate::report::Ended| {
        run.at <= now
            && now - run.at <= super::DAYS_KEPT * super::DAY
            && before.is_none_or(|before| !before.ended.contains(run))
    };
    let ended = report.ended.iter().filter(is_new);
    let ended = ended.map(|run| Event {
        at: run.at,
        machine: machine.to_owned(),
        kind: if run.killed { "killed" } else { "job" }.into(),
        title: match run.killed {
            true => format!("{} was killed for its memory", run.program),
            false => format!("{} ended", run.program),
        },
        project: run.project.clone(),
        detail: format!(
            "{} of {} used in {}",
            run.peak,
            run.asked,
            left(run.seconds)
        ),
    });
    let mut events: Vec<_> = ended.collect();
    let version = before.map_or("", |before| before.version.as_str());
    if !version.is_empty() && version != report.version {
        events.push(Event {
            at: now,
            machine: machine.to_owned(),
            kind: "skep".into(),
            title: "skep changed its version".into(),
            detail: format!("{version} to {}", report.version),
            ..Event::default()
        });
    }
    events
}

pub fn of_setup(machine: &str, before: &Setup, after: &Setup, now: u64) -> Option<Event> {
    let nothing = BTreeMap::new();
    let mut agents: Vec<_> = before.keys().chain(after.keys()).collect();
    agents.sort_unstable();
    agents.dedup();
    let changed = agents.into_iter().filter_map(|agent| {
        let [before, after] = [before, after].map(|setup| setup.get(agent).unwrap_or(&nothing));
        let is_changed = |(name, item): &(&String, &Item)| before.get(*name) != Some(item);
        let gone = before.keys().filter(|name| !after.contains_key(*name));
        let count = after.iter().filter(is_changed).count() + gone.count();
        (count > 0).then(|| format!("{agent}: {count}"))
    });
    let changed: Vec<_> = changed.collect();
    (!changed.is_empty()).then(|| Event {
        at: now,
        machine: machine.to_owned(),
        kind: "setup".into(),
        title: "The setup of the agents changed".into(),
        detail: changed.join(", "),
        ..Event::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bytes::Bytes, report::Ended};

    fn run(at: u64, killed: bool) -> Ended {
        Ended {
            program: "cargo".into(),
            project: "/r/skep".into(),
            at,
            seconds: 300,
            asked: Bytes::gib(4),
            peak: Bytes::gib(3),
            killed,
            ..Ended::default()
        }
    }

    fn told(events: &[Event]) -> Vec<String> {
        let told = |event: &Event| format!("{} {}: {}", event.at, event.title, event.detail);
        events.iter().map(told).collect()
    }

    #[test]
    fn a_report_tells_what_ended_since_the_last_one() {
        let mut report = Report {
            version: "0.6.0".into(),
            ended: vec![run(9, true), run(5, false)],
            ..Report::default()
        };
        let events = of_report("tower", None, 10, &report);
        assert_eq!(
            told(&events),
            [
                "9 cargo was killed for its memory: 3 GiB of 4 GiB used in 5m",
                "5 cargo ended: 3 GiB of 4 GiB used in 5m",
            ]
        );
        assert_eq!(events[0].project, "/r/skep");
        assert_eq!(events[0].kind, "killed");
        assert_eq!(events[1].kind, "job");
        assert!(of_report("tower", None, 4, &report).is_empty());
        assert!(of_report("tower", None, 31 * 86400, &report).is_empty());
        let before = Seen {
            at: 10,
            report: report.clone(),
        };
        assert!(of_report("tower", Some(&before), 20, &report).is_empty());
        report.version = "0.7.0".into();
        report.ended.insert(0, run(15, false));
        let events = of_report("tower", Some(&before), 20, &report);
        assert_eq!(
            told(&events),
            [
                "15 cargo ended: 3 GiB of 4 GiB used in 5m",
                "20 skep changed its version: 0.6.0 to 0.7.0",
            ]
        );
    }

    #[test]
    fn only_an_alert_that_lasted_is_told() {
        let known = |since, title: &str| Known {
            since,
            title: title.into(),
            machine: "tower".into(),
            ..Known::default()
        };
        let all = vec![known(41, "short"), known(40, "long"), known(0, "")];
        assert_eq!(told(&over(all, 100)), ["100 long: over after 1m"]);
    }

    #[test]
    fn a_changed_setup_counts_what_changed_for_each_agent() {
        let item = |text: &str| Item {
            text: Some(text.to_owned()),
            ..Item::default()
        };
        let setup = |of: &[(&str, &str, &str)]| {
            let mut setup = Setup::new();
            for (agent, name, text) in of {
                let items = setup.entry((*agent).to_owned()).or_default();
                items.insert((*name).to_owned(), item(text));
            }
            setup
        };
        let before = setup(&[("Codex", "a", "1"), ("Codex", "b", "1"), ("Pi", "a", "1")]);
        let after = setup(&[("Codex", "a", "2"), ("Codex", "c", "1"), ("Pi", "a", "1")]);
        assert!(of_setup("tower", &before, &before, 5).is_none());
        let event = of_setup("tower", &before, &after, 5).unwrap();
        assert_eq!(event.detail, "Codex: 3");
    }
}
