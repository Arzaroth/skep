use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Read,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant},
};

use argon2::Argon2;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{machine::named, run::now, store};

const SESSION_SECONDS: u64 = 30 * 86400;
const FREE_TRIES: u32 = 5;
const LONGEST_PAUSE: Duration = Duration::from_secs(300);
pub const SHORTEST_PASSWORD: usize = 12;

#[derive(Default, Serialize, Deserialize)]
struct Secrets {
    password: Option<String>,
    machines: BTreeMap<String, String>,
    #[serde(default)]
    only_report: BTreeSet<String>,
    sessions: BTreeMap<String, u64>,
}

pub struct Auth {
    folder: PathBuf,
    failures: Mutex<(u32, Instant)>,
}

impl Auth {
    pub fn new(folder: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
            failures: Mutex::new((0, Instant::now())),
        }
    }

    fn change<T>(
        &self,
        change: impl FnOnce(&mut Secrets) -> Result<T, String>,
    ) -> Result<T, String> {
        store::make_folder(&self.folder)?;
        let private = fs::Permissions::from_mode(0o700);
        fs::set_permissions(&self.folder, private).map_err(|e| named(&self.folder, e))?;
        store::update(&self.folder, "secrets", change)
    }

    fn read(&self) -> Result<Secrets, String> {
        store::read(&self.folder, "secrets")
    }

    pub fn set_password(&self, password: &str) -> Result<(), String> {
        if password.chars().count() < SHORTEST_PASSWORD {
            return Err(format!(
                "a password needs {SHORTEST_PASSWORD} characters or more"
            ));
        }
        let salt = random::<16>()?;
        let hash = format!("{} {}", hex(&salt), stretch(password, &hex(&salt))?);
        self.change(|secrets| {
            secrets.password = Some(hash);
            secrets.sessions.clear();
            Ok(())
        })
    }

    pub fn has_password(&self) -> Result<bool, String> {
        Ok(self.read()?.password.is_some())
    }

    pub fn add_machine(&self, name: &str, only_reports: bool) -> Result<String, String> {
        let fine = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
        if name.is_empty() || name.len() > 64 || !name.chars().all(fine) {
            return Err(format!(
                "`{name}` is not a name, use letters, digits, `-`, `_` and `.`"
            ));
        }
        let token = hex(&random::<32>()?);
        self.change(|secrets| {
            if secrets.machines.contains_key(name) {
                return Err(format!("{name} is already known, remove it first"));
            }
            secrets.machines.insert(name.to_owned(), digest(&token));
            if only_reports {
                secrets.only_report.insert(name.to_owned());
            }
            Ok(())
        })?;
        Ok(token)
    }

    pub fn remove_machine(&self, name: &str) -> Result<(), String> {
        self.change(|secrets| {
            let known = secrets.machines.remove(name);
            secrets.only_report.remove(name);
            known
                .map(|_| ())
                .ok_or_else(|| format!("{name} is not known"))
        })
    }

    pub fn machines(&self) -> Result<Vec<String>, String> {
        Ok(self.read()?.machines.into_keys().collect())
    }

    pub fn machine(&self, token: &str) -> Result<Option<String>, String> {
        let wanted = digest(token);
        let machines = self.read()?.machines.into_iter();
        Ok(machines
            .filter(|(_, hash)| *hash == wanted)
            .map(|(name, _)| name)
            .next())
    }

    pub fn only_reports(&self, name: &str) -> Result<bool, String> {
        Ok(self.read()?.only_report.contains(name))
    }

    pub fn log_in(&self, password: &str) -> Result<Result<String, Duration>, String> {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let (count, open_at) = *failures;
        let pause = open_at.saturating_duration_since(Instant::now());
        if !pause.is_zero() {
            return Ok(Err(pause));
        }
        let known = self.read()?.password.unwrap_or_default();
        let matches = match known.split_once(' ') {
            Some((salt, hash)) => stretch(password, salt)? == hash,
            None => false,
        };
        if !matches {
            let extra = (count + 1).saturating_sub(FREE_TRIES - 1).min(10);
            let pause = if extra == 0 {
                Duration::ZERO
            } else {
                Duration::from_secs(1 << extra).min(LONGEST_PAUSE)
            };
            *failures = ((count + 1).min(1000), Instant::now() + pause);
            return Ok(Err(pause));
        }
        *failures = (0, Instant::now());
        let session = hex(&random::<32>()?);
        self.change(|secrets| {
            let now = now();
            secrets.sessions.retain(|_, until| *until > now);
            let until = now + SESSION_SECONDS;
            secrets.sessions.insert(digest(&session), until);
            Ok(())
        })?;
        Ok(Ok(session))
    }

    pub fn is_logged_in(&self, session: &str) -> Result<bool, String> {
        let until = self.read()?.sessions.get(&digest(session)).copied();
        Ok(until.is_some_and(|until| until > now()))
    }

    pub fn log_out(&self, session: &str) -> Result<(), String> {
        self.change(|secrets| {
            secrets.sessions.remove(&digest(session));
            Ok(())
        })
    }
}

