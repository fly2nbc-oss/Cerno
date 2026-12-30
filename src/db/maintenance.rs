//! Looking after the index file (*Settings ▸ Data ▸ Check and compact*): check it for damage,
//! make it smaller, and repair it when it is damaged. Every step runs on a connection of its
//! own on a worker thread, so the app's connection keeps reading meanwhile (WAL).
//!
//! Before the file is changed a copy of it is kept beside it (`cerno-backup.db`, the last one
//! replaced) – page by page through SQLite's backup, so it holds what the WAL holds too and
//! is taken from a damaged file as well. A repair builds a new file from every row that can
//! still be read – read past the indices, which are built anew – and puts it in the old
//! one's place, which stays beside it under a dated name. (`REINDEX` alone was tried: on a
//! damaged index page it fails itself.)

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use rusqlite::{Connection, MAIN_DB};

use super::Db;

/// The copy kept before the file is changed – the last one is replaced.
pub const BACKUP: &str = "cerno-backup.db";
/// A worker waits this long for the app's own short writes.
const BUSY: Duration = Duration::from_secs(30);
/// Rows copied at a time while a damaged table is rebuilt.
const CHUNK: i64 = 500;

/// What `PRAGMA integrity_check` found: nothing when the file is sound.
/// A file too damaged for the check to run through is damage too, not a failure.
pub fn check(path: &Path) -> Result<Vec<String>> {
    let conn = open(path)?;
    match integrity(&conn) {
        Ok(rows) => Ok(problems(rows)),
        Err(err) if is_damage(&err) => Ok(vec![err.to_string()]),
        Err(err) => Err(err.into()),
    }
}

fn integrity(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    conn.prepare("PRAGMA integrity_check")?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect()
}

fn is_damage(err: &rusqlite::Error) -> bool {
    matches!(
        err.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase)
    )
}

/// The check's answer is one row `ok`, or one row per problem.
fn problems(rows: Vec<String>) -> Vec<String> {
    if rows.len() == 1 && rows[0] == "ok" {
        Vec::new()
    } else {
        rows
    }
}

/// The file and its write-ahead log together, in bytes.
pub fn size(path: &Path) -> u64 {
    let len = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    len(path) + len(&with_suffix(path, "-wal"))
}

/// Keeps a copy of the file beside it (`BACKUP`), replacing the last one. Page by page: it
/// holds what is still in the WAL, and works on a damaged file too.
pub fn back_up(path: &Path) -> Result<PathBuf> {
    let dir = path.parent().context("index has no folder")?;
    let target = dir.join(BACKUP);
    let part = dir.join(format!("{BACKUP}.part"));
    let _ = std::fs::remove_file(&part);
    {
        let conn = open(path)?;
        conn.backup(MAIN_DB, &part, None::<fn(rusqlite::backup::Progress)>)
            .with_context(|| format!("cannot copy the index to {}", part.display()))?;
    }
    std::fs::rename(&part, &target)
        .with_context(|| format!("cannot keep the copy as {}", target.display()))?;
    Ok(target)
}

/// Makes the file smaller: `VACUUM`, then the WAL written back and cut, so the file shrinks
/// now and not at some later checkpoint.
pub fn compact(path: &Path) -> Result<()> {
    let conn = open(path)?;
    conn.execute_batch("VACUUM")?;
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    Ok(())
}

/// What a rebuild could not carry over: the table and how many of its rows (`None`: the
/// table could not be counted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lost {
    pub table: String,
    pub rows: Option<i64>,
}

/// The repair: a new file `rebuilt` from every row of `path` that can still be read –
/// the current schema first (`Db::open`), then table by table, a damaged table in chunks and
/// row by row. What was left behind is returned.
pub fn rebuild(path: &Path, rebuilt: &Path) -> Result<Vec<Lost>> {
    for stale in [
        rebuilt.to_path_buf(),
        with_suffix(rebuilt, "-wal"),
        with_suffix(rebuilt, "-shm"),
    ] {
        let _ = std::fs::remove_file(stale);
    }
    // The current tables and columns, as a fresh index has them.
    drop(Db::open(rebuilt)?);
    let conn = Connection::open(rebuilt)?;
    conn.busy_timeout(BUSY)?;
    conn.execute(
        "ATTACH DATABASE ?1 AS old",
        [path.to_string_lossy().as_ref()],
    )?;
    let tables: Vec<String> = conn
        .prepare(
            "SELECT name FROM main.sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
        )?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut lost = Vec::new();
    for table in tables {
        if let Some(gone) = copy_table(&conn, &table)? {
            lost.push(gone);
        }
    }
    conn.execute_batch("DETACH DATABASE old")?;
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    let left = problems(integrity(&conn)?);
    if !left.is_empty() {
        bail!("the rebuilt index is not sound either: {}", left.join("; "));
    }
    Ok(lost)
}

