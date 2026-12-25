use std::{
    fs,
    path::Path,
    process::{self, Child, Command},
    thread,
    time::{Duration, Instant},
};

use clap::Parser;
use serde_json::{Value, json};
use skep::{
    cli::{Cli, Outcome, run},
    machine::Sources,
};

use crate::{Host, words};

const VM_STAT: &str = "Mach Virtual Memory Statistics: (page size of 16384 bytes)
Pages free: 262144.
Pages purgeable: 0.
File-backed pages: 524288.";

struct Mac(Host);

impl Mac {
    fn new() -> Self {
        let mac = Self(Host::new("exit 1"));
        fs::create_dir(mac.0.path().join("tools")).unwrap();
        mac.tool("sysctl", "echo 34359738368");
        mac.tool("vm_stat", &format!("echo '{VM_STAT}'"));
        mac.tool(
            "df",
            "echo 'Filesystem 1024-blocks Used Available Capacity Mounted on
/dev/disk3s1s1 1000 10 500 3% /
devfs 200 200 0 100% /dev
/dev/disk3s5 1000 400 500 45% /System/Volumes/Data'",
        );
        mac.tool(
            "ps",
            "cd ${0%/*}; PATH=/usr/bin:/bin; mv fail failed 2>/dev/null && exit 1
             ps \"$@\"; [ ! -e failed ] || touch watched",
        );
        mac
    }

    fn tool(&self, name: &str, text: &str) {
        self.0.script(&format!("tools/{name}"), text);
    }

    fn sources(&self) -> Sources {
        Sources {
            mac: Some(self.0.path().join("tools").into()),
            nvidia_smi: self.0.path().join("missing"),
            meminfo: "/nonexistent".into(),
            mounts: "/nonexistent".into(),
            processes: "/nonexistent".into(),
            cgroups: "/nonexistent".into(),
            systemd_run: "/nonexistent".into(),
            ..self.0.sources()
        }
    }

    fn skep(&self, args: &[&str]) -> Result<Outcome, String> {
        let cli = Cli::try_parse_from([&["skep"], args].concat()).unwrap();
        run(&cli, &self.sources(), &mut |_| {}).map_err(|failure| failure.text)
    }

    fn reply(&self, args: &[&str]) -> Result<String, String> {
        match self.skep(args)? {
            Outcome::Reply { text, .. } => Ok(text),
            _ => panic!("no reply"),
        }
    }

    fn start(&self, script: &str) -> Child {
        let script = Command::new("sh").args(["-c", script]).spawn().unwrap();
        self.0.queued("[]");
        self.skep(&["run", "--ram", "1G", "--", "make"]).unwrap();
        script
    }

    fn follow(&self, child: &Child, change: &[(&str, Value)]) {
        let mut jobs: Value = serde_json::from_str(&self.0.queue()).unwrap();
        let queue: Value =
            serde_json::from_str(&self.reply(&["queue", "--json"]).unwrap()).unwrap();
        assert_eq!(queue[0]["pid"], process::id());
        let tools = self.sources().mac.unwrap();
        let all = skep::mac::processes(&tools).unwrap();
        jobs[0]["pid"] = child.id().into();
        jobs[0]["started"] = json!(skep::mac::started(&all, child.id()));
        for (name, value) in change {
            jobs[0][*name] = value.clone();
        }
        fs::write(self.0.path().join("tools/fail"), "").unwrap();
        self.skep(&["__follow", &jobs[0].to_string()]).unwrap();
    }
}

