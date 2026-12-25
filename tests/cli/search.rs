use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
};

use clap::Parser;
use serde_json::{Value, json};
use skep::{
    cli::{Cli, run},
    run::now,
};

use crate::{Host, one_card};

struct Talks(Host);

impl Talks {
    fn new() -> Self {
        let talks = Self(one_card());
        talks.claude("one", "/work/app", &[
            ("user", json!("Why does the parser drop the last row?")),
            ("assistant", json!([
                { "type": "thinking", "thinking": "walrus" },
                { "type": "text", "text": "The parser stops at a blank row." },
                { "type": "tool_use", "input": { "command": "cargo test parser", "description": "Run it" } },
            ])),
            ("user", json!([{ "type": "tool_result", "content": "walrus" }])),
            ("user", json!("<system-reminder>walrus</system-reminder>")),
            ("summary", json!([{ "type": "user", "text": "walrus" }])),
            ("user", Value::Null),
        ]);
        talks.codex(
            "two",
            "/home/me/garden",
            "Plan the garden, then fix its parser",
        );
        talks
    }

    fn path(&self, name: &str) -> PathBuf {
        let path = self.0.path().join("home").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        path
    }

    fn claude(&self, session: &str, folder: &str, said: &[(&str, Value)]) {
        let path = self.path(&format!(".claude/projects/{session}/{session}.jsonl"));
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        for (who, content) in said {
            let line = json!({
                "type": who, "cwd": folder, "sessionId": session,
                "timestamp": "2026-12-20T10:00:00.000Z", "message": { "content": content },
            });
            writeln!(file, "{line}").unwrap();
        }
    }

