//! Index of analysis results and thumbnails. Scores live here – never in the photos.
//!
//! `files` maps a path (valid while size and mtime match) to a content fingerprint; `images`
//! holds everything computed from the pixels, keyed by that fingerprint, so a renamed or
//! re-rated file keeps its scores. `feedback` held deleted photos as negative examples for the
//! personal taste model up to 1.8.0; it stays empty now (`migrate` clears it).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, UNIX_EPOCH};

use anyhow::{Context as _, Result};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::metadata::{Label, Rating};

mod backups;
mod camera_offsets;
mod files;
mod images;
pub mod maintenance;
mod pins;
mod positions;
mod settings;
mod taste;

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS files (
        path        TEXT PRIMARY KEY,
        size        INTEGER NOT NULL,
        mtime_ns    INTEGER NOT NULL,
        fingerprint INTEGER NOT NULL,
        rating      INTEGER
    );
    CREATE TABLE IF NOT EXISTS images (
        fingerprint       INTEGER PRIMARY KEY,
        sharpness         REAL,
        sharpness_version INTEGER NOT NULL DEFAULT 0,
        aesthetic         REAL,
        aesthetic_model   TEXT,
        -- CLIP image embedding (768 × f32 LE): personal taste model, CLIP attributes.
        embedding         BLOB,
        thumbnail         BLOB
    );
    CREATE TABLE IF NOT EXISTS settings (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS feedback (
        fingerprint INTEGER PRIMARY KEY,
        label       REAL NOT NULL,
        at          INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS taste_skip (
        fingerprint INTEGER PRIMARY KEY
    );
    -- Copies of originals taken before straighten, crop or a quarter turn (Ctrl+Z).
    CREATE TABLE IF NOT EXISTS backups (
        id     INTEGER PRIMARY KEY,
        path   TEXT NOT NULL,
        backup TEXT NOT NULL,
        at_ms  INTEGER NOT NULL
    );
    -- Photos deleted in Cerno lie in `.originals`: where each one came from (since 1.6).
    CREATE TABLE IF NOT EXISTS set_aside (
        aside    TEXT PRIMARY KEY,
        original TEXT NOT NULL,
        at_ms    INTEGER NOT NULL
    );
    -- Up to 1.8.0: photos put back before their fingerprint was known. Unused, cleared.
    CREATE TABLE IF NOT EXISTS restored (
        path TEXT PRIMARY KEY
    );
    -- Every face YuNet found, in 0..1 of the upright photo (the faces grid `F8`, since 1.7).
    -- `landmarks`: ten f32 LE – eyes, nose, mouth corners as x, y.
    CREATE TABLE IF NOT EXISTS faces (
        fingerprint INTEGER NOT NULL,
        idx         INTEGER NOT NULL,
        score       REAL NOT NULL,
        x           REAL NOT NULL,
        y           REAL NOT NULL,
        w           REAL NOT NULL,
        h           REAL NOT NULL,
        landmarks   BLOB NOT NULL,
        eyes        REAL,
        PRIMARY KEY (fingerprint, idx)
    );
    -- A camera whose clock was off, per open folder (since 1.7): added to the capture time of
    -- every photo of that camera model (`metadata::camera_id`) there. The files keep theirs.
    CREATE TABLE IF NOT EXISTS camera_offsets (
        folder    TEXT NOT NULL,
        camera    INTEGER NOT NULL,
        offset_ms INTEGER NOT NULL,
        PRIMARY KEY (folder, camera)
    );
    -- Photos marked in Cerno alone (`V`, since 1.16, CER-74): never written into a file.
    CREATE TABLE IF NOT EXISTS pins (
        path  TEXT PRIMARY KEY,
        at_ms INTEGER NOT NULL
    );
    -- The photo shown when a folder was left, per folder (since 1.18, CER-84): it reopens
    -- there. `taken_ms` is its capture time with camera offsets added, NULL when unknown.
    CREATE TABLE IF NOT EXISTS folder_positions (
        dir      TEXT PRIMARY KEY,
        path     TEXT NOT NULL,
        taken_ms INTEGER,
        at_ms    INTEGER NOT NULL
    );
";

/// SQL: the column `path` lies outside every `.originals` folder. A deleted photo's row (it
/// lies there, see `record_deletion`) teaches the taste model nothing, not even the stars it
/// had. `LIKE` ignores ASCII case, like `originals::is_inside`.
fn live(path: &str) -> String {
    format!("{path} NOT LIKE '%/.originals/%' AND {path} NOT LIKE '%\\.originals\\%'")
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// Columns added after the first release; `migrate` adds whichever an index lacks.
const ADDED_IMAGE_COLUMNS: &[(&str, &str)] = &[
    ("aesthetic25", "REAL"),
    ("aesthetic25_model", "TEXT"),
    ("highlights", "REAL"),
    ("shadows", "REAL"),
    ("exposure_version", "INTEGER NOT NULL DEFAULT 0"),
    ("eyes", "REAL"),
    ("faces", "INTEGER"),
    ("faces_version", "INTEGER NOT NULL DEFAULT 0"),
    ("taken_ms", "INTEGER"),
    ("metadata_version", "INTEGER NOT NULL DEFAULT 0"),
    ("camera", "TEXT"),
    ("truncated", "INTEGER"),
    ("camera_serial", "TEXT"),
];

/// Columns added to `files` after the first release.
/// `keywords` (since `metadata::VERSION` 4, CER-68): the file's keywords, one per line; NULL
/// until read, empty for none.
/// `taken_ms` … `metadata_version` (since 1.21, CER-92): what belongs to the file, not to its
/// pixels – two copies with the same pixels and another capture time, camera or end are two
/// files. `images` keeps its older columns of the same names; they stand in for a row whose
/// file was not read again yet (`metadata_version` 0).
const ADDED_FILE_COLUMNS: &[(&str, &str)] = &[
    ("label", "TEXT"),
    ("keywords", "TEXT"),
    ("taken_ms", "INTEGER"),
    ("camera", "TEXT"),
    ("camera_serial", "TEXT"),
    ("truncated", "INTEGER"),
    ("metadata_version", "INTEGER NOT NULL DEFAULT 0"),
];

/// Everything `ImageRecord` needs, in the order `image_from_row` reads it.
const IMAGE_COLUMNS: &str = "i.sharpness, i.sharpness_version, i.aesthetic, i.aesthetic_model,
    i.aesthetic25, i.aesthetic25_model, i.highlights, i.shadows, i.exposure_version,
    i.eyes, i.faces, i.faces_version, i.thumbnail IS NOT NULL, i.embedding,
    i.taken_ms, i.metadata_version, i.camera, i.truncated, i.camera_serial";
/// How many columns `IMAGE_COLUMNS` names: what a query reads after them starts there.
const IMAGE_COLUMN_COUNT: usize = 19;

/// Cheap identity check for a file: if size or mtime changed, the fingerprint is recomputed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStamp {
    pub size: u64,
    pub mtime_ns: i64,
}

impl FileStamp {
    pub fn of(path: &Path) -> std::io::Result<Self> {
        Self::from_metadata(&std::fs::metadata(path)?)
    }

    /// From metadata already in hand – a directory listing's (`DirEntry::metadata`, which on
    /// Windows comes with the listing and opens no file).
    pub fn from_metadata(meta: &std::fs::Metadata) -> std::io::Result<Self> {
        let mtime = meta
            .modified()?
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Ok(Self {
            size: meta.len(),
            mtime_ns: i64::try_from(mtime.as_nanos()).unwrap_or(i64::MAX),
        })
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Scores {
    /// Laplacian variance of the sharpest tiles.
    pub sharpness: Option<f32>,
    /// LAION predictor on CLIP ViT-L/14, ~1–10.
    pub aesthetic: Option<f32>,
    /// Aesthetic Predictor V2.5 on SigLIP, ~1–10.
    pub aesthetic25: Option<f32>,
    /// Share of clipped highlight / shadow pixels, 0..1.
    pub highlights: Option<f32>,
    pub shadows: Option<f32>,
    /// Blur measure of the largest face's eye band (`faces::eye_sharpness`); `None` without a
    /// face large enough.
    pub eyes: Option<f32>,
    /// Faces found; `None` until face detection ran.
    pub faces: Option<u8>,
    /// A JPEG that ends inside its image data (`jpeg_info::is_complete`); `None` until checked,
    /// and for every other format.
    pub truncated: Option<bool>,
}

/// What was computed from an image's pixels – and, read through `files` (`lookup`), the
/// file's own capture time, camera and end (CER-92).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ImageRecord {
    pub scores: Scores,
    pub sharpness_version: i64,
    pub aesthetic_model: Option<String>,
    pub aesthetic25_model: Option<String>,
    pub exposure_version: i64,
    pub faces_version: i64,
    pub has_thumbnail: bool,
    pub embedding: Option<Vec<f32>>,
    /// Local wall-clock milliseconds; `None` until metadata of `metadata_version` was read,
    /// or when the file has no capture time.
    pub taken_ms: Option<i64>,
    pub metadata_version: i64,
    /// Camera model (`CameraInfo::model`): only photos of one camera form a series.
    pub camera: Option<String>,
    /// The body's serial number (`CameraInfo::serial`, since `metadata::VERSION` 3): the
    /// camera filter tells two bodies of one model apart by it.
    pub camera_serial: Option<String>,
}

/// What the index knows about one path.
#[derive(Debug, Clone, PartialEq)]
pub struct FileRecord {
    pub fingerprint: u64,
    /// Rating read from the file when it was indexed (kept current by the rating writer).
    /// Stored as in the file: 1–5, -1 for rejected, NULL for unrated.
    pub rating: Rating,
    /// Colour label Cerno understands (`Red` …). A foreign `xmp:Label` is stored as none.
    pub label: Option<Label>,
    /// The file's keywords as read when it was indexed (kept current by the rating writer);
    /// `None` until they were read (indexed before `metadata::VERSION` 4).
    pub keywords: Option<Vec<String>>,
    pub image: ImageRecord,
}

/// One face of a photo, in 0..1 of the upright image (`faces` table).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceRow {
    pub score: f32,
    /// x, y, width, height.
    pub bbox: [f32; 4],
    /// Right eye, left eye, nose, right and left mouth corner.
    pub landmarks: [[f32; 2]; 5],
    /// Laplacian variance around its eyes; `None` when it is too small to measure.
    pub eyes: Option<f32>,
}

/// One example of the taste model: the CLIP embedding and its label, 0–5 stars.
pub type TasteExample = (Vec<f32>, f32);

/// Where the taste model's examples come from (the settings name them). Deleted photos are
/// none since 1.9.0: a good photo is often deleted only because there are too many alike.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TasteSources {
    /// Photos with 1–5 stars.
    pub stars: usize,
    /// Rejected photos: 0 stars.
    pub rejected: usize,
}

fn opt_f32(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<f32>> {
    Ok(row.get::<_, Option<f64>>(index)?.map(|v| v as f32))
}

fn blob_to_f32(blob: &[u8]) -> Vec<f32> {
    blob.as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect()
}

/// Reads `IMAGE_COLUMNS` starting at `at`. Columns are NULL when there is no images row.
/// A sharpness or eye value of an older measure reads as not measured: its numbers mean
/// something else (before 2027-01-01 the variance of the Laplacian, 0..thousands, where the
/// fixed scale expects 0..1), and the analysis measures it again.
fn image_from_row(row: &Row<'_>, at: usize) -> rusqlite::Result<ImageRecord> {
    let sharpness_version = row.get::<_, Option<i64>>(at + 1)?.unwrap_or(0);
    let faces_version = row.get::<_, Option<i64>>(at + 11)?.unwrap_or(0);
    let current =
        |value: Option<f32>, version: i64, wanted: i64| value.filter(|_| version == wanted);
    Ok(ImageRecord {
        scores: Scores {
            sharpness: current(
                opt_f32(row, at)?,
                sharpness_version,
                crate::analysis::sharpness::VERSION,
            ),
            aesthetic: opt_f32(row, at + 2)?,
            aesthetic25: opt_f32(row, at + 4)?,
            highlights: opt_f32(row, at + 6)?,
            shadows: opt_f32(row, at + 7)?,
            eyes: current(
                opt_f32(row, at + 9)?,
                faces_version,
                crate::analysis::faces::VERSION,
            ),
            faces: row
                .get::<_, Option<i64>>(at + 10)?
                .map(|n| n.clamp(0, 255) as u8),
            truncated: row.get(at + 17)?,
        },
        sharpness_version,
        aesthetic_model: row.get(at + 3)?,
        aesthetic25_model: row.get(at + 5)?,
        exposure_version: row.get::<_, Option<i64>>(at + 8)?.unwrap_or(0),
        faces_version,
        has_thumbnail: row.get::<_, Option<bool>>(at + 12)?.unwrap_or(false),
        embedding: row
            .get::<_, Option<Vec<u8>>>(at + 13)?
            .map(|b| blob_to_f32(&b)),
        taken_ms: row.get(at + 14)?,
        metadata_version: row.get::<_, Option<i64>>(at + 15)?.unwrap_or(0),
        camera: row.get(at + 16)?,
        camera_serial: row.get(at + 18)?,
    })
}

pub struct Db {
    conn: Mutex<Connection>,
    /// The fallback when the index file can't be opened: everything is gone on exit.
    in_memory: bool,
    /// The index file (`None` in memory): its maintenance opens connections of its own.
    path: Option<std::path::PathBuf>,
}

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut db = Self::init(Self::connect(path)?, false)?;
        db.path = Some(path.to_path_buf());
        Ok(db)
    }

    /// The app's connection to the index file, without schema or migration.
    fn connect(path: &Path) -> Result<Connection> {
        let conn = Connection::open(path)
            .with_context(|| format!("cannot open database {}", path.display()))?;
        // A larger page cache and memory-mapped reads: `preload` reads a row per photo, and the
        // later columns lie behind each row's thumbnail (measured 2026-10-10 on a 143 MB index:
        // 522 lookups 12.5 → 8 ms).
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;
             PRAGMA cache_size = -32768; PRAGMA mmap_size = 268435456;",
        )?;
        conn.busy_timeout(Duration::from_secs(5))?;
        Ok(conn)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?, true)
    }

    fn init(conn: Connection, in_memory: bool) -> Result<Self> {
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.execute_batch(SCHEMA)?;
        migrate(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            in_memory,
            path: None,
        })
    }

    /// Nothing written here survives the session (the index file could not be opened).
    pub fn is_in_memory(&self) -> bool {
        self.in_memory
    }

    fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|p| p.into_inner())
    }
}

