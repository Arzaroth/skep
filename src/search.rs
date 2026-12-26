use std::{
    collections::{BTreeMap, HashMap},
    fs,
    iter::from_fn,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering::Relaxed},
        mpsc::sync_channel,
    },
    thread,
};

use rusqlite::{Connection, ErrorCode, params};
use serde::Serialize;

use crate::{
    machine::{Sources, named},
    places::{Place, Places, expand, matches},
    settings::settings,
    store,
    transcripts::{Part, Transcript, find, read},
};

const READERS: usize = 4;
const WAITING: usize = 32;
const AT_ONCE: usize = 200;
const WORTH_TELLING: usize = 200;
const SHOWN: usize = 2;
const LAYOUT: u32 = 2;
pub const OTHER: &str = "other";
const TABLES: &str = "
CREATE TABLE rule (text TEXT NOT NULL);
CREATE TABLE files (
    id INTEGER PRIMARY KEY,
    path TEXT UNIQUE NOT NULL,
    agent TEXT NOT NULL,
    folder TEXT,
    session TEXT,
    size INTEGER NOT NULL,
    changed INTEGER NOT NULL,
    read_to INTEGER NOT NULL,
    place INTEGER NOT NULL,
    is_unsure INTEGER NOT NULL
);
CREATE TABLE messages (
    id INTEGER PRIMARY KEY,
    file INTEGER NOT NULL,
    at INTEGER NOT NULL,
    who TEXT NOT NULL,
    text TEXT NOT NULL
);
CREATE INDEX messages_of_file ON messages (file);
CREATE VIRTUAL TABLE words USING fts5 (text, content='messages', content_rowid='id');
CREATE TRIGGER message_added AFTER INSERT ON messages BEGIN
    INSERT INTO words (rowid, text) VALUES (new.id, new.text);
END;
CREATE TRIGGER message_removed AFTER DELETE ON messages BEGIN
    INSERT INTO words (words, rowid, text) VALUES ('delete', old.id, old.text);
END;
";

pub struct Question<'a> {
    pub words: &'a [String],
    pub space: Option<&'a str>,
    pub folder: Option<&'a Path>,
    pub since: Option<u64>,
    pub most: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    pub agent: String,
    pub folder: String,
    pub session: String,
    pub path: PathBuf,
    pub at: u64,
    pub matches: u64,
    pub shown: Vec<Said>,
}

