//! Background analysis of every image in the folder: fingerprint, thumbnail, sharpness,
//! exposure, faces/eyes and aesthetics (LAION, V2.5), stored in the database. The personal
//! taste model and the CLIP attributes are computed from the stored CLIP embeddings.
//!
//! Nearest images first, like the loader. Work pauses while the user navigates, so decoding for
//! the display always wins. Files the database already knows cost one `stat` and one query.
//!
//! A photo the rating writer is about to change, or changed while it was analysed, is put back
//! and taken up again a moment later: its bytes (and the rating read from them) would be stale.

pub mod aesthetic;
pub mod attributes;
pub mod exposure;
pub mod faces;
pub mod manifest;
pub(crate) mod models;
pub mod sharpness;
pub mod taste;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use eframe::egui;

use crate::cloud::Cloud;
use crate::db::{Db, FileStamp, ImageRecord, Scores};
use crate::filelock::FileLocks;
use crate::metadata::{Label, Rating};
use crate::{decode, jpeg_info, library, metadata, paths, thumbs};
use aesthetic::{AestheticModel, V25Model};
use faces::FaceDetector;
use taste::TasteModel;

use crate::sync::lock;
pub use models::ModelState;
use models::{Slot, clip_path, installed, run_model};

/// Long side of the image the analysis works on.
const ANALYSIS_SIZE: u32 = 2048;
/// Analysis waits this long after the last navigation.
const NAVIGATION_PAUSE: Duration = Duration::from_millis(900);
/// … and this long more at start-up: the first photo, its neighbours and the GPU set-up come
/// first, and loading a model (a GB from disk, a DirectML session) waits for them.
const START_PAUSE: Duration = Duration::from_secs(2);
/// How often a worker waiting out a pause looks whether Cerno is ending.
const STOP_CHECK: Duration = Duration::from_millis(50);
/// The taste model retrains this long after the last rating or deletion.
const TASTE_DELAY: Duration = Duration::from_secs(2);
/// The first training waits this long: the first photo, its neighbours and the GPU set-up come
/// first (it takes ~30 ms for 223 examples since the dual form, 2.7 s before).
const TASTE_START: Duration = Duration::from_secs(5);
/// New results show within this long, and redraw the window at most this often.
const RESULT_REPAINT: Duration = Duration::from_millis(100);
const WORKERS: usize = 2;
/// A photo that was being written is tried again after this long …
const RETRY_DELAY: Duration = Duration::from_secs(1);
/// … this many times; a file that keeps changing is left for the next visit.
const MAX_RETRIES: u32 = 10;
/// What is known about a file, as far as the UI is concerned.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Known {
    pub rating: Rating,
    pub label: Option<Label>,
    pub taken_ms: Option<i64>,
    /// `metadata::camera_id` of the camera model; only one camera's photos form a series.
    pub camera: Option<u64>,
    /// `metadata::camera_id` of the body's serial number, when the file states one: the camera
    /// filter tells two bodies of one model apart by it.
    pub serial: Option<u64>,
    /// `None` until the file has been indexed.
    pub fingerprint: Option<u64>,
    pub scores: Scores,
}

/// `metadata::camera_id` of a model or serial number; the text is kept in `names` for the UI.
fn remember(names: &RwLock<HashMap<u64, String>>, text: &str) -> u64 {
    let text = text.trim();
    let id = metadata::camera_id(text);
    let known = names
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(&id);
    if !known {
        names
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .insert(id, text.to_owned());
    }
    id
}

/// Results shared with the UI. `version` changes whenever an entry does.
#[derive(Default)]
pub struct ScoreBoard {
    entries: RwLock<HashMap<PathBuf, Known>>,
    /// The model name behind each `Known::camera`, for the camera time card.
    camera_names: RwLock<HashMap<u64, String>>,
    /// The serial number behind each `Known::serial`, for the camera filter's labels.
    serials: RwLock<HashMap<u64, String>>,
    /// Each file's keywords as read (CER-68): the keyword filter and the suggestions. Apart
    /// from `Known`, which stays `Copy`.
    keywords: RwLock<HashMap<PathBuf, Arc<[String]>>>,
    version: AtomicU64,
}

impl ScoreBoard {
    /// The keywords read from the file (or its sidecar); `None` until the analysis has read it.
    pub fn keywords(&self, path: &Path) -> Option<Arc<[String]>> {
        self.keywords
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .get(path)
            .cloned()
    }

    /// Only a real change bumps the version.
    pub fn set_keywords(&self, path: &Path, keywords: Vec<String>) {
        let mut map = self.keywords.write().unwrap_or_else(|p| p.into_inner());
        if map.get(path).is_some_and(|known| **known == keywords[..]) {
            return;
        }
        map.insert(path.to_path_buf(), keywords.into());
        drop(map);
        self.bump();
    }

