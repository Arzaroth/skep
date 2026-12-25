use std::{
    env,
    ffi::OsStr,
    fs::{self, File},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
};

use serde::{Deserialize, Serialize};

use crate::{machine::named, store};

const LAST: &str = "refs/skep/last";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub project: String,
    pub folder: String,
    pub head: String,
    pub files: String,
}

#[derive(Debug)]
pub struct Work {
    pub root: PathBuf,
    pub changed: usize,
    pub snapshot: Snapshot,
}

pub fn snapshot(folder: &Path, spare: &Path) -> Result<Work, String> {
    let root = ask(folder, &["rev-parse", "--show-toplevel"], &[])
        .map_err(|e| format!("only a git project can be sent: {e}"))?;
    let root = PathBuf::from(root);
    let url = ask(&root, &["remote", "get-url", "origin"], &[])
        .map_err(|_| "this project has no `origin`, which is what names it on other machines")?;
    let head = ask(&root, &["rev-parse", "--verify", "HEAD^{commit}"], &[])?;
    if ask(&root, &["rev-parse", "--is-shallow-repository"], &[])? == "true" {
        return Err("this clone is shallow, run `git fetch --unshallow` first".into());
    }
    let index = ask(&root, &["rev-parse", "--git-path", "index"], &[])?;
    let index = root.join(index);
    if index.exists() {
        copy_with_date(&index, spare).map_err(|e| named(&index, e))?;
    }
    let with = [("GIT_INDEX_FILE", spare.as_os_str())];
    ask(&root, &["add", "--all"], &with)?;
    let tree = ask(&root, &["write-tree"], &with)?;
    let changed = ask(
        &root,
        &["diff-index", "--cached", "--name-only", &head],
        &with,
    )?;
    let me = [
        ("GIT_AUTHOR_NAME", OsStr::new("skep")),
        ("GIT_AUTHOR_EMAIL", OsStr::new("skep")),
        ("GIT_COMMITTER_NAME", OsStr::new("skep")),
        ("GIT_COMMITTER_EMAIL", OsStr::new("skep")),
    ];
    let commit = [
        "commit-tree",
        "--no-gpg-sign",
        "-p",
        &head,
        "-m",
        "skep",
        &tree,
    ];
    let files = ask(&root, &commit, &me)?;
    let real = |path: &Path| path.canonicalize().map_err(|e| named(path, e));
    let below = real(folder)?;
    let below = below.strip_prefix(real(&root)?).unwrap_or(Path::new(""));
    Ok(Work {
        changed: changed.lines().count(),
        snapshot: Snapshot {
            project: identity(&url)?,
            folder: below.to_str().ok_or("the folder is not UTF-8")?.to_owned(),
            head,
            files,
        },
        root,
    })
}

// Git trusts a file as old as the index less, which finds an edit made in the same second.
fn copy_with_date(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::copy(from, to)?;
    let at = fs::metadata(from)?.modified()?;
    File::options().write(true).open(to)?.set_modified(at)
}

pub fn pack(work: &Work, known: &[String], to: &Path) -> Result<(), String> {
    let is_here = |commit: &&String| {
        is_commit(commit) && ask(&work.root, &["cat-file", "-e", commit], &[]).is_ok()
    };
    let mut wanted = format!("{}\n{}\n", work.snapshot.files, work.snapshot.head);
    for commit in known.iter().filter(is_here) {
        wanted.push_str(&format!("^{commit}\n"));
    }
    let list = to.with_extension("list");
    store::write(&list, wanted)?;
    let open = store::open(&list)?;
    let file = store::create(to)?;
    let packed = finish(
        git(&work.root)
            .args(["pack-objects", "--revs", "--thin", "--stdout", "-q"])
            .stdin(open)
            .stdout(file),
    );
    let _ = fs::remove_file(&list);
    packed.map(|_| ())
}

pub fn unpack(code: &Path, pack: &Path, snapshot: &Snapshot) -> Result<(), String> {
    let Snapshot { head, files, .. } = snapshot;
    if !is_commit(head) || !is_commit(files) {
        return Err("the job does not name its commit".into());
    }
    store::make_folder(code)?;
    if !code.join(".git").is_dir() {
        own(code, &["init", "--quiet"])?;
    }
    let _ = fs::remove_file(code.join(".git/index.lock"));
    let open = store::open(pack)?;
    finish(
        mine(code)
            .args(["index-pack", "--stdin", "--fix-thin"])
            .stdin(open)
            .stdout(Stdio::piped()),
    )
    .map_err(|e| format!("the project did not arrive whole: {e}"))?;
    if own(code, &["rev-parse", "--verify", "--quiet", LAST]).is_ok() {
        own(code, &["reset", "--quiet", LAST])?;
    }
    own(code, &["update-ref", LAST, files])?;
    own(code, &["reset", "--quiet", "--hard", files])?;
    own(code, &["clean", "-ffdq"])?;
    own(code, &["update-ref", "--no-deref", "HEAD", head])?;
    own(code, &["reset", "--quiet"])?;
    let _ = own(code, &["gc", "--auto", "--quiet"]);
    Ok(())
}

