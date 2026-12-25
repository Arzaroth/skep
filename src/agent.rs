use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use rustix::process::nice;
use serde::{Deserialize, Serialize};

use crate::{
    hub::REPORT_EVERY,
    machine::{Sources, named},
    report::{Tool, report},
    run::now,
    storage, store,
    tools::tools,
    web::{self, Call, Failed, Send, Wait},
    worker::keep_working,
};

const LEAST_URGENT: i32 = 19;
const READ_TOOLS_EVERY: u64 = 6;
const SEARCH_AGAIN_AFTER: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub url: String,
    pub token: String,
}

fn path(sources: &Sources) -> Result<PathBuf, String> {
    sources.keeps("link.json")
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
    store::make_folder(&folder)?;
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
    let send = Send::Text(&body);
    call(sources, link, "/api/report", send, None, Wait::Seconds(20))?;
    Ok(())
}

pub fn keep_reporting(sources: &Sources, tell: &mut dyn FnMut(&str)) -> Result<(), String> {
    let link = link(sources)?;
    let mut last = None;
    let mut read = BTreeMap::new();
    let mut turn = 0u64;
    let mut search = None;
    let worker = (sources.clone(), link.clone());
    thread::spawn(move || keep_working(&worker.0, &worker.1));
    loop {
        if turn.is_multiple_of(READ_TOOLS_EVERY) {
            read = tools(sources);
        }
        look_for_storage(sources, &mut search);
        let error = send(sources, &link, &read).err();
        if last.as_ref() != Some(&error) {
            tell(error.as_deref().unwrap_or("reporting to the hub"));
        }
        last = Some(error);
        turn = turn.wrapping_add(1);
        thread::sleep(sources.poll * REPORT_EVERY as u32);
    }
}

fn look_for_storage(sources: &Sources, search: &mut Option<(Instant, JoinHandle<()>)>) {
    let may_search = search.as_ref().is_none_or(|(began, search)| {
        search.is_finished() && began.elapsed() >= SEARCH_AGAIN_AFTER
    });
    if may_search && storage::last(sources).is_ok_and(|last| storage::is_due(&last, now())) {
        let sources = sources.clone();
        let search_now = move || {
            let _ = nice(LEAST_URGENT);
            if let Err(error) = storage::read(&sources) {
                eprintln!("skep: {error}");
            }
        };
        *search = Some((Instant::now(), thread::spawn(search_now)));
    }
}

pub fn call(
    sources: &Sources,
    link: &Link,
    path: &str,
    send: Send,
    save: Option<&Path>,
    wait: Wait,
) -> Result<Vec<u8>, Failed> {
    let kind = match send {
        Send::File(_) => "application/octet-stream",
        _ => "application/json",
    };
    let headers = [
        format!("Authorization: Bearer {}", link.token),
        format!("Content-Type: {kind}"),
    ];
    let url = format!("{}{path}", link.url);
    let call = Call {
        url: &url,
        headers: &headers,
        send,
        save,
        wait,
    };
    web::ask(&sources.curl, &call).map_err(|failed| match failed {
        Failed::Refused(text) => Failed::Refused(format!("{}: {text}", link.url)),
        Failed::Lost(text) => Failed::Lost(format!("{}: {text}", link.url)),
    })
}
