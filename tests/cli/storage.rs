use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

use serde_json::Value;

use crate::{Host, one_card};

const SETTINGS: &str = "[storage]\nat_least = \"64K\"\n";

fn git(folder: &Path, words: &str) {
    let done = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["-c", "user.name=a", "-c", "user.email=a@b"])
        .args([
            "-c",
            "init.defaultBranch=main",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(words.split(' '))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(done.status.success(), "{words}: {done:?}");
}

fn heavy(folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join("large"), vec![7; 100 << 10]).unwrap();
}

fn found(host: &Host) -> Vec<(String, String)> {
    let text = host.skep(&["storage", "--json"]).unwrap().text;
    let places: Vec<Value> = serde_json::from_str(&text).unwrap();
    let root = format!("{}/", host.path().join("home/repos").display());
    let mut found: Vec<_> = places
        .iter()
        .map(|place| {
            assert!(place["size"].as_u64().unwrap() >= 100 << 10);
            let folder = place["folder"].as_str().unwrap().replace(&root, "");
            (folder, place["what"].as_str().unwrap().to_owned())
        })
        .collect();
    found.sort();
    found
}

fn project(host: &Host) -> std::path::PathBuf {
    fs::write(host.path().join("config.toml"), SETTINGS).unwrap();
    let project = host.path().join("home/repos/app");
    fs::create_dir_all(&project).unwrap();
    project
}

#[test]
fn build_output_is_found_by_what_made_it() {
    let host = one_card();
    assert_eq!(
        host.skep(&["storage"]).unwrap().text,
        "nothing large to clean"
    );
    let app = project(&host);
    git(&app, "init -q");
    for (folder, sign) in [
        ("target", "target/CACHEDIR.TAG"),
        ("web/node_modules", "web/package.json"),
        ("docs/node_modules", "docs/package.json"),
        ("web/.next", "web/package.json"),
        ("php/vendor", "php/composer.json"),
        ("java/build", "java/build.gradle"),
        ("py/env", "py/env/pyvenv.cfg"),
        ("cache", "cache/CACHEDIR.TAG"),
        ("build", "build/notes"),
        ("vendor", "vendor/notes"),
    ] {
        heavy(&app.join(folder));
        fs::write(app.join(sign), "").unwrap();
    }
    let closed = app.join("closed");
    fs::create_dir(&closed).unwrap();
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
    std::os::unix::fs::symlink(&app, host.path().join("home/repos/again")).unwrap();
    let what = found(&host);
    let what: Vec<_> = what
        .iter()
        .map(|(folder, what)| (&folder[..], &what[..]))
        .collect();
    assert_eq!(
        what,
        [
            ("app", "Cache"),
            ("app", "Gradle build output"),
            ("app", "Next.js build output"),
            ("app", "Node packages"),
            ("app", "PHP packages"),
            ("app", "Python packages"),
            ("app", "Rust build output"),
        ]
    );
    let text = host.skep(&["storage"]).unwrap().text;
    let first = text.lines().next().unwrap();
    assert!(
        first.contains("Node packages, used ") && first.contains("s ago: /"),
        "{text}"
    );
}

#[test]
fn only_a_worktree_without_own_work_is_named() {
    let host = one_card();
    let app = project(&host);
    git(&app, "init -q");
    git(&app, "commit -q --allow-empty -m first");
    for name in ["merged", "fresh", "ahead", "dirty", "gone"] {
        git(&app, &format!("worktree add -q -b {name} ../{name}"));
        let tree = app.with_file_name(name);
        heavy(&tree.join("node_modules"));
        fs::write(tree.join(".gitignore"), "node_modules\n.gitignore\n").unwrap();
        if name != "fresh" {
            git(&tree, &format!("commit -q --allow-empty -m {name}"));
        }
    }
    git(&app, "merge -q -m all merged dirty");
    fs::write(app.with_file_name("dirty").join("new"), "").unwrap();
    git(&app, "update-ref refs/remotes/origin/next main");
    git(
        &app,
        "symbolic-ref refs/remotes/origin/HEAD refs/remotes/origin/next",
    );
    git(&app, "remote add origin /nowhere");
    git(&app, "config branch.gone.remote origin");
    git(&app, "config branch.gone.merge refs/heads/gone");
    let expected = [
        ("ahead", "Node packages"),
        ("dirty", "Node packages"),
        ("fresh", "Node packages"),
        ("gone", "Worktree, its remote branch is gone"),
        ("merged", "Merged worktree"),
    ];
    let expected = expected.map(|(folder, what)| (folder.to_owned(), what.to_owned()));
    assert_eq!(found(&host), expected);
}

#[test]
fn a_folder_that_cannot_be_searched_is_an_error() {
    let host = one_card();
    fs::write(host.path().join("file"), "").unwrap();
    let folder = host.path().join("file");
    let settings = format!("[storage]\nlook_in = [\"{}\"]\n", folder.display());
    fs::write(host.path().join("config.toml"), settings).unwrap();
    assert!(host.skep(&["storage"]).unwrap_err().contains("file: "));
}
