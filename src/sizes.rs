use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{bytes::Bytes, machine::Sources, queue::Job, store};

const RUNS_KEPT: usize = 10;
const SIZES_KEPT: usize = 300;
const STEP: u64 = 256 << 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub peak: Bytes,
    pub asked: Bytes,
    pub killed: bool,
    pub seconds: u64,
    pub ended: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub program: String,
    pub project: PathBuf,
    pub command: u64,
    pub runs: Vec<Run>,
}

impl Size {
    pub fn peak(&self) -> Bytes {
        let peaks = self.runs.iter().map(|run| run.peak);
        peaks.max().unwrap_or_default()
    }

    pub fn killed_at(&self) -> Option<Bytes> {
        let asked = |killed| {
            let runs = self.runs.iter().filter(move |run| run.killed == killed);
            runs.map(|run| run.asked).max()
        };
        asked(true).filter(|size| asked(false) <= Some(*size))
    }

    pub fn suggestion(&self) -> Bytes {
        let enough = Bytes(self.peak().0 / 4 * 5);
        let more = self
            .killed_at()
            .map_or(Bytes(0), |size| Bytes(size.0 / 2 * 3));
        Bytes(enough.max(more).0.div_ceil(STEP).max(1) * STEP)
    }

    pub fn advice(&self, asked: Bytes) -> Option<String> {
        let suggestion = self.suggestion();
        if self.killed_at().is_some_and(|size| asked <= size) {
            let size = self.killed_at().unwrap_or_default();
            return Some(format!(
                "this command was killed at {size}, --ram {} may be enough",
                suggestion.as_option()
            ));
        }
        (asked.0 / 2 >= suggestion.0).then(|| {
            format!(
                "this command used {} at most in its last {}, --ram {} would do",
                self.peak(),
                runs(self.runs.len()),
                suggestion.as_option()
            )
        })
    }
}

pub fn runs(count: usize) -> String {
    format!("{count} run{}", if count == 1 { "" } else { "s" })
}

pub fn record(sources: &Sources, job: &Job, run: Run) -> Result<(), String> {
    let Some(command) = job.command else {
        return Ok(());
    };
    let project = project(Path::new(&job.folder));
    store::update(&folder(sources)?, "sizes", |sizes: &mut Vec<Size>| {
        let known = sizes
            .iter()
            .position(|size| size.command == command && size.project == project);
        let mut size = known.map_or_else(
            || Size {
                program: job.program.clone(),
                project,
                command,
                runs: Vec::new(),
            },
            |index| sizes.remove(index),
        );
        size.runs.insert(0, run);
        size.runs.truncate(RUNS_KEPT);
        sizes.insert(0, size);
        sizes.truncate(SIZES_KEPT);
        Ok(())
    })
}

pub fn known(sources: &Sources) -> Result<Vec<Size>, String> {
    store::read(&folder(sources)?, "sizes")
}

pub fn of(sources: &Sources, job: &Job) -> Result<Option<Size>, String> {
    let project = project(Path::new(&job.folder));
    let mut sizes = known(sources)?.into_iter();
    Ok(sizes.find(|size| Some(size.command) == job.command && size.project == project))
}

fn folder(sources: &Sources) -> Result<PathBuf, String> {
    let state = sources.state.as_ref();
    Ok(state
        .ok_or("neither XDG_STATE_HOME nor HOME is set")?
        .join("skep"))
}

pub fn project(folder: &Path) -> PathBuf {
    let shared = folder.ancestors().find_map(|root| {
        let link = fs::read_to_string(root.join(".git")).ok()?;
        let (main, _) = link
            .strip_prefix("gitdir: ")?
            .split_once("/.git/worktrees/")?;
        Some(Path::new(main).join(folder.strip_prefix(root).ok()?))
    });
    let path = shared.unwrap_or_else(|| folder.to_path_buf());
    path.components().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(peak: u64, asked: u64, killed: bool) -> Run {
        Run {
            peak: Bytes::mib(peak),
            asked: Bytes::mib(asked),
            killed,
            seconds: 9,
            ended: 1,
        }
    }

    fn size(runs: &[Run]) -> Size {
        Size {
            program: "cargo".into(),
            project: "/work".into(),
            command: 1,
            runs: runs.to_vec(),
        }
    }

    #[test]
    fn suggests_the_largest_peak_with_a_quarter_more() {
        let size = size(&[run(1000, 8192, false), run(2000, 8192, false)]);
        assert_eq!(size.suggestion(), Bytes::mib(2560));
        assert_eq!(
            size.advice(Bytes::gib(8)).unwrap(),
            "this command used 2 GiB at most in its last 2 runs, --ram 2560M would do"
        );
        assert_eq!(size.advice(Bytes::gib(4)), None);
        assert_eq!(size.advice(Bytes::gib(1)), None);
    }

    #[test]
    fn suggests_more_after_a_kill_until_a_larger_run_lives() {
        let killed = size(&[run(3900, 4096, true), run(1000, 2048, false)]);
        assert_eq!(killed.suggestion(), Bytes::gib(6));
        assert_eq!(
            killed.advice(Bytes::gib(4)).unwrap(),
            "this command was killed at 4 GiB, --ram 6G may be enough"
        );
        assert_eq!(killed.advice(Bytes::gib(6)), None);

        let lived = size(&[run(4200, 6144, false), run(3900, 4096, true)]);
        assert_eq!(lived.suggestion(), Bytes::mib(5376));
    }

    #[test]
    fn a_worktree_shares_the_sizes_of_its_repository() {
        let dir = tempfile::tempdir().unwrap();
        let tree = dir.path().join("app.worktrees/feat");
        fs::create_dir_all(tree.join("web")).unwrap();
        fs::write(
            tree.join(".git"),
            "gitdir: /home/me/app/.git/worktrees/feat\n",
        )
        .unwrap();
        assert_eq!(project(&tree), Path::new("/home/me/app"));
        assert_eq!(project(&tree.join("web")), Path::new("/home/me/app/web"));
        assert_eq!(project(dir.path()), dir.path());
    }
}