pub fn name_at_random() -> Result<String, String> {
    Ok(hex(&random::<16>()?))
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let source = Path::new("/dev/urandom");
    let mut bytes = [0; N];
    let read = File::open(source).and_then(|mut file| file.read_exact(&mut bytes));
    read.map_err(|e| named(source, e))?;
    Ok(bytes)
}

fn stretch(password: &str, salt: &str) -> Result<String, String> {
    let mut hash = [0; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt.as_bytes(), &mut hash)
        .map_err(|e| format!("cannot hash the password: {e}"))?;
    Ok(hex(&hash))
}

fn digest(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_opens_a_session_until_it_is_changed() {
        let dir = tempfile::tempdir().unwrap();
        let auth = Auth::new(dir.path());
        assert!(!auth.has_password().unwrap());
        assert!(auth.log_in("").unwrap().is_err());
        assert!(auth.set_password("short").is_err());
        auth.set_password("correct horse battery").unwrap();
        let session = auth.log_in("correct horse battery").unwrap().unwrap();
        assert!(auth.is_logged_in(&session).unwrap());
        assert!(!auth.is_logged_in("other").unwrap());
        let kept = fs::read_to_string(dir.path().join("secrets.json")).unwrap();
        assert!(!kept.contains(&session) && !kept.contains("horse"));

        auth.log_out(&session).unwrap();
        assert!(!auth.is_logged_in(&session).unwrap());
        let session = auth.log_in("correct horse battery").unwrap().unwrap();
        auth.set_password("another long password").unwrap();
        assert!(!auth.is_logged_in(&session).unwrap());
    }

    #[test]
    fn wrong_passwords_slow_down_the_next_try() {
        let dir = tempfile::tempdir().unwrap();
        let auth = Auth::new(dir.path());
        auth.set_password("correct horse battery").unwrap();
        for _ in 0..FREE_TRIES - 1 {
            assert_eq!(auth.log_in("wrong").unwrap(), Err(Duration::ZERO));
        }
        assert!(auth.log_in("correct horse battery").unwrap().is_ok());
        for _ in 0..FREE_TRIES {
            assert!(auth.log_in("wrong").unwrap().is_err());
        }
        let pause = auth.log_in("correct horse battery").unwrap().unwrap_err();
        assert!(!pause.is_zero());
    }

    #[test]
    fn a_folder_that_cannot_be_used_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("file");
        fs::write(&file, "").unwrap();
        let auth = Auth::new(&file);
        assert!(auth.add_machine("tower", false).is_err());
        assert!(auth.log_in("wrong").is_err());
        assert!(auth.machines().is_err());
    }

    #[test]
    fn a_machine_is_known_by_its_token() {
        let dir = tempfile::tempdir().unwrap();
        let auth = Auth::new(dir.path());
        let token = auth.add_machine("tower", false).unwrap();
        assert_eq!(auth.machine(&token).unwrap().as_deref(), Some("tower"));
        assert_eq!(auth.machine("").unwrap(), None);
        assert!(auth.add_machine("tower", false).is_err());
        for wrong in ["", "a b", "../x", "é"] {
            assert!(auth.add_machine(wrong, false).is_err());
        }
        assert_eq!(auth.machines().unwrap(), ["tower"]);
        auth.remove_machine("tower").unwrap();
        assert!(auth.remove_machine("tower").is_err());
        assert_eq!(auth.machine(&token).unwrap(), None);
    }
}
