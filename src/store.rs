use std::{
    fs::{self, File},
    io::ErrorKind,
    path::Path,
};

use serde::{Serialize, de::DeserializeOwned};

use crate::machine::named;

pub fn update<S: Default + Serialize + DeserializeOwned, T>(
    folder: &Path,
    name: &str,
    change: impl FnOnce(&mut S) -> Result<T, String>,
) -> Result<T, String> {
    fs::create_dir_all(folder).map_err(|e| named(folder, e))?;
    let lock = folder.join("lock");
    let held = File::create(&lock).map_err(|e| named(&lock, e))?;
    held.lock().map_err(|e| named(&lock, e))?;

    let path = folder.join(format!("{name}.json"));
    let mut state = match fs::read(&path) {
        Ok(text) => serde_json::from_slice(&text).map_err(|e| named(&path, e.into()))?,
        Err(error) if error.kind() == ErrorKind::NotFound => S::default(),
        Err(error) => return Err(named(&path, error)),
    };
    let result = change(&mut state)?;

    let next = folder.join(format!("{name}.next"));
    fs::write(&next, serde_json::json!(state).to_string()).map_err(|e| named(&next, e))?;
    fs::rename(&next, &path).map_err(|e| named(&path, e))?;
    Ok(result)
}
