use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    os::unix::fs::PermissionsExt,
    process::{Command, Stdio},
    sync::mpsc,
    thread::{self, JoinHandle},
    time::Duration,
};

use clap::Parser;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use skep::{
    agent::join,
    cli::{Cli, Outcome, run},
    hub::{Hub, notify::notify},
    machine::{Sources, Space},
};

use crate::{Host, one_card, program};

pub struct Answer {
    pub status: u16,
    head: String,
    pub body: Value,
}

pub fn start(sources: Sources, args: &'static [&str]) -> (mpsc::Receiver<String>, JoinHandle<()>) {
    let (told, hears) = mpsc::channel();
    let running = thread::spawn(move || {
        let cli = Cli::try_parse_from([&["skep"], args].concat()).unwrap();
        let _ = run(&cli, &sources, &mut |text| {
            told.send(text.to_owned()).unwrap();
            assert!(!text.contains("not known"), "stops the agent");
        });
    });
    (hears, running)
}

pub fn hub(host: &Host) -> String {
    hub_with(host, host.sources())
}

pub fn hub_with(host: &Host, sources: Sources) -> String {
    host.skep(&["hub", "password"]).unwrap();
    let (hears, _) = start(sources, &["hub", "serve", "--listen", "127.0.0.1:0"]);
    let told = hears.recv_timeout(Duration::from_secs(10)).unwrap();
    told.rsplit_once("//").unwrap().1.to_owned()
}

pub fn ask(hub: &str, request: &str, headers: &str, body: &str) -> Answer {
    let mut stream = TcpStream::connect(hub).unwrap();
    let size = body.len();
    write!(
        stream,
        "{request} HTTP/1.1\r\nHost: hub\r\nConnection: close\r\n{headers}Content-Length: {size}\r\n\r\n{body}"
    )
    .unwrap();
    let mut text = String::new();
    stream.read_to_string(&mut text).unwrap();
    let (head, body) = text.split_once("\r\n\r\n").unwrap();
    Answer {
        status: head.split(' ').nth(1).unwrap().parse().unwrap(),
        head: head.to_owned(),
        body: serde_json::from_str(body).unwrap_or_default(),
    }
}

fn login(given: &str) -> String {
    json!({ "password": given }).to_string()
}

pub fn log_in(hub: &str) -> String {
    let answer = ask(hub, "POST /api/login", "", &login("correct horse battery"));
    assert_eq!(answer.status, 200);
    let cookie = answer
        .head
        .lines()
        .find_map(|l| l.strip_prefix("Set-Cookie: "));
    let cookie = cookie.unwrap();
    assert!(cookie.contains("HttpOnly; SameSite=Strict"), "{cookie}");
    format!("Cookie: {}\r\n", cookie.split(';').next().unwrap())
}

pub fn worker(host: &Host) -> Sources {
    Sources {
        curl: "curl".into(),
        ..host.sources()
    }
}

pub fn working() -> Host {
    let host = one_card();
    fs::write(host.path().join("proc/stat"), "cpu  4 0 0 4 0 0 0 0 0 0\n").unwrap();
    host
}

