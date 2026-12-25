use std::{borrow::Cow, sync::LazyLock};

use regex::{Captures, Regex};

const HIDDEN: &str = "[hidden]";
const NAMES: &str = "password|passwd|passphrase|pwd|secret|token|api[_-]?key|access[_-]?key|private[_-]?key|auth[_-]?key|authorization|credentials?";

struct Rules {
    whole: Regex,
    named: Regex,
    quoted: Regex,
    names: Regex,
    login: Regex,
    placeholder: Regex,
    mixed: Regex,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let rule = |text: &str| Regex::new(text).expect("the rules are fixed");
    Rules {
        whole: rule(concat!(
            r"(?s)-----BEGIN [A-Z ]*PRIVATE KEY-----.*?(?:-----END [A-Z ]*PRIVATE KEY-----|\z)",
            r"|\b(?:sk|rk|pk)[-_][A-Za-z0-9_-]{16,}",
            r"|\bgh[opsur]_[A-Za-z0-9]{20,}|\bgithub_pat_\w{20,}|\bglpat-[\w-]{16,}",
            r"|\bxox[a-z]-[\w-]{10,}|\b(?:AKIA|ASIA)[A-Z0-9]{16}\b|\bAIza[\w-]{30,}",
            r"|\bya29\.[\w-]{20,}|\beyJ[\w-]{10,}\.[\w-]{10,}(?:\.[\w-]*)?",
            r"|\b(?:hf|npm|dop_v1|shpat|whsec|tskey)[-_][A-Za-z0-9_-]{16,}",
            r"|\bAGE-SECRET-KEY-[A-Z0-9]{20,}",
        )),
        named: rule(&format!(
            r#"(?i)((?:{NAMES})[\w-]*\\?["']?\s*(?:[:=]|\s)\s*\\?["']?(?:(?:bearer|basic|token)\s+)?|\bbearer\s+)([^\s"'\\]{{6,}})"#
        )),
        quoted: rule(&format!(
            r#"(?i)((?:{NAMES})[\w-]*\\?["']?\s*[:=]\s*)("(?:[^"\\]|\\.){{6,}}|'(?:[^'\\]|\\.){{6,}}|\\"[^"\\]{{6,}}|\\'[^'\\]{{6,}})"#
        )),
        names: rule(&format!("(?i){NAMES}|bearer|cookie")),
        login: rule(r"(://[^\s/:@]*:)[^\s/@]+@"),
        placeholder: rule(concat!(
            r"^(?:\$(?:[A-Z0-9_]+|[a-z_]+)|\$\{[^}]*\}|\{\{.*\}\}|<[^<>]+>)\W*$",
            r"|^\$\(",
        )),
        mixed: rule(r"[A-Za-z0-9_+=-]{32,}"),
    }
});

pub fn hide(text: &str) -> Cow<'_, str> {
    let rules = &*RULES;
    let text = rules.whole.replace_all(text, HIDDEN);
    let named = |found: &Captures| {
        let separated = found[1].ends_with([':', '=', '"', '\'']) || found[1].contains([':', '=']);
        let is_flag = !separated && !looks_random(&found[2], 12);
        if is_flag || rules.placeholder.is_match(&found[2]) {
            return found[0].to_owned();
        }
        format!("{}{HIDDEN}", &found[1])
    };
    let quoted = |found: &Captures| {
        let (quote, value) = found[2].split_at(1 + usize::from(found[2].starts_with('\\')));
        if rules.placeholder.is_match(value) {
            return found[0].to_owned();
        }
        format!("{}{quote}{HIDDEN}", &found[1])
    };
    let text = replace(text, |text| rules.quoted.replace_all(text, quoted));
    let text = replace(text, |text| rules.named.replace_all(text, named));
    let login = format!("${{1}}{HIDDEN}@");
    let text = replace(text, |text| rules.login.replace_all(text, &login));
    replace(text, |text| {
        rules.mixed.replace_all(text, |found: &Captures| {
            let word = &found[0];
            let shown = if looks_random(word, 32) { HIDDEN } else { word };
            shown.to_owned()
        })
    })
}