/// Adds columns introduced after an index was created, and clears what no longer counts.
fn migrate(conn: &Connection) -> Result<()> {
    add_columns(conn, "images", ADDED_IMAGE_COLUMNS)?;
    add_columns(conn, "files", ADDED_FILE_COLUMNS)?;
    // Up to 1.8.0 every deleted photo was a 0-star example for the prediction – wrong: a good
    // photo is often deleted only because there are too many alike. Those rows go (the
    // tables stay, never dropped).
    // Only when there is something: a DELETE takes the write lock at every start.
    let any = |table: &str| -> Result<bool> {
        Ok(conn.query_row(
            &format!("SELECT EXISTS (SELECT 1 FROM {table})"),
            [],
            |row| row.get(0),
        )?)
    };
    if any("feedback")? {
        let cleared = conn.execute("DELETE FROM feedback", [])?;
        log::info!("index: {cleared} deletions no longer count for the prediction");
    }
    if any("restored")? {
        conn.execute("DELETE FROM restored", [])?;
    }
    Ok(())
}

fn add_columns(conn: &Connection, table: &str, columns: &[(&str, &str)]) -> Result<()> {
    let existing: HashSet<String> = conn
        .prepare(&format!("PRAGMA table_info({table})"))?
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<rusqlite::Result<_>>()?;
    for (name, declaration) in columns {
        if !existing.contains(*name) {
            conn.execute_batch(&format!(
                "ALTER TABLE {table} ADD COLUMN {name} {declaration}"
            ))?;
            log::info!("index: added column {table}.{name}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
