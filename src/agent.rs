use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
};

use serde::{Deserialize, Serialize};

use crate::{
    hub::REPORT_EVERY,
    machine::{Sources, named},
    report::{Tool, report},
    tools::tools,
};

const READ_TOOLS_EVERY: u64 = 6;

#[derive(Debug, Serialize, Deserialize)]
pub struct Link {
    pub url: String,
    pub token: String,
}

fn path(sources: &Sources) -> Result<PathBuf, String> {
    let state = sources.state.as_ref();
    let state = state.ok_or("neither XDG_STATE_HOME nor HOME is set")?;
    Ok(state.join("skep/link.json"))
}

pub fn join(sources: &Sources, url: &str, token: &str) -> Result<(), String> {
    if !["http://", "https://"]
        .iter()
        .any(|start| url.starts_with(start))
    {
        return Err(format!(
            "`{url}` is not an address like http://hub.example:7077"
        ));
    }
    let link = Link {
        url: url.trim_end_matches('/').to_owned(),
        token: token.trim().to_owned(),
    };
    send(sources, &link, &tools(sources))?;
    let path = path(sources)?;
    let folder = path.with_file_name("");
    fs::create_dir_all(&folder).map_err(|e| named(&folder, e))?;
    let next = path.with_extension("next");
    let _ = fs::remove_file(&next);
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&next);
    let written = file.and_then(|mut file| {
        file.write_all(serde_json::json!(link).to_string().as_bytes())?;
        fs::rename(&next, &path)
    });
    written.map_err(|e| named(&path, e))
}

pub fn link(sources: &Sources) -> Result<Link, String> {
    let path = path(sources)?;
    let text =
        fs::read(&path).map_err(|e| format!("{}, run `skep join <url>` first", named(&path, e)))?;
    serde_json::from_slice(&text).map_err(|e| named(&path, e.into()))
}

pub fn send(sources: &Sources, link: &Link, tools: &BTreeMap<String, Tool>) -> Result<(), String> {
    let report = report(sources, tools.clone());
    let body = serde_json::json!(report).to_string();
    post(sources, link, "/api/report", &body).map(|_| ())
}

pub fn keep_reporting(sources: &Sources, tell: &mut dyn FnMut(&str)) -> Result<(), String> {
    let link = link(sources)?;
    let mut last = None;
    let mut read = BTreeMap::new();
    let mut turn = 0u64;
    loop {
        if turn.is_multiple_of(READ_TOOLS_EVERY) {
            read = tools(sources);
        }
        let error = send(sources, &link, &read).err();
        if last.as_ref() != Some(&error) {
            tell(error.as_deref().unwrap_or("reporting to the hub"));
        }
        last = Some(error);
        turn = turn.wrapping_add(1);
        thread::sleep(sources.poll * REPORT_EVERY as u32);
    }
}

pub fn post(sources: &Sources, link: &Link, path: &str, body: &str) -> Result<String, String> {
    let quote = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    let config = format!(
        "url = \"{}{path}\"\nheader = \"Authorization: Bearer {}\"\n\
         header = \"Content-Type: application/json\"\ndata-binary = \"{}\"\n",
        quote(&link.url),
        quote(&link.token),
        quote(body)
    );
    let mut child = Command::new(&sources.curl)
        .args([
            "-sS",
            "--fail-with-body",
            "--max-time",
            "20",
            "--config",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| named(&sources.curl, e))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let output = child
        .wait_with_output()
        .map_err(|e| named(&sources.curl, e))?;
    let answer = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        return Ok(answer);
    }
    let refused = serde_json::from_str::<serde_json::Value>(&answer).ok();
    let refused = refused.and_then(|value| Some(value["error"].as_str()?.to_owned()));
    let said = String::from_utf8_lossy(&output.stderr);
    Err(format!(
        "{}: {}",
        link.url,
        refused.unwrap_or_else(|| said.trim().to_owned())
    ))
}
