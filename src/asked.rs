use std::{path::Path, thread};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    agent::{Link, call},
    hub::REPORT_EVERY,
    log::log,
    machine::Sources,
    run::now,
    search::{self, OTHER, Said, search},
    settings::settings,
    web::{Send, Wait},
};

const DAY: u64 = 86400;
const MOST_FOUND: usize = 20;
const MOST_LINES: usize = 100;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchFor {
    pub words: Vec<String>,
    pub space: Option<String>,
    pub days: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LogFor {
    pub most: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Question {
    pub id: String,
    pub search: Option<SearchFor>,
    pub log: Option<LogFor>,
    pub inspect: Option<String>,
}

impl Question {
    pub fn is_empty(&self) -> bool {
        let is_blank = |search: &SearchFor| search.words.iter().all(|word| word.trim().is_empty());
        match (&self.inspect, &self.log, &self.search) {
            (Some(_), None, None) | (None, Some(_), None) => false,
            (None, None, Some(search)) => is_blank(search),
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reply {
    pub error: Option<String>,
    pub value: Value,
}

#[derive(Debug, Serialize)]
struct Session {
    agent: String,
    folder: String,
    session: String,
    resume: String,
    at: u64,
    matches: u64,
    shown: Vec<Said>,
}

pub fn keep_answering(sources: &Sources, link: &Link) {
    loop {
        match next(sources, link) {
            Ok(Some(question)) => {
                let (sources, link) = (sources.clone(), link.clone());
                thread::spawn(move || answer(&sources, &link, &question));
            }
            Ok(None) => {}
            Err(_) => thread::sleep(sources.poll * REPORT_EVERY as u32),
        }
    }
}

fn next(sources: &Sources, link: &Link) -> Result<Option<Question>, String> {
    let wait = Wait::Seconds(40);
    let answer = call(sources, link, "/api/asked", Send::Nothing, None, wait)?;
    serde_json::from_slice(&answer).map_err(|e| e.to_string())
}

fn answer(sources: &Sources, link: &Link, question: &Question) {
    if question.id.is_empty() || !question.id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return eprintln!("skep: the hub sent a question that cannot be read");
    }
    let reply = json!(reply(sources, question)).to_string();
    let to = format!("/api/asked?id={}", question.id);
    let sent = call(
        sources,
        link,
        &to,
        Send::Text(&reply),
        None,
        Wait::Seconds(20),
    );
    if let Err(error) = sent {
        eprintln!("skep: {}", String::from(error));
    }
}

fn reply(sources: &Sources, question: &Question) -> Reply {
    let value = match question {
        Question {
            inspect: Some(what),
            ..
        } => crate::inspect::inspect(sources, what),
        Question {
            search: Some(asked),
            ..
        } => look(sources, asked),
        Question {
            log: Some(asked), ..
        } => Ok(json!(log(
            sources,
            asked.most.unwrap_or(MOST_LINES).clamp(1, 2 * MOST_LINES)
        ))),
        _ => Err("this version of skep does not know the question".to_owned()),
    };
    match value {
        Ok(value) => Reply { error: None, value },
        Err(error) => Reply {
            error: Some(error),
            value: Value::Null,
        },
    }
}

fn look(sources: &Sources, asked: &SearchFor) -> Result<Value, String> {
    let rules = settings(sources)?.search;
    if !rules.share {
        return Err("it keeps its transcripts to itself, `share = true` under `[search]` in its config.toml opens them".to_owned());
    }
    let mut spaces: Vec<_> = rules.apart.into_keys().collect();
    if !spaces.is_empty() {
        spaces.push(OTHER.to_owned());
    }
    let question = search::Question {
        words: &asked.words,
        space: asked.space.as_deref(),
        folder: None,
        since: asked
            .days
            .map(|days| now().saturating_sub(days.saturating_mul(DAY))),
        most: MOST_FOUND,
    };
    let mut notes = Vec::new();
    let nowhere = Path::new("/");
    let answer = search(sources, nowhere, &question, &mut |note| {
        notes.push(note.to_owned())
    })?;
    let session = |found: search::Found| Session {
        resume: found.resume(),
        agent: found.agent,
        folder: found.folder,
        session: found.session,
        at: found.at,
        matches: found.matches,
        shown: found.shown,
    };
    let found: Vec<_> = answer.found.into_iter().map(session).collect();
    Ok(json!({ "spaces": spaces, "space": answer.space, "found": found, "notes": notes }))
}
