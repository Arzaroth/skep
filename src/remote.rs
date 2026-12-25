use std::{
    ffi::OsStr,
    fs,
    io::Write,
    path::Path,
    process::{self, Command},
    thread,
    time::Instant,
};

use serde::Deserialize;
use serde_json::json;

use crate::{
    agent::{Link, call, link},
    hub::jobs::{End, Kind, Order, next_frame},
    machine::{Sources, named},
    project::{Work, below, pack, snapshot},
    store,
    web::{Failed, Send, Wait},
};

const GIVE_UP_AFTER: u32 = 60;

#[derive(Deserialize)]
struct Chosen {
    id: String,
    machine: String,
    known: Option<Vec<String>>,
}

pub struct Screen<'a> {
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
}

impl Screen<'_> {
    fn show(&mut self, kind: u8, bytes: &[u8]) -> Result<(), String> {
        let to = match kind {
            1 => &mut self.out,
            _ => &mut self.err,
        };
        let shown = to.write_all(bytes).and_then(|()| to.flush());
        shown.map_err(|e| format!("cannot show the output: {e}"))
    }
}

pub fn send(
    sources: &Sources,
    folder: &Path,
    order: Order,
    screen: &mut Screen,
    tell: &mut dyn FnMut(&str),
) -> Result<u8, String> {
    let link = link(sources)?;
    for path in &order.bring {
        below(path)?;
    }
    let spare = sources.keeps(&format!("sending/{}", process::id()))?;
    let _ = fs::remove_dir_all(&spare);
    store::make_folder(&spare)?;
    let ended = Sending {
        sources,
        link: &link,
        folder,
        spare: &spare,
    }
    .send(order, screen, tell);
    let _ = fs::remove_dir_all(&spare);
    ended
}

struct Sending<'a> {
    sources: &'a Sources,
    link: &'a Link,
    folder: &'a Path,
    spare: &'a Path,
}

impl Sending<'_> {
    fn send(
        &self,
        order: Order,
        screen: &mut Screen,
        tell: &mut dyn FnMut(&str),
    ) -> Result<u8, String> {
        let work = snapshot(self.folder, &self.spare.join("index"))?;
        let order = Order {
            snapshot: work.snapshot.clone(),
            ..order
        };
        let text = json!(order).to_string();
        let answer = self.call("/api/jobs", Send::Text(&text), None, Wait::Seconds(20))?;
        let chosen: Chosen = serde_json::from_slice(&answer).map_err(|e| e.to_string())?;
        let job = format!("/api/jobs/{}", chosen.id);
        let ended = self.follow(&work, &chosen, &job, screen, tell);
        let ended = ended.and_then(|end| {
            if end.files {
                self.bring(&job, &order.bring)?;
            }
            if let Some(error) = &end.error {
                tell(&format!("{}: {error}", chosen.machine));
            }
            Ok(end.code)
        });
        let _ = self.call(
            &format!("{job}/stop"),
            Send::Text("{}"),
            None,
            Wait::Seconds(20),
        );
        ended
    }

    fn follow(
        &self,
        work: &Work,
        chosen: &Chosen,
        job: &str,
        screen: &mut Screen,
        tell: &mut dyn FnMut(&str),
    ) -> Result<End, String> {
        let file = self.spare.join("code");
        pack(work, chosen.known.as_deref().unwrap_or_default(), &file)?;
        self.call(
            &format!("{job}/code"),
            Send::File(&file),
            None,
            Wait::WhileItMoves,
        )?;
        let changed = match work.changed {
            0 => String::new(),
            1 => " with 1 changed file".into(),
            count => format!(" with {count} changed files"),
        };
        tell(&format!("sent to {}{changed}", chosen.machine));

        let mut at = 0;
        let mut waiting = Vec::new();
        let mut heard = Instant::now();
        loop {
            let from = format!("{job}/log?from={at}");
            match self.call(&from, Send::Nothing, None, Wait::Seconds(40)) {
                Ok(bytes) => {
                    at += bytes.len() as u64;
                    waiting.extend(bytes);
                    heard = Instant::now();
                }
                Err(Failed::Lost(_)) if heard.elapsed() < self.sources.poll * GIVE_UP_AFTER => {
                    thread::sleep(self.sources.poll);
                }
                Err(error) => return Err(error.into()),
            }
            while let Some((kind, bytes)) = next_frame(&mut waiting) {
                if kind == Kind::End as u8 {
                    return serde_json::from_slice(&bytes).map_err(|e| e.to_string());
                }
                screen.show(kind, &bytes)?;
            }
        }
    }

    fn bring(&self, job: &str, wanted: &[String]) -> Result<(), String> {
        let file = self.spare.join("files");
        self.call(
            &format!("{job}/files"),
            Send::Nothing,
            Some(&file),
            Wait::WhileItMoves,
        )?;
        let beside = self.folder.join(format!(".skep-{}", process::id()));
        store::make_folder(&beside)?;
        let words = ["-xzf".as_ref(), file.as_os_str(), "-C".as_ref()];
        let unpacked = tar(&words, &beside).and_then(|()| {
            wanted.iter().try_for_each(|path| {
                let path = below(path)?;
                if beside.join(&path).symlink_metadata().is_ok() {
                    move_in(&beside, self.folder, &path)?;
                }
                Ok(())
            })
        });
        let _ = fs::remove_dir_all(&beside);
        unpacked
    }

    fn call(
        &self,
        path: &str,
        send: Send,
        save: Option<&Path>,
        wait: Wait,
    ) -> Result<Vec<u8>, Failed> {
        call(self.sources, self.link, path, send, save, wait)
    }
}

