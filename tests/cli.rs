#[path = "cli/activity.rs"]
mod activity;
#[path = "cli/hub.rs"]
mod hub;
#[path = "cli/mac.rs"]
mod mac;
#[path = "cli/remote.rs"]
mod remote;
#[path = "cli/search.rs"]
mod search;
#[path = "cli/setups.rs"]
mod setups;
#[path = "cli/storage.rs"]
mod storage;

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{self, Command},
    thread,
    time::Duration,
};

use clap::Parser;
use skep::{
    cli::{Cli, Failure, Outcome, run},
    machine::{Sources, Space},
    run::now,
};
use tempfile::TempDir;

const MEMINFO: &str = "MemTotal: 67108864 kB\nMemAvailable: 12582912 kB\n";

/// The program under test, which is the one written in Blood when `SKEP_PROGRAM` names it.
fn program() -> String {
    std::env::var("SKEP_PROGRAM").unwrap_or_else(|_| env!("CARGO_BIN_EXE_skep").into())
}

struct Host(TempDir);

#[derive(Debug)]
struct Reply {
    text: String,
    code: u8,
}

impl Host {
    fn new(smi: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("meminfo"), MEMINFO).unwrap();
        fs::write(
            dir.path().join("mounts"),
            "1 0 0:1 / / rw - ext4 /dev/sda rw\n",
        )
        .unwrap();
        let host = Self(dir);
        fs::create_dir(host.path().join("bin")).unwrap();
        fs::create_dir(host.path().join("home")).unwrap();
        host.script("bin/make", "");
        host.script("nvidia-smi", smi);
        host.process(process::id());
        host
    }

    fn script(&self, name: &str, text: &str) -> String {
        let program = self.path().join(name);
        let write = r#"printf '#!/bin/sh\n%s\n' "$1" > "$0" && chmod +x "$0""#;
        let written = Command::new("sh")
            .args(["-c", write])
            .arg(&program)
            .arg(text)
            .status();
        assert!(written.unwrap().success());
        program.to_str().unwrap().to_owned()
    }

    fn uses(&self, pid: u32, bytes: u64) {
        let unit = format!("skep-{pid}-7.scope");
        let group = self.path().join("cgroup").join(&unit);
        fs::create_dir_all(&group).unwrap();
        fs::write(
            group.join("memory.stat"),
            format!("anon {bytes}\nshmem 0\n"),
        )
        .unwrap();
        let groups = self.path().join(format!("proc/{pid}/cgroup"));
        fs::write(groups, format!("0::/{unit}\n")).unwrap();
    }

    fn process(&self, pid: u32) {
        let folder = self.path().join("proc").join(pid.to_string());
        fs::create_dir_all(&folder).unwrap();
        let zeros = "0 ".repeat(18);
        fs::write(folder.join("stat"), format!("{pid} (job) S {zeros}7 0")).unwrap();
    }

    fn ram_free(&self, gib: u64) {
        let text = format!("MemTotal: 67108864 kB\nMemAvailable: {} kB\n", gib << 20);
        fs::write(self.path().join("meminfo"), text).unwrap();
    }

    fn queue(&self) -> String {
        fs::read_to_string(self.path().join("run/skep/jobs.json")).unwrap()
    }

    fn queued(&self, jobs: &str) {
        fs::create_dir_all(self.path().join("run/skep")).unwrap();
        fs::write(self.path().join("run/skep/jobs.json"), jobs).unwrap();
    }

    fn sources(&self) -> Sources {
        Sources {
            mac: None,
            meminfo: self.path().join("meminfo"),
            nvidia_smi: self.path().join("nvidia-smi"),
            systemd_run: "systemd-run".into(),
            bwrap: "bwrap".into(),
            kiln: self.path().join("bin/kiln"),
            remuda: self.path().join("bin/remuda"),
            tokengauge: self.path().join("bin/tokengauge"),
            curl: self.path().join("bin/curl"),
            bin: self.path().join("bin"),
            journalctl: self.path().join("bin/journalctl"),
            processes: self.path().join("proc"),
            cgroups: self.path().join("cgroup"),
            runtime: Some(self.path().join("run")),
            state: Some(self.path().join("state")),
            home: Some(self.path().join("home")),
            settings: Some(self.path().join("config.toml")),
            program: "skep".into(),
            path: self.path().join("bin").into(),
            inside_job: false,
            poll: Duration::from_millis(1),
            mounts: self.path().join("mounts"),
            space: |folder| {
                if !folder.exists() {
                    return Err(folder.display().to_string());
                }
                Ok(Space {
                    total: "100G".parse()?,
                    free: "60G".parse()?,
                })
            },
            threads: (0..8).collect(),
            card_chosen: false,
            secret: |_, _| Ok("correct horse battery".into()),
        }
    }

    fn run(&self, args: &[&str], tell: &mut dyn FnMut(&str)) -> Result<Vec<String>, (u8, String)> {
        let cli = Cli::try_parse_from([&["skep", "run"], args].concat()).unwrap();
        match run(&cli, &self.sources(), tell) {
            Ok(Outcome::Become(command)) => Ok(words(&command)),
            Ok(_) => panic!("run printed a reply"),
            Err(Failure { text, code }) => Err((code, text)),
        }
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn skep(&self, args: &[&str]) -> Result<Reply, String> {
        let cli = Cli::try_parse_from([&["skep"], args].concat()).unwrap();
        match run(&cli, &self.sources(), &mut |_| {}) {
            Ok(Outcome::Reply { text, code }) => Ok(Reply { text, code }),
            Ok(_) => panic!("a report started a command"),
            Err(failure) => Err(failure.text),
        }
    }
}

fn words(command: &Command) -> Vec<String> {
    [command.get_program()]
        .into_iter()
        .chain(command.get_args())
        .map(|word| word.to_string_lossy().into_owned())
        .collect()
}

