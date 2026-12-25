use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, BufRead, BufReader, ErrorKind},
    path::Path,
};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{
    hub::auth::hex,
    machine::{Sources, named},
    secrets::{hide, names_a_secret},
};

struct Agent {
    name: &'static str,
    folder: &'static str,
    texts: &'static [&'static str],
    settings: &'static [(&'static str, Option<&'static str>)],
    folders: &'static [&'static str],
}

const SHARED: &str = ".agents";
const AGENTS: [Agent; 6] = [
    Agent {
        name: "Shared",
        folder: SHARED,
        texts: &["AGENTS.md"],
        settings: &[],
        folders: &["skills"],
    },
    Agent {
        name: "Claude Code",
        folder: ".claude",
        texts: &["CLAUDE.md"],
        settings: &[
            ("settings.json", None),
            ("../.claude.json", Some("mcpServers")),
        ],
        folders: &["skills", "agents", "commands", "hooks", "output-styles"],
    },
    Agent {
        name: "Codex",
        folder: ".codex",
        texts: &["AGENTS.md"],
        settings: &[("config.toml", None), ("hooks.json", None)],
        folders: &["skills", "prompts", "rules"],
    },
    Agent {
        name: "OpenCode",
        folder: ".config/opencode",
        texts: &["AGENTS.md"],
        settings: &[("opencode.json", None), ("opencode.jsonc", None)],
        folders: &["skills", "agents", "commands", "plugins"],
    },
    Agent {
        name: "Gemini",
        folder: ".gemini",
        texts: &["GEMINI.md"],
        settings: &[("settings.json", None)],
        folders: &["skills", "commands"],
    },
    Agent {
        name: "Pi",
        folder: ".pi/agent",
        texts: &["AGENTS.md"],
        settings: &[("settings.json", None)],
        folders: &["skills", "extensions", "prompts"],
    },
];
const OF_ONE_MACHINE: [&str; 3] = ["projects", "notice", "tui"];
const NOT_WRITTEN_BY_HAND: [&str; 5] =
    ["node_modules", ".git", "target", "__pycache__", ".DS_Store"];
const MOST_FILES: usize = 5000;
const MOST_TEXT: usize = 256 << 10;
const MOST_SHOWN: usize = 100;
const LINKS_TO: &str = "links to";

pub type Setup = BTreeMap<String, BTreeMap<String, Item>>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn read(sources: &Sources) -> Result<Setup, String> {
    let home = sources.home.as_ref().ok_or("HOME is not set")?;
    let home = fs::canonicalize(home).map_err(|e| named(home, e))?;
    let mut setup = Setup::new();
    for agent in &AGENTS {
        let folder = home.join(agent.folder);
        if !folder.is_dir() {
            continue;
        }
        let mut items = BTreeMap::new();
        for name in agent.texts {
            keep(&mut items, name, text(&home, &folder.join(name)));
        }
        for (name, key) in agent.settings {
            let shown = name.trim_start_matches("../");
            keep(&mut items, shown, settings(&home, &folder.join(name), *key));
        }
        for kind in agent.folders {
            read_folder(&home, &folder.join(kind), kind, &mut items);
        }
        if !items.is_empty() {
            setup.insert(agent.name.to_owned(), items);
        }
    }
    Ok(setup)
}

fn keep(items: &mut BTreeMap<String, Item>, name: &str, read: Result<Option<Item>, String>) {
    let item = read.unwrap_or_else(|error| {
        Some(Item {
            error: Some(error),
            ..Item::default()
        })
    });
    if let Some(item) = item {
        items.insert(name.to_owned(), item);
    }
}

fn load(home: &Path, path: &Path) -> Result<Option<String>, String> {
    match fs::read(path) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            Ok(Some(text.replace(&*home.to_string_lossy(), "~")))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(named(path, error)),
    }
}

fn digest(bytes: impl AsRef<[u8]>) -> String {
    shown_as(Sha256::new_with_prefix(bytes))
}

fn digest_of(path: &Path) -> io::Result<String> {
    let mut file = BufReader::new(File::open(path)?);
    let mut read = Sha256::new();
    loop {
        let bytes = file.fill_buf()?;
        if bytes.is_empty() {
            return Ok(shown_as(read));
        }
        read.update(bytes);
        let size = bytes.len();
        file.consume(size);
    }
}

fn shown_as(read: Sha256) -> String {
    format!("content #{}", hex(&read.finalize()[..4]))
}

