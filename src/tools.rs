use std::{
    collections::BTreeMap,
    io::ErrorKind,
    os::unix::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    sync::mpsc::channel,
    thread,
    time::Duration,
};

use rustix::process::{Pid, Signal, kill_process_group};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{machine::Sources, report::Tool, run::now};

const ANSWER_WITHIN: Duration = Duration::from_secs(20);
const NOT_FOUND: i32 = 127;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Logins {
    credentials: Vec<Login>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Login {
    provider: String,
    name: String,
    label: Option<String>,
    active: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Quotas {
    rows: Vec<Quota>,
    errors: Vec<Problem>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Quota {
    label: String,
    provider: String,
    plan_label: Option<String>,
    stale: bool,
    stale_reason: Option<String>,
    overview: Vec<Window>,
    cost: Option<Cost>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Window {
    label: String,
    fraction: Option<f64>,
    marker: Option<f64>,
    value: String,
    reset: String,
    tooltip: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Cost {
    today_usd: Option<f64>,
    today_tokens: Option<f64>,
    monthly_usd: Option<f64>,
    monthly_tokens: Option<f64>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Problem {
    provider: String,
    display: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Models {
    models: Vec<Model>,
    services: BTreeMap<String, Service>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Model {
    id: String,
    runtime: String,
    loaded: Option<bool>,
    size: Option<f64>,
    context: Option<f64>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Service {
    running: Option<bool>,
    health: Option<String>,
}

pub fn tools(sources: &Sources) -> BTreeMap<String, Tool> {
    thread::scope(|scope| {
        let reads = [
            (
                "Remuda",
                scope.spawn(|| read::<Logins>(&sources.remuda, &["list", "--json"])),
            ),
            (
                "TokenGauge",
                scope.spawn(|| read::<Quotas>(&sources.tokengauge, &["--json"])),
            ),
            (
                "Kiln",
                scope.spawn(|| read::<Models>(&sources.kiln, &["list", "--json"])),
            ),
        ];
        let named = reads.into_iter().map(|(name, reading)| {
            let read = reading.join();
            let read = read.unwrap_or_else(|_| Err("skep failed while reading it".into()));
            let tool = Tool {
                read_at: now(),
                error: read.as_ref().err().cloned(),
                value: read.unwrap_or_default(),
            };
            (name.to_owned(), tool)
        });
        named.collect()
    })
}

fn read<S: Serialize + DeserializeOwned>(program: &Path, words: &[&str]) -> Result<Value, String> {
    let Some(text) = ask(program, words)? else {
        return Ok(Value::Null);
    };
    let known: S = serde_json::from_str(&text).map_err(|e| format!("cannot read it: {e}"))?;
    Ok(json!(known))
}

pub fn ask(program: &Path, words: &[&str]) -> Result<Option<String>, String> {
    ask_within(ANSWER_WITHIN, program, words)
}

fn ask_within(limit: Duration, program: &Path, words: &[&str]) -> Result<Option<String>, String> {
    let started = Command::new(program)
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn();
    let child = match started {
        Ok(child) => child,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let group = i32::try_from(child.id()).ok().and_then(Pid::from_raw);
    let (answers, answer) = channel();
    thread::spawn(move || answers.send(child.wait_with_output()));
    let Ok(output) = answer.recv_timeout(limit) else {
        let _ = group.map(|group| kill_process_group(group, Signal::KILL));
        return Err(format!("no answer within {} seconds", limit.as_secs()));
    };
    let output = output.map_err(|e| e.to_string())?;
    match output.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&output.stdout).into_owned())),
        Some(NOT_FOUND) => Ok(None),
        _ => {
            let said = String::from_utf8_lossy(&output.stderr);
            let said = said.trim().lines().next().unwrap_or_default();
            Err(format!("{} {said}", output.status))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_tool_is_no_error() {
        let ask = |program: &str, words: &[&str]| ask(Path::new(program), words);
        assert_eq!(ask("/nonexistent", &[]), Ok(None));
        assert_eq!(ask("sh", &["-c", "exit 127"]), Ok(None));
        assert!(ask("/", &[]).is_err());
        assert!(ask("sh", &["-c", "echo no >&2; exit 1"]).is_err());
    }

    #[test]
    fn a_tool_that_hangs_is_stopped_with_what_it_started() {
        let folder = tempfile::tempdir().unwrap();
        let mark = folder.path().join("mark");
        let script = format!("(sleep 1; touch {}) & wait", mark.display());
        let limit = Duration::from_millis(200);
        let answer = ask_within(limit, Path::new("sh"), &["-c", &script]);
        assert_eq!(answer, Err("no answer within 0 seconds".into()));
        thread::sleep(Duration::from_millis(1200));
        assert!(!mark.exists());
    }
}