    pub fn get(&self, path: &Path) -> Option<Known> {
        self.entries
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .get(path)
            .copied()
    }

    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Relaxed)
    }

    /// The id of a camera model (`metadata::camera_id`); its name is kept for the UI.
    fn camera(&self, model: Option<&str>) -> Option<u64> {
        Some(remember(&self.camera_names, model?))
    }

    /// The id of a body's serial number; the number is kept for the UI.
    fn serial(&self, serial: Option<&str>) -> Option<u64> {
        Some(remember(&self.serials, serial?))
    }

    /// The serial number of a `Known::serial`, as the file states it.
    pub fn serial_number(&self, id: u64) -> Option<String> {
        self.serials
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .get(&id)
            .cloned()
    }

    /// The model name of a camera id, as the file states it.
    pub fn camera_name(&self, id: u64) -> Option<String> {
        self.camera_names
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .get(&id)
            .cloned()
    }

    /// Tests: a photo of this camera model and body, as the analysis would find it.
    #[cfg(test)]
    pub fn put_camera(&self, path: &Path, model: &str, serial: Option<&str>) {
        let known = Known {
            camera: self.camera(Some(model)),
            serial: self.serial(serial),
            ..self.get(path).unwrap_or_default()
        };
        self.set(path, known);
    }

    /// Tests: a photo taken at `taken_ms`, as the analysis would find it.
    #[cfg(test)]
    pub fn put_taken(&self, path: &Path, taken_ms: i64) {
        let known = Known {
            taken_ms: Some(taken_ms),
            ..self.get(path).unwrap_or_default()
        };
        self.set(path, known);
    }

    /// Only a real change bumps the version (the analysis re-confirms known values).
    fn set(&self, path: &Path, known: Known) {
        let previous = self
            .entries
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .insert(path.to_path_buf(), known);
        if previous != Some(known) {
            self.bump();
        }
    }

    /// A photo was renamed (`F2`): what is known about it keeps, under the new path – the
    /// analysis would otherwise find it again only on its next visit.
    pub fn rename(&self, from: &Path, to: &Path) {
        let known = self
            .entries
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .remove(from);
        if let Some(known) = known {
            self.entries
                .write()
                .unwrap_or_else(|p| p.into_inner())
                .insert(to.to_path_buf(), known);
        }
        let mut keywords = self.keywords.write().unwrap_or_else(|p| p.into_inner());
        if let Some(words) = keywords.remove(from) {
            keywords.insert(to.to_path_buf(), words);
        }
        drop(keywords);
        self.bump();
    }

    /// Something derived changed (e.g. the taste model was retrained).
    fn bump(&self) {
        self.version.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TasteStatus {
    /// Rated or deleted photos with an embedding.
    pub examples: usize,
    /// How many of them have stars, are rejected or were deleted.
    pub sources: crate::db::TasteSources,
    pub model: Option<(usize, f32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    pub done: usize,
    pub total: usize,
    /// CLIP + LAION.
    pub aesthetics: ModelState,
    /// SigLIP + Aesthetic Predictor V2.5.
    pub v25: ModelState,
    pub faces: ModelState,
    pub taste: TasteStatus,
}

struct State {
    generation: u64,
    paths: Arc<Vec<PathBuf>>,
    current: usize,
    done: HashSet<usize>,
    in_flight: HashSet<usize>,
    /// Put back while a write was pending: when to try again, and how often it was tried.
    deferred: HashMap<usize, (Instant, u32)>,
    shutdown: bool,
}

struct TasteState {
    dirty_since: Option<Instant>,
    shutdown: bool,
    status: TasteStatus,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    ctx: egui::Context,
    db: Arc<Db>,
    board: Arc<ScoreBoard>,
    thumbs: Arc<thumbs::Thumbs>,
    files: Arc<FileLocks>,
    /// Online-only photos: not read here (CER-83); the UI calls `revisit` once one is local.
    cloud: Arc<Cloud>,
    last_navigation: Mutex<Instant>,
    clip: Mutex<Slot<AestheticModel>>,
    clip_state: Mutex<ModelState>,
    v25: Mutex<Slot<V25Model>>,
    v25_state: Mutex<ModelState>,
    faces: Mutex<Slot<FaceDetector>>,
    faces_state: Mutex<ModelState>,
    /// CLIP embeddings of the files seen in this session (personal model, attributes).
    embeddings: RwLock<HashMap<PathBuf, Arc<[f32]>>>,
    taste: RwLock<Option<Arc<TasteModel>>>,
    taste_state: Mutex<TasteState>,
    taste_wake: Condvar,
    /// The result of "Delete models", until the UI picks it up.
    removal: Mutex<Option<Result<(), String>>>,
    /// The result of the last model download, until the UI picks it up.
    download: Mutex<Option<Result<(), String>>>,
}

struct Job {
    generation: u64,
    index: usize,
    path: PathBuf,
}

/// How one analysis ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Done,
    /// The file is being written (or was, meanwhile): try again shortly.
    Retry,
}

/// Which models can run – decides what a complete record needs. A model that failed to load
/// (even the embedded face detector) is not waited for, or every photo would be decoded
/// again on every visit.
#[derive(Debug, Clone, Copy, Default)]
struct Capabilities {
    clip: bool,
    v25: bool,
    faces: bool,
}

/// Scores and thumbnail are current. Capture time is checked separately so a metadata bump
/// does not decode the image again.
fn scores_complete(image: &ImageRecord, caps: Capabilities) -> bool {
    image.has_thumbnail
        && image.scores.sharpness.is_some()
        && image.sharpness_version == sharpness::VERSION
        && image.exposure_version == exposure::VERSION
        && (!caps.faces || image.faces_version == faces::VERSION)
        && (!caps.clip || image.aesthetic_model.as_deref() == Some(aesthetic::MODEL_ID))
        && (!caps.v25 || image.aesthetic25_model.as_deref() == Some(aesthetic::V25_MODEL_ID))
}

/// Everything the current analysis would compute is already stored.
fn is_complete(image: &ImageRecord, caps: Capabilities, jpeg: bool) -> bool {
    scores_complete(image, caps)
        && image.metadata_version == metadata::VERSION
        && (!jpeg || image.scores.truncated.is_some())
}

/// What the index knows. For a photo whose marks live in a sidecar the sidecar has the last
/// word: another program may have changed it without touching the photo's stamp.
/// Its keywords go on the board too (`None`: not read yet).
fn put_known(path: &Path, record: &crate::db::FileRecord, board: &ScoreBoard) {
    let (mut rating, mut label) = (record.rating, record.label);
    let mut keywords = record.keywords.clone();
    // An online-only sidecar is not fetched for this: the index has the marks last written.
    if crate::sidecar::applies(path)
        && let Some(bytes) = crate::sidecar::read_local(path)
    {
        let side = metadata::read(&bytes);
        (rating, label) = (side.rating.value, side.label.known());
        keywords = Some(side.description.keywords);
    }
    if let Some(keywords) = keywords {
        board.set_keywords(path, keywords);
    }
    let known = Known {
        rating,
        label,
        taken_ms: record.image.taken_ms,
        camera: board.camera(record.image.camera.as_deref()),
        serial: board.serial(record.image.camera_serial.as_deref()),
        fingerprint: Some(record.fingerprint),
        scores: record.image.scores,
    };
    board.set(path, known);
}

pub struct Analyzer {
    shared: Arc<Shared>,
    workers: Vec<JoinHandle<()>>,
}

impl Analyzer {
    pub fn new(
        ctx: egui::Context,
        db: Arc<Db>,
        board: Arc<ScoreBoard>,
        thumbs: Arc<thumbs::Thumbs>,
        files: Arc<FileLocks>,
        cloud: Arc<Cloud>,
    ) -> Self {
        let models = paths::models_dir().ok();
        let present =
            |pack| ModelState::present(models.as_deref().is_some_and(|dir| installed(dir, pack)));
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                generation: 0,
                paths: Arc::new(Vec::new()),
                current: 0,
                done: HashSet::new(),
                in_flight: HashSet::new(),
                deferred: HashMap::new(),
                shutdown: false,
            }),
            wake: Condvar::new(),
            ctx,
            db,
            board,
            thumbs,
            files,
            cloud,
            last_navigation: Mutex::new(Instant::now() + START_PAUSE),
            clip: Mutex::new(Slot::NotLoaded),
            clip_state: Mutex::new(present(manifest::Pack::Clip)),
            v25: Mutex::new(Slot::NotLoaded),
            v25_state: Mutex::new(present(manifest::Pack::V25)),
            faces: Mutex::new(Slot::NotLoaded),
            faces_state: Mutex::new(ModelState::Available),
            embeddings: RwLock::default(),
            taste: RwLock::default(),
            taste_state: Mutex::new(TasteState {
                // Train once at start-up, after the first photo and its neighbours.
                dirty_since: Some(Instant::now() + TASTE_START - TASTE_DELAY),
                shutdown: false,
                status: TasteStatus {
                    examples: 0,
                    sources: Default::default(),
                    model: None,
                },
            }),
            taste_wake: Condvar::new(),
            removal: Mutex::new(None),
            download: Mutex::new(None),
        });
        let mut workers: Vec<JoinHandle<()>> = (0..WORKERS)
            .map(|i| {
                let shared = Arc::clone(&shared);
                std::thread::Builder::new()
                    .name(format!("cerno-analysis-{i}"))
                    .spawn(move || worker(&shared))
                    .unwrap_or_else(crate::process::no_thread)
            })
            .collect();
        let trainer_shared = Arc::clone(&shared);
        workers.push(
            std::thread::Builder::new()
                .name("cerno-taste".into())
                .spawn(move || taste_trainer(&trainer_shared))
                .unwrap_or_else(crate::process::no_thread),
        );
        Self { shared, workers }
    }

    pub fn set_library(&self, paths: Arc<Vec<PathBuf>>, current: usize) {
        let mut state = lock(&self.shared.state);
        state.generation += 1;
        state.paths = paths;
        state.current = current;
        state.done.clear();
        state.in_flight.clear();
        state.deferred.clear();
        drop(state);
        self.shared.wake.notify_all();
    }

    /// Fills the score board from the index for unchanged files, so a saved sort order or
    /// filter applies immediately when an analysed folder is reopened. `paths` lie below
    /// `dir`; `stamps[i]` is the folder listing's for `paths[i]` (`library::stamps_for`), a path
    /// without one is asked for its own. One range query reads the index rows of the whole
    /// folder (CER-71).
    pub fn preload(&self, dir: &Path, paths: &[PathBuf], stamps: &[Option<FileStamp>]) {
        let started = Instant::now();
        let records = match self.shared.db.records_under(dir) {
            Ok(records) => records,
            Err(err) => {
                log::warn!("preload: the index could not be read: {err:#}");
                return;
            }
        };
        let mut found = 0;
        for (i, path) in paths.iter().enumerate() {
            let Some(stamp) = stamps
                .get(i)
                .copied()
                .flatten()
                .or_else(|| FileStamp::of(path).ok())
            else {
                continue;
            };
            if let Some((stored, record)) = records.get(path.to_string_lossy().as_ref())
                && *stored == stamp
            {
                remember_embedding(&self.shared, path, record.image.embedding.as_deref());
                put_known(path, record, &self.shared.board);
                found += 1;
            }
        }
        log::info!(
            "preloaded {found} of {} files from the index in {} ms",
            paths.len(),
            started.elapsed().as_millis()
        );
    }

    /// `current` indexes the full folder list; also pauses the analysis for a moment.
    pub fn set_current(&self, current: usize) {
        self.pause();
        self.set_current_quietly(current);
    }

    /// The analysis rests for a moment: a photo show asks for it as long as it runs.
    pub fn pause(&self) {
        // Never earlier than the start-up pause.
        let mut last = lock(&self.shared.last_navigation);
        *last = (*last).max(Instant::now());
    }

    /// The same without the pause: the grid decodes no big photo that could compete, and its
    /// cursor moves fast – the analysis would hardly get on.
    pub fn set_current_quietly(&self, current: usize) {
        lock(&self.shared.state).current = current;
    }

    pub fn status(&self) -> Status {
        let state = lock(&self.shared.state);
        Status {
            done: state.done.len(),
            total: state.paths.len(),
            aesthetics: lock(&self.shared.clip_state).clone(),
            v25: lock(&self.shared.v25_state).clone(),
            faces: lock(&self.shared.faces_state).clone(),
            taste: lock(&self.shared.taste_state).status.clone(),
        }
    }

    /// Predicted stars from the personal taste model, 0..=5.
    pub fn personal(&self, path: &Path) -> Option<f32> {
        let embedding = self.embedding(path)?;
        let model = self
            .shared
            .taste
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .clone()?;
        model.predict(&embedding)
    }

    /// CLIP zero-shot attributes (see `attributes::NAMES`).
    pub fn attributes(&self, path: &Path) -> Option<[f32; 6]> {
        attributes::scores(&self.embedding(path)?)
    }

    /// The CLIP embedding of `path`, once the analysis or the index has it.
    pub fn embedding_of(&self, path: &Path) -> Option<Arc<[f32]>> {
        self.embedding(path)
    }

    /// How alike `path` looks to the photo `reference` belongs to: the cosine of their CLIP
    /// embeddings (1 = the same content). The embeddings are stored as the model gives them,
    /// not normalised.
    pub fn similarity(&self, path: &Path, reference: &[f32]) -> Option<f32> {
        cosine(&self.embedding(path)?, reference)
    }

    fn embedding(&self, path: &Path) -> Option<Arc<[f32]>> {
        self.shared
            .embeddings
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .get(path)
            .cloned()
    }

    /// A rating or deletion happened: retrain the taste model shortly.
    pub fn taste_changed(&self) {
        lock(&self.shared.taste_state).dirty_since = Some(Instant::now());
        self.shared.taste_wake.notify_all();
    }

    /// The file's pixels changed. Drop this path from the "already done" set so it is
    /// analysed again, and ignore an analysis that is still running on the old bytes.
    pub fn revisit(&self, path: &Path) {
        self.shared
            .embeddings
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .remove(path);
        let mut state = lock(&self.shared.state);
        state.generation += 1;
        state.in_flight.clear();
        if let Some(index) = state.paths.iter().position(|p| p == path) {
            state.done.remove(&index);
        }
        drop(state);
        self.shared.wake.notify_all();
    }

    /// Downloads the CLIP model in the background, then re-runs the analysis to add the
    /// scores.
    /// Clears taste feedback in the index; star ratings in the files stay.
    pub fn reset_taste_learning(&self) {
        if let Err(err) = self.shared.db.reset_taste_learning() {
            log::warn!("taste reset: {err:#}");
            return;
        }
        self.taste_changed();
    }
}

