use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use crate::{
    machine::Sources,
    project::ask,
    settings::{Search, at_home},
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Searched,
    LeftOut,
    Unknown,
}

#[derive(Debug, Default)]
pub struct Places {
    servers: Vec<String>,
    folders: Vec<String>,
    keep: Vec<String>,
    judged: Mutex<HashMap<String, Place>>,
}

impl Places {
    pub fn new(sources: &Sources, search: &Search) -> Result<Self, String> {
        let mut places = Self::default();
        for one in &search.exclude {
            if one.starts_with(['/', '~']) {
                places.folders.push(expand(sources, one));
            } else if one.is_empty() || one.contains(['/', ':', '@', '*']) {
                return Err(format!(
                    "`{one}` in `[search] exclude` is neither a git server, like git.example.com, nor a folder, like ~/work"
                ));
            } else {
                places.servers.push(one.to_lowercase());
            }
        }
        places.keep = search.keep.iter().map(|one| expand(sources, one)).collect();
        Ok(places)
    }

    pub fn rule(&self) -> String {
        format!("{:?}", (&self.servers, &self.folders, &self.keep))
    }

    pub fn judge(&self, folder: Option<&str>, remote: Option<&str>) -> Place {
        if self.servers.is_empty() && self.folders.is_empty() {
            return Place::Searched;
        }
        let Some(folder) = folder else {
            return Place::Unknown;
        };
        let known = self.judged().get(folder).copied();
        let place = match (known, remote) {
            (Some(place), None) => return place,
            (Some(Place::LeftOut), _) => return Place::LeftOut,
            _ => self.look_at(folder, remote),
        };
        self.judged().insert(folder.to_owned(), place);
        place
    }

    fn judged(&self) -> MutexGuard<'_, HashMap<String, Place>> {
        self.judged.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn look_at(&self, folder: &str, remote: Option<&str>) -> Place {
        let is_in = |folders: &[String]| folders.iter().any(|one| matches(one, folder));
        if is_in(&self.folders) {
            return Place::LeftOut;
        }
        if self.servers.is_empty() {
            return Place::Searched;
        }
        let is_left_out = |url: &str| server(url).is_some_and(|name| self.servers.contains(&name));
        let remotes = remotes(Path::new(folder));
        let mut urls = remotes.iter().flatten().map(String::as_str).chain(remote);
        if urls.any(is_left_out) {
            Place::LeftOut
        } else if remotes.is_some() || remote.is_some() || is_in(&self.keep) {
            Place::Searched
        } else {
            Place::Unknown
        }
    }
}

pub fn expand(sources: &Sources, folder: &str) -> String {
    at_home(sources, Path::new(folder)).display().to_string()
}

pub fn matches(pattern: &str, folder: &str) -> bool {
    let mut left = folder;
    let mut parts = pattern.trim_end_matches('/').split('*').peekable();
    let first = parts.next().unwrap_or_default();
    let Some(rest) = left.strip_prefix(first) else {
        return false;
    };
    left = rest;
    if parts.peek().is_none() {
        return left.is_empty() || left.starts_with('/');
    }
    parts.all(|part| {
        let at = left.find(part);
        left = at.map_or(left, |at| &left[at + part.len()..]);
        at.is_some()
    })
}

fn server(url: &str) -> Option<String> {
    let host = match url.split_once("://") {
        Some((_, rest)) => rest.split('/').next()?,
        None => url.split_once(':')?.0,
    };
    let host = host.rsplit('@').next()?.split(':').next()?;
    let is_name = !host.is_empty() && !host.contains('/');
    is_name.then(|| host.trim_end_matches('.').to_lowercase())
}

fn remotes(folder: &Path) -> Option<Vec<String>> {
    let place = if folder.is_relative() {
        return None;
    } else if folder.is_dir() {
        folder.to_path_buf()
    } else {
        stood_for(folder)?
    };
    for one in place.ancestors() {
        if one.join(".git").try_exists().ok()? {
            let listed = ask(one, &["remote", "-v"], &[]).ok()?;
            let urls = listed.lines().filter_map(|line| line.split_once('\t'));
            let urls = urls.map(|(_, rest)| rest.split(" (").next().unwrap_or(rest).to_owned());
            return Some(urls.collect());
        }
    }
    Some(Vec::new())
}

fn stood_for(gone: &Path) -> Option<PathBuf> {
    let is_project = |folder: &Path| folder.join(".git").exists();
    let there = gone.ancestors().find(|one| one.is_dir())?;
    let name = gone.strip_prefix(there).ok()?.iter().next()?.to_str()?;
    let mut projects = name
        .rmatch_indices('.')
        .map(|(at, _)| there.join(&name[..at]));
    projects.find(|one| is_project(one)).or_else(|| {
        there
            .ancestors()
            .any(is_project)
            .then(|| there.to_path_buf())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_covers_what_is_below_it() {
        assert!(matches("/a/*/c", "/a/b/c/d") && !matches("/a/*/c", "/a/b/d"));
        assert!(matches("/a/b/", "/a/b") && !matches("/a/b", "/a/bc"));
    }

    #[test]
    fn a_server_is_read_from_every_kind_of_url() {
        for url in [
            "https://git.example.com/me/app.git",
            "https://me:key@Git.Example.com:8443/me/app",
            "ssh://git@git.example.com:2222/me/app.git",
            "git@git.example.com:me/app.git",
            "git.example.com:me/app.git",
            "https://git.example.com./me/app",
        ] {
            assert_eq!(server(url).as_deref(), Some("git.example.com"), "{url}");
        }
        for url in ["/srv/git/app.git", "../app", "./a:b", "file:///srv/app"] {
            assert_eq!(server(url), None, "{url}");
        }
    }
}