#[test]
fn a_machine_reports_until_the_hub_refuses_it() {
    let (server, host) = (one_card(), working());
    let hub = hub(&server);
    let token = server.skep(&["hub", "add", "tower"]).unwrap().text;
    let url = format!("http://{hub}/");
    let sources = worker(&host);
    let error = skep::agent::link(&sources).err().unwrap();
    assert!(error.contains("skep join"), "{error}");
    let error = join(&sources, &url, "wrong").unwrap_err();
    assert!(error.contains("this token is not known"), "{error}");
    assert!(join(&sources, "file:///etc/passwd", &token).is_err());

    let (started, ended) = (skep::run::now() - 7200, skep::run::now() - 60);
    let mine = std::process::id();
    host.queued(&format!(
        r#"[{{"pid": {mine}, "started": 7, "ram": 99999999999, "vram": 0, "running": false, "since": {started},
             "program": "cargo", "folder": "/repo"}}]"#
    ));
    fs::create_dir_all(host.path().join("state/skep")).unwrap();
    fs::write(
        host.path().join("state/skep/sizes.json"),
        json!([{"program": "make", "project": "/repo", "command": 7, "runs": [
            {"asked": 5, "peak": 5, "seconds": 3, "ended": ended, "killed": true}]}])
        .to_string(),
    )
    .unwrap();
    join(&sources, &url, &token).unwrap();
    let kept = host.path().join("state/skep/link.json");
    assert_eq!(
        fs::metadata(kept).unwrap().permissions().mode() & 0o777,
        0o600
    );

    let cookie = log_in(&hub);
    let state = ask(&hub, "GET /api/state", &cookie, "").body;
    let tower = &state["machines"][0];
    assert_eq!(tower["report"]["error"], Value::Null);
    assert_eq!(tower["name"], "tower");
    assert_eq!(tower["report"]["ram_free"], 12u64 << 30);
    assert_eq!(tower["report"]["cards"][0]["name"], "Card");
    assert_eq!(tower["report"]["disks"][0]["folder"], "/");
    assert_eq!(tower["report"]["disks"][0]["kept"], 10u64 << 30);
    assert_eq!(tower["report"]["jobs"][0]["state"], "waiting");
    assert_eq!(tower["report"]["ended"][0]["killed"], true);
    assert_eq!(tower["peak"]["ram"], 0.813);
    let titles: Vec<_> = state["attention"].as_array().unwrap().iter().collect();
    assert_eq!(titles[0]["title"], "make was killed on tower");
    assert_eq!(titles[1]["title"], "cargo has waited 2h on tower");

    let past = ask(&hub, "GET /api/history?machine=tower&hours=2", &cookie, "").body;
    let points = past["points"].as_array().unwrap();
    assert_eq!(points.len(), 120);
    assert_eq!(points[119]["ram"], 0.813);

    let (hears, running) = start(worker(&host), &["agent"]);
    let wait = Duration::from_secs(20);
    assert_eq!(hears.recv_timeout(wait).unwrap(), "reporting to the hub");
    let storage = || {
        let state = ask(&hub, "GET /api/state", &cookie, "").body;
        state["machines"][0]["report"]["storage"]["read_at"].as_u64()
    };
    while storage().is_none() {
        thread::sleep(Duration::from_millis(5));
    }
    server.skep(&["hub", "remove", "tower"]).unwrap();
    assert!(hears.recv_timeout(wait).unwrap().contains("not known"));
    assert!(running.join().is_err());
    let left = ask(&hub, "GET /api/state", &cookie, "").body;
    assert_eq!(left["machines"], json!([]));
    assert_eq!(left["attention"], json!([]));
}

#[test]
fn the_token_is_asked_for_and_kept() {
    let (server, host) = (one_card(), working());
    let hub = hub(&server);
    let secrets = server.path().join("state/skep/hub/secrets.json");
    let mut known: Value = serde_json::from_slice(&fs::read(&secrets).unwrap()).unwrap();
    let token = Sha256::digest("correct horse battery");
    let token: String = token.iter().map(|byte| format!("{byte:02x}")).collect();
    known["machines"] = json!({ "tower": token });
    fs::write(&secrets, known.to_string()).unwrap();

    let service = host.path().join("cgroup/search.service");
    fs::create_dir_all(&service).unwrap();
    fs::write(service.join("cgroup.procs"), "900\n").unwrap();
    host.process(900);
    fs::write(host.path().join("proc/900/comm"), "search\n").unwrap();
    let used = format!("anon {}\nshmem 0\n", 3u64 << 30);
    fs::write(service.join("memory.stat"), used).unwrap();
    host.skep(&["reserve", "--for", "2h", "--ram", "8G"])
        .unwrap();
    let skep = |args: &[&str]| {
        let cli = Cli::try_parse_from([&["skep"], args].concat()).unwrap();
        match run(&cli, &worker(&host), &mut |_| {}) {
            Ok(Outcome::Reply { text, .. }) => text,
            _ => panic!("{args:?} failed"),
        }
    };
    let joined = skep(&["join", &format!("http://{hub}")]);
    assert!(joined.starts_with("linked to http://"), "{joined}");
    assert!(skep(&["agent", "--once"]).starts_with("reported to http://"));

    let state = ask(&hub, "GET /api/state", &log_in(&hub), "").body;
    let report = &state["machines"][0]["report"];
    assert_eq!(report["reserved"]["ram"], 8u64 << 30);
    assert_eq!(report["held"][0]["name"], "search");
}

