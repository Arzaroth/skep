use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, Metadata},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
    time::UNIX_EPOCH,
};

use serde::{Deserialize, Serialize};

use crate::{
    bytes::Bytes,
    machine::{Sources, named},
    run::now,
    settings::settings,
    store,
};

const DEEPEST: usize = 6;
const MOST_PLACES: usize = 50;
const READ_EVERY: u64 = 6 * 3600;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Storage {
    pub read_at: u64,
    pub error: Option<String>,
    pub places: Vec<Place>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    pub folder: String,
    pub what: String,
    pub size: Bytes,
    pub used: u64,
}

pub fn last(sources: &Sources) -> Result<Storage, String> {
    store::read(&folder(sources)?, "storage")
}

pub fn is_due(last: &Storage, now: u64) -> bool {
    now.saturating_sub(last.read_at) >= READ_EVERY
}

pub fn read(sources: &Sources) -> Result<Storage, String> {
    let found = places(sources);
    let storage = Storage {
        read_at: now(),
        error: found.as_ref().err().cloned(),
        places: found.unwrap_or_default(),
    };
    store::update(&folder(sources)?, "storage", |kept| {
        *kept = storage.clone();
        Ok(())
    })?;
    Ok(storage)
}

fn folder(sources: &Sources) -> Result<PathBuf, String> {
    let state = sources.state.as_ref();
    let state = state.ok_or("neither XDG_STATE_HOME nor HOME is set")?;
    Ok(state.join("skep/storage"))
}

fn places(sources: &Sources) -> Result<Vec<Place>, String> {
    let wanted = settings(sources)?.storage;
    let mut search = Search::default();
    for root in wanted.look_in {
        let root = match (root.strip_prefix("~/"), &sources.home) {
            (Ok(rest), Some(home)) => home.join(rest),
            _ => root,
        };
        if root.exists() {
            search.look(&root, None, 0)?;
        }
    }
    let mut measured = HashSet::new();
    let mut places = Vec::new();
    let merged = search.merged();
    for (folder, what) in &merged {
        places.push(Place {
            folder: folder.display().to_string(),
            what: what.clone(),
            size: size(folder, &mut measured),
            used: used(folder),
        });
    }
    let mut outputs: BTreeMap<(PathBuf, &str), Bytes> = BTreeMap::new();
    for (project, what, path) in &search.outputs {
        if !merged.iter().any(|(folder, _)| project == folder) {
            let sum = outputs.entry((project.clone(), what)).or_default();
            *sum = sum.plus(size(path, &mut measured));
        }
    }
    places.extend(outputs.into_iter().map(|((project, what), size)| Place {
        used: used(&project),
        folder: project.display().to_string(),
        what: what.to_owned(),
        size,
    }));
    places.retain(|place| place.size >= wanted.at_least);
    places.sort_by_key(|place| std::cmp::Reverse(place.size));
    places.truncate(MOST_PLACES);
    Ok(places)
}

#[derive(Default)]
struct Search {
    projects: Vec<PathBuf>,
    outputs: Vec<(PathBuf, &'static str, PathBuf)>,
}

impl Search {
    fn look(&mut self, folder: &Path, project: Option<&Path>, depth: usize) -> Result<(), String> {
        let git = folder.join(".git");
        let project = if git.exists() {
            if git.is_dir() {
                self.projects.push(folder.to_path_buf());
            }
            Some(folder)
        } else {
            project
        };
        let entries = match fs::read_dir(folder) {
            Ok(entries) => entries,
            Err(error) if depth == 0 => return Err(named(folder, error)),
            Err(_) => return Ok(()),
        };
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) || entry.file_name() == ".git" {
                continue;
            }
            let path = entry.path();
            if let Some(what) = output(folder, &path) {
                let project = project.unwrap_or(folder).to_path_buf();
                self.outputs.push((project, what, path));
            } else if depth < DEEPEST {
                self.look(&path, project, depth + 1)?;
            }
        }
        Ok(())
    }

    fn merged(&self) -> Vec<(PathBuf, String)> {
        let mut merged = Vec::new();
        for project in &self.projects {
            let Some(list) = git(project, &["worktree", "list", "--porcelain"]) else {
                continue;
            };
            let folders = list.lines().filter_map(|l| l.strip_prefix("worktree "));
            let linked: Vec<_> = folders.skip(1).map(PathBuf::from).collect();
            let trunk = if linked.is_empty() {
                None
            } else {
                trunk(project)
            };
            for folder in linked {
                let why = trunk.as_deref().and_then(|trunk| spent(&folder, trunk));
                merged.extend(why.map(|why| (folder, why.to_owned())));
            }
        }
        merged
    }
}

