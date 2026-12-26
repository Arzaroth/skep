use std::{fs, thread, time::Duration};

use serde_json::{Value, json};
use skep::{agent::join, hub::Hub, machine::Sources, run::now};

use crate::{
    hub::{ask, hub, hub_with, log_in, start, worker, working},
    one_card,
    search::answers,
};

fn titles(address: &str, session: &str, days: u64) -> Vec<String> {
    let answer = ask(
        address,
        &format!("GET /api/activity?days={days}"),
        session,
        "",
    );
    assert_eq!(answer.status, 200, "{:?}", answer.body);
    let events = answer.body["events"].as_array().unwrap();
    let text = |event: &Value, name: &str| event[name].as_str().unwrap().to_owned();
    let title = |event| format!("{}: {}", text(event, "title"), text(event, "detail"));
    events.iter().map(title).collect()
}

#[test]
fn what_happened_is_kept_once_and_shown_newest_first() {
    let host = one_card();
    let address = hub(&host);
    let session = log_in(&address);
    assert_eq!(ask(&address, "GET /api/activity", "", "").status, 401);
    let token = host.skep(&["hub", "add", "tower"]).unwrap().text;
    let bearer = format!("Authorization: Bearer {token}\r\n");
    let send = |path: &str, body: &Value| {
        let sent = ask(
            &address,
            &format!("POST {path}"),
            &bearer,
            &body.to_string(),
        );
        assert_eq!(sent.status, 200, "{:?}", sent.body);
    };
    let run = |ago: u64, program: &str, killed: bool| {
        json!({ "program": program, "project": "/r/skep", "command": 1, "at": now() - ago,
            "seconds": 300, "asked": 4_u64 << 30, "peak": 3_u64 << 30, "killed": killed })
    };
    let (old, new) = (run(90_000, "make", false), run(60, "cargo", true));
    send(
        "/api/report",
        &json!({ "version": "0.5.0", "ended": [old] }),
    );
    send(
        "/api/report",
        &json!({ "version": "0.5.0", "error": "gone" }),
    );
    let ended = json!({ "version": "0.6.0", "ended": [new, old] });
    send("/api/report", &ended);
    send("/api/report", &ended);
    send("/api/setup", &json!({ "Codex": { "a": { "text": "1" } } }));
    send("/api/setup", &json!({ "Codex": { "a": { "text": "1" } } }));
    send(
        "/api/setup",
        &json!({ "Codex": { "a": { "text": "2" } }, "Pi": { "b": {} } }),
    );

    let mut today = titles(&address, &session, 1);
    assert_eq!(
        today.pop().unwrap(),
        "cargo was killed for its memory: 3 GiB of 4 GiB used in 5m"
    );
    today.sort();
    assert_eq!(
        today,
        [
            format!("The hub started: skep {}", env!("CARGO_PKG_VERSION")),
            "The setup of the agents changed: Codex: 1, Pi: 1".to_owned(),
            "skep changed its version: 0.5.0 to 0.6.0".to_owned(),
        ]
    );
    let all = titles(&address, &session, 2);
    assert_eq!(all.len(), 5);
    assert_eq!(all[4], "make ended: 3 GiB of 4 GiB used in 5m");

    host.skep(&["hub", "remove", "tower"]).unwrap();
    assert_eq!(titles(&address, &session, 2).len(), 1);
}

#[test]
fn an_alert_that_lasted_is_told_when_it_is_over() {
    let host = one_card();
    host.skep(&["hub", "add", "tower"]).unwrap();
    let folder = host.path().join("state/skep/hub");
    let short = json!({ "tower": { "at": 1000, "report": { "ram_free": 1, "ram_kept": 2 } } });
    fs::write(folder.join("seen.json"), short.to_string()).unwrap();
    let hub = Hub::open(&host.sources()).unwrap();
    for at in [1000, 1100, 1200] {
        assert_eq!(hub.attention(at).unwrap().len(), 1, "{at}");
    }
    let told = fs::read_dir(folder.join("events"));
    assert!(told.is_err(), "the machine is only silent");
    let fine = json!({ "tower": { "at": 1300, "report": {} } });
    fs::write(folder.join("seen.json"), fine.to_string()).unwrap();
    let hub = Hub::open(&host.sources()).unwrap();
    assert!(hub.attention(1300).unwrap().is_empty());
    let told = fs::read_to_string(folder.join("events/0.jsonl")).unwrap();
    assert_eq!(told.lines().count(), 2, "{told}");
    assert!(told.contains("tower is short of memory") && told.contains("over after 5m"));
    assert!(told.contains("tower stopped reporting") && told.contains("over after 1m"));
}