#[test]
fn the_tools_of_a_machine_are_reported_without_what_is_private() {
    let (server, host) = (one_card(), working());
    host.script(
        "bin/remuda",
        r#"echo '{"store": "/x", "credentials": [{"provider": "claude", "name": "work",
            "email": "me@example.com", "accountId": "secret-id", "active": true}]}'"#,
    );
    host.script(
        "bin/tokengauge",
        r#"echo '{"rows": [{"label": "Codex", "provider": "Codex", "overview": [
            {"label": "Weekly", "fraction": 1.0, "value": "100%", "reset": "2d"},
            {"label": "Session", "fraction": 0.5, "value": "50%", "reset": "1h"}],
            "cost": {"today_usd": 2, "monthly_models": null, "weekly_history": [{"date": "2026-01-02",
                "tokens": 9, "usd": 2.5, "by_model": [{"model": "gpt", "tokens": 9, "usd": 2.5}],
                "by_device": [{"label": "tower", "deviceId": "secret-id", "tokens": 9, "usd": 2.5}]}]},
            "history": {"series": [{"id": "90d", "total_usd": "$2", "points": [
                {"key": "2026-01-02", "fraction": 1.0, "usd": "$2", "tokens": "9"}]}]}}],
            "errors": [{"provider": "x", "display": "not signed in", "raw": "secret-id"}]}'"#,
    );
    host.script("bin/kiln", "echo 'no docker' >&2; exit 3");
    let hub = hub(&server);
    let token = server.skep(&["hub", "add", "tower"]).unwrap().text;
    join(&worker(&host), &format!("http://{hub}"), &token).unwrap();
    let state = ask(&hub, "GET /api/state", &log_in(&hub), "").body;
    let tools = &state["machines"][0]["report"]["tools"];
    assert_eq!(tools["Remuda"]["value"]["credentials"][0]["name"], "work");
    assert_eq!(tools["TokenGauge"]["value"]["rows"][0]["label"], "Codex");
    assert_eq!(tools["Kiln"]["value"], Value::Null);
    assert_eq!(
        tools["Usage"],
        Value::Null,
        "told only when it is asked for"
    );
    let usage = ask(&hub, "GET /api/usage", &log_in(&hub), "").body;
    let account = &usage["machines"]["tower"]["value"]["rows"][0];
    let day = &account["cost"]["weekly_history"][0];
    assert_eq!(day["by_model"][0]["model"], "gpt");
    assert_eq!(day["by_device"][0]["label"], "tower");
    assert_eq!(account["history"]["series"][0]["points"][0]["usd"], "$2");
    let limits = usage["limits"].as_array().unwrap();
    assert_eq!(limits.len(), 2);
    assert_eq!(limits[1]["window"], "Weekly");
    assert_eq!(limits[1]["points"][0]["used"], 1.0);
    let text = format!("{state}{usage}");
    assert!(!text.contains("secret-id") && !text.contains("me@example.com"));
    let alerts = state["attention"].as_array().unwrap();
    let titles: Vec<_> = alerts.iter().map(|alert| &alert["title"]).collect();
    assert!(
        titles.contains(&&json!("Codex has no quota left")),
        "{titles:?}"
    );
    assert!(
        titles.contains(&&json!("Kiln fails on tower")),
        "{titles:?}"
    );
    assert_eq!(titles.len(), 2);

    host.script("bin/remuda", "echo oops");
    fs::remove_file(host.path().join("bin/kiln")).unwrap();
    join(&worker(&host), &format!("http://{hub}"), &token).unwrap();
    let state = ask(&hub, "GET /api/state", &log_in(&hub), "").body;
    let tools = &state["machines"][0]["report"]["tools"];
    let error = tools["Remuda"]["error"].as_str().unwrap();
    assert!(error.starts_with("cannot read it"), "{error}");
    assert_eq!(tools["Kiln"]["error"], Value::Null);
}

