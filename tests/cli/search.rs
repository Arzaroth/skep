use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::PathBuf,
    process::Command,
    thread,
    time::Duration,
};

use clap::Parser;
use serde_json::{Value, json};
use skep::{
    agent::join,
    cli::{Cli, run},
    machine::Sources,
    run::now,
};

use crate::{
    Host,
    hub::{ask, hub_with, log_in, start, worker, working},
    one_card, program,
};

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

    fn project(&self, name: &str, remote: Option<&str>) -> String {
        let folder = self.path(&format!("{name}/.git"));
        let folder = folder.parent().unwrap().to_str().unwrap().to_owned();
        let mut asked = vec![vec!["init", "-q"]];
        asked.extend(remote.map(|url| vec!["remote", "add", "origin", url]));
        for words in asked {
            let mut git = Command::new("git");
            let git = git.arg("-C").arg(&folder).args(words).status();
            assert!(git.unwrap().success());
        }
        folder
    }

    fn told(&self, words: &str) -> Vec<String> {
        let cli = Cli::try_parse_from(["skep", "search", words]).unwrap();
        let mut told = Vec::new();
        run(&cli, &self.0.sources(), &mut |text| told.push(text.into()))
            .map_err(|failure| failure.text)
            .unwrap();
        told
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

    talks.claude("an\nother", "/work/\u{1b}[2J", &[("user", json!("heron"))]);
    let (text, _) = talks.search(&["heron"]).unwrap();
    assert!(text.contains(" in /work/?[2J, 1 match\n"), "{text}");
    assert!(text.contains("  claude --resume an?other"), "{text}");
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
fn projects_of_a_git_server_are_left_out() {
    let talks = Talks::new();
    let work = talks.project("repos/work", Some("git@Git.Client.example:team/app.git"));
    let mine = talks.project("repos/mine", Some("https://forge.example/me/mine.git"));
    let local = talks.project("repos/local", None);
    let plain = talks.path("notes/today").parent().unwrap().to_owned();
    let plain = plain.to_str().unwrap();
    let broken = talks.project("repos/broken", None);
    fs::write(format!("{broken}/.git/config"), "[").unwrap();
    let gone = |name: &str| {
        format!(
            "{}/{name}",
            talks.path("repos/x").parent().unwrap().display()
        )
    };
    let folders = [
        ("work", format!("{work}/apps/web")),
        ("work-tree", gone("work.worktrees/fix/a")),
        ("work-branch", gone("work.fix-1.2/apps")),
        ("work-inside", format!("{work}/.claude/worktrees/a")),
        ("mine", mine.clone()),
        ("mine-tree", gone("mine.worktrees/fix/a")),
        ("local", local),
        ("plain", plain.to_owned()),
        ("broken", broken),
        ("lost", gone("lost")),
        ("nowhere", "lost".into()),
    ];
    for (session, folder) in &folders {
        talks.claude(session, folder, &[("user", json!("the heron"))]);
    }
    let sessions = || {
        let mut found = talks.sessions(&["heron", "--most", "20"]);
        found.sort();
        found
    };
    assert_eq!(sessions().len(), folders.len());

    let settings = talks.0.path().join("config.toml");
    let rule = "[search]\nexclude = [\"git.client.example\"]\n";
    fs::write(&settings, rule).unwrap();
    let told = talks.told("heron");
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("part of 5 sessions"), "{told:?}");
    assert_eq!(sessions(), ["local", "mine", "mine-tree", "plain"]);

    fs::write(&settings, format!("{rule}keep = [\"~/repos\"]\n")).unwrap();
    let kept = ["broken", "local", "lost", "mine", "mine-tree", "plain"];
    assert_eq!(sessions(), kept);
    fs::write(&settings, "[search]\nexclude = [\"~/repos/mine*\"]\n").unwrap();
    assert_eq!(sessions().len(), folders.len() - 2);
    for wrong in ["https://git.client.example", "", "git.client.example/team"] {
        fs::write(&settings, format!("[search]\nexclude = [\"{wrong}\"]\n")).unwrap();
        let error = talks.search(&["heron"]).unwrap_err();
        assert!(error.contains("neither a git server"), "{error}");
    }
    fs::remove_file(&settings).unwrap();
    assert_eq!(sessions().len(), folders.len());
}

