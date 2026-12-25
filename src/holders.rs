use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::{
    bytes::Bytes,
    mac,
    machine::{Sources, ram_folders},
    queue::{field, memory_of},
};

const WORTH_NAMING: Bytes = Bytes::mib(512);
const NAMED: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Holder {
    pub name: String,
    pub ram: Bytes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub folder: PathBuf,
    pub program: String,
    pub pids: Vec<u32>,
    pub ram: Bytes,
}

impl Group {
    fn name(&self) -> String {
        let unit = self.folder.file_name().unwrap_or_default();
        let unit = unit.to_string_lossy();
        if unit.starts_with("docker-") || unit.starts_with("libpod-") {
            return format!("{} in a container", self.program);
        }
        match unit
            .strip_suffix(".service")
            .filter(|unit| !unit.contains('@'))
        {
            Some(service) => service.replace("\\x2d", "-"),
            None => self.program.clone(),
        }
    }

    pub fn processor_time(&self) -> Option<u64> {
        let stat = fs::read_to_string(self.folder.join("cpu.stat")).ok()?;
        field(&stat, "usage_usec ")
    }
}

pub fn groups(sources: &Sources) -> Vec<Group> {
    let mut found = Vec::new();
    let mut folders = vec![sources.cgroups.clone()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder).into_iter().flatten().flatten();
        let inside = entries.filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
        folders.extend(
            inside
                .map(|entry| entry.path())
                .filter(|path| !path.ends_with("skep.slice")),
        );
        if folder != sources.cgroups {
            found.extend(group(sources, folder));
        }
    }
    found
}

fn group(sources: &Sources, folder: PathBuf) -> Option<Group> {
    let members = fs::read_to_string(folder.join("cgroup.procs")).ok()?;
    let pids: Vec<u32> = members.lines().filter_map(|pid| pid.parse().ok()).collect();
    let resident = |pid: &u32| {
        let sizes = fs::read_to_string(sources.processes.join(format!("{pid}/statm")));
        let pages = sizes.ok()?.split(' ').nth(1)?.parse::<u64>();
        pages.ok()
    };
    let largest = pids.iter().max_by_key(|pid| resident(pid))?;
    let program = fs::read_to_string(sources.processes.join(format!("{largest}/comm"))).ok()?;
    Some(Group {
        ram: memory_of(&folder)?,
        program: program.trim_end().to_owned(),
        folder,
        pids,
    })
}

pub fn holders(sources: &Sources) -> Vec<Holder> {
    let mut named: BTreeMap<String, Bytes> = BTreeMap::new();
    if let Some(tools) = &sources.mac {
        named = mac::programs(tools);
    }
    for group in groups(sources) {
        let sum = named.entry(group.name()).or_default();
        *sum = sum.plus(group.ram);
    }
    for (folder, used) in ram_folders(sources) {
        named.insert(format!("files in {}", folder.display()), used);
    }
    let named = named.into_iter().map(|(name, ram)| Holder { name, ram });
    let mut holders: Vec<_> = named.filter(|holder| holder.ram >= WORTH_NAMING).collect();
    holders.sort_by_key(|holder| std::cmp::Reverse(holder.ram));
    holders.truncate(NAMED);
    holders
}

pub fn describe(holders: &[Holder]) -> String {
    let named = holders
        .iter()
        .map(|held| format!("{} {}", held.name, held.ram));
    let text = named.collect::<Vec<_>>().join(", ");
    text.replace(char::is_control, "?")
}

pub fn is_inside(group: &Group, runtime: &str) -> bool {
    let unit = group.folder.file_name().map(Path::new);
    let contained = unit.is_some_and(|unit| unit.to_string_lossy().ends_with(".scope"));
    contained && !runtime.is_empty() && group.program.starts_with(runtime)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Space;

    #[test]
    fn names_services_programs_and_folders_kept_in_ram() {
        let dir = tempfile::tempdir().unwrap();
        let write = |path: &str, text: &str| {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        let groups = [
            ("", 1, 900),
            ("a.slice/my\\x2dapp.service", 2, 5),
            ("a.slice/wm@session.service", 3, 4),
            ("a.slice/app-1.scope", 4, 2),
            ("a.slice/app-2.scope", 5, 1),
            ("skep.slice/skep-6-1.scope", 6, 50),
            ("a.slice/tiny.service", 7, 0),
        ];
        for (group, pid, gib) in groups {
            let bytes = Bytes::gib(gib).0;
            write(
                &format!("group/{group}/memory.stat"),
                &format!("anon {bytes}\nshmem 0\n"),
            );
            write(&format!("group/{group}/cgroup.procs"), &format!("{pid}\n"));
            write(
                &format!("proc/{pid}/comm"),
                if pid > 3 { "app\n" } else { "wm\n" },
            );
        }
        write(
            "mounts",
            "1 0 0:1 / /tmp rw - tmpfs tmpfs rw\n2 0 0:2 / / rw - ext4 /dev/a rw\n",
        );
        let sources = Sources {
            mac: None,
            cgroups: dir.path().join("group"),
            processes: dir.path().join("proc"),
            mounts: dir.path().join("mounts"),
            space: |_| {
                Ok(Space {
                    total: Bytes::gib(8),
                    free: Bytes::gib(2),
                })
            },
            ..Sources::default()
        };
        assert_eq!(
            describe(&holders(&sources)),
            "files in /tmp 6 GiB, my-app 5 GiB, wm 4 GiB, app 3 GiB"
        );
    }
}