#[test]
fn what_lasts_is_notified_once() {
    let host = one_card();
    assert!(
        host.skep(&["hub", "notify"])
            .unwrap_err()
            .contains("notify_url")
    );
    host.script("bin/curl", "cat >> \"$0.sent\"");
    let settings = "[hub]\nnotify_url = \"https://example.com/topic\"\n\
                    page_url = \"https://hub.example.com\"\n";
    fs::write(host.path().join("config.toml"), settings).unwrap();
    let sent = || fs::read_to_string(host.path().join("bin/curl.sent")).unwrap_or_default();
    assert_eq!(host.skep(&["hub", "notify"]).unwrap().text, "sent");
    assert!(sent().contains("header = \"Click: https://hub.example.com\""));
    fs::remove_file(host.path().join("bin/curl.sent")).unwrap();

    host.skep(&["hub", "add", "tower"]).unwrap();
    let folder = host.path().join("state/skep/hub");
    let short = json!({"tower": {"at": 1000, "report": {"ram_free": 1, "ram_kept": 2}}});
    fs::write(folder.join("seen.json"), short.to_string()).unwrap();
    let sources = host.sources();
    let hub = Hub::open(&sources).unwrap();
    notify(&hub, &sources, 1000).unwrap();
    assert_eq!(hub.attention(1050).unwrap()[0].since, 1000);
    assert_eq!(sent(), "");

    host.script("bin/curl", "echo offline >&2; exit 6");
    let error = notify(&hub, &sources, 1060).unwrap_err();
    assert_eq!(error, "cannot send a notification: offline");
    host.script("bin/curl", "cat >> \"$0.sent\"");
    notify(&hub, &sources, 1070).unwrap();
    assert!(
        sent().contains("Title: tower is short of memory"),
        "{}",
        sent()
    );
    assert!(sent().contains("Priority: high"));
    let hub = Hub::open(&sources).unwrap();
    notify(&hub, &sources, 1080).unwrap();
    assert_eq!(sent().matches("Title").count(), 1);

    notify(&hub, &sources, 1200).unwrap();
    assert_eq!(
        hub.attention(1200).unwrap()[0].title,
        "tower stopped reporting"
    );
    notify(&hub, &sources, 1270).unwrap();
    assert_eq!(sent().matches("Title").count(), 2);
}

#[test]
fn a_mistake_in_the_settings_does_not_stop_the_hub() {
    let host = one_card();
    host.skep(&["hub", "password"]).unwrap();
    fs::write(host.path().join("config.toml"), "[hub]\nnotify = 1\n").unwrap();
    let (hears, _) = start(host.sources(), &["hub", "serve", "--listen", "127.0.0.1:0"]);
    let wait = Duration::from_secs(10);
    let told = hears.recv_timeout(wait).unwrap();
    assert!(hears.recv_timeout(wait).unwrap().contains("config.toml"));
    let hub = told.rsplit_once("//").unwrap().1;
    assert_eq!(
        ask(hub, "POST /api/login", "", &login("correct horse battery")).status,
        200
    );
}

#[test]
fn a_link_that_cannot_work_is_an_error() {
    let host = working();
    let error = host.skep(&["agent", "--once"]).unwrap_err();
    assert!(error.contains("skep join"), "{error}");
    let error = host.skep(&["join", "http://127.0.0.1:1"]).unwrap_err();
    assert!(error.contains("bin/curl"), "{error}");
    let error = join(&worker(&host), "http://127.0.0.1:1", "token").unwrap_err();
    assert!(error.contains("127.0.0.1"), "{error}");
    host.script("bin/curl", "");
    join(&host.sources(), "http://hub", "token").unwrap();
    fs::write(host.path().join("state/skep/link.json"), "{").unwrap();
    let error = host.skep(&["agent"]).unwrap_err();
    assert!(error.contains("link.json"), "{error}");
    fs::remove_file(host.path().join("state/skep/link.json")).unwrap();
    fs::create_dir(host.path().join("state/skep/link.json")).unwrap();
    assert!(join(&host.sources(), "http://hub", "token").is_err());

    host.skep(&["hub", "password"]).unwrap();
    let error = host.skep(&["hub", "serve", "--listen", "nowhere"]);
    assert!(error.unwrap_err().starts_with("nowhere: "));
    let lost = Sources {
        state: None,
        ..host.sources()
    };
    assert!(join(&lost, "http://hub", "token").is_err());
    assert!(skep::hub::folder(&lost).is_err());
}

#[test]
fn a_machine_that_cannot_be_read_says_so() {
    let (server, host) = (one_card(), working());
    let hub = hub(&server);
    let token = server.skep(&["hub", "add", "tower"]).unwrap().text;
    host.script("nvidia-smi", "exit 9");
    let sources = Sources {
        space: |_| Err::<Space, _>("denied".into()),
        ..worker(&host)
    };
    join(&sources, &format!("http://{hub}"), &token).unwrap();
    let cookie = log_in(&hub);
    let state = ask(&hub, "GET /api/state", &cookie, "").body;
    assert_eq!(state["attention"][0]["title"], "tower cannot be read");
    assert!(state["machines"][0]["peak"].is_null());

    host.script("nvidia-smi", "");
    join(&sources, &format!("http://{hub}"), &token).unwrap();
    let state = ask(&hub, "GET /api/state", &cookie, "").body;
    assert_eq!(state["attention"][0]["title"], "/ cannot be read on tower");
}