    fn codex(&self, session: &str, folder: &str, said: &str) {
        let line = |payload: Value| {
            let kind = match payload["id"] {
                Value::Null => "response_item",
                _ => "session_meta",
            };
            json!({ "timestamp": "2026-12-21T10:00:00Z", "type": kind, "payload": payload })
        };
        let message = |role: &str, text: &str| {
            line(json!({ "type": "message", "role": role, "content": [{ "text": text }] }))
        };
        let called = |words: &str| line(json!({ "type": "function_call", "arguments": words }));
        let lines = [
            line(json!({ "id": session, "cwd": folder })),
            message("user", said),
            message("developer", "walrus"),
            message("assistant", "Roses first."),
            called(r#"{"command":["rg","tulips"]}"#),
            called(r#"{"path":"walrus"}"#),
            called(r#"{"command":" "}"#),
            line(json!({ "type": "custom_tool_call", "input": "ls beds" })),
            line(json!([{ "type": "message", "text": "walrus" }])),
            json!({ "type": "event_msg", "payload": { "type": "message", "text": "walrus" } }),
        ];
        let text = lines.map(|line| format!("{line}\n")).concat();
        let path = self.path(&format!(".codex/sessions/2026/12/{session}.jsonl"));
        fs::write(path, text).unwrap();
    }

    fn search(&self, args: &[&str]) -> Result<(String, u8), String> {
        let answer = self.0.skep(&[&["search"], args].concat());
        answer.map(|answer| (answer.text, answer.code))
    }

    fn sessions(&self, args: &[&str]) -> Vec<String> {
        let (text, _) = self.search(&[args, &["--json"]].concat()).unwrap();
        let answer: Value = serde_json::from_str(&text).unwrap();
        let found = answer["found"].as_array().unwrap().iter();
        found
            .map(|one| one["session"].as_str().unwrap().to_owned())
            .collect()
    }
}

#[test]
fn what_was_said_is_found_in_every_agent() {
    let talks = Talks::new();
    assert_eq!(talks.sessions(&["parser"]), ["two", "one"], "newest first");
    assert_eq!(talks.sessions(&["parser", "--most", "1"]), ["two"]);
    assert_eq!(talks.sessions(&["parser", "row"]), ["one"]);
    assert_eq!(talks.sessions(&["last row"]), ["one"]);
    assert_eq!(talks.sessions(&["tulips"]), ["two"]);
    assert_eq!(talks.sessions(&["beds"]), ["two"]);
    assert_eq!(talks.sessions(&["roses"]), ["two"]);
    assert_eq!(talks.sessions(&["row\" OR \"tulips"]), Vec::<String>::new());
    let (text, code) = talks.search(&["walrus"]).unwrap();
    assert_eq!((text.as_str(), code), ("nothing was found", 1));

    let (text, code) = talks.search(&["parser"]).unwrap();
    assert_eq!(code, 0);
    for line in [
        "Claude Code in /work/app, 3 matches",
        "  agent: The [parser] stops at a blank row.",
        "  claude --resume one",
        "Codex in /home/me/garden, 1 match",
        "  codex resume two",
    ] {
        assert!(text.contains(line), "{line} in {text}");
    }
}

#[test]
fn only_what_is_new_is_read_again() {
    let talks = Talks::new();
    assert_eq!(talks.sessions(&["parser"]).len(), 2);
    let path = talks.path(".claude/projects/one/one.jsonl");
    talks.claude("one", "/work/app", &[("user", json!("Now add a heron."))]);
    let whole = fs::read_to_string(&path).unwrap();
    let half = format!("{whole}{}", &whole.lines().last().unwrap()[..40]);
    fs::write(&path, half).unwrap();
    assert_eq!(talks.sessions(&["heron"]), ["one"]);
    let more = whole.lines().last().unwrap().replace("heron", "stork");
    fs::write(&path, format!("{whole}{more}\n")).unwrap();
    assert_eq!(talks.sessions(&["stork"]), ["one"], "its end arrived later");
    let (text, _) = talks.search(&["parser"]).unwrap();
    assert!(text.contains("3 matches"), "{text}");

    fs::write(&path, format!("{more}\n")).unwrap();
    assert_eq!(talks.sessions(&["parser"]), ["two"], "written anew");
    assert_eq!(talks.sessions(&["stork"]), ["one"]);
    fs::remove_file(&path).unwrap();
    assert_eq!(talks.sessions(&["stork"]), Vec::<String>::new());
}

#[test]
fn projects_kept_apart_are_searched_apart() {
    let talks = Talks::new();
    let settings = talks.0.path().join("config.toml");
    let apart = "[search.apart]\nwork = [\"/work\", \"/trees/work-*\"]\nhome = [\"~/own\"]\n";
    fs::write(settings, apart).unwrap();
    talks.claude(
        "moved",
        "/trees/work-app",
        &[("user", json!("parser of the client"))],
    );
    let second = talks.path(".claude/projects/moved/agent.jsonl");
    let line = json!({
        "type": "user", "cwd": "/elsewhere", "sessionId": "moved",
        "timestamp": "2026-12-22T10:00:00Z", "message": { "content": "parser of mine" },
    });
    fs::write(second, format!("{line}\n")).unwrap();

    let (text, _) = talks.search(&["parser"]).unwrap();
    assert!(
        text.starts_with("only projects that are not kept apart\n"),
        "{text}"
    );
    assert!(text.contains("[parser] of mine"), "{text}");
    assert!(
        !text.contains("client") && !text.contains("/work"),
        "{text}"
    );
    let (text, _) = talks.search(&["parser", "--in", "work"]).unwrap();
    assert!(text.starts_with("only work projects\n"), "{text}");
    assert!(
        text.contains("of the client") && !text.contains("of mine"),
        "{text}"
    );
    let own = talks.path("own/app").display().to_string();
    let nothing = talks.search(&["parser", "--in", "home"]).unwrap();
    assert_eq!(nothing, ("nothing was found in home projects".into(), 1));
    talks.claude("mine", &own, &[("user", json!("a parser"))]);
    let (text, _) = talks.search(&["parser", "--in", "home"]).unwrap();
    assert!(
        text.contains("Claude Code in ~/own/app, 1 match\n"),
        "{text}"
    );
    let error = talks.search(&["parser", "--in", "play"]).unwrap_err();
    assert_eq!(error, "no projects are kept apart as `play`");
}

#[test]
fn a_search_is_narrowed_to_a_folder_or_a_while() {
    let talks = Talks::new();
    let own = talks.0.path().join("own");
    fs::create_dir(&own).unwrap();
    let own = own.to_str().unwrap();
    talks.claude(
        "mine",
        &format!("{own}/app"),
        &[("user", json!("a parser"))],
    );
    assert_eq!(talks.sessions(&["parser", "--folder", own]), ["mine"]);
    assert!(talks.search(&["parser", "--folder", "/not/there"]).is_err());

    let between = 1797811200;
    let since = format!("{}s", now() - between);
    assert_eq!(talks.sessions(&["parser", "--since", &since]), ["two"]);
}

#[test]
fn secrets_are_hidden_before_they_are_kept() {
    let talks = Talks::new();
    let key = format!("sk-ant-{}", "a1B2".repeat(8));
    let command =
        json!([{ "type": "tool_use", "input": { "command": format!("PASSWORD={key} deploy") } }]);
    let said = json!(format!("use {key} for the gate"));
    talks.claude("three", "/work", &[("user", said), ("assistant", command)]);
    let (text, _) = talks.search(&["gate"]).unwrap();
    assert!(text.contains("use [hidden] for the [gate]"), "{text}");
    assert_eq!(talks.sessions(&["deploy"]), ["three"]);
    let folder = talks.0.path().join("state/skep/search");
    let mode = fs::metadata(&folder).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    for entry in fs::read_dir(folder).unwrap() {
        let kept = fs::read(entry.unwrap().path()).unwrap();
        let kept = String::from_utf8_lossy(&kept).to_lowercase();
        assert!(!kept.contains("a1b2a1b2"));
    }
}

#[test]
fn only_a_long_wait_is_announced() {
    let talks = Talks::new();
    let line = json!({
        "type": "user", "cwd": "~", "sessionId": "many", "isMeta": true,
        "message": { "content": "walrus" },
    });
    for at in 0..250 {
        let path = talks.path(&format!(".claude/projects/many/{at}.jsonl"));
        fs::write(path, format!("{line}\n")).unwrap();
    }
    let closed = talks.path(".claude/projects/many/closed.jsonl");
    fs::write(&closed, "").unwrap();
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o0)).unwrap();
    let is_closed = fs::read(&closed).is_err();
    let cli = Cli::try_parse_from(["skep", "search", "walrus"]).unwrap();
    let ask = || {
        let mut told = Vec::new();
        run(&cli, &talks.0.sources(), &mut |text| {
            told.push(text.to_owned())
        })
        .map_err(|failure| failure.text)
        .unwrap();
        told
    };
    let told = ask();
    assert!(told[0].starts_with("reading 253 transcripts"), "{told:?}");
    assert_eq!(told.len() == 2, is_closed);
    assert!(told.iter().skip(1).all(|text| text.contains("left out ")));
    assert_eq!(ask().len(), usize::from(is_closed), "it is tried again");
}

#[test]
fn what_cannot_be_read_is_told() {
    let talks = Talks::new();
    let index = talks.0.path().join("state/skep/search/index.db");
    fs::create_dir_all(index.parent().unwrap()).unwrap();
    fs::write(&index, "not an index".repeat(500)).unwrap();
    assert_eq!(talks.sessions(&["parser"]).len(), 2, "it is made anew");
    let damaged = rusqlite::Connection::open(&index).unwrap();
    damaged.execute_batch("DROP TABLE messages").unwrap();
    let error = talks.search(&["parser"]).unwrap_err();
    assert!(error.starts_with("the search index: "), "{error}");
    fs::remove_file(&index).unwrap();
    fs::create_dir(&index).unwrap();
    assert!(talks.search(&["parser"]).is_err());
    fs::remove_dir(&index).unwrap();

    let path = talks.path(".claude/projects/bad/bad.jsonl");
    fs::write(&path, "{\"type\":\"user\" broken\n[]\n").unwrap();
    symlink("nowhere", path.with_file_name("gone.jsonl")).unwrap();
    assert_eq!(talks.sessions(&["parser"]).len(), 2);

    let folder = talks.path(".codex/archived_sessions");
    fs::write(folder, "not a folder").unwrap();
    assert!(talks.search(&["parser"]).is_err());
}
