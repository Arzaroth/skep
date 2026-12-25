use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, ErrorKind, Write},
    path::{Path, PathBuf},
};

use serde::{Serialize, de::DeserializeOwned};

use crate::{machine::named, store};

const DAY: u64 = 86400;
pub const DAYS_KEPT: u64 = 30;

pub trait Dated {
    fn at(&self) -> u64;
}

pub struct Days {
    folder: PathBuf,
}

impl Days {
    pub fn new(folder: &Path, name: &str) -> Self {
        Self {
            folder: folder.join(name),
        }
    }

    fn file(&self, day: u64) -> PathBuf {
        self.folder.join(format!("{day}.jsonl"))
    }

    pub fn add<T: Dated + Serialize>(&self, entry: &T) -> Result<(), String> {
        store::make_folder(&self.folder)?;
        let day = entry.at() / DAY;
        let path = self.file(day);
        let is_new = !path.exists();
        let mut line = serde_json::json!(entry).to_string();
        line.push('\n');
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| named(&path, e))?;
        file.write_all(line.as_bytes())
            .map_err(|e| named(&path, e))?;
        if is_new {
            self.forget_before(day.saturating_sub(DAYS_KEPT));
        }
        Ok(())
    }

    fn forget_before(&self, oldest: u64) {
        for entry in fs::read_dir(&self.folder).into_iter().flatten().flatten() {
            let path = entry.path();
            let day = path
                .file_stem()
                .and_then(|day| day.to_str()?.parse::<u64>().ok());
            if day.is_some_and(|day| day < oldest) {
                let _ = fs::remove_file(path);
            }
        }
    }

    pub fn since<T: Dated + DeserializeOwned>(
        &self,
        start: u64,
        now: u64,
    ) -> Result<Vec<T>, String> {
        let mut entries = Vec::new();
        for day in start / DAY..=now / DAY {
            let path = self.file(day);
            let file = match fs::File::open(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(named(&path, error)),
            };
            for line in BufReader::new(file).lines() {
                let line = line.map_err(|e| named(&path, e))?;
                let entry = serde_json::from_str::<T>(&line).ok();
                entries.extend(entry.filter(|entry| (start..=now).contains(&entry.at())));
            }
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Entry(u64);

    impl Dated for Entry {
        fn at(&self) -> u64 {
            self.0
        }
    }

    #[test]
    fn keeps_thirty_days_and_skips_a_torn_line() {
        let dir = tempfile::tempdir().unwrap();
        let days = Days::new(dir.path(), "days");
        assert!(days.since::<Entry>(0, DAY).unwrap().is_empty());
        days.add(&Entry(5)).unwrap();
        days.add(&Entry(DAY + 5)).unwrap();
        fs::write(days.file(2), "17280").unwrap();
        days.add(&Entry(2 * DAY + 5)).unwrap();
        assert_eq!(days.since::<Entry>(6, 2 * DAY).unwrap(), [Entry(DAY + 5)]);

        days.add(&Entry(32 * DAY)).unwrap();
        let kept = days.since::<Entry>(0, 32 * DAY).unwrap();
        assert_eq!(kept.last(), Some(&Entry(32 * DAY)));
        assert!(!days.file(1).exists() && days.file(2).exists());
    }

    #[test]
    fn a_folder_that_cannot_be_used_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("file"), "").unwrap();
        let days = Days::new(dir.path(), "file");
        assert!(days.add(&Entry(5)).is_err());
        assert!(days.since::<Entry>(0, 9).is_err());
        let days = Days::new(dir.path(), "days");
        fs::create_dir_all(days.file(0)).unwrap();
        assert!(days.add(&Entry(5)).is_err());
        assert!(days.since::<Entry>(0, 9).is_err());
    }
}
