use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

use crate::machine::named;

const HTTP_REFUSED: i32 = 22;

pub struct Call<'a> {
    pub url: &'a str,
    pub headers: &'a [String],
    pub send: Send<'a>,
    pub save: Option<&'a Path>,
    pub wait: Wait,
}

pub enum Send<'a> {
    Nothing,
    Text(&'a str),
    File(&'a Path),
}

pub enum Wait {
    Seconds(u64),
    WhileItMoves,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Failed {
    Refused(String),
    Lost(String),
}

impl From<Failed> for String {
    fn from(failed: Failed) -> Self {
        match failed {
            Failed::Refused(text) | Failed::Lost(text) => text,
        }
    }
}

pub fn post(curl: &Path, url: &str, headers: &[String], body: &str) -> Result<String, String> {
    let call = Call {
        url,
        headers,
        send: Send::Text(body),
        save: None,
        wait: Wait::Seconds(20),
    };
    Ok(String::from_utf8_lossy(&ask(curl, &call)?).into_owned())
}

pub fn ask(curl: &Path, call: &Call) -> Result<Vec<u8>, Failed> {
    let mut config = format!("url = {}\n", quoted(call.url));
    match call.send {
        Send::Nothing => {}
        Send::Text(text) => config.push_str(&format!("data-raw = {}\n", quoted(text))),
        Send::File(path) => {
            let path = quoted(&path.to_string_lossy());
            config.push_str(&format!("request = POST\nupload-file = {path}\n"));
        }
    }
    if let Some(path) = call.save {
        let path = quoted(&path.to_string_lossy());
        config.push_str(&format!("output = {path}\n"));
    }
    config.push_str(&match call.wait {
        Wait::Seconds(most) => format!("max-time = {most}\n"),
        Wait::WhileItMoves => "connect-timeout = 20\nspeed-limit = 1\nspeed-time = 60\n".into(),
    });
    for header in call.headers {
        let line = header.replace(char::is_control, " ");
        config.push_str(&format!("header = {}\n", quoted(&line)));
    }
    let lost = |e| Failed::Lost(named(curl, e));
    let mut child = Command::new(curl)
        .args(["-sS", "--fail-with-body", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(lost)?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let output = child.wait_with_output().map_err(lost)?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let answer = match call.save {
        Some(path) => {
            let saved = fs::read(path).unwrap_or_default();
            let _ = fs::remove_file(path);
            saved
        }
        None => output.stdout,
    };
    if output.status.code() != Some(HTTP_REFUSED) {
        return Err(Failed::Lost(said));
    }
    let why = serde_json::from_slice::<serde_json::Value>(&answer).ok();
    let why = why.and_then(|value| Some(value["error"].as_str()?.to_owned()));
    Err(why.map_or(Failed::Lost(said), Failed::Refused))
}

fn quoted(text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"");
    let text = text.replace('\n', "\\n").replace('\r', "\\r");
    format!("\"{text}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_stays_on_its_line() {
        assert_eq!(quoted("a\"b\\c\nurl = x"), r#""a\"b\\c\nurl = x""#);
    }

    #[test]
    fn a_missing_curl_is_named() {
        let call = Call {
            url: "http://hub",
            headers: &[],
            send: Send::Nothing,
            save: None,
            wait: Wait::Seconds(1),
        };
        let Err(Failed::Lost(why)) = ask(Path::new("/nonexistent/curl"), &call) else {
            panic!("it was called");
        };
        assert!(why.starts_with("/nonexistent/curl: "), "{why}");
    }

    #[test]
    fn a_file_is_sent_and_a_failed_download_leaves_none() {
        let folder = tempfile::tempdir().unwrap();
        let (curl, saved) = (folder.path().join("curl"), folder.path().join("saved"));
        let answers = |exit: i32, said: &str| {
            let text = format!(
                "cat > \"$0.asked\"; echo '{said}' > '{}'; echo why >&2; exit {exit}",
                saved.display()
            );
            let write = r#"printf '#!/bin/sh\n%s\n' "$1" > "$0" && chmod +x "$0""#;
            let mut command = Command::new("sh");
            command.args(["-c", write]).arg(&curl).arg(text);
            assert!(command.status().unwrap().success());
            let call = Call {
                url: "http://hub",
                headers: &[],
                send: Send::File(Path::new("/some/pack")),
                save: Some(&saved),
                wait: Wait::WhileItMoves,
            };
            ask(&curl, &call)
        };
        assert_eq!(answers(0, "whole"), Ok(Vec::new()));
        assert_eq!(fs::read_to_string(&saved).unwrap(), "whole\n");
        let asked = fs::read_to_string(folder.path().join("curl.asked")).unwrap();
        assert!(asked.contains("upload-file = \"/some/pack\"\n"), "{asked}");

        let refused = Err(Failed::Refused("no".into()));
        assert_eq!(answers(22, r#"{"error": "no"}"#), refused);
        assert!(!saved.exists());
        assert_eq!(answers(22, "<html>"), Err(Failed::Lost("why".into())));
        assert_eq!(answers(28, "half"), Err(Failed::Lost("why".into())));
        assert!(!saved.exists());
    }
}
