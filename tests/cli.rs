use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

use clap::Parser;
use skep::{
    cli::{Cli, Reply, run},
    machine::Sources,
};
use tempfile::TempDir;

const MEMINFO: &str = "MemTotal: 67108864 kB\nMemAvailable: 12582912 kB\n";

struct Host(TempDir);

impl Host {
    fn new(smi: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("meminfo"), MEMINFO).unwrap();
        let program = dir.path().join("nvidia-smi");
        fs::write(&program, format!("#!/bin/sh\n{smi}\n")).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn skep(&self, args: &[&str]) -> Result<Reply, String> {
        let sources = Sources {
            meminfo: self.path().join("meminfo"),
            nvidia_smi: self.path().join("nvidia-smi"),
            ..Sources::default()
        };
        run(
            &Cli::try_parse_from([&["skep"], args].concat()).unwrap(),
            &sources,
        )
    }
}

fn one_card() -> Host {
    Host::new("echo '16384, 8192, Card'")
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
    assert!(error(&Host::new("echo '[N/A], [N/A], Card'")).contains("cannot read"));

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
fn the_binary_separates_a_refusal_from_a_mistake() {
    let skep = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_skep"))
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