impl Drop for Analyzer {
    fn drop(&mut self) {
        let started = Instant::now();
        lock(&self.shared.state).shutdown = true;
        lock(&self.shared.taste_state).shutdown = true;
        self.shared.wake.notify_all();
        self.shared.taste_wake.notify_all();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
        // Only dropped when Cerno ends, and the window stays on screen until it is: releasing
        // the DirectML sessions took ~0.25 s and ONNX Runtime's teardown after them ~0.15 s
        // more (measured 2026-10-13). The process end frees them anyway.
        std::mem::forget(std::mem::replace(
            &mut *lock(&self.shared.clip),
            Slot::NotLoaded,
        ));
        std::mem::forget(std::mem::replace(
            &mut *lock(&self.shared.v25),
            Slot::NotLoaded,
        ));
        log::info!(
            "exit: analysis stopped after {} ms",
            started.elapsed().as_millis()
        );
    }
}

/// Cosine of two vectors; `None` when their lengths differ or one is zero.
fn cosine(a: &[f32], b: &[f32]) -> Option<f32> {
    if a.len() != b.len() {
        return None;
    }
    let (mut dot, mut aa, mut bb) = (0.0f32, 0.0f32, 0.0f32);
    for (x, y) in a.iter().zip(b) {
        dot += x * y;
        aa += x * x;
        bb += y * y;
    }
    let norms = (aa * bb).sqrt();
    (norms > f32::EPSILON).then_some(dot / norms)
}

