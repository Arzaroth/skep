use std::{fs, io::ErrorKind, path::Path};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{machine::Sources, tools::ask};

#[derive(Deserialize)]
struct Store {
    store: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Proxy {
    enabled: bool,
    lan: bool,
    port: Option<u16>,
}

#[derive(Deserialize)]
struct Vital {
    id: String,
    level: String,
}

fn router(sources: &Sources) -> Result<Value, String> {
    let run = |what| ask(&sources.remuda, &[what, "--json"]);
    let Some(text) = run("list").map_err(|_| "Remuda did not answer")? else {
        return Ok(json!({"installed": false}));
    };
    let store: Store = serde_json::from_str(&text).map_err(|_| "cannot locate the Remuda store")?;
    if !Path::new(&store.store).is_absolute() {
        return Err("cannot locate the Remuda store".into());
    }
    let proxy = match fs::read(Path::new(&store.store).join(".proxy.json")) {
        Ok(bytes) => {
            serde_json::from_slice::<Proxy>(&bytes).map_err(|_| "cannot read proxy settings")?
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Proxy::default(),
        Err(_) => return Err("cannot read proxy settings".into()),
    };
    let service = run("doctor")
        .ok()
        .flatten()
        .and_then(|text| serde_json::from_str::<Vec<Vital>>(&text).ok())
        .and_then(|checks| checks.into_iter().find(|check| check.id == "serve"))
        .map(|vital| vital.level);
    Ok(json!({"installed":true, "proxy":proxy, "service":service}))
}

fn version(program: &Path) -> String {
    match ask(program, &["--version"]) {
        Ok(None) => "Not installed".into(),
        Ok(Some(text)) => text
            .split_whitespace()
            .find(|word| word.starts_with(|c: char| c.is_ascii_digit()))
            .unwrap_or("Unknown")
            .to_owned(),
        Err(_) => "Unreadable".into(),
    }
}

fn maintenance(sources: &Sources) -> Value {
    let tools = json!({
        "skep":env!("CARGO_PKG_VERSION"), "Remuda":version(&sources.remuda),
        "TokenGauge":version(&sources.tokengauge), "Kiln":version(&sources.kiln),
    });
    let managers: &[(&str, &[&str])] = &[
        ("pacman", &["-Q"]),
        (
            "dpkg-query",
            &[
                "-W",
                "-f=${db:Status-Status} ${binary:Package} ${Version}\\n",
            ],
        ),
        ("rpm", &["-qa", "--qf", "%{NAME} %{VERSION}-%{RELEASE}\\n"]),
        ("brew", &["list", "--versions"]),
    ];
    for &(manager, args) in managers {
        let text = match ask(&sources.bin.join(manager), args) {
            Ok(None) => continue,
            Ok(Some(text)) => text,
            Err(_) => return json!({"tools":tools,"error":format!("{manager} failed")}),
        };
        let mut packages = Vec::new();
        for row in text.lines() {
            let mut fields = row.split_whitespace();
            if manager == "dpkg-query" && fields.next() != Some("installed") {
                continue;
            }
            let (Some(name), Some(version)) = (fields.next(), fields.next()) else {
                return json!({"tools":tools,"error":format!("cannot read {manager} output")});
            };
            packages.push(format!("{name} {version}"));
        }
        packages.sort();
        let count = packages.len();
        packages.truncate(5000);
        return json!({"tools":tools,"manager":manager,"count":count,"packages":packages});
    }
    json!({"tools":tools,"error":"No supported package manager found"})
}

pub fn inspect(sources: &Sources, what: &str) -> Result<Value, String> {
    match what {
        "router" => router(sources),
        "maintenance" => Ok(maintenance(sources)),
        _ => Err("unknown inspection".into()),
    }
}
