use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use serde::{Deserialize, Serialize};

use crate::machine::CARD;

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

impl Sandbox {
    pub fn hold(&self, bwrap: &Path, home: &Path, words: &[OsString]) -> Command {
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
        let command = sandbox.hold(Path::new("bwrap"), Path::new("/home/me"), &words);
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
}
