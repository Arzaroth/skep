use std::{collections::BTreeMap, path::Path, process::Command, thread};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{machine::Sources, report::Tool, run::now};

const ANSWER_WITHIN: &str = "20";
const NOT_FOUND: i32 = 127;
const TOO_LATE: i32 = 124;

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
    let output = Command::new("timeout")
        .arg(ANSWER_WITHIN)
        .arg(program)
        .args(words)
        .output()
        .map_err(|e| format!("timeout: {e}"))?;
    match output.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&output.stdout).into_owned())),
        Some(NOT_FOUND) => Ok(None),
        Some(TOO_LATE) => Err(format!("no answer within {ANSWER_WITHIN} seconds")),
        _ => {
            let said = String::from_utf8_lossy(&output.stderr);
            let said = said.trim().lines().next().unwrap_or_default();
            Err(format!("{} {said}", output.status))
        }
    }
}