fn text(home: &Path, path: &Path) -> Result<Option<Item>, String> {
    let Some(text) = load(home, path)? else {
        return Ok(None);
    };
    let mut shown = hide(&text).into_owned();
    if shown.len() > MOST_TEXT {
        let end = (0..=MOST_TEXT).rev().find(|at| shown.is_char_boundary(*at));
        shown.truncate(end.unwrap_or_default());
    }
    Ok(Some(Item {
        parts: [("text".to_owned(), digest(&text))].into(),
        text: Some(shown),
        ..Item::default()
    }))
}

fn settings(home: &Path, path: &Path, key: Option<&str>) -> Result<Option<Item>, String> {
    let Some(text) = load(home, path)? else {
        return Ok(None);
    };
    let is_toml = path.extension().is_some_and(|kind| kind == "toml");
    let value: Option<Value> = if is_toml {
        toml::from_str(&text).ok()
    } else {
        serde_json::from_str(&text).ok()
    };
    let mut parts = BTreeMap::new();
    match (value, key) {
        (Some(mut value), Some(key)) => {
            let value = value.get_mut(key).map(Value::take).unwrap_or_default();
            if value.is_null() {
                return Ok(None);
            }
            flatten(key, &value, false, &mut parts);
        }
        (Some(value), None) => flatten("", &value, false, &mut parts),
        (None, _) => {
            parts.insert("text".to_owned(), digest(&text));
        }
    }
    Ok(Some(Item {
        parts,
        ..Item::default()
    }))
}

fn flatten(name: &str, value: &Value, is_secret: bool, parts: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(fields) => {
            for (key, value) in fields {
                if name.is_empty() && OF_ONE_MACHINE.contains(&key.as_str()) {
                    continue;
                }
                let is_secret = is_secret
                    || names_a_secret(key)
                    || ["env", "headers", "http_headers"].contains(&key.as_str());
                let key = hide(key);
                let name = if name.is_empty() {
                    key.into_owned()
                } else {
                    format!("{name}.{key}")
                };
                flatten(&name, value, is_secret, parts);
            }
        }
        Value::Array(values) if values.iter().any(|value| !value.is_string()) => {
            for (at, value) in values.iter().enumerate() {
                flatten(&format!("{name}[{at}]"), value, is_secret, parts);
            }
        }
        Value::Array(values) => {
            let mut after_a_name = false;
            for value in values {
                let is_secret = is_secret || after_a_name;
                parts.insert(format!("{name}: {}", shown(value, is_secret)), "yes".into());
                after_a_name = value.as_str().is_some_and(names_a_secret);
            }
        }
        value => {
            parts.insert(name.to_owned(), shown(value, is_secret));
        }
    }
}

fn shown(value: &Value, is_secret: bool) -> String {
    let Value::String(text) = value else {
        return value.to_string();
    };
    let is_plain = !is_secret && text.len() <= MOST_SHOWN && hide(text) == *text;
    if is_plain {
        text.replace(char::is_control, " ")
    } else {
        digest(text).replace("content", "hidden")
    }
}

fn read_folder(home: &Path, folder: &Path, kind: &str, items: &mut BTreeMap<String, Item>) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries.flatten(),
        Err(error) if error.kind() == ErrorKind::NotFound => return,
        Err(error) => return keep(items, kind, Err(named(folder, error))),
    };
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if NOT_WRITTEN_BY_HAND.contains(&name.as_str()) || name.starts_with('.') {
            continue;
        }
        let item = entry_parts(home, &entry.path()).map(|parts| {
            Some(Item {
                parts,
                ..Item::default()
            })
        });
        keep(items, &format!("{kind}/{name}"), item);
    }
}