pub fn names_a_secret(name: &str) -> bool {
    RULES.names.is_match(name)
}

fn replace<'a>(text: Cow<'a, str>, change: impl Fn(&str) -> Cow<'_, str>) -> Cow<'a, str> {
    let changed = match change(&text) {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed),
    };
    changed.map_or(text, Cow::Owned)
}

fn looks_random(word: &str, least: usize) -> bool {
    let has = |kind: fn(&char) -> bool| word.chars().any(|c| kind(&c));
    let digits = word.chars().filter(char::is_ascii_digit).count();
    word.len() >= least
        && digits >= 2
        && has(char::is_ascii_lowercase)
        && has(char::is_ascii_uppercase)
        && !word.contains("--")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn random(length: usize) -> String {
        "aB3xK9".chars().cycle().take(length).collect()
    }

    #[test]
    fn secrets_are_hidden_wherever_they_stand() {
        let key = random(24);
        for (text, shown) in [
            (format!("use sk-{key} here"), "use [hidden] here"),
            (format!("ghp_{key}"), "[hidden]"),
            (
                format!("DB_PASSWORD={}", "hunter22"),
                "DB_PASSWORD=[hidden]",
            ),
            (
                format!("{{\"api_key\": \"{key}\"}}"),
                "{\"api_key\": \"[hidden]\"}",
            ),
            (
                format!("{{\\\"token\\\":\\\"{key}\\\"}}"),
                "{\\\"token\\\":\\\"[hidden]\\\"}",
            ),
            (
                format!("-H 'Authorization: Bearer {key}'"),
                "-H 'Authorization: Bearer [hidden]'",
            ),
            (format!("--token {key} run"), "--token [hidden] run"),
            (
                format!("postgres://me:{}@db/app", "hunter22"),
                "postgres://me:[hidden]@db/app",
            ),
            (
                format!("password={}@2024;x, then", "hunter"),
                "password=[hidden] then",
            ),
            (
                format!("password: \"{} of words\"", "a phrase"),
                "password: \"[hidden]\"",
            ),
            (format!("password=${}1!", "uperSecret"), "password=[hidden]"),
            (format!("token=[{}]", "abc123xyz"), "token=[hidden]"),
            (
                format!("password: \"{{{}!}}\"", "s3cret"),
                "password: \"[hidden]\"",
            ),
            (
                format!("password = \"ab\\\"{} \\\\ of it\", then", "the rest"),
                "password = \"[hidden]\", then",
            ),
            (
                format!("{{\\\"token\\\":\\\"{}\\\",\\\"a\\\":1}}", "a phrase"),
                "{\\\"token\\\":\\\"[hidden]\\\",\\\"a\\\":1}",
            ),
            (format!("signed {}", random(40)), "signed [hidden]"),
            (
                format!(
                    "-----BEGIN {0}-----\nabc\n-----END {0}----- after",
                    "PRIVATE KEY"
                ),
                "[hidden] after",
            ),
            (
                format!("-----BEGIN {} KEY-----\nabc", "PRIVATE"),
                "[hidden]",
            ),
        ] {
            assert_eq!(hide(&text), shown);
        }
    }

    #[test]
    fn ordinary_text_is_left_alone() {
        for text in [
            "the token count of each session",
            "password: $PASSWORD, token={{ token }}",
            "token={{token}} password=<password> secret=$(cat file)",
            "password: \"${DATABASE_PASSWORD}\"",
            "commit f138b4c396c32bab8767be23528bddcdec5c26f4",
            "see https://example.com:8443/path and src/main.rs:12",
            "a_function_name_that_is_long_enough_to_look_odd",
            "ask for the secret question again",
        ] {
            assert_eq!(hide(text), text);
        }
        assert!(names_a_secret("GITHUB_TOKEN") && !names_a_secret("theme"));
    }
}
