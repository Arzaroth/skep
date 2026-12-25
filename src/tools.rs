use std::{path::Path, process::Command};

const ANSWER_WITHIN: &str = "20";
const NOT_FOUND: i32 = 127;
const TOO_LATE: i32 = 124;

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
            Err(format!("{} {}", output.status, said.trim()))
        }
    }
}
