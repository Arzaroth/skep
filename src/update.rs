use std::{
    env::consts::{ARCH, OS},
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{
    hub::auth::hex,
    machine::{Sources, named},
};

const LATEST: &str = "https://api.github.com/repos/Arzaroth/skep/releases/latest";
const FILES: &str = "https://github.com/Arzaroth/skep/releases/download";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

pub fn newer(sources: &Sources) -> Result<Option<String>, String> {
    let text = output(Command::new(&sources.curl).args(["-fsSL", "--max-time", "20", LATEST]))?;
    let release: Release = serde_json::from_str(&text).map_err(|e| format!("{LATEST}: {e}"))?;
    let version = release.tag_name.trim_start_matches('v').to_owned();
    let number = |text: &str| {
        let parts: Option<Vec<u64>> = text.split('.').map(|part| part.parse().ok()).collect();
        parts.filter(|parts| parts.len() == 3)
    };
    let offered = number(&version).ok_or_else(|| format!("cannot read version `{version}`"))?;
    Ok((Some(offered) > number(VERSION)).then_some(version))
}

pub fn update(sources: &Sources, version: &str) -> Result<(), String> {
    let asset = format!("skep-{OS}-{ARCH}");
    let program = fs::canonicalize(&sources.program).map_err(|e| named(&sources.program, e))?;
    let next = program.with_extension("next");
    let replaced = fetch(sources, version, &asset, &next).and_then(|()| {
        let runnable = fs::Permissions::from_mode(0o755);
        fs::set_permissions(&next, runnable).map_err(|e| named(&next, e))?;
        fs::rename(&next, &program).map_err(|e| named(&program, e))
    });
    if replaced.is_err() {
        let _ = fs::remove_file(&next);
    }
    replaced
}

fn fetch(sources: &Sources, version: &str, asset: &str, next: &PathBuf) -> Result<(), String> {
    let from = |file: &str| format!("{FILES}/v{version}/{file}");
    let sums = output(Command::new(&sources.curl).args([
        "-fsSL",
        "--max-time",
        "20",
        &from("SHA256SUMS"),
    ]))?;
    let line = sums
        .lines()
        .find_map(|line| line.split_once("  ").filter(|(_, name)| *name == asset));
    let (wanted, _) = line.ok_or_else(|| format!("version {version} has no {asset}"))?;
    let mut download = Command::new(&sources.curl);
    download.args(["-fsSL", "--max-time", "300", &from(asset), "-o"]);
    output(download.arg(next))?;
    let got = sum(next)?;
    (got == wanted)
        .then_some(())
        .ok_or_else(|| format!("{asset} does not match its checksum, nothing was changed"))
}

fn sum(file: &Path) -> Result<String, String> {
    let bytes = fs::read(file).map_err(|e| named(file, e))?;
    Ok(hex(&Sha256::digest(&bytes)))
}

fn output(command: &mut Command) -> Result<String, String> {
    let program = command.get_program().display().to_string();
    let output = command.output().map_err(|e| format!("{program}: {e}"))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    Err(format!("{program}: {} {}", output.status, said.trim()))
}
