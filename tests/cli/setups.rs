use std::{
    fs,
    io::Write,
    os::unix::fs::symlink,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use serde_json::Value;
use skep::{
    agent::join,
    machine::Sources,
    setups::{What, compare, read},
};

use crate::{
    Host,
    hub::{ask, hub, log_in, start},
    one_card, program,
};

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join("home").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn machine() -> Host {
    let host = one_card();
    let home = host.path().join("home");
    write(
        host.path(),
        ".claude/CLAUDE.md",
        &format!("Be brief.\nLook in {}/repos.\n", home.display()),
    );
    let settings = r#"{"model":"opus","env":{"REGION":"eu"},"permissions":{"allow":["Read"]}}"#;
    write(host.path(), ".claude/settings.json", settings);
    write(
        host.path(),
        ".claude.json",
        r#"{"visits":3,"mcpServers":{"a":{"command":"a"}}}"#,
    );
    write(host.path(), ".agents/skills/build/SKILL.md", "Build it.");
    write(
        host.path(),
        ".agents/skills/build/node_modules/x.js",
        "left out",
    );
    fs::create_dir_all(home.join(".claude/skills")).unwrap();
    symlink(
        home.join(".agents/skills/build"),
        home.join(".claude/skills/build"),
    )
    .unwrap();
    host
}

#[test]
fn two_machines_set_up_alike_do_not_differ() {
    let (one, other) = (machine(), machine());
    let setup = read(&one.sources()).unwrap();
    let text = serde_json::json!(setup).to_string();
    assert!(!text.contains("visits") && !text.contains("node_modules"));
    assert!(text.contains("Look in ~/repos"), "{text}");
    assert_eq!(
        setup["Claude Code"]["skills/build"].parts["links to"],
        "~/.agents/skills/build"
    );
    assert_eq!(compare(&setup, &read(&other.sources()).unwrap()), []);
}

#[test]
fn every_kind_of_difference_is_named() {
    let (wanted, found) = (machine(), machine());
    let home = found.path();
    write(home, ".claude/CLAUDE.md", "Be brief.\nAsk first.\n");
    write(
        home,
        ".claude/settings.json",
        r#"{"model":"sonnet","env":{"REGION":"us"}}"#,
    );
    write(home, ".agents/skills/build/SKILL.md", "Build it twice.");
    write(home, ".agents/skills/more/SKILL.md", "More.");
    write(home, ".codex/config.toml", "model = 'x'\n[projects.'/a']\n");
    write(home, ".claude.json", r#"{"visits":3}"#);
    fs::create_dir_all(home.join("home/.pi/agent")).unwrap();
    write(wanted.path(), ".gemini/GEMINI.md", "Hello.");
    write(wanted.path(), ".claude/commands/go.md", "Go.");
    fs::create_dir_all(home.join("home/.claude/commands/go.md/a")).unwrap();
    symlink("nowhere", home.join("home/.claude/hooks")).unwrap();

    let read = |host: &Host| read(&host.sources()).unwrap();
    let differences = compare(&read(&wanted), &read(&found));
    let what = |agent: &str, item: &str| {
        let mut all = differences.iter();
        let found = all.find(|one| (one.agent.as_str(), one.item.as_str()) == (agent, item));
        found.unwrap_or_else(|| panic!("{item} in {differences:?}"))
    };
    assert_eq!(what("Codex", "").what, What::Extra);
    assert_eq!(what("Gemini", "").what, What::Missing);
    assert_eq!(what("Claude Code", ".claude.json").what, What::Missing);
    assert_eq!(what("Shared", "skills/more").what, What::Extra);
    assert_eq!(
        what("Shared", "skills/build").parts[0].name,
        "SKILL.md",
        "names the file"
    );
    let text = skep::setups::describe(&differences, true);
    for line in [
        "Codex\n  is only set up here",
        "  settings.json differs",
        "      model: sonnet here, opus there",
        "      permissions.allow: Read: nothing here, yes there",
        "      - Look in ~/repos.\n      + Ask first.",
        "      env.REGION: hidden #",
        "  commands/go.md differs",
        "      SKILL.md: content #",
    ] {
        assert!(text.contains(line), "{line} in {text}");
    }
    assert!(!text.contains(" eu ") && !text.contains(" us "), "{text}");
}

#[test]
fn what_is_too_long_to_compare_says_so() {
    let (wanted, found) = (machine(), machine());
    let long = "é".repeat(140_000);
    let key = ["sk", "ant", "api03"].join("-");
    let many = |word: &str| -> String { (0..2500).map(|at| format!("{word}{at}\n")).collect() };
    for (host, end, word) in [(&wanted, "a", "there"), (&found, "b", "here")] {
        let home = host.path();
        write(home, ".claude/CLAUDE.md", &format!("{long}{end}"));
        write(home, ".codex/AGENTS.md", &many(word));
        let secret = format!("Use {key}-{}", format!("{end}1C3").repeat(9));
        write(home, ".gemini/GEMINI.md", &secret);
        write(home, ".agents/skills/.cache/x", word);
    }
    for at in 0..5001 {
        write(found.path(), &format!(".agents/skills/build/{at}"), "");
    }
    let read = |host: &Host| read(&host.sources()).unwrap();
    let (wanted, found) = (read(&wanted), read(&found));
    let text = skep::setups::describe(&compare(&wanted, &found), true);
    for line in [
        "2500 lines there and 2500 here are too many to compare",
        "skills/build cannot be read\n      more than 5000 files",
    ] {
        assert!(text.contains(line), "{line} in {text}");
    }
    let hidden = "only in a hidden secret, blank space or past what is compared";
    assert_eq!(text.matches(hidden).count(), 2, "{text}");
    assert!(!text.contains(".cache") && !text.contains(&key), "{text}");
}

#[test]
fn what_cannot_be_read_is_not_called_the_same() {
    let (wanted, found) = (machine(), machine());
    let home = found.path().join("home");
    fs::remove_file(home.join(".claude/CLAUDE.md")).unwrap();
    fs::create_dir(home.join(".claude/CLAUDE.md")).unwrap();
    symlink("nowhere", home.join(".agents/skills/broken")).unwrap();
    write(found.path(), ".claude/agents", "not a folder");
    write(found.path(), ".claude/settings.json", "{ broken");
    let read = |host: &Host| read(&host.sources()).unwrap();
    let setup = read(&found);
    assert!(setup["Shared"]["skills/broken"].error.is_some());
    assert!(setup["Claude Code"]["agents"].error.is_some());
    let text = skep::setups::describe(&compare(&read(&wanted), &setup), true);
    assert!(text.contains("CLAUDE.md cannot be read\n      /"), "{text}");
    assert!(text.contains("  settings.json differs"), "{text}");
    let nowhere = Sources {
        home: None,
        ..found.sources()
    };
    assert!(skep::setups::read(&nowhere).is_err());
}

#[test]
fn a_machine_that_only_reports_learns_nothing() {
    let (server, tower, guest) = (one_card(), machine(), machine());
    let hub = hub(&server);
    let url = format!("http://{hub}");
    let add = |name: &str, more: &[&str]| {
        let args = [&["hub", "add", name], more].concat();
        server.skep(&args).unwrap().text
    };
    let tokens = [add("tower", &[]), add("guest", &["--only-reports"])];
    for (host, token) in [&tower, &guest].into_iter().zip(&tokens) {
        host.script("bin/curl", "PATH=/usr/bin:/bin exec curl \"$@\"");
        fs::write(host.path().join("proc/stat"), "cpu  4 0 0 4 0 0 0 0\n").unwrap();
        join(&host.sources(), &url, token).unwrap();
        host.skep(&["agent", "--once"]).unwrap();
    }
    server.skep(&["hub", "baseline", "tower"]).unwrap();
    let error = guest.skep(&["drift", "--lines"]).unwrap_err();
    assert_eq!(error, format!("{url}: guest may only report to this hub"));
    let token = |at: usize| format!("Authorization: Bearer {}\r\n", tokens[at]);
    for asked in [
        "GET /api/setup",
        "GET /api/work",
        "POST /api/work",
        "POST /api/jobs",
        "GET /api/jobs/a/log",
    ] {
        assert_eq!(ask(&hub, asked, &token(1), "{}").status, 403, "{asked}");
    }
    assert_eq!(ask(&hub, "GET /api/setup", &token(0), "").status, 200);
    let page = ask(&hub, "GET /api/state", &log_in(&hub), "").body;
    assert_eq!(page["machines"].as_array().unwrap().len(), 2);
    let page = ask(&hub, "GET /api/setups", &log_in(&hub), "").body;
    assert!(page["machines"]["guest"].is_object());

    server.skep(&["hub", "remove", "guest"]).unwrap();
    let trusted = format!("Authorization: Bearer {}\r\n", add("guest", &[]));
    assert_eq!(ask(&hub, "GET /api/setup", &trusted, "").status, 200);
}

#[test]
fn a_machine_learns_from_the_hub_how_it_differs() {
    let (server, tower, laptop) = (one_card(), machine(), machine());
    write(laptop.path(), ".claude/CLAUDE.md", "Be brief.\n");
    let hub = hub(&server);
    let url = format!("http://{hub}");
    let mut tokens = Vec::new();
    for (name, host) in [("tower", &tower), ("laptop", &laptop)] {
        let token = server.skep(&["hub", "add", name]).unwrap().text;
        host.script("bin/curl", "PATH=/usr/bin:/bin exec curl \"$@\"");
        fs::write(host.path().join("proc/stat"), "cpu  4 0 0 4 0 0 0 0\n").unwrap();
        join(&host.sources(), &url, &token).unwrap();
        tokens.push(token);
    }
    let drift = |host: &Host, args: &[&str]| host.skep(&[&["drift"], args].concat()).unwrap().text;
    assert!(drift(&laptop, &[]).starts_with("no machine is the baseline"));
    assert!(server.skep(&["hub", "baseline", "nobody"]).is_err());
    server.skep(&["hub", "baseline", "tower"]).unwrap();
    assert!(drift(&laptop, &[]).starts_with("tower is the baseline and has not"));

    tower.skep(&["agent", "--once"]).unwrap();
    assert!(drift(&tower, &[]).starts_with("this machine is the baseline"));
    let text = drift(&laptop, &["--lines"]);
    assert!(text.starts_with("compared with tower, read "), "{text}");
    assert!(text.ends_with("  CLAUDE.md differs\n      - Look in ~/repos."));
    let value: Value = serde_json::from_str(&drift(&laptop, &["--json"])).unwrap();
    let mine = &value["machines"]["laptop"]["differences"];
    assert_eq!(mine[0]["item"], "CLAUDE.md");
    let agents = serde_json::json!(["Claude Code", "Shared"]);
    assert_eq!(value["machines"]["laptop"]["agents"], agents);
    assert_eq!(value["baseline_agents"], agents);
    assert!(value["machines"]["tower"].is_null());

    let settings = laptop.path().join("config.toml");
    fs::write(&settings, "[setups]\nshare = false\n").unwrap();
    write(laptop.path(), ".claude/CLAUDE.md", "Something else.\n");
    assert_eq!(drift(&laptop, &["--lines"]).lines().count(), 4, "not sent");
    fs::remove_file(&settings).unwrap();
    write(
        laptop.path(),
        ".claude/CLAUDE.md",
        "Be brief.
Look in ~/repos.
",
    );
    assert_eq!(
        drift(&laptop, &[]).lines().last(),
        Some("the same as tower")
    );
    let page = ask(&hub, "GET /api/setups", &log_in(&hub), "").body;
    assert_eq!(page["baseline"], "tower");
    let token = format!("Authorization: Bearer {}\r\n", tokens[0]);
    assert_eq!(ask(&hub, "POST /api/setup", &token, "{").status, 400);
    let (hears, _) = start(laptop.sources(), &["agent"]);
    let told = hears.recv_timeout(Duration::from_secs(10)).unwrap();
    assert_eq!(told, "reporting to the hub");

    std::thread::sleep(Duration::from_millis(500));
    write(laptop.path(), ".claude/CLAUDE.md", "Changed.\n");
    let cookie = log_in(&hub);
    let is_told = || {
        let page = ask(&hub, "GET /api/setups", &cookie, "").body;
        page["machines"]["laptop"]["differences"][0]["item"] == "CLAUDE.md"
    };
    let until = Instant::now() + Duration::from_secs(20);
    while !is_told() {
        assert!(Instant::now() < until, "the hub was not told");
        std::thread::sleep(Duration::from_millis(50));
    }

    server.skep(&["hub", "remove", "tower"]).unwrap();
    assert!(drift(&laptop, &[]).starts_with("no machine is the baseline"));
    server.skep(&["hub", "add", "tower"]).unwrap();
    assert!(drift(&laptop, &[]).starts_with("no machine is the baseline"));
}

#[test]
fn the_binary_reports_and_compares_through_the_hub() {
    let (server, tower, laptop) = (one_card(), machine(), machine());
    write(laptop.path(), ".claude/CLAUDE.md", "Be brief.\n");
    let hub = hub(&server);
    let ask_for = |host: &Host, args: &[&str], typed: &str| {
        host.script("bin/curl", "PATH=/usr/bin:/bin exec curl \"$@\"");
        fs::copy(
            host.path().join("nvidia-smi"),
            host.path().join("bin/nvidia-smi"),
        )
        .unwrap();
        let mut child = Command::new(program())
            .args(args)
            .env("HOME", host.path().join("home"))
            .env("PATH", host.path().join("bin"))
            .env("XDG_STATE_HOME", host.path().join("state"))
            .env("XDG_CONFIG_HOME", host.path().join("config"))
            .env_remove("SKEP_JOB")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(typed.as_bytes()).unwrap();
        drop(stdin);
        let output = child.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&output.stderr).into_owned();
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            said,
        )
    };
    let url = format!("http://{hub}");
    for (name, host) in [("tower", &tower), ("laptop", &laptop)] {
        let token = server.skep(&["hub", "add", name]).unwrap().text;
        let (code, _, said) = ask_for(host, &["join", &url], &format!("{token}\n"));
        assert_eq!(code, Some(0), "{said}");
    }
    server.skep(&["hub", "baseline", "tower"]).unwrap();
    let (code, _, said) = ask_for(&tower, &["agent", "--once"], "");
    assert_eq!(code, Some(0), "{said}");
    let (_, told, said) = ask_for(&laptop, &["drift", "--lines"], "");
    assert!(
        told.starts_with("compared with tower, read "),
        "{told}{said}"
    );
    assert!(
        told.contains("  CLAUDE.md differs\n      - Look in ~/repos."),
        "{told}"
    );
    let page = ask(&hub, "GET /api/state", &log_in(&hub), "").body;
    let machines = page["machines"].as_array().unwrap();
    let report = &machines.iter().find(|m| m["name"] == "tower").unwrap()["report"];
    assert_eq!(report["error"], Value::Null, "{report}");
    assert_eq!(report["cards"][0]["name"], "Card");
    assert!(report["ram_free"].is_u64(), "{report}");

    let (code, _, said) = ask_for(&laptop, &["join", &url], "made-up\n");
    assert_eq!(code, Some(2), "{said}");
}