#[test]
fn the_logs_of_a_machine_are_read_without_addresses() {
    let (owner, host) = (working(), working());
    let patient = Sources {
        poll: Duration::from_millis(50),
        ..owner.sources()
    };
    let address = hub_with(&owner, patient);
    let session = log_in(&address);
    let token = owner.skep(&["hub", "add", "tower"]).unwrap().text;
    join(&worker(&host), &format!("http://{address}"), &token).unwrap();
    host.script(
        "bin/remuda",
        r#"[ "$*" = "log --json -n 5" ] || exit 9; echo '[
            {"at": 7000, "kind": "switch", "provider": "claude", "name": "work", "by": "cli",
                "ok": true, "message": "switched Claude Code to work me@example.com"},
            {"at": 9000, "kind": "refresh", "provider": "codex", "name": "me@example.com",
                "ok": false, "message": "refused"}]'"#,
    );
    host.script(
        "bin/journalctl",
        r#"echo '{"__REALTIME_TIMESTAMP": "8000000", "MESSAGE": "skep: reporting to the hub",
            "_SYSTEMD_UNIT": "user@1000.service", "_SYSTEMD_USER_UNIT": "skep-agent.service"}' | tr -d '\n'
        echo; echo '{"__REALTIME_TIMESTAMP": "6000000", "MESSAGE": [1, 2]}'"#,
    );
    let _agent = start(worker(&host), &["agent"]);
    let request = r#"{ "log": { "most": 5 } }"#;
    let mut answer = answers(&address, &session, request);
    for _ in 0..200 {
        if answer["tower"]["error"].is_null() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
        answer = answers(&address, &session, request);
    }
    let entry = |at: u64, from: &str, text: &str, is_bad: bool| json!({ "at": at, "from": from, "text": text, "is_bad": is_bad });
    assert_eq!(
        answer["tower"]["value"],
        json!({ "notes": [], "entries": [
            entry(9, "Remuda codex", "refused", true),
            entry(8, "skep-agent", "reporting to the hub", false),
            entry(7, "Remuda claude work", "switched Claude Code to work", false),
            entry(6, "skep", "a line that is not text", false),
        ] })
    );

    host.script("bin/remuda", "echo 'no store me@example.com' >&2; exit 3");
    host.script("bin/journalctl", "echo '{}'");
    let answer = answers(&address, &session, request);
    let notes = answer["tower"]["value"]["notes"].to_string();
    assert!(!notes.contains("example.com"));
    assert!(
        notes.contains("the log of Remuda: exit status: 3 no store"),
        "{notes}"
    );
    assert!(
        notes.contains("the log of skep: a line has no time"),
        "{notes}"
    );
}

#[test]
fn a_broken_event_log_does_not_block_reports_or_setups() {
    let host = one_card();
    let folder = host.path().join("state/skep/hub");
    let token = host.skep(&["hub", "add", "tower"]).unwrap().text;
    fs::write(folder.join("events"), "").unwrap();
    let address = hub(&host);
    let bearer = format!("Authorization: Bearer {token}\r\n");
    let send = |path: &str, body: Value| {
        assert_eq!(ask(&address, path, &bearer, &body.to_string()).status, 200);
    };
    send(
        "POST /api/report",
        json!({"ended":[{"at":now(), "program":"make"}]}),
    );
    assert!(folder.join("seen.json").is_file());
    send("POST /api/setup", json!({}));
    send("POST /api/setup", json!({"Codex":{"new":{}}}));
    assert!(
        fs::read_to_string(folder.join("setups.json"))
            .unwrap()
            .contains("new")
    );
}

#[test]
fn a_question_cannot_mix_a_search_and_a_log_request() {
    let host = one_card();
    let address = hub(&host);
    let session = log_in(&address);
    let both = r#"{"log":{},"search":{"words":["hello"]}}"#;
    assert_eq!(ask(&address, "POST /api/ask", &session, both).status, 400);
}

#[test]
fn an_inspection_returns_only_public_settings_and_installed_packages() {
    let host = working();
    let sources = host.sources();
    let read = |what| skep::inspect::inspect(&sources, what).unwrap();
    let router = || read("router");
    assert_eq!(router()["installed"], false);
    assert!(read("maintenance")["error"].is_string());
    let store = host.path().join("store");
    fs::create_dir(&store).unwrap();
    host.script(
        "bin/remuda",
        &format!(
            r#"case $1 in
        list) echo '{}' ;;
        doctor) echo '[{{"id":"serve","level":"ok","detail":"private"}}]' ;;
        --version) echo 'remuda 1.2.3' ;;
        *) exit 2 ;;
    esac"#,
            json!({"store":store})
        ),
    );
    assert_eq!(router()["proxy"]["enabled"], false);
    let path = store.join(".proxy.json");
    fs::write(
        &path,
        r#"{"enabled":true,"port":4321,"lan":true,"keys":["private"]}"#,
    )
    .unwrap();
    assert_eq!(
        router(),
        json!({"installed":true,"service":"ok","proxy":{"enabled":true,"port":4321,"lan":true}})
    );
    fs::write(path, "{").unwrap();
    assert!(skep::inspect::inspect(&sources, "router").is_err());
    host.script(
        "bin/dpkg-query",
        "printf 'installed z 2\\n\\nconfig-files old 1\\ninstalled a 3\\n'",
    );
    let found = read("maintenance");
    assert_eq!(found["packages"], json!(["a 3", "z 2"]));
    assert_eq!(found["tools"]["Remuda"], "1.2.3");
    assert_eq!(found["tools"]["Kiln"], "Not installed");
    host.script("bin/pacman", "exit 4");
    assert_eq!(read("maintenance")["error"], "pacman failed");
    host.script("bin/pacman", "echo bad");
    assert_eq!(read("maintenance")["error"], "cannot read pacman output");
    assert!(skep::inspect::inspect(&sources, "other").is_err());
}