fn remember_embedding(shared: &Shared, path: &Path, embedding: Option<&[f32]>) {
    if let Some(embedding) = embedding {
        shared
            .embeddings
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .insert(path.to_path_buf(), Arc::from(embedding));
    }
}

fn worker(shared: &Shared) {
    loop {
        let job = {
            let mut state = lock(&shared.state);
            loop {
                if state.shutdown {
                    return;
                }
                let now = Instant::now();
                if let Some(job) = next_job(&mut state, now) {
                    break job;
                }
                // Only put-back photos left: wake up when the first of them is due.
                let due = state.deferred.values().map(|(at, _)| *at).min();
                state = match due {
                    Some(at) => {
                        shared
                            .wake
                            .wait_timeout(state, at.saturating_duration_since(now))
                            .unwrap_or_else(|p| p.into_inner())
                            .0
                    }
                    None => shared.wake.wait(state).unwrap_or_else(|p| p.into_inner()),
                };
            }
        };

        // Let the display decode first while the user is browsing.
        loop {
            if stopping(shared) {
                return;
            }
            let since = lock(&shared.last_navigation).elapsed();
            if since >= NAVIGATION_PAUSE {
                break;
            }
            std::thread::sleep((NAVIGATION_PAUSE - since).min(STOP_CHECK));
        }

        let outcome = decode::catch_panic(|| analyze(shared, &job.path)).unwrap_or_else(|err| {
            log::warn!("analysis of {}: {err:#}", job.path.display());
            Outcome::Done
        });

        let mut state = lock(&shared.state);
        if state.generation == job.generation {
            state.in_flight.remove(&job.index);
            finish(&mut state, job.index, outcome, Instant::now());
        }
        drop(state);
        // At most every 100 ms: an analysed folder's fast pass finishes hundreds of photos a
        // second, and each frame re-reads the board.
        shared.ctx.request_repaint_after(RESULT_REPAINT);
    }
}

/// Cerno is ending: a job stops between its steps. What it stored so far stays – the next
/// start computes only what is missing.
fn stopping(shared: &Shared) -> bool {
    lock(&shared.state).shutdown
}

fn stopping_taste(shared: &Shared) -> bool {
    lock(&shared.taste_state).shutdown
}

/// Marks the job done, or puts it back for a later try (a bounded number of times).
fn finish(state: &mut State, index: usize, outcome: Outcome, now: Instant) {
    let tries = state.deferred.remove(&index).map_or(0, |(_, tries)| tries);
    if outcome == Outcome::Retry && tries < MAX_RETRIES {
        state.deferred.insert(index, (now + RETRY_DELAY, tries + 1));
    } else {
        state.done.insert(index);
    }
}

fn next_job(state: &mut State, now: Instant) -> Option<Job> {
    let len = state.paths.len();
    for distance in 0..len {
        for index in [
            state.current.checked_add(distance),
            state.current.checked_sub(distance),
        ]
        .into_iter()
        .flatten()
        .filter(|&i| i < len)
        {
            let waiting = state.deferred.get(&index).is_some_and(|(at, _)| *at > now);
            if state.done.contains(&index) || waiting || !state.in_flight.insert(index) {
                continue;
            }
            return Some(Job {
                generation: state.generation,
                index,
                path: state.paths[index].clone(),
            });
        }
    }
    None
}