pub fn identity(url: &str) -> Result<String, String> {
    let refuse = || "`origin` does not name a project on a server".to_owned();
    let rest = match url.split_once("://") {
        Some(("file", _)) => return Err(refuse()),
        Some((_, rest)) => rest.to_owned(),
        None => {
            let (host, path) = url.split_once(':').ok_or_else(refuse)?;
            format!("{host}/{path}")
        }
    };
    let (host, path) = rest.split_once('/').ok_or_else(refuse)?;
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let host = host.split_once(':').map_or(host, |(host, _)| host);
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let project = format!("{}/{path}", host.to_lowercase());
    is_project(&project).then_some(project).ok_or_else(refuse)
}

pub fn is_project(name: &str) -> bool {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
    name.contains('/')
        && name
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && part.chars().all(is_plain))
}

pub fn accepts(patterns: &[String], project: &str) -> bool {
    let project = project.to_lowercase();
    patterns.iter().any(|pattern| {
        let pattern = pattern.to_lowercase();
        match pattern.strip_suffix('*') {
            Some(start) => project.starts_with(start),
            None => project == pattern,
        }
    })
}

pub fn below(path: &str) -> Result<PathBuf, String> {
    let mut plain = PathBuf::new();
    for part in Path::new(path).components() {
        match part {
            Component::Normal(name) if !name.eq_ignore_ascii_case(".git") => plain.push(name),
            Component::CurDir => {}
            _ => return Err(format!("`{path}` is not a path inside the project")),
        }
    }
    Ok(plain)
}

fn is_commit(text: &str) -> bool {
    (40..=64).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn git(folder: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(folder)
        .args(["-c", "core.fsmonitor=false"])
        .stdin(Stdio::null())
        .stderr(Stdio::piped());
    for (name, _) in env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            command.env_remove(name);
        }
    }
    command
}

pub(crate) fn ask(
    folder: &Path,
    words: &[&str],
    with: &[(&str, &OsStr)],
) -> Result<String, String> {
    let mut command = git(folder);
    command.args(words).envs(with.iter().copied());
    finish(command.stdout(Stdio::piped()))
}

fn mine(code: &Path) -> Command {
    let mut command = git(code);
    command
        .args(["-c", "core.hooksPath=/dev/null"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1");
    command
}

fn own(code: &Path, words: &[&str]) -> Result<String, String> {
    finish(mine(code).args(words).stdout(Stdio::piped()))
}

fn finish(command: &mut Command) -> Result<String, String> {
    let output = command.spawn().and_then(|child| child.wait_with_output());
    let output = output.map_err(|e| named(Path::new("git"), e))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    Err(said.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_project_has_one_name_however_it_is_reached() {
        let with_login = format!("https://{}@GitHub.com/Arzaroth/skep", "user:word");
        for url in [
            "https://github.com/Arzaroth/skep.git",
            &with_login,
            "ssh://git@github.com:22/Arzaroth/skep.git",
            "git@github.com:Arzaroth/skep.git",
        ] {
            assert_eq!(identity(url).unwrap(), "github.com/Arzaroth/skep");
        }
        for url in [
            "/srv/skep.git",
            "file:///srv/skep",
            "https://github.com/",
            "git@host:../up",
            "git@host:a b",
        ] {
            assert!(identity(url).is_err(), "{url}");
        }
    }

    #[test]
    fn a_machine_takes_only_the_projects_it_names() {
        let mine = [
            "github.com/arzaroth/*".to_owned(),
            "git.example/work/app".into(),
        ];
        assert!(accepts(&mine, "github.com/Arzaroth/skep"));
        assert!(accepts(&mine, "git.example/work/app"));
        assert!(!accepts(&mine, "git.example/work/app2"));
        assert!(!accepts(&mine, "github.com/other/skep"));
        assert!(!accepts(&[], "github.com/Arzaroth/skep"));
    }

    #[test]
    fn a_path_stays_inside_the_project() {
        assert_eq!(below("./a/b").unwrap(), Path::new("a/b"));
        for path in ["/etc", "../a", "a/../../b", ".git/hooks", "a/.GIT"] {
            assert!(below(path).is_err(), "{path}");
        }
    }
}