fn one_card() -> Host {
    Host::new("case $1 in *gpu=*) echo '16384, 8192, GPU-1, Card' ;; esac")
}

#[test]
fn shows_what_is_free() {
    let text = one_card().skep(&["machine"]).unwrap().text;
    assert!(text.contains("RAM   12 GiB free of 64 GiB"), "{text}");
    assert!(text.contains("GPU   8 GiB free of 16 GiB (Card)"), "{text}");
}

#[test]
fn gives_programs_exact_bytes() {
    let text = one_card().skep(&["machine", "--json"]).unwrap().text;
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["ram_free"], 12u64 << 30);
    assert_eq!(value["gpus"][0]["vram_free"], 8u64 << 30);
}

#[test]
fn a_job_that_fits_exits_with_zero() {
    let reply = one_card()
        .skep(&["fits", "--ram", "8G", "--vram", "7G"])
        .unwrap();
    assert_eq!((reply.text.as_str(), reply.code), ("fits", 0));
}

#[test]
fn a_job_that_does_not_fit_says_why() {
    let host = one_card();
    let reply = host.skep(&["fits", "--ram", "9G", "--vram", "8G"]).unwrap();
    assert_eq!(reply.code, 1);
    assert_eq!(
        reply.text,
        "RAM: wants 9 GiB, 12 GiB free, 4 GiB kept back\n\
         VRAM: wants 8 GiB, 8 GiB free, 512 MiB kept back"
    );
    let reply = host.skep(&["fits", "--ram", "9G", "--json"]).unwrap();
    let value: serde_json::Value = serde_json::from_str(&reply.text).unwrap();
    assert_eq!(value["fits"], false);
    assert_eq!(value["short"][0]["resource"], "RAM");
}

#[test]
fn a_machine_without_the_nvidia_tool_has_no_gpu() {
    let host = one_card();
    fs::remove_file(host.path().join("nvidia-smi")).unwrap();
    let text = host.skep(&["machine"]).unwrap().text;
    assert!(!text.contains("GPU"), "{text}");
    assert_eq!(host.skep(&["fits", "--vram", "1G"]).unwrap().code, 1);
}