fn analyze(shared: &Shared, path: &Path) -> Result<Outcome> {
    // A mark on its way would make the rating read below stale; take the photo up later.
    let files = &*shared.files;
    if files.busy(path) {
        return Ok(Outcome::Retry);
    }
    // Nothing to measure in a video; its marks (sidecar) still go on the board, for the
    // filters, the filmstrip and "Delete rejected photos". No index row.
    if library::format_of(path) == Some(library::Format::Video) {
        // An online-only sidecar would be fetched: left for when the video is opened.
        let Some(meta) = metadata::read_sidecar_local(path) else {
            return Ok(Outcome::Done);
        };
        shared.board.set(
            path,
            Known {
                rating: meta.rating.value,
                label: meta.label.known(),
                ..Known::default()
            },
        );
        shared.board.set_keywords(path, meta.description.keywords);
        return Ok(Outcome::Done);
    }
    let generation = files.generation(path);
    // Written meanwhile (the stamp can stay the same: same size, dates put back)?
    let changed = || files.busy(path) || files.generation(path) != generation;
    let stamp = FileStamp::of(path)?;
    let key = path.to_string_lossy();
    let jpeg = library::format_of(path) == Some(library::Format::Jpeg);
    let caps = Capabilities {
        clip: lock(&shared.clip_state).usable(),
        v25: lock(&shared.v25_state).usable(),
        faces: lock(&shared.faces_state).usable(),
    };

    // Online only: reading would fetch it (CER-83). What the index knows still shows; the
    // UI calls `revisit` once the photo was opened and is local.
    let online_only = shared.cloud.contains(path);

    // Fast path: nothing to compute.
    if let Some(record) = shared.db.lookup(&key, stamp)? {
        remember_embedding(shared, path, record.image.embedding.as_deref());
        // Keywords not read yet: an index row from before `metadata::VERSION` 4, or a copy
        // whose pixels another file's re-read already brought up to date (`files` is per path,
        // `metadata_version` per fingerprint).
        if is_complete(&record.image, caps, jpeg) && record.keywords.is_some() {
            put_known(path, &record, &shared.board);
            return Ok(Outcome::Done);
        }
        if online_only {
            put_known(path, &record, &shared.board);
            return Ok(Outcome::Done);
        }
        // Scores are done; only the capture time (and a fresh read of rating/label) or a
        // JPEG's end check is missing: the file is read, not decoded.
        if scores_complete(&record.image, caps) {
            let bytes = files.read(path)?;
            let meta = metadata::read_for(path, &bytes);
            let truncated = jpeg.then(|| !jpeg_info::is_complete(&bytes));
            drop(bytes);
            if changed() {
                return Ok(Outcome::Retry);
            }
            shared.db.put_file(
                &key,
                stamp,
                record.fingerprint,
                meta.rating.value,
                meta.label.known(),
            )?;
            shared.db.put_keywords(&key, &meta.description.keywords)?;
            shared.db.put_metadata(
                &key,
                record.fingerprint,
                meta.camera.taken_ms,
                meta.camera.model.as_deref(),
                meta.camera.serial.as_deref(),
                metadata::VERSION,
            )?;
            let mut scores = record.image.scores;
            if let Some(truncated) = truncated {
                shared
                    .db
                    .put_truncated(&key, record.fingerprint, truncated)?;
            }
            scores.truncated = truncated;
            shared.board.set(
                path,
                Known {
                    rating: meta.rating.value,
                    label: meta.label.known(),
                    taken_ms: meta.camera.taken_ms,
                    camera: shared.board.camera(meta.camera.model.as_deref()),
                    serial: shared.board.serial(meta.camera.serial.as_deref()),
                    fingerprint: Some(record.fingerprint),
                    scores,
                },
            );
            shared.board.set_keywords(path, meta.description.keywords);
            // A write that slipped in between is repaired by the next try.
            return Ok(if changed() {
                Outcome::Retry
            } else {
                Outcome::Done
            });
        }
    }

    let mut timings = Vec::new();
    let mut stage = Instant::now();
    let mut lap = |name: &'static str, timings: &mut Vec<(&'static str, u128)>| {
        timings.push((name, stage.elapsed().as_millis()));
        stage = Instant::now();
    };

    if online_only {
        return Ok(Outcome::Done);
    }
    if stopping(shared) {
        return Ok(Outcome::Retry);
    }
    let format = library::format_of(path).context("unsupported file type")?;
    let bytes = files.read(path)?;
    let meta = metadata::read_for(path, &bytes);
    let truncated = jpeg.then(|| !jpeg_info::is_complete(&bytes));
    let image = match decode::decode_for_display(
        &bytes,
        format,
        meta.orientation,
        [ANALYSIS_SIZE, ANALYSIS_SIZE],
    ) {
        Ok(image) => image,
        Err(err) => {
            // No pixels, no fingerprint – so no index row to keep them in –, but the keywords
            // were read: the keyword filter and its card count the photo instead of calling it
            // not read yet for the whole session.
            if !changed() {
                shared.board.set_keywords(path, meta.description.keywords);
            }
            return Err(err);
        }
    };
    drop(bytes);
    let (rgb, w, h) = (&image.rgb, image.width, image.height);
    lap("decode", &mut timings);

    let (tw, th, thumb) = thumbs::downscale(rgb, w, h)?;
    let fingerprint = fingerprint(&thumb, image.original_size);
    let mut record = shared.db.image(fingerprint)?;
    // A mark, straighten or crop rewrote the file while this ran on the old bytes.
    if changed() || FileStamp::of(path).ok() != Some(stamp) {
        log::debug!(
            "file changed during analysis, again later: {}",
            path.display()
        );
        return Ok(Outcome::Retry);
    }
    shared.db.put_file(
        &key,
        stamp,
        fingerprint,
        meta.rating.value,
        meta.label.known(),
    )?;
    shared.db.put_keywords(&key, &meta.description.keywords)?;
    if !record.has_thumbnail {
        shared
            .db
            .put_thumbnail(fingerprint, &thumbs::encode_jpeg(tw, th, &thumb)?)?;
    }
    if !shared.thumbs.contains(path) {
        shared.thumbs.insert(path, tw, th, &thumb);
    }
    // Always: `put_file` just wrote the file's row anew, and the end is the file's (CER-92).
    if let Some(truncated) = truncated {
        shared.db.put_truncated(&key, fingerprint, truncated)?;
    }
    // Not the fingerprint's: a JPEG of the same pixels says nothing about this file.
    record.scores.truncated = truncated;

    if record.scores.sharpness.is_none() || record.sharpness_version != sharpness::VERSION {
        let value = sharpness::measure(rgb, w, h);
        shared
            .db
            .put_sharpness(fingerprint, value, sharpness::VERSION)?;
        record.scores.sharpness = Some(value);
        lap("sharpness", &mut timings);
    }
    if record.exposure_version != exposure::VERSION {
        let (highlights, shadows) = exposure::measure(rgb);
        shared
            .db
            .put_exposure(fingerprint, highlights, shadows, exposure::VERSION)?;
        record.scores.highlights = Some(highlights);
        record.scores.shadows = Some(shadows);
    }
    if stopping(shared) {
        return Ok(Outcome::Retry);
    }
    if caps.faces
        && record.faces_version != faces::VERSION
        && let Some(found) = run_model(
            &shared.faces,
            &shared.faces_state,
            &shared.ctx,
            FaceDetector::load,
            |_| "CPU",
            |detector| detector.detect(rgb, w, h),
        )
    {
        let eyes = faces::eye_sharpness(rgb, w, h, &found);
        let count = found.len().min(255) as u8;
        shared
            .db
            .put_faces(fingerprint, eyes, count, faces::VERSION)?;
        // Where each face is, for the faces grid (photos analysed before 1.7 get theirs
        // when it shows them).
        shared
            .db
            .put_face_rows(fingerprint, &faces::rows(&found, rgb, w, h))?;
        record.scores.eyes = eyes;
        record.scores.faces = Some(count);
        lap("faces", &mut timings);
    }
    if stopping(shared) {
        return Ok(Outcome::Retry);
    }
    if caps.clip
        && record.aesthetic_model.as_deref() != Some(aesthetic::MODEL_ID)
        && let Some((value, embedding)) = run_model(
            &shared.clip,
            &shared.clip_state,
            &shared.ctx,
            || AestheticModel::load(&clip_path().context("no data directory")?),
            |m| m.backend,
            |model| model.score(rgb, w, h),
        )
    {
        shared
            .db
            .put_aesthetic(fingerprint, value, aesthetic::MODEL_ID, &embedding)?;
        record.scores.aesthetic = Some(value);
        record.embedding = Some(embedding);
        lap("clip", &mut timings);
    }
    remember_embedding(shared, path, record.embedding.as_deref());
    if stopping(shared) {
        return Ok(Outcome::Retry);
    }
    if caps.v25
        && record.aesthetic25_model.as_deref() != Some(aesthetic::V25_MODEL_ID)
        && let Some(value) = run_model(
            &shared.v25,
            &shared.v25_state,
            &shared.ctx,
            || V25Model::load(&paths::models_dir()?),
            |m| m.backend,
            |model| model.score(rgb, w, h),
        )
    {
        shared
            .db
            .put_aesthetic25(fingerprint, value, aesthetic::V25_MODEL_ID)?;
        record.scores.aesthetic25 = Some(value);
        lap("v2.5", &mut timings);
    }
    shared.db.put_metadata(
        &key,
        fingerprint,
        meta.camera.taken_ms,
        meta.camera.model.as_deref(),
        meta.camera.serial.as_deref(),
        metadata::VERSION,
    )?;
    log::debug!("analysed {}: {timings:?} ms", path.display());

    shared.board.set(
        path,
        Known {
            rating: meta.rating.value,
            label: meta.label.known(),
            taken_ms: meta.camera.taken_ms,
            camera: shared.board.camera(meta.camera.model.as_deref()),
            serial: shared.board.serial(meta.camera.serial.as_deref()),
            fingerprint: Some(fingerprint),
            scores: record.scores,
        },
    );
    shared.board.set_keywords(path, meta.description.keywords);
    // A write that slipped in after the check above: the next try stores its rating.
    Ok(if changed() {
        Outcome::Retry
    } else {
        Outcome::Done
    })
}