fn wait_for(path: &Path) {
    let since = Instant::now();
    while !path.exists() {
        assert!(since.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_mac_is_read_with_its_own_tools() {
    let mac = Mac::new();
    let text = mac.reply(&["machine"]).unwrap();
    assert!(text.contains("12 GiB free of 32 GiB"), "{text}");
    let report = skep::report::report(&mac.sources(), Default::default());
    assert_eq!(report.error, None);
    assert_eq!(report.disks.len(), 1);
    assert_eq!(report.disks[0].device, "/dev/disk3");
}

#[test]
fn a_mac_that_cannot_be_read_is_never_free() {
    let mac = Mac::new();
    for tool in ["vm_stat", "sysctl", "ps", "df"] {
        let host = Mac::new();
        host.tool(tool, "echo broken >&2; exit 1");
        let args = ["run", "--ram", "1G", "--disk", "1G", "--", "make"];
        assert!(host.skep(&args).is_err(), "{tool}");
        fs::remove_file(host.0.path().join("tools").join(tool)).unwrap();
        assert!(host.skep(&args).is_err(), "{tool}");
    }
    mac.skep(&["run", "--ram", "1G", "--", "make"]).unwrap();
    let before = mac.0.queue();
    mac.tool("ps", "exit 1");
    assert!(mac.reply(&["queue"]).is_err());
    assert_eq!(mac.0.queue(), before, "a running job was forgotten");
}

#[test]
fn a_job_on_a_mac_starts_without_systemd() {
    let mac = Mac::new();
    let args = ["run", "--ram", "1G", "--disk", "1G", "--", "make", "all"];
    let Outcome::Become(command) = mac.skep(&args).unwrap() else {
        panic!("no command");
    };
    assert_eq!(words(&command), ["skep", "__enter", "--", "make", "all"]);
    assert!(command.get_envs().any(|(name, _)| name == "SKEP_JOB"));
    assert!(mac.0.queue().contains("/dev/disk3"));
}

#[test]
fn a_job_over_its_memory_is_killed_with_all_it_started() {
    let mac = Mac::new();
    let sleeper = mac.0.path().join("sleeper");
    let script = format!("sleep 60 & echo $! > {}; wait", sleeper.display());
    let mut child = mac.start(&script);
    wait_for(&sleeper);
    let since = Instant::now();
    mac.follow(&child, &[("ram", 1.into())]);
    assert!(!child.wait().unwrap().success());
    assert!(since.elapsed() < Duration::from_secs(30));
    let sizes = mac.reply(&["sizes"]).unwrap();
    assert!(sizes.contains("killed at"), "{sizes}");
    let sleeper = fs::read_to_string(sleeper).unwrap().trim().parse().unwrap();
    let tools = mac.sources().mac.unwrap();
    let is_there = || skep::mac::started(&skep::mac::processes(&tools).unwrap(), sleeper).is_some();
    while is_there() {
        assert!(since.elapsed() < Duration::from_secs(30));
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_job_that_cannot_be_watched_is_stopped() {
    let mac = Mac::new();
    let mut child = mac.start("exec sleep 20");
    let all = skep::mac::processes(&mac.sources().mac.unwrap()).unwrap();
    let mut jobs: Value = serde_json::from_str(&mac.0.queue()).unwrap();
    jobs[0]["pid"] = child.id().into();
    jobs[0]["started"] = json!(skep::mac::started(&all, child.id()));
    mac.tool("ps", "exit 1");
    assert!(mac.skep(&["__follow", &jobs[0].to_string()]).is_err());
    let since = Instant::now();
    child.wait().unwrap();
    assert!(since.elapsed() < Duration::from_secs(5));
}

#[test]
fn only_a_contained_job_takes_what_it_left_with_it() {
    for contained in [true, false] {
        let mac = Mac::new();
        let path = |name: &str| mac.0.path().join(name);
        let script = format!(
            "cd {}; (until [ -e end ]; do sleep 0.05; done; sleep 1; touch mark) &
             touch started; until [ -e end ]; do sleep 0.05; done",
            mac.0.path().display()
        );
        let mut child = mac.start(&script);
        wait_for(&path("started"));
        thread::scope(|scope| {
            scope.spawn(|| {
                wait_for(&path("tools/watched"));
                fs::write(path("end"), "").unwrap();
            });
            mac.follow(&child, &[("contained", contained.into())]);
        });
        child.wait().unwrap();
        assert_eq!(path("mark").exists(), !contained);
    }
}
