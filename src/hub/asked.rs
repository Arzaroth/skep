use std::{
    collections::BTreeMap,
    sync::{Condvar, Mutex, MutexGuard},
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use super::{Answer, Ask, Seen, auth::name_at_random};
use crate::{
    asked::{Question, Reply},
    run::now,
};

const WAIT: u32 = 20;
const LOOK_AGAIN: u32 = 5;
const HEARD: u32 = 60;
const SLOWEST: u32 = 180;
const KEPT: u32 = 300;
const MOST_OPEN: usize = 20;
const FRESH: u64 = 45;

struct Turn {
    is_told: bool,
    reply: Option<Reply>,
}

struct Open {
    question: Question,
    since: Instant,
    turns: BTreeMap<String, Turn>,
}

#[derive(Default)]
struct State {
    open: Vec<Open>,
    heard: BTreeMap<String, Instant>,
}

pub struct Asked {
    state: Mutex<State>,
    changed: Condvar,
    second: Duration,
}

fn failed(why: &str) -> Reply {
    Reply {
        error: Some(why.to_owned()),
        value: Value::Null,
    }
}

impl Asked {
    pub fn new(second: Duration) -> Self {
        Self {
            state: Mutex::default(),
            changed: Condvar::new(),
            second,
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.sweep(&mut state);
        state
    }

    fn sweep(&self, state: &mut State) {
        state
            .open
            .retain(|open| open.since.elapsed() <= self.second * KEPT);
        for open in &mut state.open {
            if open.since.elapsed() > self.second * SLOWEST {
                for turn in open.turns.values_mut() {
                    turn.reply
                        .get_or_insert_with(|| failed("it did not answer in time"));
                }
            }
        }
    }

    pub fn open(
        &self,
        mut question: Question,
        seen: &BTreeMap<String, Seen>,
        only_report: &[String],
    ) -> Result<String, String> {
        let id = name_at_random()?;
        question.id.clone_from(&id);
        let mut state = self.state();
        let turn = |(name, seen): (&String, &Seen)| {
            let is_heard = |at: &Instant| at.elapsed() <= self.second * HEARD;
            let reply = if now().saturating_sub(seen.at) > FRESH {
                Some(failed("it is silent"))
            } else if only_report.contains(name) {
                Some(failed("it may only report to this hub"))
            } else if !state.heard.get(name).is_some_and(is_heard) {
                Some(failed("it takes no questions yet, it needs skep 0.6.0"))
            } else {
                None
            };
            let is_told = false;
            (name.clone(), Turn { is_told, reply })
        };
        let turns = seen.iter().map(turn).collect();
        if state.open.len() >= MOST_OPEN {
            state.open.remove(0);
        }
        state.open.push(Open {
            question,
            since: Instant::now(),
            turns,
        });
        self.changed.notify_all();
        Ok(id)
    }

    pub fn so_far(&self, id: &str) -> Answer {
        let state = self.state();
        let Some(open) = state.open.iter().find(|open| open.question.id == id) else {
            return Answer::refused(404, "the hub no longer has this question");
        };
        let turns: BTreeMap<_, _> = open
            .turns
            .iter()
            .map(|(name, turn)| (name, &turn.reply))
            .collect();
        Answer::json(200, &json!({ "machines": turns }))
    }

    pub fn next(&self, machine: &str) -> Answer {
        let since = Instant::now();
        let mut state = self.state();
        loop {
            state.heard.insert(machine.to_owned(), Instant::now());
            for open in &mut state.open {
                let turn = open.turns.get_mut(machine);
                if let Some(turn) = turn.filter(|turn| !turn.is_told && turn.reply.is_none()) {
                    turn.is_told = true;
                    return Answer::json(200, &json!(open.question));
                }
            }
            let Some(left) = (self.second * WAIT).checked_sub(since.elapsed()) else {
                return Answer::json(200, &Value::Null);
            };
            let left = left.min(self.second * LOOK_AGAIN);
            let waited = self.changed.wait_timeout(state, left);
            state = waited.unwrap_or_else(|e| e.into_inner()).0;
            self.sweep(&mut state);
        }
    }

    pub fn take(&self, machine: &str, ask: &Ask) -> Answer {
        let reply = match serde_json::from_str::<Reply>(&ask.body) {
            Ok(reply) => reply,
            Err(error) => return Answer::refused(400, &error.to_string()),
        };
        let id = ask.field("id").unwrap_or_default();
        let mut state = self.state();
        let mut open = state.open.iter_mut();
        let turn = open
            .find(|open| open.question.id == id)
            .and_then(|open| open.turns.get_mut(machine));
        match turn {
            Some(turn) if turn.is_told && turn.reply.is_none() => {
                turn.reply = Some(reply);
                Answer::json(200, &json!({}))
            }
            _ => Answer::refused(404, "the hub does not wait for this answer"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(at: u64) -> Seen {
        Seen {
            at,
            ..Seen::default()
        }
    }

    fn reply(asked: &Asked, id: &str, name: &str) -> Value {
        let answer: Value = serde_json::from_slice(&asked.so_far(id).body).unwrap();
        answer["machines"][name].clone()
    }

    fn told(asked: &Asked, machine: &str) -> Question {
        serde_json::from_slice(&asked.next(machine).body).unwrap()
    }

    fn sent(id: &str, body: &str) -> Ask {
        Ask {
            query: format!("id={id}"),
            body: body.to_owned(),
            ..Ask::default()
        }
    }

    fn fleet() -> BTreeMap<String, Seen> {
        let names = [
            ("anvil", now()),
            ("forge", now()),
            ("gone", now() - 300),
            ("watched", now()),
        ];
        names.map(|(name, at)| (name.to_owned(), seen(at))).into()
    }

    #[test]
    fn each_machine_is_asked_once_and_answers_once() {
        let asked = Asked::new(Duration::from_millis(5));
        assert_eq!(asked.next("anvil").body.as_ref(), b"null");
        let only_report = ["watched".to_owned()];
        let id = asked
            .open(Question::default(), &fleet(), &only_report)
            .unwrap();
        assert_eq!(reply(&asked, &id, "anvil"), Value::Null);
        for (name, why) in [
            ("forge", "0.6.0"),
            ("gone", "silent"),
            ("watched", "only report"),
        ] {
            let error = reply(&asked, &id, name)["error"].to_string();
            assert!(error.contains(why), "{name}: {error}");
        }
        assert_eq!(asked.take("anvil", &sent(&id, "{}")).status, 404);
        assert_eq!(told(&asked, "anvil").id, id);
        assert_eq!(asked.next("anvil").body.as_ref(), b"null");
        assert_eq!(asked.take("anvil", &sent(&id, "[")).status, 400);
        assert_eq!(asked.take("forge", &sent(&id, "{}")).status, 404);
        assert_eq!(
            asked.take("anvil", &sent(&id, r#"{ "value": 7 }"#)).status,
            200
        );
        assert_eq!(reply(&asked, &id, "anvil")["value"], 7);
        assert_eq!(asked.take("anvil", &sent(&id, "{}")).status, 404);
    }

    #[test]
    fn a_question_does_not_wait_for_ever() {
        let asked = Asked::new(Duration::from_millis(5));
        asked.next("anvil");
        let id = asked.open(Question::default(), &fleet(), &[]).unwrap();
        std::thread::sleep(Duration::from_millis(1000));
        let error = reply(&asked, &id, "anvil")["error"].to_string();
        assert!(error.contains("in time"), "{error}");
        std::thread::sleep(Duration::from_millis(700));
        assert_eq!(asked.so_far(&id).status, 404);
    }

    #[test]
    fn only_the_newest_questions_are_kept() {
        let asked = Asked::new(Duration::from_secs(1));
        let open = || asked.open(Question::default(), &fleet(), &[]).unwrap();
        let first = open();
        let rest: Vec<_> = (0..MOST_OPEN).map(|_| open()).collect();
        assert_eq!(asked.so_far(&first).status, 404);
        assert_eq!(asked.so_far(&rest[0]).status, 200);
    }
}