impl Found {
    pub fn resume(&self) -> String {
        let session = &self.session;
        match self.agent.as_str() {
            "Codex" => format!("codex resume {session}"),
            _ => format!("claude --resume {session}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Said {
    pub who: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Answer {
    pub space: Option<String>,
    pub found: Vec<Found>,
}

fn failed(error: rusqlite::Error) -> String {
    format!("the search index: {error}")
}

fn is_damaged(error: &rusqlite::Error) -> bool {
    let code = error.sqlite_error_code();
    matches!(
        code,
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)
    )
}

fn open(folder: &Path, rule: &str) -> Result<Connection, String> {
    store::make_folder(folder)?;
    let private = fs::Permissions::from_mode(0o700);
    fs::set_permissions(folder, private).map_err(|e| named(folder, e))?;
    let path = folder.join("index.db");
    let known = Connection::open(&path).and_then(|index| {
        let layout: u32 = index.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        let is_same = layout == LAYOUT
            && index.query_row("SELECT text = ? FROM rule", [rule], |row| row.get(0))?;
        Ok((index, is_same))
    });
    match known {
        Ok((index, true)) => return Ok(index),
        Ok((index, _)) => drop(index),
        Err(error) if is_damaged(&error) => {}
        Err(error) => return Err(failed(error)),
    }
    for name in ["index.db", "index.db-wal", "index.db-shm"] {
        let _ = fs::remove_file(folder.join(name));
    }
    let mut index = Connection::open(&path).map_err(failed)?;
    make(&mut index, rule).map_err(failed)?;
    Ok(index)
}

fn make(index: &mut Connection, rule: &str) -> rusqlite::Result<()> {
    index.execute_batch("PRAGMA journal_mode = WAL")?;
    let change = index.transaction()?;
    change.execute_batch(TABLES)?;
    change.execute("INSERT INTO rule VALUES (?)", [rule])?;
    change.pragma_update(None, "user_version", LAYOUT)?;
    change.commit()
}

struct Task {
    transcript: Transcript,
    known: Option<i64>,
    from: u64,
    place: Place,
}

fn update(
    index: &mut Connection,
    home: &Path,
    places: &Places,
    tell: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let mut known = HashMap::new();
    {
        let mut rows = index
            .prepare("SELECT path, id, size, changed, read_to, place FROM files")
            .map_err(failed)?;
        let rows = rows.query_map([], |row| {
            let place = place_of(row.get(5)?);
            let read: (i64, u64, u64, u64, Place) =
                (row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, place);
            Ok((row.get::<_, String>(0)?, read))
        });
        for row in rows.map_err(failed)? {
            let (path, read) = row.map_err(failed)?;
            known.insert(path, read);
        }
    }
    let mut tasks = Vec::new();
    let mut again = Vec::new();
    let unplaced = places.judge(None, None);
    for transcript in find(home)? {
        let read = known.remove(&*transcript.path.to_string_lossy());
        let task = match read {
            None => (None, 0, unplaced),
            Some((_, size, changed, ..))
                if (size, changed) == (transcript.size, transcript.changed) =>
            {
                continue;
            }
            Some((id, size, _, read_to, place)) if transcript.size >= size => {
                (Some(id), read_to, place)
            }
            Some((id, ..)) => {
                again.push(id);
                (None, 0, unplaced)
            }
        };
        tasks.push(Task {
            transcript,
            known: task.0,
            from: task.1,
            place: task.2,
        });
    }
    again.extend(known.into_values().map(|(id, ..)| id));
    forget(index, &again).map_err(failed)?;
    if tasks.len() >= WORTH_TELLING {
        tell(&format!(
            "reading {} transcripts, the next search only reads what is new",
            tasks.len()
        ));
    }
    add(index, &tasks, places, tell)
}

fn place_of(kept: i64) -> Place {
    let places = [Place::Searched, Place::LeftOut];
    let mut places = places.into_iter();
    places
        .find(|place| *place as i64 == kept)
        .unwrap_or(Place::Unknown)
}

fn forget(index: &mut Connection, files: &[i64]) -> rusqlite::Result<()> {
    let change = index.transaction()?;
    for file in files {
        change.execute("DELETE FROM messages WHERE file = ?", [file])?;
        change.execute("DELETE FROM files WHERE id = ?", [file])?;
    }
    change.commit()
}

fn add(
    index: &mut Connection,
    tasks: &[Task],
    places: &Places,
    tell: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let next = AtomicUsize::new(0);
    let (parts, arriving) = sync_channel(WAITING);
    thread::scope(|scope| {
        for _ in 0..READERS.min(tasks.len()) {
            let (parts, next) = (parts.clone(), &next);
            scope.spawn(move || {
                let mut mine = from_fn(|| tasks.get(next.fetch_add(1, Relaxed)));
                let _ = mine.try_for_each(|task| {
                    let part = read(&task.transcript, task.from, task.place, places);
                    parts.send((task, part))
                });
            });
        }
        drop(parts);
        let mut arriving = arriving.into_iter().peekable();
        while arriving.peek().is_some() {
            let change = index.transaction().map_err(failed)?;
            for (task, part) in arriving.by_ref().take(AT_ONCE) {
                match part {
                    Ok(part) => keep(&change, task, &part).map_err(failed)?,
                    Err(error) => tell(&format!("left out {error}")),
                }
            }
            change.commit().map_err(failed)?;
        }
        Ok(())
    })
}

fn keep(index: &Connection, task: &Task, part: &Part) -> rusqlite::Result<()> {
    let Transcript {
        path,
        agent,
        size,
        changed,
    } = &task.transcript;
    let folder = &part.folder;
    let id = match task.known {
        Some(id) => index
            .prepare_cached(
                "UPDATE files SET size = ?2, changed = ?3, read_to = ?4,
                 folder = coalesce(folder, ?5), session = coalesce(session, ?6),
                 place = ?7, is_unsure = is_unsure OR ?8 WHERE id = ?1",
            )?
            .execute(params![
                id,
                size,
                changed,
                part.read_to,
                folder,
                part.session,
                part.place as i64,
                part.is_unsure
            ])
            .map(|_| id),
        None => index
            .prepare_cached(
                "INSERT INTO files (path, agent, size, changed, read_to, folder, session,
                 place, is_unsure) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )?
            .insert(params![
                path.to_string_lossy(),
                agent,
                size,
                changed,
                part.read_to,
                folder,
                part.session,
                part.place as i64,
                part.is_unsure
            ]),
    }?;
    let mut add =
        index.prepare_cached("INSERT INTO messages (file, at, who, text) VALUES (?, ?, ?, ?)")?;
    for message in &part.messages {
        add.execute(params![id, message.at, message.who.name(), message.text])?;
    }
    Ok(())
}

fn space_of<'a>(apart: &'a BTreeMap<String, Vec<String>>, folder: &str) -> &'a str {
    let mut spaces = apart.iter();
    let found = spaces.find(|(_, folders)| folders.iter().any(|one| matches(one, folder)));
    found.map_or(OTHER, |(name, _)| name)
}

