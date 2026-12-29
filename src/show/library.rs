//! The music folder: its pieces, and their bars found on a thread – the ticked ones first.
//! Kept in memory for the session.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use eframe::egui;

use super::beats::{Brake, SAMPLE_RATE, Tracker};
use super::music::{self, Piece};
use crate::playback;
use crate::sync::lock;

/// What is known of a piece.
#[derive(Debug, Clone, Default)]
pub enum Known {
    /// Not looked at yet, or being listened to.
    #[default]
    Waiting,
    Ready(Arc<Piece>),
    /// It can't be opened (copy-protected, damaged); the reason is in the log.
    Failed,
}

#[derive(Default)]
struct State {
    pieces: HashMap<PathBuf, Known>,
    /// What to listen to, the most urgent first.
    queue: Vec<PathBuf>,
    /// The piece being listened to.
    working: Option<PathBuf>,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    stop: AtomicBool,
    /// Breaks off the model's run, once it is loaded.
    brake: Mutex<Option<Brake>>,
    ctx: egui::Context,
}

/// Its thread ends with it.
pub struct Library {
    shared: Arc<Shared>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl Library {
    pub fn new(ctx: &egui::Context) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::default(),
            wake: Condvar::new(),
            stop: AtomicBool::new(false),
            brake: Mutex::default(),
            ctx: ctx.clone(),
        });
        let worker = Arc::clone(&shared);
        let spawned = std::thread::Builder::new()
            .name("cerno-music".into())
            .spawn(move || work(&worker));
        let worker = spawned
            .inspect_err(|err| log::error!("photo show: {err}"))
            .ok();
        Self { shared, worker }
    }

    /// What is known of each of `paths`.
    pub fn known(&self, paths: &[PathBuf]) -> Vec<Known> {
        let state = lock(&self.shared.state);
        paths
            .iter()
            .map(|path| state.pieces.get(path).cloned().unwrap_or_default())
            .collect()
    }

    /// Listens to these next, in this order; what it was asked before and has not begun is
    /// forgotten.
    pub fn listen(&self, paths: impl Iterator<Item = PathBuf>) {
        let mut state = lock(&self.shared.state);
        let queue: Vec<PathBuf> = paths
            .filter(|path| !state.pieces.contains_key(path) && state.working.as_ref() != Some(path))
            .collect();
        if queue != state.queue {
            state.queue = queue;
            self.shared.wake.notify_all();
        }
    }

    /// A piece as known, for tests.
    #[cfg(test)]
    pub fn put(&self, path: &Path, piece: Piece) {
        lock(&self.shared.state)
            .pieces
            .insert(path.to_owned(), Known::Ready(Arc::new(piece)));
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        let started = std::time::Instant::now();
        {
            // Under the lock the thread waits with, or it could miss the call.
            let _state = lock(&self.shared.state);
            self.shared.stop.store(true, Ordering::Release);
        }
        self.shared.wake.notify_all();
        if let Some(brake) = &*lock(&self.shared.brake) {
            brake.pull();
        }
        // Waited for: ONNX Runtime must not be taken down under a running model.
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        log::info!(
            "exit: music stopped after {} ms",
            started.elapsed().as_millis()
        );
    }
}

fn work(shared: &Shared) {
    let mut tracker = None;
    loop {
        let path = {
            let mut state = lock(&shared.state);
            loop {
                if shared.stop.load(Ordering::Acquire) {
                    return;
                }
                if !state.queue.is_empty() {
                    let path = state.queue.remove(0);
                    state.working = Some(path.clone());
                    break path;
                }
                state = shared
                    .wake
                    .wait(state)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        let known = match listen(&path, &mut tracker, shared) {
            Ok(Some(piece)) => Known::Ready(Arc::new(piece)),
            Ok(None) => return,
            Err(_) if shared.stop.load(Ordering::Acquire) => return,
            Err(err) => {
                log::warn!("photo show: {}: {err}", path.display());
                Known::Failed
            }
        };
        let mut state = lock(&shared.state);
        state.pieces.insert(path, known);
        state.working = None;
        drop(state);
        shared.ctx.request_repaint();
    }
}

/// `None`: told to stop.
fn listen(
    path: &Path,
    tracker: &mut Option<Tracker>,
    shared: &Shared,
) -> Result<Option<Piece>, String> {
    let stop = || shared.stop.load(Ordering::Acquire);
    let started = std::time::Instant::now();
    let samples = playback::samples(path, SAMPLE_RATE, &|| !stop())?;
    if stop() {
        return Ok(None);
    }
    let read = started.elapsed();
    let tracker = match tracker {
        Some(tracker) => tracker,
        empty => {
            let loaded = Tracker::load().map_err(|err| format!("{err:#}"))?;
            *lock(&shared.brake) = Some(loaded.brake());
            empty.insert(loaded)
        }
    };
    let Some(beats) = tracker
        .track(&samples, stop)
        .map_err(|err| format!("{err:#}"))?
    else {
        return Ok(None);
    };
    let piece = Piece::of(&samples, &beats);
    log::info!(
        "photo show: {}: {:.0} s, {} bars, {:?} bpm – read in {} ms, heard in {} ms",
        path.display(),
        piece.seconds,
        piece.bars.len(),
        piece.bpm.map(f64::round),
        read.as_millis(),
        (started.elapsed() - read).as_millis()
    );
    Ok(Some(piece))
}

/// The pieces of a folder, or why it can't be read.
pub fn pieces_in(dir: &Path) -> Result<Vec<PathBuf>, String> {
    music::list(dir).map_err(|err| err.to_string())
}
