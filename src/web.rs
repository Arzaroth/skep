use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

use crate::machine::named;

pub fn post(curl: &Path, url: &str, headers: &[String], body: &str) -> Result<String, String> {
    let mut config = format!("url = {}\ndata-raw = {}\n", quoted(url), quoted(body));
    for header in headers {
        let line = header.replace(char::is_control, " ");
        config.push_str(&format!("header = {}\n", quoted(&line)));
    }
    let mut child = Command::new(curl)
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
        .map_err(|e| named(curl, e))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let output = child.wait_with_output().map_err(|e| named(curl, e))?;
    let answer = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        return Ok(answer);
    }
    let refused = serde_json::from_str::<serde_json::Value>(&answer).ok();
    let refused = refused.and_then(|value| Some(value["error"].as_str()?.to_owned()));
    let said = String::from_utf8_lossy(&output.stderr);
    Err(refused.unwrap_or_else(|| said.trim().to_owned()))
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
}