#[test]
fn the_page_comes_with_all_it_needs() {
    let hub = hub(&one_card());
    let load = |path: &str| {
        let mut stream = TcpStream::connect(&hub).unwrap();
        let request = format!("GET {path} HTTP/1.1\r\nHost: hub\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        String::from_utf8_lossy(&answer).into_owned()
    };
    let kinds = [
        ("/app.js", "text/javascript"),
        ("/app.css", "text/css"),
        ("/icon.svg", "image/svg+xml"),
        ("/familjen-grotesk.woff2", "font/woff2"),
    ];
    let sources = ["/", "/app.js", "/app.css"].map(load).concat();
    for (path, kind) in kinds {
        let answer = load(path);
        assert!(answer.starts_with("HTTP/1.1 200"), "{path}");
        assert!(answer.contains(&format!("Content-Type: {kind}")), "{path}");
        assert!(sources.contains(path), "{path} is not used");
    }
    let overview = load("/");
    let (_, document) = overview.split_once("\r\n\r\n").unwrap();
    assert!(document.contains("</html>"));
    for view in [
        "/machines",
        "/jobs",
        "/storage",
        "/tokens",
        "/quotas",
        "/models",
        "/agents",
        "/search",
        "/activity",
        "/router",
        "/maintenance",
        "/setups",
        "/machines/a%20b",
    ] {
        let answer = load(view);
        assert!(answer.starts_with("HTTP/1.1 200"), "{view}");
        assert!(answer.ends_with(document), "{view}");
    }
    for nowhere in ["/nothing", "/machines/", "/machines/a/b", "/app.map"] {
        assert!(load(nowhere).starts_with("HTTP/1.1 404"), "{nowhere}");
    }
}

#[test]
fn nothing_is_shown_before_a_login() {
    let server = one_card();
    let error = server.skep(&["hub", "serve"]).unwrap_err();
    assert!(error.contains("skep hub password"), "{error}");
    let hub = hub(&server);
    let bearer = "Authorization: Bearer wrong\r\n";
    let refused = [
        ("GET /api/state", "", "", 401),
        (
            "GET /api/history",
            "Cookie: skep_session=wrong\r\n",
            "",
            401,
        ),
        ("POST /api/logout", "", "", 401),
        ("PUT /api/state", "", "", 401),
        ("POST /api/report", bearer, "{}", 401),
        ("POST /api/setup", bearer, "{}", 401),
        ("GET /api/setup", bearer, "", 401),
        ("GET /api/setups", "", "", 401),
        ("POST /api/login", "", &login("wrong"), 403),
        ("POST /api/login", "", "not json", 403),
        ("GET /nothing", "", "", 404),
        ("POST /nothing", "", "", 404),
    ];
    for (request, headers, body, status) in refused {
        let answer = ask(&hub, request, headers, body);
        assert_eq!(answer.status, status, "{request}");
        assert!(
            answer
                .head
                .contains("Content-Security-Policy: default-src 'none'")
        );
    }
    let cookie = log_in(&hub);
    assert_eq!(ask(&hub, "GET /api/state", &cookie, "").status, 200);
    let left = ask(&hub, "POST /api/logout", &cookie, "");
    assert!(left.head.contains("Max-Age=0"));
    assert_eq!(ask(&hub, "GET /api/state", &cookie, "").status, 401);
    for _ in 0..5 {
        ask(&hub, "POST /api/login", "", "{}");
    }
    assert_eq!(
        ask(&hub, "POST /api/login", "", &login("correct horse battery")).status,
        429
    );
}

#[test]
fn a_broken_request_or_store_does_not_stop_the_hub() {
    let server = one_card();
    let hub = hub(&server);
    let token = server.skep(&["hub", "add", "tower"]).unwrap().text;
    let bearer = format!("Authorization: Bearer {token}\r\n");
    assert_eq!(ask(&hub, "POST /api/report", &bearer, "[").status, 400);
    let large = " ".repeat((4 << 20) + 1);
    assert_eq!(ask(&hub, "POST /api/report", &bearer, &large).status, 413);
    let large = login(&" ".repeat(5000));
    assert_eq!(ask(&hub, "POST /api/login", "", &large).status, 413);
    let mut stream = TcpStream::connect(&hub).unwrap();
    let head = "POST /api/login HTTP/1.1\r\nHost: hub\r\nConnection: close\r\n";
    write!(stream, "{head}Content-Length: 1\r\n\r\n").unwrap();
    stream.write_all(&[0xff]).unwrap();
    let mut text = Vec::new();
    stream.read_to_end(&mut text).unwrap();
    assert!(text.starts_with(b"HTTP/1.1 400"));
    fs::write(server.path().join("state/skep/hub/secrets.json"), "{").unwrap();
    assert_eq!(ask(&hub, "GET /api/state", "", "").status, 500);
    fs::remove_file(server.path().join("state/skep/hub/secrets.json")).unwrap();
    assert_eq!(ask(&hub, "GET /api/state", "", "").status, 401);
}

#[test]
fn the_binary_is_a_hub() {
    let host = one_card();
    let command = |args: &[&str]| {
        let mut command = Command::new(program());
        command
            .args([&["hub"], args].concat())
            .env("XDG_STATE_HOME", host.path().join("state"))
            .env("XDG_CONFIG_HOME", host.path().join("config"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    };
    let says = |args: &[&str], given: &str| {
        let mut child = command(args).spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let _ = stdin.write_all(given.as_bytes());
        drop(stdin);
        let output = child.wait_with_output().unwrap();
        let text = [output.stdout, output.stderr].concat();
        (output.status.code(), String::from_utf8(text).unwrap())
    };
    let (code, text) = says(&["serve"], "");
    assert_eq!(code, Some(2));
    assert!(text.contains("set a password first"), "{text}");
    let (code, text) = says(&["password"], "correct horse battery\n");
    assert_eq!((code, &text[..]), (Some(0), "the password is set\n"));
    let (code, token) = says(&["add", "tower"], "");
    assert_eq!((code, token.trim().len()), (Some(0), 64));
    let (code, text) = says(&["add", "tower"], "");
    assert_eq!(code, Some(2));
    assert!(text.contains("tower is already known"), "{text}");
    assert_eq!(says(&["baseline", "tower"], "").0, Some(0));
    let (code, text) = says(&["notify"], "");
    assert_eq!(code, Some(2));
    assert!(text.contains("notify_url"), "{text}");

    let mut serving = command(&["serve", "--listen", "127.0.0.1:0"]);
    let mut serving = serving.spawn().unwrap();
    let mut told = String::new();
    BufReader::new(serving.stderr.as_mut().unwrap())
        .read_line(&mut told)
        .unwrap();
    let hub = told.trim().rsplit_once("//").unwrap().1;
    let cookie = log_in(hub);
    let bearer = format!("Authorization: Bearer {}\r\n", token.trim());
    let report = r#"{"processor":0.5}"#;
    assert_eq!(ask(hub, "POST /api/report", &bearer, report).status, 200);
    let state = ask(hub, "GET /api/state", &cookie, "").body;
    assert_eq!(state["machines"][0]["report"]["processor"], 0.5);
    let setups = ask(hub, "GET /api/setups", &cookie, "").body;
    assert_eq!(setups["baseline"], "tower");
    assert_eq!(ask(hub, "GET /", "", "").status, 200);
    let (code, _) = says(&["remove", "tower"], "");
    assert_eq!(code, Some(0));
    assert_eq!(ask(hub, "POST /api/report", &bearer, report).status, 401);
    serving.kill().unwrap();
    serving.wait().unwrap();
}

#[test]
fn a_failed_quota_write_preserves_the_report_and_retries_the_reading() {
    let server = one_card();
    let hub = hub(&server);
    let token = server.skep(&["hub", "add", "tower"]).unwrap().text;
    let bearer = format!("Authorization: Bearer {}\r\n", token.trim());
    let folder = server.path().join("state/skep/hub");
    let blocked = folder.join("limits");
    fs::write(&blocked, "").unwrap();
    let report = json!({"tools": {"TokenGauge": {
        "read_at": skep::run::now(),
        "value": {"rows": [{"overview": [{"fraction": 0.5}]}]}
    }}})
    .to_string();
    let send = || ask(&hub, "POST /api/report", &bearer, &report).status;
    assert_eq!(send(), 500);
    assert!(folder.join("seen.json").is_file());
    fs::remove_file(blocked).unwrap();
    assert_eq!(send(), 200);
    assert_eq!(send(), 200);
    let usage = ask(&hub, "GET /api/usage", &log_in(&hub), "").body;
    assert_eq!(usage["limits"][0]["points"].as_array().unwrap().len(), 1);
}