#[test]
fn only_what_was_said_in_a_project_left_out_is_missing() {
    let talks = Talks::new();
    let work = talks.project("work", Some("ssh://git@git.client.example/app"));
    let mine = talks.project("mine", None);
    let settings = talks.0.path().join("config.toml");
    let rule = "[search]\nexclude = [\"git.client.example\"]\n";
    fs::write(settings, rule).unwrap();
    let said = |text: &str| [("user", json!(text))];
    talks.claude("both", &mine, &said("a heron of mine"));
    talks.claude("both", &work, &said("a stork of the client"));
    assert_eq!(talks.sessions(&["heron"]), ["both"]);
    talks.claude("both", &work, &said("another stork"));
    assert_eq!(talks.sessions(&["stork"]), Vec::<String>::new());
    talks.claude("both", &mine, &said("a stork of mine"));
    let (text, _) = talks.search(&["stork"]).unwrap();
    assert!(text.contains("1 match\n"), "{text}");
    let index = fs::read(talks.0.path().join("state/skep/search/index.db")).unwrap();
    let index = String::from_utf8_lossy(&index);
    assert!(index.contains("stork of mine") && !index.contains("of the client"));

    let line = |kind: &str, payload: Value| json!({ "timestamp": "2026-12-22T10:00:00Z", "type": kind, "payload": payload });
    let start = |id: &str, folder: &str, url: Option<&str>| {
        let git = url.map(|url| json!({ "repository_url": url }));
        line(
            "session_meta",
            json!({ "id": id, "cwd": folder, "git": git }),
        )
    };
    let turn = |folder: &str| line("turn_context", json!({ "cwd": folder }));
    let said = || {
        let content = json!([{ "text": "an ibis" }]);
        line(
            "response_item",
            json!({ "type": "message", "role": "user", "content": content }),
        )
    };
    let client = Some("https://git.client.example/app.git");
    let mut wanted = Vec::new();
    for (name, lines, is_found) in [
        (
            "codex-gone",
            vec![start("codex-gone", "/gone/a", client), said()],
            false,
        ),
        (
            "codex-same",
            vec![start("codex-same", "/gone/a", None), said()],
            false,
        ),
        (
            "codex-mine",
            vec![
                start("codex-mine", "/gone/b", Some("https://forge.example/b")),
                turn("/gone/b"),
                said(),
            ],
            true,
        ),
        (
            "codex-moved",
            vec![start("codex-moved", &mine, None), turn(&work), said()],
            false,
        ),
        (
            "codex-back",
            vec![start("codex-back", &work, None), turn(&mine), said()],
            true,
        ),
    ] {
        let text = lines
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>();
        fs::write(talks.path(&format!(".codex/sessions/{name}.jsonl")), text).unwrap();
        wanted.extend(is_found.then_some(name));
        let mut found = talks.sessions(&["ibis"]);
        found.sort();
        wanted.sort();
        assert_eq!(found, wanted);
    }
    let moved = talks.path(".codex/sessions/codex-moved.jsonl");
    let mut moved = OpenOptions::new().append(true).open(moved).unwrap();
    writeln!(moved, "{}", said()).unwrap();
    assert_eq!(
        talks.sessions(&["ibis"]).len(),
        2,
        "it is still in the same place"
    );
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
    let ask = || talks.told("walrus");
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

pub fn answers(address: &str, session: &str, words: &str) -> Value {
    let asked = ask(address, "POST /api/ask", session, words);
    assert_eq!(asked.status, 200, "{:?}", asked.body);
    let path = format!("GET /api/ask?id={}", asked.body["id"].as_str().unwrap());
    for _ in 0..200 {
        let answer = ask(address, &path, session, "").body["machines"].clone();
        if answer
            .as_object()
            .unwrap()
            .values()
            .all(|one| !one.is_null())
        {
            return answer;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("nobody answers");
}

#[test]
fn a_search_asks_every_machine() {
    let owner = working();
    let patient = Sources {
        poll: Duration::from_millis(50),
        ..owner.sources()
    };
    let address = hub_with(&owner, patient);
    let session = log_in(&address);
    let talks = Talks::new();
    fs::write(
        talks.0.path().join("proc/stat"),
        "cpu  4 0 0 4 0 0 0 0 0 0\n",
    )
    .unwrap();
    let old = working();
    for (name, host) in [("tower", &talks.0), ("old", &old)] {
        let token = owner.skep(&["hub", "add", name]).unwrap().text;
        join(&worker(host), &format!("http://{address}"), &token).unwrap();
    }
    let _agent = start(worker(&talks.0), &["agent"]);
    let request = r#"{ "search": { "words": ["parser"], "space": null } }"#;
    let is_heard = |answer: &Value| !answer["tower"]["error"].to_string().contains("0.6.0");
    let mut answer = answers(&address, &session, request);
    for _ in 0..200 {
        if is_heard(&answer) {
            break;
        }
        thread::sleep(Duration::from_millis(50));
        answer = answers(&address, &session, request);
    }
    let error = answer["tower"]["error"].as_str().unwrap();
    assert!(error.contains("keeps its transcripts to itself"), "{error}");
    let error = answer["old"]["error"].as_str().unwrap();
    assert!(error.contains("needs skep 0.6.0"), "{error}");

    let settings = talks.0.path().join("config.toml");
    let rules = "[search]\nshare = true\n[search.apart]\nwork = [\"/work\"]\n";
    fs::write(settings, rules).unwrap();
    let answer = answers(&address, &session, request);
    let told = &answer["tower"]["value"];
    assert_eq!(told["spaces"], json!(["work", "other"]), "{answer}");
    assert_eq!(told["space"], "other");
    assert_eq!(told["found"].as_array().unwrap().len(), 1);
    assert_eq!(told["found"][0]["resume"], "codex resume two");
    assert!(told["found"][0].get("path").is_none());
    let request = r#"{ "search": { "words": ["parser"], "space": "work", "days": 100000 } }"#;
    let answer = answers(&address, &session, request);
    assert_eq!(answer["tower"]["value"]["found"][0]["session"], "one");
    let request = r#"{ "search": { "words": ["parser"], "space": "play" } }"#;
    let answer = answers(&address, &session, request);
    assert_eq!(
        answer["tower"]["error"],
        "no projects are kept apart as `play`"
    );

    let refused =
        |request: &str, headers: &str, body: &str| ask(&address, request, headers, body).status;
    assert_eq!(refused("POST /api/ask", "", request), 401);
    assert_eq!(refused("GET /api/ask?id=x", "", ""), 401);
    assert_eq!(refused("GET /api/ask?id=x", &session, ""), 404);
    assert_eq!(
        refused(
            "POST /api/ask",
            &session,
            r#"{ "search": { "words": [" "] } }"#
        ),
        400
    );
    assert_eq!(refused("POST /api/ask", &session, "["), 400);
    assert_eq!(refused("GET /api/asked", &session, ""), 401);
    assert_eq!(refused("POST /api/asked?id=x", &session, "{}"), 401);
}

#[test]
fn the_binary_searches_the_same_index() {
    let talks = Talks::new();
    let own = |name: &str| talks.0.path().join(name);
    fs::create_dir_all(own("config/skep")).unwrap();
    let rules = r#"[search]
keep = ["~/a \"b\" é"]
exclude = ["Git.Client.example"]
[search.apart]
work = ["/work"]
"#;
    fs::write(own("config/skep/config.toml"), rules).unwrap();
    fs::write(own("config.toml"), rules).unwrap();
    let search = |args: &[&str]| {
        let mut command = Command::new(program());
        command.arg("search").args(args).env("HOME", own("home"));
        command.env("XDG_STATE_HOME", own("state"));
        command.env("XDG_CONFIG_HOME", own("config"));
        command.output().unwrap()
    };
    let found = search(&["parser", "--in", "work", "--json"]);
    assert_eq!(found.status.code(), Some(1), "{found:?}");
    let project = talks.project("app", None);
    talks.claude(
        "three",
        &project,
        &[("user", json!("one  more\n\tparser\u{1b}[2J"))],
    );
    let found = search(&["parser", "--json"]);
    assert_eq!(found.status.code(), Some(0), "{found:?}");
    let answer: Value = serde_json::from_slice(&found.stdout).unwrap();

    let shown = search(&["parser"]);
    let shown = String::from_utf8(shown.stdout).unwrap();
    let (text, _) = talks.search(&["parser"]).unwrap();
    assert_eq!(shown.trim_end(), text);
    assert!(text.contains(": one more [parser]?[2J\n"), "{text}");

    let index = own("state/skep/search/index.db");
    let made = fs::metadata(&index).unwrap().ino();
    let (text, _) = talks.search(&["parser", "--json"]).unwrap();
    assert_eq!(answer, serde_json::from_str::<Value>(&text).unwrap());
    assert_eq!(answer["found"].as_array().unwrap().len(), 1);
    assert_eq!(made, fs::metadata(&index).unwrap().ino(), "made anew");
}
