use std::{
    fs::{self, File},
    io::{BufRead, BufReader, ErrorKind, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use serde::Deserialize;
use serde_json::Value;

use crate::{
    machine::named,
    places::{Place, Places},
    secrets::hide,
};

const CLAUDE: &str = "Claude Code";
const CODEX: &str = "Codex";
const PLACES: [(&str, &str); 3] = [
    (CLAUDE, ".claude/projects"),
    (CODEX, ".codex/sessions"),
    (CODEX, ".codex/archived_sessions"),
];
const NOT_SAID: [&str; 9] = [
    "system-reminder",
    "task-notification",
    "local-command-stdout",
    "local-command-caveat",
    "command-name",
    "command-message",
    "environment_context",
    "INSTRUCTIONS",
    "user_instructions",
];
const MOST_COMMAND: usize = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    pub path: PathBuf,
    pub agent: &'static str,
    pub size: u64,
    pub changed: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    pub folder: Option<String>,
    pub session: Option<String>,
    pub messages: Vec<Message>,
    pub read_to: u64,
    pub place: Place,
    pub is_unsure: bool,
    said_in: Option<String>,
}

impl Part {
    fn move_to(&mut self, folder: Option<String>, remote: Option<&str>, places: &Places) {
        if folder.is_some() && (folder != self.said_in || remote.is_some()) {
            self.place = places.judge(folder.as_deref(), remote);
            self.said_in = folder;
        }
    }

    fn add(&mut self, message: Message) {
        match self.place {
            Place::Searched => self.messages.push(message),
            Place::LeftOut => {}
            Place::Unknown => self.is_unsure = true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub at: u64,
    pub who: Who,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    User,
    Agent,
    Command,
}

impl Who {
    pub fn name(self) -> &'static str {
        match self {
            Self::User => "you",
            Self::Agent => "agent",
            Self::Command => "command",
        }
    }
}

pub fn find(home: &Path) -> Result<Vec<Transcript>, String> {
    let mut found = Vec::new();
    for (agent, place) in PLACES {
        let mut folders = vec![home.join(place)];
        while let Some(folder) = folders.pop() {
            let entries = match fs::read_dir(&folder) {
                Ok(entries) => entries,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(named(&folder, error)),
            };
            for entry in entries {
                let entry = entry.map_err(|e| named(&folder, e))?;
                let path = entry.path();
                let Ok(known) = entry.metadata() else {
                    continue;
                };
                if known.is_dir() {
                    folders.push(path);
                } else if known.is_file() && path.extension().is_some_and(|kind| kind == "jsonl") {
                    let changed = known.modified().ok();
                    let changed = changed.and_then(|at| at.duration_since(UNIX_EPOCH).ok());
                    found.push(Transcript {
                        path,
                        agent,
                        size: known.len(),
                        changed: changed.unwrap_or_default().as_secs(),
                    });
                }
            }
        }
    }
    Ok(found)
}

pub fn read(
    transcript: &Transcript,
    from: u64,
    place: Place,
    places: &Places,
) -> Result<Part, String> {
    let path = &transcript.path;
    let mut file = File::open(path).map_err(|e| named(path, e))?;
    file.seek(SeekFrom::Start(from))
        .map_err(|e| named(path, e))?;
    let mut file = BufReader::with_capacity(1 << 20, file);
    let mut part = Part {
        read_to: from,
        place,
        ..Part::default()
    };
    let mut line = Vec::new();
    loop {
        line.clear();
        let size = file
            .read_until(b'\n', &mut line)
            .map_err(|e| named(path, e))?;
        if line.last() != Some(&b'\n') {
            return Ok(part);
        }
        part.read_to += size as u64;
        if transcript.agent == CLAUDE {
            read_claude(&line, &mut part, places);
        } else {
            read_codex(&line, &mut part, places);
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeLine {
    #[serde(rename = "type")]
    kind: String,
    cwd: Option<String>,
    session_id: Option<String>,
    timestamp: Option<String>,
    #[serde(default)]
    is_meta: bool,
    #[serde(default)]
    is_compact_summary: bool,
    message: Option<ClaudeMessage>,
}

#[derive(Deserialize)]
struct ClaudeMessage {
    content: Option<Content>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Content {
    Text(String),
    Blocks(Vec<Block>),
}

#[derive(Deserialize)]
struct Block {
    #[serde(rename = "type", default)]
    kind: String,
    text: Option<String>,
    input: Option<Value>,
}

fn read_claude(line: &[u8], part: &mut Part, places: &Places) {
    let is_said = has(line, br#""type":"user""#) || has(line, br#""type":"assistant""#);
    if !is_said {
        return;
    }
    let Ok(line) = serde_json::from_slice::<ClaudeLine>(line) else {
        return;
    };
    let who = match line.kind.as_str() {
        "user" => Who::User,
        "assistant" => Who::Agent,
        _ => return,
    };
    part.folder = part.folder.take().or_else(|| line.cwd.clone());
    part.move_to(line.cwd, None, places);
    part.session = part.session.take().or(line.session_id);
    if line.is_meta || line.is_compact_summary {
        return;
    }
    let at = line.timestamp.as_deref().and_then(seconds).unwrap_or(0);
    match line.message.and_then(|message| message.content) {
        Some(Content::Text(text)) => say(part, at, who, &text),
        Some(Content::Blocks(blocks)) => {
            for block in blocks {
                match (block.kind.as_str(), &block.text, &block.input) {
                    ("text", Some(text), _) => say(part, at, who, text),
                    ("tool_use", _, Some(input)) => run(part, at, input),
                    _ => {}
                }
            }
        }
        None => {}
    }
}

#[derive(Deserialize)]
struct CodexLine {
    timestamp: Option<String>,
    payload: Option<CodexPayload>,
}

#[derive(Deserialize)]
struct CodexPayload {
    #[serde(rename = "type", default)]
    kind: String,
    role: Option<String>,
    content: Option<Vec<Block>>,
    arguments: Option<String>,
    input: Option<Value>,
    cwd: Option<String>,
    id: Option<String>,
    git: Option<CodexGit>,
}

#[derive(Deserialize)]
struct CodexGit {
    repository_url: Option<String>,
}

fn read_codex(line: &[u8], part: &mut Part, places: &Places) {
    let is_start = has(line, br#""type":"session_meta""#);
    let is_turn = has(line, br#""type":"turn_context""#);
    let is_said = has(line, br#""type":"message""#)
        || has(line, br#""type":"function_call""#)
        || has(line, br#""type":"custom_tool_call""#);
    if !is_start && !is_turn && (!is_said || !has(line, br#""type":"response_item""#)) {
        return;
    }
    let Ok(CodexLine {
        timestamp,
        payload: Some(payload),
    }) = serde_json::from_slice(line)
    else {
        return;
    };
    if is_start {
        part.folder = part.folder.take().or_else(|| payload.cwd.clone());
        part.session = part.session.take().or(payload.id);
    }
    if is_start || is_turn {
        let remote = payload.git.and_then(|git| git.repository_url);
        return part.move_to(payload.cwd, remote.as_deref(), places);
    }
    let at = timestamp.as_deref().and_then(seconds).unwrap_or(0);
    let who = match (payload.kind.as_str(), payload.role.as_deref()) {
        ("message", Some("user")) => Who::User,
        ("message", Some("assistant")) => Who::Agent,
        ("function_call", _) => {
            let words = payload.arguments.unwrap_or_default();
            let words = serde_json::from_str(&words).unwrap_or(Value::String(words));
            return run(part, at, &words);
        }
        ("custom_tool_call", _) => return run(part, at, &payload.input.unwrap_or_default()),
        _ => return,
    };
    for block in payload.content.unwrap_or_default() {
        say(part, at, who, &block.text.unwrap_or_default());
    }
}

fn has(line: &[u8], wanted: &[u8]) -> bool {
    memchr::memmem::find(line, wanted).is_some()
}

fn say(part: &mut Part, at: u64, who: Who, text: &str) {
    let mut text = text.to_owned();
    for tag in NOT_SAID {
        let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
        while let Some(start) = text.find(&open) {
            let end = text[start..].find(&close);
            let end = end.map_or(text.len(), |end| start + end + close.len());
            text.replace_range(start..end, "");
        }
    }
    let text = text.trim();
    if !text.is_empty() {
        part.add(Message {
            at,
            who,
            text: hide(text).into_owned(),
        });
    }
}

fn run(part: &mut Part, at: u64, input: &Value) {
    let field = |name: &str| input.get(name).filter(|value| !value.is_null());
    let command = ["command", "cmd", "code"]
        .iter()
        .find_map(|name| field(name));
    let command = match command.or(input.is_string().then_some(input)) {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(words)) => {
            let words = words.iter().filter_map(Value::as_str);
            words.collect::<Vec<_>>().join(" ")
        }
        _ => return,
    };
    let about = field("description").and_then(Value::as_str);
    let text = about.map_or(command.clone(), |about| format!("{about}\n{command}"));
    let hidden = hide(&text);
    let text: String = hidden.chars().take(MOST_COMMAND).collect();
    if !text.trim().is_empty() {
        let who = Who::Command;
        part.add(Message { at, who, text });
    }
}

fn seconds(text: &str) -> Option<u64> {
    let number = |from: usize, to: usize| text.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
    u64::try_from(days * 86400 + hour * 3600 + minute * 60 + second).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_read_as_seconds() {
        assert_eq!(seconds("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(seconds("2024-02-29T12:30:05.123Z"), Some(1_709_209_805));
        assert_eq!(seconds("2026-12-25T00:00:00.000Z"), Some(1_798_156_800));
        assert_eq!(seconds("yesterday"), None);
    }

    #[test]
    fn only_what_was_said_is_kept() {
        let mut part = Part::default();
        let text = "a <system-reminder>b</system-reminder>c<system-reminder>d";
        say(&mut part, 1, Who::User, text);
        say(
            &mut part,
            1,
            Who::User,
            "<command-name>/clear</command-name>",
        );
        let said: Vec<_> = part.messages.iter().map(|m| m.text.as_str()).collect();
        assert_eq!(said, ["a c"]);
    }
}