fn entry_parts(home: &Path, path: &Path) -> Result<BTreeMap<String, String>, String> {
    let shared = home.join(SHARED);
    let real = fs::canonicalize(path).map_err(|e| named(path, e))?;
    if path.is_symlink() && real.starts_with(&shared) {
        let to = real.strip_prefix(home).unwrap_or(&real);
        return Ok([(LINKS_TO.to_owned(), format!("~/{}", to.display()))].into());
    }
    let mut parts = BTreeMap::new();
    let mut left = vec![(real, String::new())];
    while let Some((path, name)) = left.pop() {
        if !path.is_dir() {
            let content = digest_of(&path).map_err(|e| named(&path, e))?;
            let name = if name.is_empty() { "file" } else { &name };
            parts.insert(name.to_owned(), content);
            if parts.len() > MOST_FILES {
                return Err(format!("more than {MOST_FILES} files"));
            }
            continue;
        }
        for entry in fs::read_dir(&path).map_err(|e| named(&path, e))? {
            let entry = entry.map_err(|e| named(&path, e))?;
            let own = entry.file_name().to_string_lossy().into_owned();
            let is_link = entry.file_type().is_ok_and(|kind| kind.is_symlink());
            if is_link || NOT_WRITTEN_BY_HAND.contains(&own.as_str()) {
                continue;
            }
            let name = Path::new(&name).join(own).display().to_string();
            left.push((entry.path(), name));
        }
    }
    Ok(parts)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Difference {
    pub agent: String,
    pub item: String,
    pub what: What,
    pub parts: Vec<Part>,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum What {
    Missing,
    Extra,
    Differs,
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub wanted: Option<String>,
    pub found: Option<String>,
}

pub fn compare(wanted: &Setup, found: &Setup) -> Vec<Difference> {
    let agents: BTreeSet<_> = wanted.keys().chain(found.keys()).collect();
    let mut differences = Vec::new();
    for agent in agents {
        let difference = |item: &str, what| Difference {
            agent: agent.clone(),
            item: item.to_owned(),
            what,
            parts: Vec::new(),
            lines: Vec::new(),
        };
        let (Some(wanted), Some(found)) = (wanted.get(agent), found.get(agent)) else {
            let what = if wanted.contains_key(agent) {
                What::Missing
            } else {
                What::Extra
            };
            differences.push(difference("", what));
            continue;
        };
        let items: BTreeSet<_> = wanted.keys().chain(found.keys()).collect();
        for item in items {
            match (wanted.get(item), found.get(item)) {
                (_, None) => differences.push(difference(item, What::Missing)),
                (None, _) => differences.push(difference(item, What::Extra)),
                (Some(wanted), Some(found)) => {
                    let error = found.error.as_ref().or(wanted.error.as_ref());
                    if let Some(error) = error {
                        differences.push(Difference {
                            lines: vec![error.clone()],
                            ..difference(item, What::Unreadable)
                        });
                    } else if wanted != found {
                        differences.push(Difference {
                            parts: parts(wanted, found),
                            lines: lines(wanted, found),
                            ..difference(item, What::Differs)
                        });
                    }
                }
            }
        }
    }
    differences
}

fn parts(wanted: &Item, found: &Item) -> Vec<Part> {
    if wanted.text.is_some() && found.text.is_some() {
        return Vec::new();
    }
    let names: BTreeSet<_> = wanted.parts.keys().chain(found.parts.keys()).collect();
    let parts = names.into_iter().map(|name| Part {
        name: name.clone(),
        wanted: wanted.parts.get(name).cloned(),
        found: found.parts.get(name).cloned(),
    });
    parts.filter(|part| part.wanted != part.found).collect()
}

fn lines(wanted: &Item, found: &Item) -> Vec<String> {
    let (Some(wanted), Some(found)) = (&wanted.text, &found.text) else {
        return Vec::new();
    };
    let lines = changed_lines(
        &wanted.lines().collect::<Vec<_>>(),
        &found.lines().collect::<Vec<_>>(),
    );
    if lines.is_empty() {
        return vec!["only in a hidden secret, blank space or past what is compared".into()];
    }
    lines
}

const MOST_COMPARED: usize = 4_000_000;

fn changed_lines(wanted: &[&str], found: &[&str]) -> Vec<String> {
    let same = |(a, b): &(&&str, &&str)| a == b;
    let start = wanted.iter().zip(found).take_while(same).count();
    let (wanted, found) = (&wanted[start..], &found[start..]);
    let backwards = wanted.iter().rev().zip(found.iter().rev());
    let end = backwards.take_while(same).count();
    let (wanted, found) = (&wanted[..wanted.len() - end], &found[..found.len() - end]);

    if wanted.len().saturating_mul(found.len()) > MOST_COMPARED {
        let (there, here) = (wanted.len(), found.len());
        return vec![format!(
            "{there} lines there and {here} here are too many to compare"
        )];
    }
    let width = found.len() + 1;
    let mut common = vec![0u32; (wanted.len() + 1) * width];
    for a in (0..wanted.len()).rev() {
        for b in (0..found.len()).rev() {
            common[a * width + b] = if wanted[a] == found[b] {
                common[(a + 1) * width + b + 1] + 1
            } else {
                common[(a + 1) * width + b].max(common[a * width + b + 1])
            };
        }
    }
    let (mut a, mut b) = (0, 0);
    let mut lines = Vec::new();
    while a < wanted.len() || b < found.len() {
        let can_drop = a < wanted.len();
        let can_add = b < found.len();
        if can_drop && can_add && wanted[a] == found[b] {
            (a, b) = (a + 1, b + 1);
        } else if can_drop && (!can_add || common[(a + 1) * width + b] >= common[a * width + b + 1])
        {
            lines.push(format!("- {}", wanted[a]));
            a += 1;
        } else {
            lines.push(format!("+ {}", found[b]));
            b += 1;
        }
    }
    lines
}

pub fn describe(differences: &[Difference], with_lines: bool) -> String {
    let mut text = Vec::new();
    let mut agent = "";
    for difference in differences {
        if difference.agent != agent {
            agent = &difference.agent;
            text.push(agent.to_owned());
        }
        let what = match (difference.what, difference.item.is_empty()) {
            (What::Missing, true) => "is not set up here",
            (What::Extra, true) => "is only set up here",
            (What::Missing, false) => "is missing here",
            (What::Extra, false) => "is only here",
            (What::Differs, _) => "differs",
            (What::Unreadable, _) => "cannot be read",
        };
        text.push(match difference.item.as_str() {
            "" => format!("  {what}"),
            item => format!("  {item} {what}"),
        });
        if with_lines {
            for Part {
                name,
                wanted,
                found,
            } in &difference.parts
            {
                let side = |value: &Option<String>| value.clone().unwrap_or("nothing".into());
                text.push(format!(
                    "      {name}: {} here, {} there",
                    side(found),
                    side(wanted)
                ));
            }
            text.extend(difference.lines.iter().map(|line| format!("      {line}")));
        }
    }
    text.join("\n")
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub baseline: Option<String>,
    pub machines: BTreeMap<String, Read>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Read {
    pub at: u64,
    pub setup: Setup,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Compared {
    pub baseline: Option<String>,
    pub baseline_at: Option<u64>,
    #[serde(default)]
    pub baseline_agents: Vec<String>,
    pub machines: BTreeMap<String, Differences>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Differences {
    pub at: u64,
    #[serde(default)]
    pub agents: Vec<String>,
    pub differences: Vec<Difference>,
}

impl Kept {
    pub fn keep_only(&mut self, known: &[String]) {
        self.machines.retain(|name, _| known.contains(name));
        self.baseline = self.baseline.take().filter(|name| known.contains(name));
    }

    pub fn compared(&self) -> Compared {
        let agents = |read: &Read| read.setup.keys().cloned().collect::<Vec<_>>();
        let baseline = self.baseline.as_ref();
        let wanted = baseline.and_then(|name| self.machines.get(name));
        let machines = self.machines.iter();
        let others = machines.filter(|(name, _)| Some(*name) != baseline);
        let compared = others.map(|(name, read)| {
            let differences = Differences {
                at: read.at,
                agents: agents(read),
                differences: wanted
                    .map(|wanted| compare(&wanted.setup, &read.setup))
                    .unwrap_or_default(),
            };
            (name.clone(), differences)
        });
        Compared {
            baseline: baseline.cloned(),
            baseline_at: wanted.map(|wanted| wanted.at),
            baseline_agents: wanted.map(agents).unwrap_or_default(),
            machines: compared.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lines_that_changed_are_listed() {
        let wanted = ["a", "b", "c", "d", "e"];
        let found = ["a", "c", "x", "d", "e", "f"];
        assert_eq!(changed_lines(&wanted, &found), ["- b", "+ x", "+ f"]);
        assert_eq!(changed_lines(&wanted, &wanted), [""; 0]);
        assert_eq!(changed_lines(&[], &["a"]), ["+ a"]);
    }

    #[test]
    fn a_setting_that_may_be_secret_is_only_compared() {
        let settings = serde_json::json!({
            "model": "opus",
            "env": { "REGION": "eu" },
            "projects": { "/home/me/app": 1 },
            "apiKeyHelper": "print-it",
            "allow": ["Bash(ls)", "x".repeat(200)],
            "args": ["--api-key", "hunter", "--port", "80"],
            "servers": [{ "url": "https://example.com", "port": 80 }],
        });
        let mut parts = BTreeMap::new();
        flatten("", &settings, false, &mut parts);
        let text = format!("{parts:?}");
        assert_eq!(parts["model"], "opus");
        assert_eq!(parts["allow: Bash(ls)"], "yes");
        assert_eq!(parts["servers[0].port"], "80");
        assert!(parts.contains_key("args: 80") && !text.contains("hunter"));
        assert!(parts["env.REGION"].starts_with("hidden #"), "{text}");
        assert!(parts["apiKeyHelper"].starts_with("hidden #"), "{text}");
        assert!(!text.contains("xxx") && !text.contains("/home/me"));
    }
}
