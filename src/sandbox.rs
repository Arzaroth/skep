use std::{
    env,
    ffi::OsString,
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
};

use serde::{Deserialize, Serialize};

use crate::{
    machine::{CARD, Sources, named},
    store::make_folder,
};

const SYSTEM: [&str; 5] = ["bin", "sbin", "lib", "lib32", "lib64"];
const NAME_SERVERS: [&str; 2] = ["/run/systemd/resolve", "/run/NetworkManager"];
const PASSED_ON: [&str; 7] = ["PATH", "HOME", "USER", "LOGNAME", "LANG", "LC_ALL", "TERM"];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Sandbox {
    pub code: PathBuf,
    pub folder: PathBuf,
    pub home: PathBuf,
    pub read: Vec<PathBuf>,
    pub network: bool,
    pub gpu: bool,
}

const MAC_RULES: &str = r##"(version 1)
(deny default)
(import "system.sb")
(allow process-fork process-exec sysctl-read)
(allow signal process-info* (target same-sandbox))
(allow file-read-metadata)
(allow file-ioctl (literal "/dev/dtracehelper"))
(allow file-read* (literal "/")
  (subpath "/usr") (subpath "/bin") (subpath "/sbin") (subpath "/opt")
  (subpath "/System") (subpath "/Library/Apple") (subpath "/Library/Developer")
  (subpath "/Library/Java") (literal "/Library/Preferences/com.apple.dt.Xcode.plist")
  (regex #"^/Applications/Xcode[^/]*\.app(/|$)")
  (subpath "/private/etc") (subpath "/private/var/select")
  (subpath "/private/var/db/xcode_select_link") (subpath "/private/var/db/timezone"))
(allow file-read* file-write* (subpath (param "HOME")) (subpath (param "CODE")))
(deny file-write* (subpath (param "GIT")))
"##;
const MAC_NETWORK: &str = "(system-network)
(allow network* system-socket)
(allow mach-lookup (global-name \"com.apple.SystemConfiguration.configd\")
  (global-name \"com.apple.trustd.agent\") (global-name \"com.apple.trustd\"))
";

impl Sandbox {
    pub fn hold(&self, sources: &Sources, words: &[OsString]) -> Result<Command, String> {
        let home = sources.home.as_ref().ok_or("HOME is not set")?;
        match sources.mac {
            Some(_) => self.hold_on_mac(home, words),
            None => Ok(self.hold_with(&sources.bwrap, home, words)),
        }
    }

    fn hold_on_mac(&self, home: &Path, words: &[OsString]) -> Result<Command, String> {
        let real = |path: &Path| fs::canonicalize(path).map_err(|e| named(path, e));
        let (code, own) = (real(&self.code)?, real(&self.home)?);
        let temporary = own.join("tmp");
        make_folder(&temporary)?;
        let mut rules = MAC_RULES.to_owned();
        if self.network {
            rules.push_str(MAC_NETWORK);
        }
        let mut command = Command::new("/usr/bin/sandbox-exec");
        let mut define = |name: &str, path: &Path| {
            let mut word = OsString::from(format!("{name}="));
            word.push(path);
            command.arg("-D").arg(word);
        };
        define("HOME", &own);
        define("CODE", &code);
        define("GIT", &code.join(".git"));
        for (at, folder) in self.read.iter().enumerate() {
            let Ok(folder) = fs::canonicalize(folder) else {
                continue;
            };
            define(&format!("READ{at}"), &folder);
            rules.push_str(&format!(
                "(allow file-read* (subpath (param \"READ{at}\")))\n"
            ));
        }
        for folder in &self.read {
            if let Ok(below) = folder.strip_prefix(home) {
                show_in(&own, below, folder)?;
            }
        }
        command.arg("-p").arg(rules).arg("/usr/bin/env");
        for (name, _) in env::vars_os() {
            if !PASSED_ON.iter().any(|passed| name == *passed) {
                command.arg("-u").arg(name);
            }
        }
        for (name, folder) in [("HOME=", &own), ("TMPDIR=", &temporary)] {
            let mut word = OsString::from(name);
            word.push(folder);
            command.arg(word);
        }
        command.args(words);
        Ok(command)
    }

    fn hold_with(&self, bwrap: &Path, home: &Path, words: &[OsString]) -> Command {
        let work = Path::new("/work").join(self.code.file_name().unwrap_or_default());
        let mut command = Command::new(bwrap);
        command.args(["--unshare-all", "--die-with-parent", "--new-session"]);
        if self.network {
            command.arg("--share-net");
            for folder in NAME_SERVERS {
                command.args(["--ro-bind-try", folder, folder]);
            }
        }
        command.args(["--ro-bind", "/usr", "/usr", "--ro-bind", "/etc", "/etc"]);
        for name in SYSTEM {
            let folder = Path::new("/").join(name);
            match fs::read_link(&folder) {
                Ok(target) => command.arg("--symlink").arg(target).arg(&folder),
                Err(_) => command.arg("--ro-bind-try").arg(&folder).arg(&folder),
            };
        }
        command.args(["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
        if self.gpu {
            command.args(["--ro-bind", "/sys", "/sys"]);
            for device in cards() {
                command.arg("--dev-bind-try").arg(&device).arg(&device);
            }
        }
        command.arg("--bind").arg(&self.home).arg(home);
        for folder in &self.read {
            command.arg("--ro-bind-try").arg(folder).arg(folder);
        }
        command.arg("--bind").arg(&self.code).arg(&work);
        let git = self.code.join(".git");
        command.arg("--ro-bind").arg(git).arg(work.join(".git"));
        command.arg("--chdir").arg(work.join(&self.folder));
        for (name, _) in env::vars_os() {
            let is_card = self.gpu && name == CARD;
            if !is_card && !PASSED_ON.iter().any(|passed| name == *passed) {
                command.arg("--unsetenv").arg(name);
            }
        }
        command.arg("--").args(words);
        command
    }
}

fn show_in(home: &Path, below: &Path, folder: &Path) -> Result<(), String> {
    let mut place = home.to_owned();
    for part in below.parent().into_iter().flat_map(Path::components) {
        place.push(part);
        if place.is_symlink() {
            return Err(format!("{}: a job made it a link", place.display()));
        }
        make_folder(&place)?;
    }
    let link = home.join(below);
    if link.symlink_metadata().is_ok() {
        return Ok(());
    }
    symlink(folder, &link).map_err(|e| named(&link, e))
}

fn cards() -> Vec<PathBuf> {
    let devices = fs::read_dir("/dev").into_iter().flatten().flatten();
    let devices = devices.map(|entry| entry.path());
    let is_card = |path: &PathBuf| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with("nvidia") || name == "dri"
    };
    devices.filter(is_card).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(sandbox: &Sandbox) -> String {
        let words = [OsString::from("make")];
        let sources = Sources {
            home: Some("/home/me".into()),
            mac: None,
            ..Sources::default()
        };
        let command = sandbox.hold(&sources, &words).unwrap();
        let words = command.get_args().map(|word| word.to_string_lossy());
        words.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_job_gets_the_network_and_gpu_only_when_it_may() {
        let mut sandbox = Sandbox {
            code: "/state/code/app".into(),
            folder: "web".into(),
            home: "/state/home".into(),
            read: vec!["/home/me/.tools".into()],
            ..Sandbox::default()
        };
        let text = held(&sandbox);
        assert!(
            !text.contains("--share-net") && !text.contains("/sys"),
            "{text}"
        );
        let home = text.find("--bind /state/home /home/me ").unwrap();
        let tools = text
            .find("--ro-bind-try /home/me/.tools /home/me/.tools")
            .unwrap();
        assert!(home < tools, "the home would hide the tools");
        let code = text.find("--bind /state/code/app /work/app ").unwrap();
        let git = text
            .find("--ro-bind /state/code/app/.git /work/app/.git")
            .unwrap();
        assert!(code < git, "the job could change the repository");
        assert!(text.contains("--chdir /work/app/web"), "{text}");
        assert!(text.ends_with(" -- make"), "{text}");
        assert!(!text.contains("--unsetenv PATH"), "{text}");

        (sandbox.network, sandbox.gpu) = (true, true);
        let text = held(&sandbox);
        assert!(
            text.contains("--share-net --ro-bind-try /run/systemd"),
            "{text}"
        );
        assert!(text.contains("--ro-bind /sys /sys"), "{text}");
    }

    #[test]
    fn a_job_on_a_mac_finds_its_tools_in_its_own_home() {
        let folder = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(folder.path()).unwrap();
        for name in ["me/.tools/bin", "me/.keys", "own", "app/.git"] {
            make_folder(&root.join(name)).unwrap();
        }
        let sources = Sources {
            home: Some(root.join("me")),
            mac: Some("/nowhere".into()),
            ..Sources::default()
        };
        let mut sandbox = Sandbox {
            code: root.join("app"),
            home: root.join("own"),
            read: vec![root.join("me/.tools/bin"), root.join("me/missing")],
            ..Sandbox::default()
        };
        let words = |sandbox: &Sandbox| {
            let command = sandbox.hold(&sources, &["make".into()]).unwrap();
            let words = command.get_args().map(|word| word.to_string_lossy());
            words.collect::<Vec<_>>().join(" ")
        };
        let at = root.display();
        let text = words(&sandbox);
        assert!(text.contains(&format!("-D GIT={at}/app/.git ")), "{text}");
        assert!(text.contains(&format!("-D READ0={at}/me/.tools/bin ")));
        assert!(!text.contains("READ1") && !text.contains("allow network"));
        assert!(!text.contains("-u PATH "), "{text}");
        assert!(text.ends_with(&format!("HOME={at}/own TMPDIR={at}/own/tmp make")));
        let link = root.join("own/.tools/bin");
        assert_eq!(fs::read_link(&link).unwrap(), root.join("me/.tools/bin"));

        sandbox.network = true;
        assert!(words(&sandbox).contains("(allow network*"));

        fs::remove_file(link).unwrap();
        fs::remove_dir(root.join("own/.tools")).unwrap();
        symlink(root.join("me/.keys"), root.join("own/.tools")).unwrap();
        let error = sandbox.hold(&sources, &["make".into()]).unwrap_err();
        assert!(error.ends_with("a job made it a link"), "{error}");
        assert!(!root.join("me/.keys/bin").exists());
    }
}
