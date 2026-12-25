use std::{
    fs::{self, File},
    io::ErrorKind,
    path::Path,
};

use serde::{Serialize, de::DeserializeOwned};

use crate::machine::named;

pub fn make_folder(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|e| named(path, e))
}

pub fn create(path: &Path) -> Result<File, String> {
    File::create(path).map_err(|e| named(path, e))
}

pub fn open(path: &Path) -> Result<File, String> {
    File::open(path).map_err(|e| named(path, e))
}

pub fn write(path: &Path, text: impl AsRef<[u8]>) -> Result<(), String> {
    fs::write(path, text).map_err(|e| named(path, e))
}

pub fn read<S: Default + DeserializeOwned>(folder: &Path, name: &str) -> Result<S, String> {
    let path = folder.join(format!("{name}.json"));
    match fs::read(&path) {
        Ok(text) => serde_json::from_slice(&text).map_err(|e| named(&path, e.into())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(S::default()),
        Err(error) => Err(named(&path, error)),
    }
}

pub fn update<S: Default + Serialize + DeserializeOwned, T>(
    folder: &Path,
    name: &str,
    change: impl FnOnce(&mut S) -> Result<T, String>,
) -> Result<T, String> {
    make_folder(folder)?;
    let lock = folder.join("lock");
    let held = create(&lock)?;
    held.lock().map_err(|e| named(&lock, e))?;

    let mut state = read(folder, name)?;
    let result = change(&mut state)?;

    let next = folder.join(format!("{name}.next"));
    write(&next, serde_json::json!(state).to_string())?;
    let path = folder.join(format!("{name}.json"));
    fs::rename(&next, &path).map_err(|e| named(&path, e))?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_names_the_file_it_is_about() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("file");
        write(&file, "text").unwrap();
        assert!(open(&file).is_ok());
        let below = file.join("below");
        for error in [
            make_folder(&below).unwrap_err(),
            write(&below, "").unwrap_err(),
            create(&below).unwrap_err(),
            open(&below).unwrap_err(),
            read::<String>(&file, "below").unwrap_err(),
        ] {
            assert!(error.contains("/file/below"), "{error}");
        }
        assert!(update(&file, "below", |_: &mut String| Ok(())).is_err());
    }
}