/// Retrains the taste model a little after ratings or deletions change.
fn taste_trainer(shared: &Shared) {
    loop {
        {
            let mut state = lock(&shared.taste_state);
            loop {
                if state.shutdown {
                    return;
                }
                // `elapsed` read once: read twice, the delay could run out in between and the
                // subtraction would panic, ending this thread for the session.
                match state.dirty_since.map(|since| {
                    TASTE_DELAY
                        .checked_sub(since.elapsed())
                        .filter(|wait| !wait.is_zero())
                }) {
                    Some(None) => break,
                    Some(Some(wait)) => {
                        state = shared
                            .taste_wake
                            .wait_timeout(state, wait)
                            .unwrap_or_else(|p| p.into_inner())
                            .0;
                    }
                    None => {
                        state = shared
                            .taste_wake
                            .wait(state)
                            .unwrap_or_else(|p| p.into_inner());
                    }
                }
            }
            state.dirty_since = None;
        }

        let started = Instant::now();
        let (examples, sources) = match shared.db.taste_examples() {
            Ok(found) => found,
            Err(err) => {
                log::warn!("taste examples: {err:#}");
                continue;
            }
        };
        let model = TasteModel::train(&examples, &|| stopping_taste(shared)).map(Arc::new);
        if stopping_taste(shared) {
            return;
        }
        match &model {
            Some(m) => log::info!(
                "taste model: {} examples, error {:.2} stars, {} ms",
                m.examples,
                m.error,
                started.elapsed().as_millis()
            ),
            None => log::info!("taste model: {} examples – not enough yet", examples.len()),
        }
        lock(&shared.taste_state).status = TasteStatus {
            examples: examples.len(),
            sources,
            model: model.as_ref().map(|m| (m.examples, m.error)),
        };
        *shared.taste.write().unwrap_or_else(|p| p.into_inner()) = model;
        shared.board.bump();
        shared.ctx.request_repaint();
    }
}

