use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{machine::Sources, secrets::hide, tools::ask};

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub at: u64,
    pub from: String,
    pub text: String,
    pub is_bad: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct Log {
    pub entries: Vec<Entry>,
    pub notes: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Change {
    at: u64,
    provider: String,
    name: String,
    ok: bool,
    message: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Line {
    #[serde(rename = "__REALTIME_TIMESTAMP")]
    at: String,
    #[serde(rename = "MESSAGE")]
    message: serde_json::Value,
    #[serde(rename = "_SYSTEMD_UNIT")]
    unit: Option<String>,
    #[serde(rename = "_SYSTEMD_USER_UNIT")]
    user_unit: Option<String>,
}

pub fn log(sources: &Sources, most: usize) -> Log {
    let mut log = Log::default();
    let most = most.to_string();
    let mut add = |name: &str, read: Result<Vec<Entry>, String>| match read {
        Ok(entries) => log.entries.extend(entries),
        Err(error) => log
            .notes
            .push(format!("the log of {name}: {}", public(&error))),
    };
    add("Remuda", changes(sources, &most));
    if sources.mac.is_none() {
        add("skep", lines(sources, &most));
    }
    log.entries.sort_by_key(|entry| std::cmp::Reverse(entry.at));
    log
}

fn read<Value: DeserializeOwned>(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("cannot read it: {e}"))
}

fn changes(sources: &Sources, most: &str) -> Result<Vec<Entry>, String> {
    let Some(text) = ask(&sources.remuda, &["log", "--json", "-n", most])? else {
        return Ok(Vec::new());
    };
    let entry = |change: Change| Entry {
        at: change.at / 1000,
        from: public(&format!("Remuda {} {}", change.provider, change.name)),
        text: public(&change.message),
        is_bad: !change.ok,
    };
    Ok(read::<Vec<_>>(&text)?.into_iter().map(entry).collect())
}

fn lines(sources: &Sources, most: &str) -> Result<Vec<Entry>, String> {
    let words = [
        "--quiet",
        "--no-pager",
        "--output=json",
        "--output-fields=MESSAGE,_SYSTEMD_UNIT,_SYSTEMD_USER_UNIT",
        "-n",
        most,
        "_COMM=skep",
    ];
    let text = ask(&sources.journalctl, &words)?.unwrap_or_default();
    let entry = |line: &str| {
        let line: Line = read(line)?;
        let at: u64 = line.at.parse().map_err(|_| "a line has no time")?;
        let unit = line.user_unit.or(line.unit).unwrap_or_default();
        let text = line.message.as_str().unwrap_or("a line that is not text");
        Ok(Entry {
            at: at / 1_000_000,
            from: match unit.strip_suffix(".service") {
                Some(unit) => public(unit),
                None => "skep".into(),
            },
            text: public(text.strip_prefix("skep: ").unwrap_or(text)),
            is_bad: false,
        })
    };
    text.lines().map(entry).collect()
}

fn public(text: &str) -> String {
    let is_address = |word: &&str| {
        let sides = word.split_once('@');
        sides.is_some_and(|(before, after)| !before.is_empty() && after.contains('.'))
    };
    let text = hide(text);
    let words: Vec<_> = text.split(' ').filter(|word| !is_address(word)).collect();
    words.join(" ").trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_left_out() {
        for (text, wanted) in [
            ("switched to perso me@example.com", "switched to perso"),
            ("work (a.b@example.com) for a page", "work for a page"),
            (
                "installed @scope/tool@2 at 5",
                "installed @scope/tool@2 at 5",
            ),
        ] {
            assert_eq!(public(text), wanted);
        }
    }
}