fn move_in(from: &Path, to: &Path, path: &Path) -> Result<(), String> {
    let (mut from, mut to) = (from.to_path_buf(), to.to_path_buf());
    for part in path {
        if from.symlink_metadata().is_ok_and(|kind| kind.is_symlink()) {
            return Err(format!("{} came back as a link", path.display()));
        }
        make_plain(&to)?;
        (from, to) = (from.join(part), to.join(part));
    }
    merge(&from, &to)
}

fn merge(from: &Path, to: &Path) -> Result<(), String> {
    let kind = from.symlink_metadata().map_err(|e| named(from, e))?;
    if !kind.is_dir() {
        return fs::rename(from, to).map_err(|e| named(to, e));
    }
    make_plain(to)?;
    let entries = fs::read_dir(from).map_err(|e| named(from, e))?;
    entries.flatten().try_for_each(|entry| {
        let name = entry.file_name();
        if name.eq_ignore_ascii_case(".git") {
            return Ok(());
        }
        merge(&from.join(&name), &to.join(&name))
    })
}

fn make_plain(folder: &Path) -> Result<(), String> {
    match folder.symlink_metadata() {
        Ok(kind) if kind.is_dir() => Ok(()),
        Ok(_) => Err(format!(
            "{} is not a plain folder, so results are not put there",
            folder.display()
        )),
        Err(_) => fs::create_dir(folder).map_err(|e| named(folder, e)),
    }
}

fn tar(words: &[&OsStr], to: &Path) -> Result<(), String> {
    let done = Command::new("tar").args(words).arg(to).output();
    let done = done.map_err(|e| named(Path::new("tar"), e))?;
    if done.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&done.stderr);
    Err(format!("cannot unpack the results: {}", said.trim()))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;

    #[test]
    fn results_join_the_project_and_never_leave_it() {
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str| folder.path().join(name);
        for name in ["new/out/deep", "app/out", "elsewhere"] {
            fs::create_dir_all(at(name)).unwrap();
        }
        fs::write(at("new/out/deep/made"), "new").unwrap();
        fs::write(at("new/out/old"), "new").unwrap();
        fs::write(at("app/out/old"), "old").unwrap();
        fs::write(at("app/out/mine"), "kept").unwrap();
        let bring = |path: &str| move_in(&at("new"), &at("app"), Path::new(path));
        bring("out").unwrap();
        let read = |name: &str| fs::read_to_string(at(name)).unwrap();
        assert_eq!(read("app/out/deep/made"), "new");
        assert_eq!(
            (read("app/out/old"), read("app/out/mine")),
            ("new".into(), "kept".into())
        );

        for name in ["new/.git", "new/out/.GIT", "app/.git"] {
            fs::create_dir_all(at(name)).unwrap();
            fs::write(at(name).join("HEAD"), name).unwrap();
        }
        bring("").unwrap();
        assert_eq!(read("app/.git/HEAD"), "app/.git");
        assert!(!at("app/out/.GIT").exists());

        symlink(at("elsewhere"), at("app/planted")).unwrap();
        fs::create_dir_all(at("new/planted")).unwrap();
        fs::write(at("new/planted/keys"), "theirs").unwrap();
        for path in ["planted", "planted/keys"] {
            assert!(bring(path).unwrap_err().contains("not a plain folder"));
        }
        symlink(at("elsewhere"), at("new/link")).unwrap();
        assert!(
            bring("link/keys")
                .unwrap_err()
                .contains("came back as a link")
        );
        assert_eq!(fs::read_dir(at("elsewhere")).unwrap().count(), 0);
    }
}