/// FNV-1a over the thumbnail pixels and the full size: survives metadata edits and renames,
/// changes when the pixels do. (Not `DefaultHasher`: its algorithm may change between Rust
/// versions.) A decoder or resizer upgrade changes fingerprints too – that only means a
/// re-analysis, no data loss.
pub fn fingerprint(thumb_rgb: &[u8], original_size: [u32; 2]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let size = original_size.map(u32::to_le_bytes);
    for byte in size.iter().flatten().chain(thumb_rgb) {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cosine_ignores_length_and_needs_matching_vectors() {
        let a = [1.0, 2.0, 2.0];
        assert!((cosine(&a, &[2.0, 4.0, 4.0]).unwrap() - 1.0).abs() < 1e-6);
        assert!((cosine(&a, &[-1.0, -2.0, -2.0]).unwrap() + 1.0).abs() < 1e-6);
        assert!(cosine(&[1.0, 0.0], &[0.0, 1.0]).unwrap().abs() < 1e-6);
        assert_eq!(cosine(&a, &[1.0, 2.0]), None);
        assert_eq!(cosine(&a, &[0.0; 3]), None);
    }

    #[test]
    fn fingerprint_depends_on_pixels_and_size() {
        let a = fingerprint(&[1, 2, 3], [100, 50]);
        assert_eq!(a, fingerprint(&[1, 2, 3], [100, 50]));
        assert_ne!(a, fingerprint(&[1, 2, 4], [100, 50]));
        assert_ne!(a, fingerprint(&[1, 2, 3], [50, 100]));
    }

    #[test]
    fn jobs_start_at_the_current_image_and_spread_out() {
        let mut state = State {
            generation: 0,
            paths: Arc::new((0..6).map(|i| PathBuf::from(format!("{i}.jpg"))).collect()),
            current: 2,
            done: HashSet::from([1]),
            in_flight: HashSet::new(),
            deferred: HashMap::new(),
            shutdown: false,
        };
        let now = Instant::now();
        let order: Vec<usize> =
            std::iter::from_fn(|| next_job(&mut state, now).map(|j| j.index)).collect();
        assert_eq!(order, [2, 3, 4, 0, 5]);
    }

    #[test]
    fn a_photo_being_written_comes_back_later_a_few_times() {
        let mut state = State {
            generation: 0,
            paths: Arc::new(vec![PathBuf::from("a.jpg"), PathBuf::from("b.jpg")]),
            current: 0,
            done: HashSet::new(),
            in_flight: HashSet::new(),
            deferred: HashMap::new(),
            shutdown: false,
        };
        let t0 = Instant::now();
        let job = next_job(&mut state, t0).unwrap();
        assert_eq!(job.index, 0);
        state.in_flight.remove(&0);
        finish(&mut state, 0, Outcome::Retry, t0);
        assert!(!state.done.contains(&0));
        // Not yet due: the neighbour goes first, then nothing until the delay has passed.
        assert_eq!(next_job(&mut state, t0).map(|j| j.index), Some(1));
        assert!(next_job(&mut state, t0).is_none());
        let again = next_job(&mut state, t0 + RETRY_DELAY).unwrap();
        assert_eq!(again.index, 0);
        state.in_flight.remove(&0);
        // A file that keeps changing is given up on after `MAX_RETRIES`.
        let mut at = t0;
        for _ in 1..MAX_RETRIES {
            finish(&mut state, 0, Outcome::Retry, at);
            at += RETRY_DELAY;
        }
        assert!(!state.done.contains(&0));
        finish(&mut state, 0, Outcome::Retry, at);
        assert!(state.done.contains(&0));
        assert!(state.deferred.is_empty());
    }

    /// The analysis' shared state without its threads: an index in memory, no models.
    fn shared_without_threads() -> Shared {
        let ctx = egui::Context::default();
        let db = Arc::new(Db::open_in_memory().expect("an index in memory"));
        Shared {
            state: Mutex::new(State {
                generation: 0,
                paths: Arc::new(Vec::new()),
                current: 0,
                done: HashSet::new(),
                in_flight: HashSet::new(),
                deferred: HashMap::new(),
                shutdown: false,
            }),
            wake: Condvar::new(),
            ctx: ctx.clone(),
            thumbs: Arc::new(thumbs::Thumbs::new(ctx, Arc::clone(&db))),
            db,
            board: Arc::new(ScoreBoard::default()),
            files: Arc::new(FileLocks::default()),
            cloud: Arc::default(),
            last_navigation: Mutex::new(Instant::now()),
            clip: Mutex::new(Slot::NotLoaded),
            clip_state: Mutex::new(ModelState::Missing),
            v25: Mutex::new(Slot::NotLoaded),
            v25_state: Mutex::new(ModelState::Missing),
            faces: Mutex::new(Slot::NotLoaded),
            faces_state: Mutex::new(ModelState::Missing),
            embeddings: RwLock::default(),
            taste: RwLock::default(),
            taste_state: Mutex::new(TasteState {
                dirty_since: None,
                shutdown: false,
                status: TasteStatus {
                    examples: 0,
                    sources: Default::default(),
                    model: None,
                },
            }),
            taste_wake: Condvar::new(),
            removal: Mutex::new(None),
            download: Mutex::new(None),
        }
    }

    /// A photo whose pixels can't be decoded still brings its keywords to the board – the
    /// keyword filter and its card would otherwise call it "not read yet" all session. No
    /// index row: without pixels there is no fingerprint.
    #[test]
    fn a_photo_that_does_not_decode_still_brings_its_keywords() {
        let xmp = "<x:xmpmeta><rdf:Description><dc:subject><rdf:Bag>\
                   <rdf:li>Familie</rdf:li></rdf:Bag></dc:subject></rdf:Description></x:xmpmeta>";
        let mut payload = b"http://ns.adobe.com/xap/1.0/\0".to_vec();
        payload.extend_from_slice(xmp.as_bytes());
        let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE1];
        bytes.extend_from_slice(&u16::try_from(payload.len() + 2).unwrap().to_be_bytes());
        bytes.extend_from_slice(&payload);
        // No frame header, no scan: nothing to decode.
        bytes.extend_from_slice(b"not an image at all");
        let dir = std::env::temp_dir().join(format!("cerno-analysis-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("broken.jpg");
        std::fs::write(&path, &bytes).unwrap();

        let shared = shared_without_threads();
        let result = analyze(&shared, &path);
        std::fs::remove_dir_all(&dir).ok();
        assert!(result.is_err(), "the decode fails");
        assert_eq!(
            shared.board.keywords(&path).as_deref(),
            Some(&["Familie".to_owned()][..])
        );
    }

    /// `tests/fixtures/tiny.jpg` with an EXIF capture time: the same pixels, another file.
    fn tiny_taken_at(path: &Path, time: &str) {
        use exif::experimental::Writer;
        use exif::{Field, In, Tag, Value};
        let field = Field {
            tag: Tag::DateTimeOriginal,
            ifd_num: In::PRIMARY,
            value: Value::Ascii(vec![time.as_bytes().to_vec()]),
        };
        let mut writer = Writer::new();
        writer.push_field(&field);
        let mut tiff = std::io::Cursor::new(Vec::new());
        writer.write(&mut tiff, false).unwrap();
        let mut segment = b"Exif\0\0".to_vec();
        segment.extend_from_slice(tiff.get_ref());
        let jpeg = std::fs::read("tests/fixtures/tiny.jpg").unwrap();
        let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE1];
        bytes.extend_from_slice(&u16::try_from(segment.len() + 2).unwrap().to_be_bytes());
        bytes.extend_from_slice(&segment);
        bytes.extend_from_slice(&jpeg[2..]);
        std::fs::write(path, bytes).unwrap();
    }

    /// Two copies with the same pixels – one fingerprint – and another capture time each keep
    /// their own through the whole analysis, on the board and in the index, in either order;
    /// the board's value is the file's, not the first copy's (CER-92).
    #[test]
    fn copies_with_the_same_pixels_keep_their_own_capture_time() {
        for order in [[0, 1], [1, 0]] {
            let dir = std::env::temp_dir().join(format!(
                "cerno-analysis-copies-{}-{}",
                std::process::id(),
                order[0]
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let paths = [dir.join("a.jpg"), dir.join("b.jpg")];
            tiny_taken_at(&paths[0], "2026:08:23 19:15:46");
            tiny_taken_at(&paths[1], "2026:08:23 21:15:46");

            let shared = shared_without_threads();
            for &i in &order {
                assert_eq!(analyze(&shared, &paths[i]).unwrap(), Outcome::Done);
            }
            let taken = |path: &Path| shared.board.get(path).and_then(|known| known.taken_ms);
            let (a, b) = (taken(&paths[0]), taken(&paths[1]));
            assert!(a.is_some(), "{order:?}");
            assert_eq!(
                b.zip(a).map(|(b, a)| b - a),
                Some(2 * 3_600_000),
                "{order:?}"
            );
            let row = |path: &Path| {
                shared
                    .db
                    .lookup(&path.to_string_lossy(), FileStamp::of(path).unwrap())
                    .unwrap()
                    .unwrap()
            };
            assert_eq!(row(&paths[0]).fingerprint, row(&paths[1]).fingerprint);
            assert_eq!(row(&paths[0]).image.taken_ms, a, "{order:?}");
            assert_eq!(row(&paths[1]).image.taken_ms, b, "{order:?}");
            std::fs::remove_dir_all(&dir).ok();
        }
    }

    /// CER-83: an online-only photo is not read – no index row, nothing on the board – while
    /// the same photo on the disk is analysed; once its flag went (`revisit`), it is.
    #[test]
    fn online_only_photos_are_not_analysed() {
        let dir = std::env::temp_dir().join(format!("cerno-analysis-cloud-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (local, online) = (dir.join("a.jpg"), dir.join("b.jpg"));
        // The index keys files by path: the same pixels in both are no matter.
        std::fs::copy("tests/fixtures/tiny.jpg", &local).unwrap();
        std::fs::copy("tests/fixtures/tiny.jpg", &online).unwrap();

        let shared = shared_without_threads();
        shared.cloud.replace(HashSet::from([online.clone()]));
        let row = |path: &Path| {
            shared
                .db
                .lookup(&path.to_string_lossy(), FileStamp::of(path).unwrap())
                .unwrap()
        };
        assert_eq!(analyze(&shared, &local).unwrap(), Outcome::Done);
        assert_eq!(analyze(&shared, &online).unwrap(), Outcome::Done);
        assert!(row(&local).is_some(), "analysed");
        assert!(row(&online).is_none(), "not read");
        assert!(shared.board.get(&online).is_none());

        // Local now: the flag went, the next visit reads it.
        assert!(shared.cloud.recheck(&online));
        analyze(&shared, &online).unwrap();
        assert!(row(&online).is_some());
        std::fs::remove_dir_all(&dir).ok();
    }

    fn complete_record() -> ImageRecord {
        ImageRecord {
            scores: Scores {
                sharpness: Some(1.0),
                ..Scores::default()
            },
            sharpness_version: sharpness::VERSION,
            aesthetic_model: Some(aesthetic::MODEL_ID.into()),
            aesthetic25_model: Some(aesthetic::V25_MODEL_ID.into()),
            exposure_version: exposure::VERSION,
            faces_version: faces::VERSION,
            has_thumbnail: true,
            embedding: None,
            metadata_version: metadata::VERSION,
            ..ImageRecord::default()
        }
    }

    #[test]
    fn completeness_checks_every_module() {
        let all = Capabilities {
            clip: true,
            v25: true,
            faces: true,
        };
        assert!(is_complete(&complete_record(), all, false));
        let missing: [fn(&mut ImageRecord); 8] = [
            |r| r.has_thumbnail = false,
            |r| r.scores.sharpness = None,
            |r| r.sharpness_version = 0,
            |r| r.exposure_version = 0,
            |r| r.faces_version = 0,
            |r| r.aesthetic_model = None,
            |r| r.aesthetic25_model = Some("old".into()),
            |r| r.metadata_version = 0,
        ];
        for (i, strip) in missing.iter().enumerate() {
            let mut record = complete_record();
            strip(&mut record);
            assert!(!is_complete(&record, all, false), "case {i}");
        }
        // Models that can't run are not required – the face detector included.
        let mut record = complete_record();
        record.aesthetic_model = None;
        record.aesthetic25_model = None;
        record.faces_version = 0;
        assert!(is_complete(&record, Capabilities::default(), false));
        // A JPEG's end is checked once; other formats have none to check.
        let mut record = complete_record();
        assert!(!is_complete(&record, all, true));
        record.scores.truncated = Some(false);
        assert!(is_complete(&record, all, true));
    }
}