#[test]
fn a_broken_reading_is_an_error_and_not_a_free_machine() {
    let error = |host: &Host| host.skep(&["machine"]).err().unwrap();
    assert!(error(&Host::new("exit 9")).contains("exit status: 9"));
    assert!(error(&Host::new("echo '[N/A], [N/A], GPU-1, Card'")).contains("cannot read"));

    let host = one_card();
    fs::set_permissions(
        host.path().join("nvidia-smi"),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    assert!(error(&host).contains("nvidia-smi"));

    fs::write(host.path().join("meminfo"), "").unwrap();
    assert!(error(&host).contains("no memory totals"));
    fs::remove_file(host.path().join("meminfo")).unwrap();
    assert!(error(&host).contains("meminfo"));

    let missing = one_card().skep(&["machine", "--path", "/nonexistent/folder"]);
    assert!(missing.err().unwrap().contains("/nonexistent/folder"));
}

#[test]
fn the_binary_says_its_version_and_looks_for_a_newer_one() {
    let host = one_card();
    let now = env!("CARGO_PKG_VERSION");
    let latest = format!(r#"echo '{{"tag_name":"v{now}"}}'"#);
    host.script("bin/curl", &latest);
    let says = |option: &str| {
        let output = Command::new(program())
            .arg(option)
            .env(
                "PATH",
                format!("{}:/bin", host.path().join("bin").display()),
            )
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        String::from_utf8(output.stdout).unwrap()
    };
    assert_eq!(says("--version"), format!("skep {now}\n"));
    for option in ["--check-update", "--update"] {
        assert_eq!(says(option), format!("skep {now} is the newest version\n"));
    }
}

#[test]
fn the_binary_separates_a_refusal_from_a_mistake() {
    let skep = |args: &[&str]| {
        Command::new(program())
            .args(args)
            .env("PATH", "")
            .output()
            .unwrap()
    };
    let code = |args: &[&str]| skep(args).status.code();
    assert_eq!(code(&["fits"]), Some(0));
    assert_eq!(code(&["fits", "--ram", "9000T"]), Some(1));
    assert_eq!(code(&["fits", "--ram", "lots"]), Some(2));
    let output = skep(&["machine", "--path", "/nonexistent/folder"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("skep: "));
}

const OTHER: &str = r#"[{"pid":42,"started":7,"ram":8589934592,"vram":0,"running":true}]"#;

#[test]
fn a_command_that_fits_starts_held_to_its_memory() {
    let host = one_card();
    let mut said = Vec::new();
    let words = host
        .run(&["--ram", "8G", "--", "make", "-j", "$$"], &mut |line| {
            said.push(line.to_owned())
        })
        .unwrap();
    assert_eq!(words[0], "systemd-run");
    for option in [
        "--property=MemoryMax=8589934592",
        "--property=MemorySwapMax=0",
        "--property=OOMPolicy=continue",
        "--expand-environment=no",
        "--description=skep job",
    ] {
        assert!(words.iter().any(|word| word == option), "{words:?}");
    }
    let command = ["--", "skep", "__enter", "--", "make", "-j", "$$"];
    assert!(words.ends_with(&command.map(String::from)));
    assert_eq!(
        said,
        ["running with at most 8 GiB of RAM, a process that goes over it is killed"]
    );
    assert!(host.queue().contains(r#""running":true"#));
}

#[test]
fn a_command_waits_until_memory_is_free() {
    let host = one_card();
    host.ram_free(5);
    let mut said = Vec::new();
    host.run(&["--ram", "2G", "--", "make"], &mut |line| {
        said.push(line.to_owned());
        host.ram_free(6);
    })
    .unwrap();
    assert_eq!(
        said[0],
        "waiting for 2 GiB of RAM (5 GiB left after the jobs before it, 4 GiB kept back)"
    );
    assert_eq!(said.len(), 2);
}

#[test]
fn a_command_counts_the_jobs_already_running() {
    let host = one_card();
    host.process(42);
    host.queued(OTHER);
    let args = ["--ram", "2G", "--max-wait", "0s", "--", "make"];
    let (code, text) = host.run(&args, &mut |_| {}).unwrap_err();
    assert_eq!(code, 75);
    assert!(
        text.starts_with("gave up waiting for 2 GiB of RAM (4 GiB left"),
        "{text}"
    );
    let left: serde_json::Value = serde_json::from_str(&host.queue()).unwrap();
    assert_eq!(left.as_array().unwrap().len(), 1);
    assert_eq!(left[0]["pid"], 42);

    fs::remove_dir_all(host.path().join("proc/42")).unwrap();
    assert!(host.run(&args, &mut |_| {}).is_ok());
}

#[test]
fn an_earlier_job_waiting_for_the_gpu_is_not_overtaken_when_it_can_start() {
    let host = one_card();
    host.process(42);
    host.queued(r#"[{"pid":42,"started":7,"ram":8589934592,"vram":4294967296,"running":false}]"#);
    let args = ["--ram", "2G", "--max-wait", "0s", "--", "make"];
    assert_eq!(host.run(&args, &mut |_| {}).unwrap_err().0, 75);

    host.queued(r#"[{"pid":42,"started":7,"ram":8589934592,"vram":15032385536,"running":false}]"#);
    assert!(host.run(&args, &mut |_| {}).is_ok());
}

#[test]
fn a_small_command_passes_a_stuck_job_for_ten_minutes() {
    let host = one_card();
    let waiting_for = |minutes: u64| {
        serde_json::json!([
            {"pid": 42, "started": 7, "ram": 4u64 << 30, "vram": 0, "running": true},
            {"pid": 43, "started": 7, "ram": 10u64 << 30, "vram": 0, "running": false,
             "since": now() - minutes * 60},
        ])
        .to_string()
    };
    host.process(42);
    host.process(43);
    host.uses(42, 4 << 30);
    let args = ["--ram", "1G", "--max-wait", "0s", "--", "make"];

    host.queued(&waiting_for(11));
    assert_eq!(host.run(&args, &mut |_| {}).unwrap_err().0, 75);
    host.queued(&waiting_for(5));
    assert!(host.run(&args, &mut |_| {}).is_ok());

    host.queued(&waiting_for(11));
    host.uses(42, 1 << 30);
    assert!(host.run(&args, &mut |_| {}).is_ok());
}

#[test]
fn the_queue_says_what_runs_and_why_the_rest_waits() {
    let host = one_card();
    assert_eq!(host.skep(&["queue"]).unwrap().text, "nothing runs or waits");

    let ago = |seconds| now() - seconds;
    let jobs = serde_json::json!([
        {"pid": 42, "started": 7, "ram": 6u64 << 30, "vram": 4u64 << 30, "running": true,
         "since": ago(7200), "program": "train", "folder": "/work/a"},
        {"pid": 43, "started": 7, "ram": 9u64 << 30, "vram": 0, "running": false,
         "since": ago(180), "program": "cargo", "folder": "/work/b\u{1b}[31m\n"},
        {"pid": 44, "started": 7, "ram": 1u64 << 30, "vram": 0, "running": true,
         "since": ago(200_000), "program": "npm", "folder": "/work/c"},
    ]);
    for pid in 42..45 {
        host.process(pid);
    }
    host.uses(42, 2 << 30);
    host.queued(&jobs.to_string());

    let text = host.skep(&["queue"]).unwrap().text;
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        [
            "42       running    2h  train in /work/a: 2 GiB used of 6 GiB of RAM, 4 GiB of VRAM",
            "43       waiting    3m  cargo in /work/b?[31m?: needs 9 GiB of RAM \
             (7 GiB left after the jobs before it, 4 GiB kept back)",
            "44       running    2d  npm in /work/c: 0 KiB used of 1 GiB of RAM",
        ]
    );
    assert_eq!(host.queue(), jobs.to_string());

    let text = host.skep(&["queue", "--json"]).unwrap().text;
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value[0]["ram_used"], 2u64 << 30);
    assert_eq!(value[0]["waits_for"], serde_json::json!([]));
    assert_eq!(value[1]["program"], "cargo");
    assert_eq!(value[1]["waits_for"][0]["resource"], "RAM");

    host.ram_free(40);
    let text = host.skep(&["queue"]).unwrap().text;
    assert!(text.contains(": about to start\n"), "{text}");
}

#[test]
fn an_upgrade_reads_the_jobs_an_older_skep_left() {
    let host = one_card();
    host.queued(OTHER);
    assert_eq!(host.skep(&["queue"]).unwrap().text, "nothing runs or waits");
    host.process(42);
    host.queued(OTHER);
    assert_eq!(
        host.skep(&["queue"]).unwrap().text,
        "42       running     ?  ? in ?: 0 KiB used of 8 GiB of RAM"
    );
}

#[test]
fn a_waiting_job_survives_an_older_skep_rewriting_the_queue() {
    let host = one_card();
    host.ram_free(5);
    let pid = process::id();
    host.run(&["--ram", "2G", "--", "make"], &mut |line| {
        if !line.starts_with("waiting") {
            return;
        }
        host.queued(&format!(
            r#"[{{"pid":{pid},"started":7,"ram":2147483648,"vram":0,"running":false}}]"#
        ));
        host.ram_free(6);
    })
    .unwrap();
    assert!(host.queue().contains(r#""running":true"#));
}

#[test]
fn the_queue_keeps_the_arguments_of_a_command_to_itself() {
    let host = one_card();
    let deploy = host.script("deploy", "");
    let args = ["--ram", "1G", "--", &deploy, "--token", "hunter2"];
    host.run(&args, &mut |_| {}).unwrap();
    assert!(!host.queue().contains("hunter2"));
    let text = host.skep(&["queue"]).unwrap().text;
    let folder = std::env::current_dir().unwrap();
    let place = format!("s  deploy in {}: ", folder.display());
    assert!(text.contains(&place), "{text}");
}

#[test]
fn the_queue_is_an_error_when_memory_cannot_be_read() {
    let host = one_card();
    fs::remove_file(host.path().join("meminfo")).unwrap();
    assert!(host.skep(&["queue"]).unwrap_err().contains("meminfo"));
}

#[test]
fn a_command_that_can_never_fit_is_refused_at_once() {
    let host = one_card();
    let refused = |args: &[&str]| {
        host.run(&[args, &["--", "make"]].concat(), &mut |_| {})
            .unwrap_err()
    };
    assert_eq!(
        refused(&["--ram", "61G"]),
        (
            125,
            "61 GiB of RAM never fits here, a job can have 60 GiB at most".into()
        )
    );
    assert!(
        refused(&["--ram", "1G", "--vram", "16G"])
            .1
            .contains("15.5 GiB at most")
    );
    assert!(refused(&["--ram", "0k"]).1.contains("--ram"));
    fs::remove_dir_all(host.path().join("proc")).unwrap();
    assert!(refused(&["--ram", "1G"]).1.contains("started"));
}

#[test]
fn a_command_started_by_a_job_runs_inside_it() {
    let host = one_card();
    let sources = Sources {
        inside_job: true,
        ..host.sources()
    };
    let cli = Cli::try_parse_from(["skep", "run", "--ram", "900T", "--", "make", "all"]).unwrap();
    let Ok(Outcome::Become(command)) = run(&cli, &sources, &mut |_| {}) else {
        panic!("the inner command did not start");
    };
    assert_eq!(words(&command), ["make", "all"]);

    let sandbox = r#"{"code":"/code/app","folder":"","home":"/home/b","read":[],"network":false,"gpu":false}"#;
    let asked = [
        "skep",
        "run",
        "--ram",
        "1G",
        "--sandbox",
        sandbox,
        "--",
        "make",
    ];
    let cli = Cli::try_parse_from(asked).unwrap();
    let Ok(Outcome::Become(command)) = run(&cli, &sources, &mut |_| {}) else {
        panic!("the job of another machine did not start");
    };
    let words = words(&command).join(" ");
    assert!(
        words.contains("bwrap") && words.contains("MemoryMax"),
        "{words}"
    );
}

#[test]
fn a_wait_needs_a_unit_and_a_command_needs_its_separator() {
    let parses = |args: &[&str]| Cli::try_parse_from([&["skep", "run"], args].concat()).is_ok();
    for wait in ["90s", "30m", "2h"] {
        assert!(parses(&["--ram", "1G", "--max-wait", wait, "--", "make"]));
    }
    for wait in [
        "90",
        "m",
        "-1m",
        "1.5h",
        "99999999999999999999h",
        "9999999999999999999h",
    ] {
        assert!(!parses(&[
            "--ram",
            "1G",
            &format!("--max-wait={wait}"),
            "--",
            "make"
        ]));
    }
    assert!(!parses(&["--ram", "1G", "make"]));
    assert!(!parses(&["--ram", "1G"]));
    assert!(!parses(&["--", "make"]));
}

#[test]
fn the_binary_becomes_the_command() {
    let skep = |command: &[&str]| {
        Command::new(program())
            .args(["run", "--ram", "1G", "--"])
            .args(command)
            .env("SKEP_JOB", "outer")
            .output()
            .unwrap()
    };
    let output = skep(&["/bin/sh", "-c", "echo $0 kept; exit 37", "$HOME"]);
    assert_eq!(output.status.code(), Some(37));
    assert_eq!(output.stdout, b"$HOME kept\n");
    let output = skep(&["/bin/sh", "-c", "echo $SKEP_JOB"]);
    assert_eq!(output.stdout, b"outer\n");
    let output = skep(&["/nonexistent/command"]);
    assert_eq!(output.status.code(), Some(125));
    assert!(String::from_utf8_lossy(&output.stderr).contains("/nonexistent/command"));
}

#[test]
fn a_command_that_does_not_exist_fails_before_it_waits() {
    let host = one_card();
    host.ram_free(1);
    fs::write(host.path().join("bin/notes"), "").unwrap();
    let folder = host.path().to_str().unwrap();
    for word in ["cargoo", "notes", "/nonexistent/make", folder] {
        let (code, text) = host
            .run(&["--ram", "1G", "--", word], &mut |_| {})
            .unwrap_err();
        assert_eq!(code, 125);
        assert_eq!(text, format!("`{word}` is not a command that can run here"));
    }
}

#[test]
fn a_job_leaves_the_size_it_reached_for_the_next_one() {
    let host = one_card();
    assert_eq!(host.skep(&["sizes"]).unwrap().text, "no job has ended yet");
    let me = process::id();
    host.process(42);
    host.uses(42, 3 << 30);
    fs::copy(
        host.path().join("proc/42/cgroup"),
        host.path().join(format!("proc/{me}/cgroup")),
    )
    .unwrap();
    let group = host.path().join("cgroup/skep-42-7.scope");
    fs::write(group.join("cgroup.procs"), format!("{me}\n43\n")).unwrap();
    fs::write(group.join("memory.events"), "oom 0\noom_kill 0\n").unwrap();
    let make = ["--ram", "8G", "--", "make"];
    host.run(&make, &mut |_| {}).unwrap();
    let mut job: serde_json::Value = serde_json::from_str(&host.queue()).unwrap();
    job[0]["pid"] = 42.into();
    let job = job[0].to_string();
    host.queued("[]");
    thread::scope(|scope| {
        let following = scope.spawn(|| host.skep(&["__follow", &job]).unwrap());
        thread::sleep(Duration::from_millis(300));
        host.uses(42, 1 << 30);
        fs::remove_dir_all(host.path().join("proc/42")).unwrap();
        thread::sleep(Duration::from_millis(300));
        let waited = !following.is_finished();
        fs::write(group.join("cgroup.procs"), format!("{me}\n")).unwrap();
        assert!(waited, "a process was left running");
    });

    let text = host.skep(&["sizes"]).unwrap().text;
    assert!(text.contains("s ago  make in /"), "{text}");
    assert!(
        text.ends_with(": 3 GiB at most in 1 run, try --ram 3840M"),
        "{text}"
    );
    let mut said = Vec::new();
    host.run(&make, &mut |line| said.push(line.to_owned()))
        .unwrap();
    assert_eq!(
        said[0],
        "this command used 3 GiB at most in its last 1 run, --ram 3840M would do"
    );
    said.clear();
    host.queued("[]");
    let other = [&make[..], &["all"]].concat();
    host.run(&other, &mut |line| said.push(line.to_owned()))
        .unwrap();
    assert_eq!(said.len(), 1, "{said:?}");

    fs::write(group.join("memory.events"), "oom 1\noom_kill 1\n").unwrap();
    host.skep(&["__follow", &job]).unwrap();
    let text = host.skep(&["sizes"]).unwrap().text;
    assert!(
        text.ends_with("2 runs, killed at 8 GiB, try --ram 12G"),
        "{text}"
    );
    let text = host.skep(&["sizes", "--json"]).unwrap().text;
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value[0]["suggestion"], 12u64 << 30);
    assert_eq!(value[0]["size"]["runs"][1]["peak"], 3u64 << 30);
}

#[test]
fn unreadable_sizes_never_stop_a_job() {
    let host = one_card();
    fs::create_dir_all(host.path().join("state/skep")).unwrap();
    fs::write(host.path().join("state/skep/sizes.json"), "[{").unwrap();
    let mut said = Vec::new();
    host.run(&["--ram", "1G", "--", "make"], &mut |line| {
        said.push(line.to_owned())
    })
    .unwrap();
    assert!(said[0].starts_with("no advice on the size: "), "{said:?}");
    assert!(host.skep(&["sizes"]).unwrap_err().contains("sizes.json"));
}

#[test]
fn the_queue_shows_what_an_ended_command_left_running() {
    let host = one_card();
    host.process(42);
    host.process(43);
    host.uses(42, 1 << 30);
    fs::copy(
        host.path().join("proc/42/cgroup"),
        host.path().join("proc/43/cgroup"),
    )
    .unwrap();
    fs::remove_dir_all(host.path().join("proc/42")).unwrap();
    host.queued(
        r#"[{"pid":42,"started":7,"ram":8589934592,"vram":0,"running":true,"watcher":[43,7]}]"#,
    );
    let text = host.skep(&["queue"]).unwrap().text;
    assert_eq!(
        text,
        "42       ended       ?  ? in ?: 1 GiB still used by what it left running"
    );
}

#[test]
fn a_job_that_cannot_be_watched_still_runs() {
    let host = one_card();
    let mut said = Vec::new();
    for (program, warned) in [
        ("/bin/true", 0),
        ("/bin/false", 1),
        ("/nonexistent/skep", 2),
    ] {
        let sources = Sources {
            program: program.into(),
            ..host.sources()
        };
        let cli = Cli::try_parse_from(["skep", "__enter", "--", "make", "all"]).unwrap();
        let mut tell = |line: &str| said.push(line.to_owned());
        let Ok(Outcome::Become(command)) = run(&cli, &sources, &mut tell) else {
            panic!("the command did not start");
        };
        assert_eq!(words(&command), ["make", "all"]);
        assert_eq!(said.len(), warned);
    }
}

#[test]
fn the_binary_watches_the_job_it_becomes() {
    let host = one_card();
    fs::create_dir_all(host.path().join("run/skep")).unwrap();
    let become_job = r#"
        set -- $(cat /proc/$$/stat)
        printf '[{"pid":%s,"started":%s,"ram":1,"vram":0,"running":true}]' $$ ${22} \
            > "$XDG_RUNTIME_DIR/skep/jobs.json"
        exec "$SKEP" __enter -- sh -c 'cat "$XDG_RUNTIME_DIR/skep/jobs.json"; exit 37'"#;
    let shell = |script: &str| {
        Command::new("sh")
            .args(["-c", script])
            .env("SKEP", program())
            .env("XDG_RUNTIME_DIR", host.path().join("run"))
            .env("XDG_STATE_HOME", host.path().join("state"))
            .output()
            .unwrap()
    };
    let output = shell(become_job);
    let said = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(37), "{output:?}");
    assert!(said.contains(r#""watcher":["#), "{said}");
    assert!(output.stderr.is_empty(), "{output:?}");

    let output = shell(r#"exec "$SKEP" __enter --threads 0 -- sh -c 'nproc; exit 38'"#);
    assert_eq!(output.stdout, b"1\n");
    assert_eq!(output.status.code(), Some(38));
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("cannot watch this job"), "{said}");
}

#[test]
fn jobs_share_the_threads_the_disk_and_the_machine() {
    let host = one_card();
    host.process(42);
    let first = |more: &str| {
        host.queued(&format!(
            r#"[{{"pid":42,"started":7,"ram":1,"vram":0,"running":true{more}}}]"#
        ))
    };
    let make = |options: &[&str]| {
        let args = [options, &["--ram", "1G", "--max-wait", "0s", "--", "make"]].concat();
        host.run(&args, &mut |_| {})
    };

    first(r#","cpus":3,"threads":[0,1,4]"#);
    let words = make(&["--cpus", "3"]).unwrap();
    let option = words.iter().position(|word| word == "--threads").unwrap();
    assert_eq!(words[option - 1], "__enter");
    assert_eq!(words[option + 1], "2,3,5");
    let text = host.skep(&["queue"]).unwrap().text;
    assert!(
        text.ends_with("of 1 GiB of RAM, 3 processor threads"),
        "{text}"
    );
    first(r#","cpus":3,"threads":[0,1,4]"#);
    let (code, text) = make(&["--cpus", "6"]).unwrap_err();
    assert_eq!(code, 75);
    assert!(text.contains("6 processor threads (5 left"), "{text}");
    let (code, text) = make(&["--cpus", "9"]).unwrap_err();
    assert_eq!(code, 125);
    assert_eq!(
        text,
        "9 processor threads never fit here, this machine has 8 for jobs"
    );

    first(r#","disk":21474836480,"disk_on":{"device":"/dev/sda","folder":"/"}"#);
    assert!(make(&["--disk", "20G"]).is_ok());
    let text = host.skep(&["queue"]).unwrap().text;
    assert!(text.ends_with(", 20 GiB of disk"), "{text}");
    first(r#","disk":21474836480,"disk_on":{"device":"/dev/sda","folder":"/"}"#);
    let (_, text) = make(&["--disk", "31G"]).unwrap_err();
    assert!(text.contains("31 GiB of disk (40 GiB left"), "{text}");
    let (_, text) = make(&["--disk", "91G"]).unwrap_err();
    assert!(text.contains("90 GiB at most"), "{text}");
    let (_, text) = make(&["--disk", "1G", "--path", "/nonexistent"]).unwrap_err();
    assert!(text.contains("/nonexistent"), "{text}");

    first("");
    let (_, text) = make(&["--alone"]).unwrap_err();
    assert!(text.ends_with("the machine to itself (after 42)"), "{text}");
    host.queued("[]");
    assert!(make(&["--alone"]).is_ok());
    let text = host.skep(&["queue"]).unwrap().text;
    assert!(text.ends_with(", alone"), "{text}");
}

#[test]
fn a_job_gets_the_freest_card_and_counts_what_it_uses_there() {
    let cards = "echo '16384, 8192, GPU-1, Card'; echo '16384, 12287, GPU-2, Card'";
    let apps = "echo '43, 4096'; echo '44, 1024'; echo '45, [N/A]'";
    let host = Host::new(&format!("case $1 in *gpu=*) {cards} ;; *) {apps} ;; esac"));
    host.process(42);
    host.process(43);
    host.uses(42, 0);
    fs::copy(
        host.path().join("proc/42/cgroup"),
        host.path().join("proc/43/cgroup"),
    )
    .unwrap();
    host.queued(
        r#"[{"pid":42,"started":7,"ram":1,"vram":8589934592,"card":"GPU-2","running":true}]"#,
    );
    let make = |vram| {
        let args = [
            "--ram",
            "1G",
            "--vram",
            vram,
            "--max-wait",
            "0s",
            "--",
            "make",
        ];
        host.run(&args, &mut |_| {})
    };
    let (_, text) = make("8G").unwrap_err();
    assert!(text.contains("8 GiB of VRAM (8 GiB left"), "{text}");
    make("7G").unwrap();
    let queue: serde_json::Value = serde_json::from_str(&host.queue()).unwrap();
    assert_eq!(queue[1]["card"], "GPU-1");

    host.queued("[]");
    let chosen = Sources {
        card_chosen: true,
        ..host.sources()
    };
    let cli = Cli::try_parse_from(["skep", "run", "--ram=1G", "--vram=1G", "--", "make"]).unwrap();
    assert!(run(&cli, &chosen, &mut |_| {}).is_ok());
    assert!(!host.queue().contains("card"));
}

#[test]
fn the_owner_keeps_the_machine_for_a_while() {
    let host = one_card();
    let make = |more: &[&str]| {
        let args = [&["--ram", "1G", "--max-wait", "0s"], more, &["--", "make"]].concat();
        host.run(&args, &mut |_| {})
    };
    let say = |args: &[&str]| host.skep(args).unwrap().text;
    assert_eq!(say(&["release"]), "nothing was reserved");
    assert_eq!(
        say(&["reserve", "--for", "2h"]),
        "kept the whole machine for its owner, for 2h"
    );
    let (code, text) = make(&[]).unwrap_err();
    assert_eq!(code, 75);
    assert!(
        text.contains("its owner, who keeps the machine for 2h"),
        "{text}"
    );
    let fits = host.skep(&["fits", "--ram", "1G"]).unwrap();
    assert_eq!(
        (fits.text.as_str(), fits.code),
        ("its owner keeps the machine for 2h", 1)
    );
    let text = say(&["machine"]);
    assert!(
        text.ends_with("\nKept  the whole machine for its owner, for 2h"),
        "{text}"
    );
    assert_eq!(say(&["release"]), "given back to the jobs");
    assert!(make(&[]).is_ok());

    host.queued("[]");
    assert_eq!(
        say(&["reserve", "--for=30m", "--ram=6G", "--vram=1G", "--cpus=6"]),
        "kept 6 GiB of RAM, 1 GiB of VRAM, 6 processor threads for its owner, for 30m"
    );
    assert!(host.skep(&["fits", "--ram", "2G"]).unwrap().code == 0);
    assert!(host.skep(&["fits", "--ram", "3G"]).unwrap().code == 1);
    let (_, text) = make(&["--cpus", "3"]).unwrap_err();
    assert!(text.contains("3 processor threads (2 left"), "{text}");
    let value: serde_json::Value = serde_json::from_str(&say(&["machine", "--json"])).unwrap();
    assert_eq!(value["reserved"]["cpus"], 6);

    let text = say(&["reserve", "--for=5395s"]);
    assert!(text.ends_with(", for 1h 30m"), "{text}");
    say(&["reserve", "--for", "0s"]);
    assert!(make(&["--cpus", "3"]).is_ok());
}

#[test]
fn the_amounts_that_stay_free_can_be_set() {
    let host = one_card();
    let fits = |ram| host.skep(&["fits", "--ram", ram]).map(|reply| reply.code);
    let settings = |text: &str| fs::write(host.path().join("config.toml"), text).unwrap();
    assert_eq!(fits("9G"), Ok(1));
    settings("[keep_free]\nram = \"2G\"\n");
    assert_eq!(fits("10G"), Ok(0));
    let fits_disk = |disk| host.skep(&["fits", "--disk", disk]).map(|reply| reply.code);
    assert_eq!(fits_disk("50G"), Ok(0));
    settings("[keep_free]\ndisk = \"20G\"\n");
    assert_eq!((fits_disk("40G"), fits_disk("41G")), (Ok(0), Ok(1)));
    for wrong in ["[keep_free]\nrma = \"2G\"", "[keep_free]\nram = 2", "["] {
        settings(wrong);
        assert!(fits("1G").unwrap_err().contains("config.toml"));
    }
    fs::remove_file(host.path().join("config.toml")).unwrap();
    fs::create_dir(host.path().join("config.toml")).unwrap();
    assert!(fits("1G").unwrap_err().contains("config.toml"));

    let homeless = Sources {
        runtime: None,
        settings: None,
        ..host.sources()
    };
    let cli = Cli::try_parse_from(["skep", "fits", "--ram", "1G"]).unwrap();
    assert!(run(&cli, &homeless, &mut |_| {}).is_ok());
}

#[test]
fn a_job_is_pinned_to_the_threads_it_got() {
    let host = one_card();
    let first = host.sources().threads[0].to_string();
    let enter = |threads: &str| {
        let sources = Sources {
            program: "/bin/true".into(),
            ..host.sources()
        };
        let args = ["skep", "__enter", "--threads", threads, "--", "make"];
        let cli = Cli::try_parse_from(args).unwrap();
        let mut said = Vec::new();
        assert!(run(&cli, &sources, &mut |line| said.push(line.to_owned())).is_ok());
        said
    };
    assert!(enter(&first).is_empty());
    assert!(enter("999999")[0].starts_with("cannot keep this job on its threads"));
}

#[test]
fn the_binary_finds_its_folders_without_a_session() {
    let host = one_card();
    let config = host.path().join(".config/skep");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("config.toml"), "nonsense").unwrap();
    let output = Command::new(program())
        .arg("fits")
        .env_clear()
        .env(
            "LLVM_PROFILE_FILE",
            std::env::var_os("LLVM_PROFILE_FILE").unwrap_or_default(),
        )
        .env("HOME", host.path())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2));
    assert!(said.contains(".config/skep/config.toml"), "{said}");
}

struct ModelServer {
    host: Host,
    group: std::path::PathBuf,
}

impl ModelServer {
    fn new() -> Self {
        let host = one_card();
        host.ram_free(5);
        let group = host.path().join("cgroup/user.slice/docker-ab12.scope");
        fs::create_dir_all(&group).unwrap();
        fs::write(group.join("memory.stat"), "anon 8589934592\nshmem 1024\n").unwrap();
        fs::write(group.join("cgroup.procs"), "69\n70\n").unwrap();
        fs::write(group.join("cpu.stat"), "usage_usec 5\n").unwrap();
        for (pid, name, pages) in [(69, "tini", 1), (70, "strata-server", 900)] {
            host.process(pid);
            let folder = host.path().join(format!("proc/{pid}"));
            fs::write(folder.join("comm"), format!("{name}\n")).unwrap();
            fs::write(folder.join("statm"), format!("999 {pages} 0")).unwrap();
        }
        let models = r#"{"models":[
            {"id":"ollama/small","runtime":"ollama","loaded":false},
            {"id":"strata/big","runtime":"strata","loaded":true,"new":1}]}"#;
        let free = "MemTotal: 67108864 kB\\nMemAvailable: 14680064 kB\\n";
        host.script(
            "bin/kiln",
            &format!(
                "cd {}\n[ \"$1\" = list ] && echo '{models}' && exit\n\
                 echo \"$@\" >> asked; printf '{free}' > meminfo",
                host.path().display()
            ),
        );
        Self { host, group }
    }

    fn wait(&self, most: &str) -> (Vec<String>, bool) {
        let mut said = Vec::new();
        let args = ["--ram", "2G", "--max-wait", most, "--", "make"];
        let ran = self.host.run(&args, &mut |line| said.push(line.to_owned()));
        (said, ran.is_ok())
    }
}

#[test]
fn a_model_that_would_not_make_room_is_not_named() {
    let server = ModelServer::new();
    for wants in [
        ["--ram", "1G", "--vram", "10G"],
        ["--ram", "1G", "--disk", "60G"],
        ["--ram", "12G", "--cpus", "1"],
    ] {
        let mut said = Vec::new();
        let args = [&["--max-wait", "1s"][..], &wants, &["--", "make"]].concat();
        let ran = server
            .host
            .run(&args, &mut |line| said.push(line.to_owned()));
        assert_eq!(ran.unwrap_err().0, 75);
        assert!(
            !said.iter().any(|line| line.contains("strata/big")),
            "{said:?}"
        );
    }
}

#[test]
fn a_waiting_job_says_what_holds_the_memory_and_leaves_it_alone() {
    let server = ModelServer::new();
    let (said, ran) = server.wait("1s");
    assert!(!ran);
    assert_eq!(
        said[1],
        "RAM held outside skep: strata-server in a container 8 GiB"
    );
    assert_eq!(
        said[2],
        "strata/big is idle, holding 8 GiB of RAM. \
         Its owner can free it with `kiln unload strata/big`"
    );
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(!server.host.path().join("asked").exists());

    let text = server.host.skep(&["machine"]).unwrap().text;
    assert!(
        text.ends_with("\nHeld  strata-server in a container 8 GiB"),
        "{text}"
    );
    let text = server.host.skep(&["machine", "--json"]).unwrap().text;
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["held"][0]["ram"], 8_589_935_616u64);
}

#[test]
fn an_idle_model_is_unloaded_only_when_the_settings_allow_it() {
    let server = ModelServer::new();
    let setting = "[kiln]\nunload_idle_after = \"0s\"\n";
    fs::write(server.host.path().join("config.toml"), setting).unwrap();
    let (said, ran) = server.wait("1m");
    assert!(ran, "{said:?}");
    assert!(said.contains(&"unloading strata/big, which was idle".to_owned()));
    let asked = fs::read_to_string(server.host.path().join("asked")).unwrap();
    assert_eq!(asked, "unload strata/big\n");
}

#[test]
fn a_model_at_work_stays_loaded() {
    let server = ModelServer::new();
    let setting = "[kiln]\nunload_idle_after = \"1h\"\n";
    fs::write(server.host.path().join("config.toml"), setting).unwrap();
    let (said, _) = server.wait("1s");
    assert!(said[2].ends_with("It is unloaded soon"), "{said:?}");
    let setting = "[kiln]\nunload_idle_after = \"1s\"\n";
    fs::write(server.host.path().join("config.toml"), setting).unwrap();
    fs::write(server.group.join("cpu.stat"), "usage_usec 0\n").unwrap();

    server.host.queued("[]");
    let done = std::sync::atomic::AtomicBool::new(false);
    let said = thread::scope(|scope| {
        scope.spawn(|| {
            let mut usage: u64 = 0;
            while !done.load(std::sync::atomic::Ordering::Relaxed) {
                usage += 60_000_000;
                let next = server.group.join("cpu.next");
                fs::write(&next, format!("usage_usec {usage}\n")).unwrap();
                fs::rename(&next, server.group.join("cpu.stat")).unwrap();
            }
        });
        let (said, _) = server.wait("2s");
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        said
    });
    assert!(said.contains(&"strata/big is at work, holding 8 GiB of RAM".to_owned()));
    assert!(!server.host.path().join("asked").exists());
}

#[test]
fn a_failing_kiln_never_stops_a_job() {
    let server = ModelServer::new();
    server.host.script("bin/kiln", "echo broken >&2; exit 3");
    let (said, _) = server.wait("1s");
    assert_eq!(
        said[2],
        "cannot ask Kiln about its models: exit status: 3 broken"
    );
    assert_eq!(said.len(), 3);
    fs::remove_file(server.host.path().join("bin/kiln")).unwrap();
    assert_eq!(server.wait("1s").0.len(), 2);
    server.host.script("bin/kiln", "echo '{'");
    let (said, _) = server.wait("1s");
    assert!(said[2].starts_with("cannot ask Kiln about its models: "));
}

#[test]
fn an_update_replaces_the_program_only_with_what_was_published() {
    let host = one_card();
    let program = host.script("skep", "echo old");
    let asset = format!("skep-{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let publish = |version: &str, sum: &str| {
        let latest = format!(r#"{{"tag_name":"v{version}"}}"#);
        host.script(
            "bin/curl",
            &format!(
                "case $* in *latest) echo '{latest}' ;; */v{version}/SHA256SUMS) echo '{sum}  {asset}' ;;\n\
                 */v{version}/{asset}*) for file; do :; done; echo new > \"$file\" ;; *) exit 22 ;; esac"
            ),
        );
    };
    let skep = |option: &str| {
        let cli = Cli::try_parse_from(["skep", option]).unwrap();
        let sources = Sources {
            program: program.clone().into(),
            ..host.sources()
        };
        match run(&cli, &sources, &mut |_| {}) {
            Ok(Outcome::Reply { text, .. }) => Ok(text),
            Ok(_) => panic!("an update started a command"),
            Err(failure) => Err(failure.text),
        }
    };
    let now = env!("CARGO_PKG_VERSION");
    let new = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c";

    publish(now, new);
    assert_eq!(
        skep("--update").unwrap(),
        format!("skep {now} is the newest version")
    );
    publish("0.0.9", new);
    assert!(skep("--check-update").unwrap().contains("is the newest"));
    publish("99.10.0", "0000");
    assert_eq!(
        skep("--check-update").unwrap(),
        format!("skep 99.10.0 is available, `skep --update` installs it over {now}")
    );
    assert!(
        skep("--update")
            .unwrap_err()
            .contains("does not match its checksum")
    );
    assert!(fs::read_to_string(&program).unwrap().contains("old"));
    assert!(!host.path().join("skep.next").exists());

    publish("99.10.0", new);
    assert_eq!(
        skep("--update").unwrap(),
        format!("updated from {now} to 99.10.0")
    );
    assert_eq!(fs::read_to_string(&program).unwrap(), "new\n");
    let mode = fs::metadata(&program).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);

    publish("next", new);
    assert!(
        skep("--update")
            .unwrap_err()
            .contains("cannot read version `next`")
    );
    host.script("bin/curl", "echo offline >&2; exit 6");
    assert!(
        skep("--update")
            .unwrap_err()
            .contains("exit status: 6 offline")
    );
}

#[test]
fn a_job_can_be_held_in_a_sandbox() {
    let host = one_card();
    let sandbox =
        r#"{"code":"/c/app","folder":"","home":"/h","read":[],"network":false,"gpu":false}"#;
    let args = ["--ram", "1G", "--sandbox", sandbox, "--", "make", "all"];
    let words = host.run(&args, &mut |_| {}).unwrap();
    let inside = words.iter().position(|word| word == "bwrap").unwrap();
    assert_eq!(words[inside - 2..inside], ["__enter", "--"]);
    assert_eq!(words[words.len() - 3..], ["--", "make", "all"]);
    assert!(host.queue().contains(r#""program":"make""#));

    let broken = ["skep", "run", "--ram", "1G", "--sandbox", "{", "--", "make"];
    assert!(Cli::try_parse_from(broken).is_err());
    let homeless = Sources {
        home: None,
        ..host.sources()
    };
    let args = [&["skep", "run"], &args[..]].concat();
    let failed = run(&Cli::try_parse_from(args).unwrap(), &homeless, &mut |_| {});
    assert_eq!(failed.err().unwrap().text, "HOME is not set");
}
