use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use serde_json::json;
use skep::{
    agent::{Link, join, link},
    hub::jobs::Order,
    machine::{Sources, Space},
    project::snapshot,
    remote::{self, Screen},
    web::{Failed, Send, Wait},
    worker,
};

use crate::{
    Host,
    hub::{ask, start, working},
    one_card, program,
};

const ONLY_COMMAND: &str = r#"echo "$*" >> "$0.args"; while [ "$1" != -- ]; do shift; done
shift; exec "$@""#;
const SAME_FOLDERS: &str = r#"while [ "$1" != -- ]; do
case $1 in --bind) code=$2 ;; --chdir) folder=${2#/work/} ;; esac
shift; done
shift; cd "$code/../$folder" && exec "$@""#;

struct Fleet {
    hub: Host,
    address: String,
    worker: Host,
    sender: Host,
    app: PathBuf,
}

fn at(host: &Host, poll: u64) -> Sources {
    Sources {
        curl: "curl".into(),
        program: host.path().join("bin/skep"),
        bwrap: host.path().join("bin/bwrap"),
        poll: Duration::from_millis(poll),
        ..host.sources()
    }
}

fn git(folder: &Path, words: &[&str]) -> String {
    let done = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["-c", "user.name=a", "-c", "user.email=a@b"])
        .args(["-c", "commit.gpgSign=false"])
        .args(words)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(done.status.success(), "{words:?}: {done:?}");
    String::from_utf8(done.stdout).unwrap().trim().to_owned()
}

fn fleet(poll: u64, settings: &str) -> Fleet {
    let (hub, worker, sender) = (working(), working(), working());
    worker.script("bin/skep", ONLY_COMMAND);
    worker.script("bin/bwrap", SAME_FOLDERS);
    fs::write(worker.path().join("config.toml"), settings).unwrap();
    hub.skep(&["hub", "password"]).unwrap();
    let left_over = hub.path().join("state/skep/hub/jobs/old");
    fs::create_dir_all(&left_over).unwrap();
    let listen = &["hub", "serve", "--listen", "127.0.0.1:0"];
    let (hears, _) = start(at(&hub, poll), listen);
    let told = hears.recv_timeout(Duration::from_secs(10)).unwrap();
    let address = told.rsplit_once("//").unwrap().1.to_owned();
    assert!(!left_over.exists());
    for (name, host) in [("tower", &worker), ("laptop", &sender)] {
        let token = hub.skep(&["hub", "add", name]).unwrap().text;
        join(&at(host, poll), &format!("http://{address}"), &token).unwrap();
    }
    let app = sender.path().join("app");
    fs::create_dir_all(app.join("web")).unwrap();
    git(&app, &["init", "-q"]);
    git(
        &app,
        &["remote", "add", "origin", "https://a:b@example.com/me/app"],
    );
    fs::write(app.join(".gitignore"), "cache\n").unwrap();
    fs::write(app.join("web/kept"), "one").unwrap();
    git(&app, &["add", "-A"]);
    git(&app, &["commit", "-qm", "first"]);
    Fleet {
        hub,
        address,
        worker,
        sender,
        app,
    }
}

fn order(command: &str) -> Order {
    Order {
        on: "any".into(),
        command: ["sh", "-c", command].map(str::to_owned).to_vec(),
        ram: "1G".parse().unwrap(),
        ..Order::default()
    }
}

#[derive(Debug, Default)]
struct Shown {
    out: String,
    err: String,
    told: Vec<String>,
}

fn send(sources: &Sources, folder: &Path, order: Order) -> (Result<u8, String>, Shown) {
    let (mut out, mut err, mut told) = (Vec::new(), Vec::new(), Vec::new());
    let mut screen = Screen {
        out: &mut out,
        err: &mut err,
    };
    let mut tell = |text: &str| told.push(text.to_owned());
    let code = remote::send(sources, folder, order, &mut screen, &mut tell);
    let shown = Shown {
        out: String::from_utf8(out).unwrap(),
        err: String::from_utf8(err).unwrap(),
        told,
    };
    (code, shown)
}

struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Fleet {
    fn send(&self, poll: u64, order: Order) -> (Result<u8, String>, Shown) {
        send(&at(&self.sender, poll), &self.app.join("web"), order)
    }

    fn works(&self, sources: Sources) {
        let link = link(&sources).unwrap();
        thread::spawn(move || worker::keep_working(&sources, &link));
    }

    fn reports_again(&self) {
        let sources = at(&self.worker, 100);
        let link = link(&sources).unwrap();
        skep::agent::send(&sources, &link, &Default::default()).unwrap();
    }

    fn jobs_left(&self) -> usize {
        let folder = self.hub.path().join("state/skep/hub/jobs");
        fs::read_dir(folder).map_or(0, Iterator::count)
    }
}

const TAKES: &str = "[jobs]\nprojects = [\"example.com/me/*\"]\nread = [\"~/.tools\"]\n";

#[test]
fn a_job_runs_on_another_machine_as_if_it_ran_here() {
    let fleet = fleet(100, TAKES);
    fleet.works(at(&fleet.worker, 100));
    fs::write(fleet.app.join("web/kept"), "two").unwrap();
    fs::write(fleet.app.join("web/fresh"), "new").unwrap();

    let first = Order {
        bring: vec!["made".into(), "./missing".into()],
        cpus: 2,
        alone: true,
        max_wait: Some(90),
        ..order(
            "cat kept fresh; echo oops >&2; echo warm > ../cache; mkdir made; echo it > made/it",
        )
    };
    let (code, shown) = fleet.send(100, first);
    assert_eq!((code, &shown.out[..]), (Ok(125), "twonew"), "{shown:?}");
    assert!(shown.err.contains("oops\n"), "{shown:?}");
    assert!(shown.err.contains("missing"), "{shown:?}");
    assert_eq!(
        shown.told,
        [
            "sent to tower with 2 changed files",
            "tower: not everything could be brought back"
        ]
    );
    assert_eq!(
        fs::read_to_string(fleet.app.join("web/made/it")).unwrap(),
        "it\n"
    );
    let args = fs::read_to_string(fleet.worker.path().join("bin/skep.args")).unwrap();
    let asked = "run --ram 1G --vram 0K --disk 0K --cpus 2 --sandbox {";
    assert!(args.starts_with(asked), "{args}");
    assert!(args.contains("--alone --max-wait 90s -- sh -c"), "{args}");
    assert!(args.contains("home/.tools\"]"), "{args}");

    fleet.reports_again();
    fs::remove_file(fleet.app.join("web/fresh")).unwrap();
    fs::remove_dir_all(fleet.app.join("web/made")).unwrap();
    let second = Order {
        bring: vec!["missing".into()],
        ..order("ls; cat ../cache; git status --short; exit 9")
    };
    let (code, shown) = fleet.send(100, second);
    assert_eq!(code, Ok(9), "{shown:?}");
    assert_eq!(shown.out, "kept\nwarm\n M kept\n");
    assert_eq!(shown.told[0], "sent to tower with 1 changed file");
    let (code, _) = fleet.send(100, order("kill $$"));
    assert_eq!(code, Ok(143));
    assert_eq!(fleet.jobs_left(), 0);
    let known = fleet
        .worker
        .path()
        .join("state/skep/work/example.com~me~app");
    let left = || fs::read_dir(known.join("jobs")).unwrap().count();
    let since = Instant::now();
    while left() > 0 {
        assert!(since.elapsed() < Duration::from_secs(10), "not cleaned up");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_job_ends_when_a_side_goes_away() {
    let fleet = fleet(50, TAKES);
    let (code, _) = fleet.send(50, order("true"));
    assert_eq!(code, Ok(125), "nobody took the job");

    fleet.reports_again();
    fleet.works(at(&fleet.worker, 50));
    let long = format!(
        "echo $$ > {}; exec sleep 60",
        fleet.worker.path().join("pid").display()
    );
    let mut screen = Screen {
        out: &mut Closed,
        err: &mut Closed,
    };
    let code = remote::send(
        &at(&fleet.sender, 50),
        &fleet.app,
        order(&format!("echo started; {long}")),
        &mut screen,
        &mut |_| {},
    );
    let error = code.unwrap_err();
    assert!(error.starts_with("cannot show the output"), "{error}");
    let pid = || fs::read_to_string(fleet.worker.path().join("pid")).unwrap_or_default();
    let since = Instant::now();
    let runs = || pid().trim().is_empty() || Path::new("/proc").join(pid().trim()).exists();
    while runs() {
        assert!(since.elapsed() < Duration::from_secs(30), "still runs");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn jobs_of_one_project_take_turns() {
    let fleet = fleet(50, TAKES);
    fleet.works(at(&fleet.worker, 50));
    let place = fleet
        .worker
        .path()
        .join("state/skep/work/example.com~me~app");
    fs::create_dir_all(&place).unwrap();
    let lock = fs::File::create(place.join("lock")).unwrap();
    lock.lock().unwrap();
    let (freed, waits) = mpsc::channel();
    thread::scope(|scope| {
        scope.spawn(|| {
            let is_here = || fs::read_dir(place.join("jobs")).is_ok_and(|jobs| jobs.count() > 0);
            let since = Instant::now();
            while !is_here() && since.elapsed() < Duration::from_secs(30) {
                thread::sleep(Duration::from_millis(10));
            }
            thread::sleep(Duration::from_millis(500));
            freed.send(()).unwrap();
            lock.unlock().unwrap();
        });
        let (code, shown) = fleet.send(50, order("true"));
        assert_eq!(code, Ok(0));
        assert!(waits.try_recv().is_ok(), "did not wait");
        assert!(shown.err.contains("another job of this project on tower"));
    });
}

#[test]
fn a_job_can_leave_while_it_waits_for_its_turn() {
    let fleet = fleet(50, TAKES);
    let place = fleet
        .worker
        .path()
        .join("state/skep/work/example.com~me~app");
    fs::create_dir_all(&place).unwrap();
    let lock = fs::File::create(place.join("lock")).unwrap();
    lock.lock().unwrap();
    fleet.works(at(&fleet.worker, 50));
    let mut screen = Screen {
        out: &mut Closed,
        err: &mut Closed,
    };
    let sender = at(&fleet.sender, 50);
    let left = remote::send(&sender, &fleet.app, order("true"), &mut screen, &mut |_| {});
    assert!(left.unwrap_err().starts_with("cannot show the output"));
    let since = Instant::now();
    while fs::read_dir(place.join("jobs")).unwrap().count() > 0 {
        assert!(since.elapsed() < Duration::from_secs(30), "still waits");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_job_taken_by_an_agent_that_went_away_is_offered_again() {
    let fleet = fleet(50, TAKES);
    let me = link(&at(&fleet.worker, 50)).unwrap();
    thread::scope(|scope| {
        let sending = scope.spawn(|| fleet.send(50, order("true")));
        let mut taken = serde_json::Value::Null;
        while taken.is_null() {
            taken = by_hand(&fleet, &me, "GET /api/work", "");
        }
        fleet.works(at(&fleet.worker, 50));
        let (code, shown) = sending.join().unwrap();
        assert_eq!(code, Ok(0), "{shown:?}");
    });
}

#[test]
fn a_machine_refuses_what_it_does_not_take() {
    let fleet = fleet(
        50,
        "[jobs]\nprojects = [\"example.com/me/app\"]\nram = \"2G\"\ncpus = 1\n",
    );
    let refused = |order: Order| fleet.send(50, order).0.unwrap_err();
    let error = refused(Order {
        on: "nowhere".into(),
        ..order("true")
    });
    assert!(error.contains("knows no machine named nowhere"), "{error}");
    let error = refused(Order {
        ram: "3G".parse().unwrap(),
        ..order("true")
    });
    assert!(error.contains("laptop takes no jobs"), "{error}");
    assert!(
        error.contains("tower gives a job 2 GiB of RAM at most"),
        "{error}"
    );
    let error = refused(Order {
        bring: vec!["../out".into()],
        ..order("true")
    });
    assert!(error.contains("not a path inside"), "{error}");

    fleet.works(Sources {
        space: |_| {
            Ok(Space {
                total: "100G".parse()?,
                free: "1G".parse()?,
            })
        },
        ..at(&fleet.worker, 50)
    });
    let (code, shown) = fleet.send(50, order("exec sleep 60"));
    assert_eq!(code, Ok(125));
    assert!(
        shown.told[1].contains("only 1 GiB of disk is left"),
        "{shown:?}"
    );

    for (settings, why) in [
        (
            "[jobs]\nprojects = [\"example.com/you\"]\n",
            "does not take jobs of",
        ),
        (
            "[jobs]\nprojects = [\"*\"]\nram = \"1M\"\n",
            "1 MiB of RAM at most",
        ),
    ] {
        fs::write(fleet.worker.path().join("config.toml"), settings).unwrap();
        let (code, shown) = fleet.send(50, order("true"));
        assert_eq!(code, Ok(125));
        assert!(shown.told[1].contains(why), "{shown:?}");
    }
}

#[test]
fn a_project_must_be_one_that_can_be_sent() {
    let fleet = fleet(50, TAKES);
    let refused = |folder: &Path| {
        let sources = at(&fleet.sender, 50);
        send(&sources, folder, order("true")).0.unwrap_err()
    };
    let bare = fleet.sender.path().join("bare");
    fs::create_dir(&bare).unwrap();
    assert!(refused(&bare).contains("only a git project can be sent"));
    git(&bare, &["init", "-q"]);
    assert!(refused(&bare).contains("no `origin`"));
    let url = format!("file://{}", fleet.app.display());
    git(
        &bare,
        &["remote", "add", "origin", "https://example.com/me/app"],
    );
    assert!(!refused(&bare).is_empty(), "nothing was committed");
    git(&fleet.app, &["commit", "-qm", "second", "--allow-empty"]);
    git(
        fleet.sender.path(),
        &["clone", "-q", "--depth", "1", &url, "shallow"],
    );
    assert!(refused(&fleet.sender.path().join("shallow")).contains("is shallow"));
}

#[test]
fn a_job_is_only_open_to_its_two_machines() {
    let fleet = fleet(100, TAKES);
    let sender = link(&at(&fleet.sender, 100)).unwrap();
    let worker = link(&at(&fleet.worker, 100)).unwrap();
    let as_one = |link: &Link, request: &str, body: &str| {
        let head = format!("Authorization: Bearer {}\r\n", link.token);
        ask(&fleet.address, request, &head, body).status
    };
    let head = format!("Authorization: Bearer {}\r\n", sender.token);
    let wanted = Order {
        on: "tower".into(),
        ..order("true")
    };
    let mut wanted = json!(wanted);
    wanted["snapshot"]["project"] = "example.com/me/app".into();
    let opened = ask(&fleet.address, "POST /api/jobs", &head, &wanted.to_string());
    assert_eq!(opened.status, 200);
    let id = opened.body["id"].as_str().unwrap();
    let job = format!("/api/jobs/{id}");

    assert_eq!(ask(&fleet.address, "GET /api/work", "", "").status, 401);
    assert_eq!(as_one(&sender, "POST /api/jobs", "{"), 400);
    assert_eq!(as_one(&worker, &format!("POST {job}/code"), "x"), 404);
    assert_eq!(as_one(&sender, &format!("POST {job}/code"), "x"), 200);
    assert_eq!(as_one(&sender, &format!("POST {job}/log"), "x"), 404);
    assert_eq!(as_one(&sender, &format!("GET {job}/code"), ""), 404);
    assert_eq!(as_one(&worker, "GET /api/work", ""), 200);
    assert_eq!(as_one(&sender, &format!("POST {job}/files"), "x"), 404);
    assert_eq!(as_one(&worker, &format!("POST {job}/files"), "x"), 200);
    assert_eq!(as_one(&worker, &format!("GET {job}/files"), ""), 404);
    assert_eq!(as_one(&worker, &format!("POST {job}/log?at=0"), "abc"), 200);
    assert_eq!(as_one(&worker, &format!("POST {job}/log?at=0"), "abc"), 200);
    assert_eq!(as_one(&worker, &format!("POST {job}/log?at=9"), "abc"), 409);
    let long = "x".repeat((1 << 20) + 1);
    assert_eq!(as_one(&worker, &format!("POST {job}/log?at=3"), &long), 400);
    assert_eq!(as_one(&worker, &format!("GET {job}/log"), ""), 404);
    let log = skep::agent::call(
        &at(&fleet.sender, 100),
        &sender,
        &format!("{job}/log?from=1"),
        Send::Nothing,
        None,
        Wait::Seconds(5),
    );
    assert_eq!(log, Ok(b"bc".to_vec()));
    assert_eq!(as_one(&worker, &format!("POST {job}/stop"), ""), 200);
    assert_eq!(fleet.jobs_left(), 1);
    assert_eq!(as_one(&sender, &format!("POST {job}/stop"), ""), 200);
    assert_eq!(fleet.jobs_left(), 0);
    assert_eq!(as_one(&sender, &format!("PUT {job}"), ""), 404);
    let gone = skep::agent::call(
        &at(&fleet.sender, 100),
        &sender,
        &format!("{job}/files"),
        Send::Nothing,
        Some(&fleet.sender.path().join("saved")),
        Wait::WhileItMoves,
    );
    let Err(Failed::Refused(why)) = gone else {
        panic!("{gone:?}")
    };
    assert!(why.contains("no longer has this job"), "{why}");
}

#[test]
fn a_job_ends_when_the_hub_goes_away() {
    let fleet = fleet(50, TAKES);
    let deaf = |host: &Host| {
        let curl = r#"asked=$(cat); case $asked in *"/log?"*) echo offline >&2; exit 7 ;; esac
printf '%s' "$asked" | exec curl "$@""#;
        Sources {
            curl: host.script("bin/deaf", curl).into(),
            ..at(host, 50)
        }
    };
    fleet.works(deaf(&fleet.worker));
    let send = |sources: &Sources| send(sources, &fleet.app, order("exec sleep 60")).0;
    assert_eq!(send(&at(&fleet.sender, 50)), Ok(125), "the worker is gone");
    fleet.reports_again();
    let error = send(&deaf(&fleet.sender)).unwrap_err();
    assert!(error.ends_with("offline"), "{error}");
}

#[test]
fn an_edit_in_the_second_of_the_last_commit_is_sent() {
    let fleet = fleet(50, TAKES);
    let file = fleet.app.join("web/kept");
    let same = fs::metadata(&file).unwrap().modified().unwrap();
    fs::write(&file, "two").unwrap();
    let dated = |path: &Path| {
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(same).unwrap();
    };
    dated(&file);
    dated(&fleet.app.join(".git/index"));
    thread::sleep(Duration::from_millis(1100));
    let spare = fleet.sender.path().join("spare");
    assert_eq!(snapshot(&fleet.app, &spare).unwrap().changed, 1);
}

#[test]
fn a_machine_without_a_hub_cannot_send() {
    let args = ["--ram", "1G", "--on", "any", "--bring", "out", "--", "make"];
    let (code, text) = one_card().run(&args, &mut |_| {}).unwrap_err();
    assert_eq!(code, 125);
    assert!(text.contains("run `skep join <url>` first"), "{text}");
}

fn by_hand(fleet: &Fleet, link: &Link, path: &str, body: &str) -> serde_json::Value {
    let head = format!("Authorization: Bearer {}\r\n", link.token);
    let answer = ask(&fleet.address, path, &head, body);
    assert_eq!(answer.status, 200, "{path}");
    answer.body
}

#[test]
fn a_worker_survives_what_the_hub_sends() {
    let fleet = fleet(50, TAKES);
    let sources = at(&fleet.sender, 50);
    let me = link(&sources).unwrap();
    fleet.works(at(&fleet.worker, 50));
    let some = "0".repeat(40);
    for (project, commit, why) in [
        ("example.com/me/app", "--help", "does not name its commit"),
        ("example.com/me/app", &some[..], "did not arrive whole"),
        (
            "example.com/me/../../up",
            &some[..],
            "tower stopped answering",
        ),
    ] {
        fleet.reports_again();
        let mut wanted = json!(order("true"));
        wanted["snapshot"] =
            json!({"project": project, "folder": "", "head": commit, "files": commit});
        let opened = by_hand(&fleet, &me, "POST /api/jobs", &wanted.to_string());
        let job = format!("/api/jobs/{}", opened["id"].as_str().unwrap());
        by_hand(&fleet, &me, &format!("POST {job}/code"), "nonsense");
        let mut log = Vec::new();
        while log.is_empty() {
            let path = format!("{job}/log?from=0");
            let wait = Wait::Seconds(5);
            log = skep::agent::call(&sources, &me, &path, Send::Nothing, None, wait).unwrap();
        }
        let log = String::from_utf8_lossy(&log).into_owned();
        assert!(log.contains(why) && log.contains(r#""code":125"#), "{log}");
    }

    let fleet = self::fleet(50, TAKES);
    fleet.works(Sources {
        program: "/nonexistent/skep".into(),
        ..at(&fleet.worker, 50)
    });
    let (code, shown) = fleet.send(50, order("true"));
    assert_eq!(code, Ok(125));
    assert!(shown.told[1].contains("/nonexistent/skep: "), "{shown:?}");
}

#[test]
fn damaged_results_are_an_error() {
    let fleet = fleet(50, TAKES);
    let me = link(&at(&fleet.worker, 50)).unwrap();
    thread::scope(|scope| {
        let wanted = Order {
            bring: vec!["out".into()],
            ..order("true")
        };
        let sending = scope.spawn(|| fleet.send(50, wanted).0);
        let mut taken = serde_json::Value::Null;
        while taken.is_null() {
            taken = by_hand(&fleet, &me, "GET /api/work", "");
        }
        let job = format!("/api/jobs/{}", taken["id"].as_str().unwrap());
        by_hand(&fleet, &me, &format!("POST {job}/files"), "nonsense");
        let end = json!({"code": 0, "files": true}).to_string();
        let size = char::from(u8::try_from(end.len()).unwrap());
        let log = format!("\u{3}\0\0\0{size}{end}");
        by_hand(&fleet, &me, &format!("POST {job}/log?at=0&end=1"), &log);
        let error = sending.join().unwrap().unwrap_err();
        assert!(error.starts_with("cannot unpack the results"), "{error}");
    });
}

const NO_LIMIT: &str = r#"while [ "$1" != -- ]; do shift; done; shift; exec "$@""#;

fn as_program(host: &Host, folder: &Path, args: &[&str]) -> Command {
    let own = |name: &str| host.path().join(name);
    fs::copy(own("nvidia-smi"), own("bin/nvidia-smi")).unwrap();
    host.script("bin/systemd-run", NO_LIMIT);
    let mut command = Command::new(program());
    command
        .args(args)
        .current_dir(folder)
        .env("HOME", own("home"))
        .env("PATH", format!("{}:/usr/bin:/bin", own("bin").display()))
        .env("XDG_STATE_HOME", own("state"))
        .env("XDG_CONFIG_HOME", own("config"))
        .env_remove("SKEP_JOB")
        .stdin(Stdio::null());
    command
}

#[test]
fn the_binary_runs_jobs_of_another_machine() {
    let fleet = fleet(1000, TAKES);
    let (worker, web) = (&fleet.worker, fleet.app.join("web"));
    fs::remove_file(worker.path().join("bin/skep")).unwrap();
    fs::create_dir_all(worker.path().join("config/skep")).unwrap();
    fs::write(worker.path().join("config/skep/config.toml"), TAKES).unwrap();
    fs::write(web.join("kept"), "two").unwrap();
    let mut agent = as_program(worker, worker.path(), &["agent"]);
    let mut agent = agent
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let run = |more: &[&str], command: &str| {
        let args = ["run", "--on", "tower", "--ram", "1M", "--max-wait", "60s"];
        let args = [&args[..], more, &["--", "sh", "-c", command]].concat();
        let output = as_program(&fleet.sender, &web, &args)
            .env("GIT_DIR", "/nowhere")
            .output()
            .unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        (
            output.status.code(),
            text(&output.stdout),
            text(&output.stderr),
        )
    };
    let made = "cat kept; echo oops >&2; echo warm > ../cache; mkdir made; echo it > made/it";
    let (code, out, err) = run(&["--bring", "made"], made);
    assert_eq!((code, &out[..]), (Some(0), "two"), "{err}");
    assert!(err.contains("sent to tower with 1 changed file"), "{err}");
    assert!(err.contains("oops\n"), "{err}");
    assert_eq!(fs::read_to_string(web.join("made/it")).unwrap(), "it\n");
    fs::remove_dir_all(web.join("made")).unwrap();

    let (code, out, err) = run(&[], "ls; cat ../cache; git status --short; exit 9");
    assert_eq!(
        (code, &out[..]),
        (Some(9), "kept\nwarm\n M kept\n"),
        "{err}"
    );
    let (code, _, err) = run(&["--bring", "../out"], "true");
    assert_eq!(code, Some(125));
    assert!(err.contains("is not a path inside the project"), "{err}");
    agent.kill().unwrap();
    agent.wait().unwrap();
}