fn output(parent: &Path, path: &Path) -> Option<&'static str> {
    let beside = |names: &[&str]| names.iter().any(|name| parent.join(name).exists());
    match path.file_name()?.to_str()? {
        "node_modules" => Some("Node packages"),
        ".next" if beside(&["package.json"]) => Some("Next.js build output"),
        "vendor" if beside(&["composer.json"]) => Some("PHP packages"),
        "build" | ".gradle" if beside(&["build.gradle", "build.gradle.kts"]) => {
            Some("Gradle build output")
        }
        "target" if path.join("CACHEDIR.TAG").exists() => Some("Rust build output"),
        _ if path.join("pyvenv.cfg").exists() => Some("Python packages"),
        _ if path.join("CACHEDIR.TAG").exists() => Some("Cache"),
        _ => None,
    }
}

fn trunk(project: &Path) -> Option<String> {
    let known = git(project, &["symbolic-ref", "refs/remotes/origin/HEAD"]);
    let guesses = ["refs/remotes/origin/main", "refs/remotes/origin/master"];
    let guesses = guesses.into_iter().map(str::to_owned);
    let mut names = known
        .map(|name| name.trim().to_owned())
        .into_iter()
        .chain(guesses);
    names.find(|name| git(project, &["rev-parse", "--verify", "--quiet", name]).is_some())
}

fn spent(folder: &Path, trunk: &str) -> Option<&'static str> {
    let branch = git(folder, &["symbolic-ref", "HEAD"])?;
    let is_clean = git(folder, &["status", "--porcelain"])?.is_empty();
    if !is_clean {
        return None;
    }
    let track = ["for-each-ref", "--format=%(upstream:track)", branch.trim()];
    if git(folder, &track)?.trim() == "[gone]" {
        return Some("Worktree, its remote branch is gone");
    }
    let own = git(folder, &["rev-list", "--count", &format!("{trunk}..HEAD")])?;
    let past = git(folder, &["reflog", "show", "--format=%gs", branch.trim()])?;
    let work = ["commit", "cherry-pick", "rebase"];
    let has_worked = past
        .lines()
        .any(|step| work.iter().any(|word| step.starts_with(word)));
    (own.trim() == "0" && has_worked).then_some("Merged worktree")
}

fn git(folder: &Path, words: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["-c", "core.fsmonitor=false"])
        .args(words)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    output.status.success().then_some(text)
}

fn used(project: &Path) -> u64 {
    let git = project.join(".git");
    let linked = fs::read_to_string(&git).ok();
    let linked = linked.and_then(|text| Some(PathBuf::from(text.strip_prefix("gitdir: ")?.trim())));
    let git = linked.unwrap_or(git);
    let times = ["index", "HEAD", "logs/HEAD"].map(|name| changed(&git.join(name)));
    times
        .into_iter()
        .chain([changed(project)])
        .max()
        .unwrap_or(0)
}

fn changed(path: &Path) -> u64 {
    let time = fs::metadata(path).and_then(|known| known.modified()).ok();
    let since = time.and_then(|time| time.duration_since(UNIX_EPOCH).ok());
    since.map_or(0, |since| since.as_secs())
}

fn size(folder: &Path, measured: &mut HashSet<(u64, u64)>) -> Bytes {
    let Ok(start) = fs::symlink_metadata(folder) else {
        return Bytes(0);
    };
    let mut blocks = start.blocks();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(known) = entry.metadata() else {
                continue;
            };
            if known.dev() != start.dev() || !is_new(&known, measured) {
                continue;
            }
            blocks += known.blocks();
            if known.is_dir() {
                folders.push(entry.path());
            }
        }
    }
    Bytes(blocks * 512)
}

fn is_new(known: &Metadata, measured: &mut HashSet<(u64, u64)>) -> bool {
    known.is_dir() || known.nlink() == 1 || measured.insert((known.dev(), known.ino()))
}