pub fn search(
    sources: &Sources,
    here: &Path,
    question: &Question,
    tell: &mut dyn FnMut(&str),
) -> Result<Answer, String> {
    let rules = settings(sources)?.search;
    let places = Places::new(sources, &rules)?;
    let mut apart = rules.apart;
    for folders in apart.values_mut() {
        for folder in folders {
            *folder = expand(sources, folder);
        }
    }
    let space = match question.space {
        _ if apart.is_empty() && question.space.is_none() => None,
        Some(name) if name == OTHER || apart.contains_key(name) => Some(name),
        Some(name) => return Err(format!("no projects are kept apart as `{name}`")),
        None => Some(space_of(&apart, &here.to_string_lossy())),
    };

    let folder = sources.keeps("search")?;
    store::make_folder(&folder)?;
    let lock = folder.join("lock");
    let held = store::create(&lock)?;
    held.lock().map_err(|e| named(&lock, e))?;
    let mut index = open(&folder, &places.rule())?;
    let home = sources.home.as_ref().ok_or("HOME is not set")?;
    update(&mut index, home, &places, tell)?;
    drop(held);
    let unsure = "SELECT count(DISTINCT coalesce(session, path)) FROM files WHERE is_unsure";
    let unsure: u64 = index
        .query_row(unsure, [], |row| row.get(0))
        .map_err(failed)?;
    if unsure > 0 {
        tell(&format!(
            "left out all or part of {unsure} session{}, since nothing tells which git server their folder uses. `[search] keep` names folders to search anyway",
            if unsure == 1 { "" } else { "s" }
        ));
    }

    let may_show = |folder: &str| {
        space.is_none_or(|space| space_of(&apart, folder) == space)
            && question
                .folder
                .is_none_or(|own| Path::new(folder).starts_with(own))
    };
    let found = look(&index, question, &may_show).map_err(failed)?;
    Ok(Answer {
        space: space.map(str::to_owned),
        found,
    })
}

fn look(
    index: &Connection,
    question: &Question,
    may_show: &dyn Fn(&str) -> bool,
) -> rusqlite::Result<Vec<Found>> {
    let words = question.words.iter();
    let words = words.map(|word| format!("\"{}\"", word.replace('"', "\"\"")));
    let words = words.collect::<Vec<_>>().join(" ");
    let mut folders = index.prepare("SELECT DISTINCT coalesce(folder, '') FROM files")?;
    let folders: rusqlite::Result<Vec<String>> = folders.query_map([], |row| row.get(0))?.collect();
    let folders = folders?;
    index.execute_batch("CREATE TEMP TABLE shown (folder TEXT PRIMARY KEY)")?;
    for folder in folders.iter().filter(|folder| may_show(folder)) {
        index.execute("INSERT INTO shown VALUES (?)", [folder])?;
    }

    let mut sessions = index.prepare(
        "SELECT coalesce(session, path) AS one, max(at), count(*), min(files.id)
         FROM words JOIN messages ON messages.id = words.rowid
         JOIN files ON files.id = messages.file
         WHERE words MATCH ?1 AND at >= ?2 AND coalesce(folder, '') IN (SELECT folder FROM shown)
         GROUP BY one ORDER BY max(at) DESC LIMIT ?3",
    )?;
    let since = question.since.unwrap_or(0);
    let sessions = sessions.query_map(params![words, since, question.most], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })?;
    let mut found = Vec::new();
    for session in sessions {
        let (session, at, matches, file): (String, u64, u64, i64) = session?;
        let (agent, folder, path) = index
            .prepare_cached("SELECT agent, coalesce(folder, ''), path FROM files WHERE id = ?")?
            .query_row([file], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get::<_, String>(2)?))
            })?;
        let mut said = index.prepare_cached(
            "SELECT who, snippet(words, 0, '[', ']', '...', 24)
             FROM words JOIN messages ON messages.id = words.rowid
             JOIN files ON files.id = messages.file
             WHERE words MATCH ?1 AND at >= ?2 AND coalesce(session, path) = ?3
             AND coalesce(folder, '') IN (SELECT folder FROM shown)
             ORDER BY rank LIMIT ?4",
        )?;
        let said = said.query_map(params![words, since, session, SHOWN], |row| {
            let (who, text) = (row.get(0)?, row.get(1)?);
            Ok(Said { who, text })
        })?;
        let shown: rusqlite::Result<_> = said.collect();
        found.push(Found {
            agent,
            folder,
            session,
            path: path.into(),
            at,
            matches,
            shown: shown?,
        });
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_belongs_to_one_space() {
        let work = vec!["/home/me/work".to_owned(), "/home/me/repos/axe*".into()];
        let apart = [("work".to_owned(), work)].into();
        for (folder, space) in [
            ("/home/me/work", "work"),
            ("/home/me/work/app", "work"),
            ("/home/me/workshop", OTHER),
            ("/home/me/repos/axe-suite.worktrees/fix/a", "work"),
            ("/home/me/repos/skep", OTHER),
            ("", OTHER),
        ] {
            assert_eq!(space_of(&apart, folder), space, "{folder}");
        }
    }
}