/// Copies one table from `old` into `main` by the columns both have; `Some` when rows were
/// left behind. A table the old file doesn't have is no loss (it was added since).
fn copy_table(conn: &Connection, table: &str) -> Result<Option<Lost>> {
    let columns = |schema: &str| -> HashSet<String> {
        conn.prepare(&format!("PRAGMA {schema}.table_info(\"{table}\")"))
            .and_then(|mut stmt| {
                stmt.query_map([], |row| row.get::<_, String>(1))?
                    .collect::<rusqlite::Result<HashSet<_>>>()
            })
            .unwrap_or_default()
    };
    let old = columns("old");
    if old.is_empty() {
        return Ok(None);
    }
    let mut shared: Vec<String> = columns("main").intersection(&old).cloned().collect();
    shared.sort();
    let list = shared
        .iter()
        .map(|c| format!("\"{c}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let insert = format!(
        "INSERT OR IGNORE INTO main.\"{table}\" ({list}) SELECT {list} FROM old.\"{table}\" NOT INDEXED"
    );
    let count = |schema: &str| -> Option<i64> {
        conn.query_row(
            &format!("SELECT COUNT(*) FROM {schema}.\"{table}\" NOT INDEXED"),
            [],
            |row| row.get(0),
        )
        .ok()
    };
    // Never through an index: a damaged one must not hide the rows of a sound table.
    let before = count("old");
    if conn.execute(&insert, []).is_err() {
        // Damaged: in chunks by rowid, a failing chunk row by row.
        conn.execute(&format!("DELETE FROM main.\"{table}\""), [])?;
        copy_in_chunks(conn, table, &insert);
    }
    let after = count("main").unwrap_or(0);
    Ok(match before {
        Some(before) if after >= before => None,
        before => Some(Lost {
            table: table.to_owned(),
            rows: before.map(|b| b - after),
        }),
    })
}

/// The rows of a damaged table, by the keys there are – never by every number between the
/// lowest and the highest: `images` is keyed by fingerprints, spread over the whole 64-bit
/// range. A chunk that can't be copied goes row by row; where even the keys can't be read,
/// the next readable key is looked for at doubling distances (at most 64 tries), and what lies
/// between is lost.
fn copy_in_chunks(conn: &Connection, table: &str, insert: &str) {
    let keys_sql = format!(
        "SELECT rowid FROM old.\"{table}\" NOT INDEXED WHERE rowid >= ?1 ORDER BY rowid LIMIT ?2"
    );
    let ranged = format!("{insert} WHERE rowid BETWEEN ?1 AND ?2");
    let keys = |from: i64, limit: i64| -> rusqlite::Result<Vec<i64>> {
        conn.prepare_cached(&keys_sql)?
            .query_map([from, limit], |row| row.get(0))?
            .collect()
    };
    let copy = |first: i64, last: i64| conn.execute(&ranged, [first, last]).is_ok();
    let mut next = Some(i64::MIN);
    while let Some(from) = next {
        let chunk = match keys(from, CHUNK) {
            Ok(chunk) => chunk,
            // Unreadable within the chunk: one key at a time, past it by probing.
            Err(_) => match keys(from, 1) {
                Ok(one) => one,
                Err(_) => {
                    next = probe(&keys, from);
                    continue;
                }
            },
        };
        let (Some(&first), Some(&last)) = (chunk.first(), chunk.last()) else {
            break;
        };
        if !copy(first, last) {
            for &key in &chunk {
                copy(key, key);
            }
        }
        next = last.checked_add(1);
    }
}

/// The first readable key after `from`, whose key can't be read: tried at `from + 1`,
/// `from + 2`, `from + 4` … `None`: none left (or none found).
fn probe(keys: &impl Fn(i64, i64) -> rusqlite::Result<Vec<i64>>, from: i64) -> Option<i64> {
    let mut step: i64 = 1;
    loop {
        let at = from.checked_add(step)?;
        match keys(at, 1) {
            Ok(found) => return found.first().copied(),
            Err(_) => step = step.checked_mul(2)?,
        }
    }
}

/// Where the damaged file is kept after a rebuild: beside it, with the time in its name.
pub fn damaged_name(path: &Path, unix_secs: u64) -> PathBuf {
    path.with_file_name(format!("cerno-damaged-{unix_secs}.db"))
}

fn open(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)
        .with_context(|| format!("cannot open database {}", path.display()))?;
    conn.busy_timeout(BUSY)?;
    Ok(conn)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

impl Db {
    /// The index file, `None` for the in-memory fallback.
    pub fn file(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// How many rows the app's connection has changed so far: the mark a repair takes before
    /// it rebuilds (`replace_file`).
    pub fn changes(&self) -> u64 {
        self.conn().total_changes()
    }

    /// Puts `rebuilt` in the index file's place: the connection is closed, the damaged file
    /// moved to `damaged` (never deleted), `rebuilt` moved in, and opened. When a rename
    /// fails the old file is opened again and nothing is lost.
    ///
    /// Whatever the app changed since `mark` (`changes`) – a pin, a setting, the analysis'
    /// scores – went into the old file after the rebuild read it (CER-92): then `again`
    /// rebuilds while the connection is held, so nothing more comes in between, and its
    /// outcome is returned.
    pub fn replace_file<T>(
        &self,
        rebuilt: &Path,
        damaged: &Path,
        mark: u64,
        again: impl FnOnce() -> Result<T>,
    ) -> Result<Option<T>> {
        let Some(path) = self.path.clone() else {
            bail!("the index is in memory");
        };
        let mut conn = self.conn();
        let rebuilt_again = if conn.total_changes() == mark {
            None
        } else {
            log::info!("index: changed during the repair – rebuilt once more");
            Some(again()?)
        };
        // Closing the app's connection writes the WAL back and releases the file.
        let old = std::mem::replace(&mut *conn, Connection::open_in_memory()?);
        if let Err((_, err)) = old.close() {
            *conn = Self::connect(&path)?;
            return Err(err).context("cannot close the index");
        }
        let moved = std::fs::rename(&path, damaged)
            .with_context(|| format!("cannot move the index to {}", damaged.display()));
        if let Err(err) = moved {
            *conn = Self::connect(&path)?;
            return Err(err);
        }
        for suffix in ["-wal", "-shm"] {
            let _ = std::fs::rename(with_suffix(&path, suffix), with_suffix(damaged, suffix));
        }
        if let Err(err) = std::fs::rename(rebuilt, &path) {
            let _ = std::fs::rename(damaged, &path);
            *conn = Self::connect(&path)?;
            return Err(err).context("cannot move the rebuilt index into place");
        }
        *conn = Self::connect(&path)?;
        Ok(rebuilt_again)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Seek, SeekFrom, Write};

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("cerno-maintenance-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An index with `n` photos and a large blob each, then half of them deleted: room to
    /// compact.
    fn filled(path: &Path, n: i64) {
        let db = Db::open(path).unwrap();
        let conn = db.conn();
        for i in 0..n {
            conn.execute(
                "INSERT INTO files (path, size, mtime_ns, fingerprint) VALUES (?1, 1, 1, ?2)",
                rusqlite::params![format!("/p/{i}.jpg"), i],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO images (fingerprint, thumbnail) VALUES (?1, ?2)",
                rusqlite::params![i, vec![7u8; 20_000]],
            )
            .unwrap();
        }
        conn.execute("DELETE FROM images WHERE fingerprint % 2 = 0", [])
            .unwrap();
        conn.execute("INSERT INTO pins (path, at_ms) VALUES ('/p/1.jpg', 1)", [])
            .unwrap();
    }

    #[test]
    fn the_answer_ok_is_no_problem() {
        assert!(problems(vec!["ok".into()]).is_empty());
        assert_eq!(problems(vec!["row 3 missing".into()]).len(), 1);
    }

    /// A sound file: no problem found, the copy kept, the file smaller afterwards and every
    /// row still there.
    #[test]
    fn a_sound_index_is_kept_and_made_smaller() {
        let dir = folder("compact");
        let path = dir.join("cerno.db");
        filled(&path, 200);
        assert!(check(&path).unwrap().is_empty());
        let before = size(&path);
        let backup = back_up(&path).unwrap();
        assert_eq!(backup, dir.join(BACKUP));
        compact(&path).unwrap();
        let after = size(&path);
        assert!(after < before, "{before} → {after}");
        assert!(check(&backup).unwrap().is_empty());
        let conn = Connection::open(&path).unwrap();
        let files: i64 = conn
            .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
            .unwrap();
        assert_eq!(files, 200);
        drop(conn);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Overwrites the root page of `object` (a table or index) in the closed file.
    fn scribble(path: &Path, object: &str) {
        let (root, page_size): (i64, i64) = {
            let conn = Connection::open(path).unwrap();
            conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
                .unwrap();
            let root = conn
                .query_row(
                    "SELECT rootpage FROM sqlite_master WHERE name = ?1",
                    [object],
                    |r| r.get(0),
                )
                .unwrap();
            let size = conn
                .query_row("PRAGMA page_size", [], |r| r.get(0))
                .unwrap();
            (root, size)
        };
        let mut file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        file.seek(SeekFrom::Start(((root - 1) * page_size) as u64))
            .unwrap();
        file.write_all(&vec![0xA5; page_size as usize]).unwrap();
    }

    /// `images` is keyed by fingerprints spread over the whole 64-bit range. With the first
    /// photo's thumbnail unreadable (its overflow chain broken) the rebuild goes by the keys
    /// there are: it ends at once, keeps the two sound rows and names the lost one – instead
    /// of 2^64 / 500 range queries, or none ending at `i64::MAX`.
    #[test]
    fn far_apart_keys_are_copied_by_the_keys_there_are() {
        let dir = folder("far-keys");
        let path = dir.join("cerno.db");
        {
            let db = Db::open(&path).unwrap();
            for key in [i64::MIN, 0, i64::MAX] {
                db.conn()
                    .execute(
                        "INSERT INTO images (fingerprint, thumbnail) VALUES (?1, ?2)",
                        rusqlite::params![key, vec![7u8; 20_000]],
                    )
                    .unwrap();
            }
        }
        // The first overflow page of the first thumbnail: its pointer to the next one broken.
        let page_size = {
            let conn = Connection::open(&path).unwrap();
            conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
                .unwrap();
            conn.query_row("PRAGMA page_size", [], |r| r.get::<_, i64>(0))
                .unwrap() as usize
        };
        let bytes = std::fs::read(&path).unwrap();
        let overflow = bytes
            .chunks(page_size)
            .position(|page| page[4..page_size].iter().all(|&b| b == 7))
            .expect("an overflow page of the thumbnails");
        let mut file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.seek(SeekFrom::Start((overflow * page_size) as u64))
            .unwrap();
        file.write_all(&[0xFF; 4]).unwrap();
        drop(file);
        assert!(!check(&path).unwrap().is_empty(), "the damage is found");

        let started = std::time::Instant::now();
        let rebuilt = dir.join("cerno-rebuilt.db");
        let lost = rebuild(&path, &rebuilt).unwrap();
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        let images = lost.iter().find(|l| l.table == "images");
        assert_eq!(images.and_then(|l| l.rows), Some(1), "{lost:?}");
        let conn = Connection::open(&rebuilt).unwrap();
        let keys: Vec<i64> = conn
            .prepare("SELECT fingerprint FROM images ORDER BY fingerprint")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(keys.len(), 2, "{keys:?}");
        assert!(keys.contains(&i64::MAX));
        drop(conn);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The keys of a table whose pages can't be read at all: looked for at doubling
    /// distances, never one by one.
    #[test]
    fn a_probe_for_the_next_key_ends() {
        let tries = std::cell::Cell::new(0);
        let none = |_: i64, _: i64| -> rusqlite::Result<Vec<i64>> {
            tries.set(tries.get() + 1);
            Err(rusqlite::Error::InvalidQuery)
        };
        assert_eq!(probe(&none, i64::MIN), None);
        assert!(tries.get() <= 64, "{} tries", tries.get());
        let after = |from: i64, _: i64| -> rusqlite::Result<Vec<i64>> {
            if from < 1_000 {
                Err(rusqlite::Error::InvalidQuery)
            } else {
                Ok(vec![from.max(5_000)])
            }
        };
        assert_eq!(probe(&after, 0), Some(5_000));
        assert_eq!(probe(&after, i64::MAX), None);
    }

    /// Damage in an index only: found; a rebuild loses no row, the index is built anew.
    #[test]
    fn a_damaged_index_alone_loses_nothing() {
        let dir = folder("index");
        let path = dir.join("cerno.db");
        filled(&path, 400);
        scribble(&path, "sqlite_autoindex_files_1");
        assert!(!check(&path).unwrap().is_empty());
        let rebuilt = dir.join("cerno-rebuilt.db");
        assert_eq!(rebuild(&path, &rebuilt).unwrap(), Vec::new());
        assert!(check(&rebuilt).unwrap().is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A table's page overwritten: the check finds it, a rebuild
    /// carries over what can be read, names what it couldn't, and is sound; the app's
    /// connection takes the new file – the damaged one stays beside it.
    #[test]
    fn a_damaged_index_is_found_and_rebuilt() {
        let dir = folder("damaged");
        let path = dir.join("cerno.db");
        filled(&path, 400);
        scribble(&path, "files");
        assert!(!check(&path).unwrap().is_empty(), "the damage is found");
        let backup = back_up(&path).unwrap();
        assert!(backup.is_file(), "a damaged file is copied too");

        let rebuilt = dir.join("cerno-rebuilt.db");
        let lost = rebuild(&path, &rebuilt).unwrap();
        assert!(check(&rebuilt).unwrap().is_empty());
        assert!(lost.iter().any(|l| l.table == "files"), "{lost:?}");
        assert!(
            lost.iter()
                .all(|l| l.table != "pins" && l.table != "images"),
            "an undamaged table comes over whole: {lost:?}"
        );

        let db = Db::open(&path).unwrap();
        let damaged = damaged_name(&path, 1);
        let mark = db.changes();
        let again = db
            .replace_file(&rebuilt, &damaged, mark, || rebuild(&path, &rebuilt))
            .unwrap();
        assert!(again.is_none(), "nothing changed meanwhile");
        assert!(damaged.is_file(), "the damaged file is kept");
        assert!(!rebuilt.exists());
        let pins: i64 = db
            .conn()
            .query_row("SELECT COUNT(*) FROM pins", [], |r| r.get(0))
            .unwrap();
        assert_eq!(pins, 1);
        assert!(check(&path).unwrap().is_empty());
        drop(db);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A pin and a setting written after the rebuild read the old file, before the swap:
    /// the swap rebuilds once more and keeps both (CER-92).
    #[test]
    fn what_is_written_during_a_repair_is_kept() {
        let dir = folder("during");
        let path = dir.join("cerno.db");
        filled(&path, 4);
        let db = Db::open(&path).unwrap();
        let rebuilt = dir.join("cerno-rebuilt.db");
        let mark = db.changes();
        let first = rebuild(&path, &rebuilt).unwrap();
        db.set_pin("/photos/IMG_1.jpg", true).unwrap();
        db.put_setting("language", "de");
        let again = db
            .replace_file(&rebuilt, &damaged_name(&path, 2), mark, || {
                rebuild(&path, &rebuilt)
            })
            .unwrap();
        assert_eq!(again, Some(first), "rebuilt once more, nothing lost");
        drop(db);
        let db = Db::open(&path).unwrap();
        assert!(db.pins().unwrap().contains(&"/photos/IMG_1.jpg".to_owned()));
        assert_eq!(db.setting("language").as_deref(), Some("de"));
        drop(db);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// How long the work takes on an index of ~190 MB (`--ignored --nocapture`).
    #[test]
    #[ignore = "timing only"]
    fn maintenance_costs() {
        let dir = folder("costs");
        let path = dir.join("cerno.db");
        filled(&path, 18_000);
        let time = |what: &str, f: &dyn Fn()| {
            let start = std::time::Instant::now();
            f();
            println!("{what}: {:?} ({} MB)", start.elapsed(), size(&path) >> 20);
        };
        time("check", &|| assert!(check(&path).unwrap().is_empty()));
        time("copy", &|| drop(back_up(&path).unwrap()));
        time("compact", &|| compact(&path).unwrap());
        let rebuilt = dir.join("cerno-rebuilt.db");
        time("rebuild", &|| drop(rebuild(&path, &rebuilt).unwrap()));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
