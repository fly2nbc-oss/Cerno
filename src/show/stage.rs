//! The show's pictures, decoded ahead: those of the slots around the moment shown, on threads
//! of their own, at the stage's size. Everything further away is let go.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use eframe::egui::{self, TextureHandle, TextureOptions, vec2};

use super::draw::Picture;
use super::plan::Plan;
use crate::db::Db;
use crate::filelock::FileLocks;
use crate::library::{self, Format};
use crate::sync::lock;
use crate::{decode, metadata, overlay, playback, video};

/// Slots kept ready after the one shown, and kept after they were.
const AHEAD: usize = 6;
const BEHIND: usize = 3;
const WORKERS: usize = 3;
/// A video is looked through for its best part this long at most: the part is chosen from what
/// was seen until then. One of an hour takes minutes, and its place in the show comes before.
const LOOK: Duration = Duration::from_secs(6);

/// One photo or video of the show.
#[derive(Debug, Clone)]
pub struct Source {
    pub path: PathBuf,
    /// Its faces are in the index under it.
    pub fingerprint: Option<u64>,
}

pub struct Loaded {
    pub texture: TextureHandle,
    pub picture: Picture,
}

#[derive(Default)]
struct State {
    ready: HashMap<usize, Arc<Loaded>>,
    failed: HashSet<usize>,
    working: HashSet<usize>,
    /// The most urgent first.
    wanted: Vec<usize>,
    target: [u32; 2],
    /// Raised with the size: what is decoded for the old one still shows meanwhile.
    stale: HashSet<usize>,
    /// How the videos looked through move, for their best parts.
    movement: HashMap<usize, Vec<playback::Movement>>,
    stop: bool,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    sources: Vec<Source>,
    files: Arc<FileLocks>,
    db: Arc<Db>,
    ctx: egui::Context,
}

pub struct Stage {
    shared: Arc<Shared>,
}

impl Stage {
    pub fn new(
        ctx: &egui::Context,
        files: Arc<FileLocks>,
        db: Arc<Db>,
        sources: Vec<Source>,
        movement: bool,
    ) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::default(),
            wake: Condvar::new(),
            sources,
            files,
            db,
            ctx: ctx.clone(),
        });
        let start = |name: String, run: fn(&Shared)| {
            let worker = Arc::clone(&shared);
            let spawned = std::thread::Builder::new()
                .name(name)
                .spawn(move || run(&worker));
            if let Err(err) = spawned {
                log::error!("photo show: {err}");
            }
        };
        for i in 0..WORKERS {
            start(format!("cerno-show-{i}"), work);
        }
        // On a thread of its own: no picture waits for it.
        if movement {
            start("cerno-show-look".to_owned(), look);
        }
        Self { shared }
    }

    /// Takes over the pictures `old` has: the same photos in another order.
    pub fn take_over(&self, old: &Stage) {
        let places: HashMap<&PathBuf, usize> = self
            .shared
            .sources
            .iter()
            .enumerate()
            .map(|(index, source)| (&source.path, index))
            .collect();
        let (ready, target) = {
            let state = lock(&old.shared.state);
            (state.ready.clone(), state.target)
        };
        let ready = ready.into_iter().filter_map(|(shot, loaded)| {
            let index = places.get(&old.source(shot).path)?;
            Some((*index, loaded))
        });
        let mut state = lock(&self.shared.state);
        state.ready = ready.collect();
        state.target = target;
    }

    pub fn source(&self, shot: usize) -> &Source {
        &self.shared.sources[shot]
    }

    /// The pictures around slot `now` of `plan`, `target` pixels large.
    pub fn want(&self, plan: &Plan, now: usize, target: [u32; 2]) {
        let near = |range: std::ops::Range<usize>| {
            plan.slots
                .get(range.start.min(plan.slots.len())..range.end.min(plan.slots.len()))
                .into_iter()
                .flatten()
                .flat_map(|slot| slot.shots.iter().copied())
                .collect::<Vec<usize>>()
        };
        let mut wanted = near(now..now + 1 + AHEAD);
        let behind = near(now.saturating_sub(BEHIND)..now);
        wanted.extend(behind);
        let mut state = lock(&self.shared.state);
        if state.target != target {
            state.target = target;
            state.stale = state.ready.keys().copied().collect();
            state.failed.clear();
        } else if state.wanted == wanted {
            return;
        }
        let keep: HashSet<usize> = wanted.iter().copied().collect();
        state.ready.retain(|shot, _| keep.contains(shot));
        state.wanted = wanted;
        drop(state);
        self.shared.wake.notify_all();
    }

    pub fn get(&self, shot: usize) -> Option<Arc<Loaded>> {
        lock(&self.shared.state).ready.get(&shot).cloned()
    }

    /// How a video moves, as far as it was looked through by now.
    pub fn movement(&self, shot: usize) -> Vec<playback::Movement> {
        let state = lock(&self.shared.state);
        state.movement.get(&shot).cloned().unwrap_or_default()
    }

    /// Whether the pictures of these shots are there, or never will be.
    pub fn settled(&self, shots: &[usize]) -> bool {
        let state = lock(&self.shared.state);
        shots
            .iter()
            .all(|shot| state.ready.contains_key(shot) || state.failed.contains(shot))
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        lock(&self.shared.state).stop = true;
        self.shared.wake.notify_all();
    }
}

fn next(state: &State) -> Option<usize> {
    state.wanted.iter().copied().find(|shot| {
        !state.working.contains(shot)
            && !state.failed.contains(shot)
            && (!state.ready.contains_key(shot) || state.stale.contains(shot))
    })
}

fn work(shared: &Shared) {
    loop {
        let (shot, target) = {
            let mut state = lock(&shared.state);
            loop {
                if state.stop {
                    return;
                }
                if let Some(shot) = next(&state) {
                    state.working.insert(shot);
                    state.stale.remove(&shot);
                    break (shot, state.target);
                }
                state = shared
                    .wake
                    .wait(state)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        let result = decode::catch_panic(|| load(shared, &shared.sources[shot], target));
        let mut state = lock(&shared.state);
        state.working.remove(&shot);
        match result {
            Ok(loaded) => {
                if state.wanted.contains(&shot) {
                    state.ready.insert(shot, Arc::new(loaded));
                }
            }
            Err(err) => {
                log::warn!(
                    "photo show: {}: {err:#}",
                    shared.sources[shot].path.display()
                );
                state.failed.insert(shot);
            }
        }
        drop(state);
        shared.ctx.request_repaint();
    }
}

/// The next video to look through. The one shown now comes last: its part is chosen already.
fn next_look(state: &State, is_video: impl Fn(usize) -> bool) -> Option<usize> {
    let later = state.wanted.iter().skip(1);
    later
        .chain(state.wanted.first())
        .copied()
        .find(|shot| is_video(*shot) && !state.movement.contains_key(shot))
}

/// Looks the videos through that come next, one after another.
fn look(shared: &Shared) {
    let is_video =
        |shot: usize| library::format_of(&shared.sources[shot].path) == Some(Format::Video);
    loop {
        let shot = {
            let mut state = lock(&shared.state);
            loop {
                if state.stop {
                    return;
                }
                if let Some(shot) = next_look(&state, is_video) {
                    break shot;
                }
                state = shared
                    .wake
                    .wait(state)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        let path = &shared.sources[shot].path;
        let started = Instant::now();
        let go_on = || {
            let state = lock(&shared.state);
            !state.stop && started.elapsed() < LOOK && state.wanted.contains(&shot)
        };
        let movement = playback::movement(path, &go_on).unwrap_or_else(|err| {
            log::info!("photo show: {}: {err}", path.display());
            Vec::new()
        });
        lock(&shared.state).movement.insert(shot, movement);
    }
}

fn load(shared: &Shared, source: &Source, target: [u32; 2]) -> Result<Loaded> {
    let path = &source.path;
    let format = library::format_of(path).context("no photo")?;
    let decoded = if format == Format::Video {
        video::poster(path, target)?
    } else {
        let bytes = shared.files.read(path)?;
        let orientation = metadata::read_for(path, &bytes).orientation;
        // A cut picture needs more than its share of the stage.
        let wide = [target[0] * 5 / 4, target[1] * 5 / 4];
        decode::decode_for_screen(&bytes, format, orientation, wide)?
    };
    let faces = source
        .fingerprint
        .filter(|_| format != Format::Video)
        .and_then(|fingerprint| shared.db.faces_of(fingerprint).ok().flatten())
        .and_then(|faces| large_faces(&faces.iter().map(|f| f.bbox).collect::<Vec<_>>()));
    let focus = if format == Format::Video {
        [0.5, 0.5]
    } else {
        faces
            .map(|faces| faces.center().into())
            .or_else(|| overlay::sharpest_point(&decoded.rgb, decoded.width, decoded.height))
            .unwrap_or([0.5, 0.5])
    };
    let [w, h] = decoded.original_size;
    let image = egui::ColorImage::from_rgb(
        [decoded.width as usize, decoded.height as usize],
        &decoded.rgb,
    );
    Ok(Loaded {
        texture: shared
            .ctx
            .load_texture("photo-show", image, TextureOptions::LINEAR),
        picture: Picture {
            size: vec2(w as f32, h as f32),
            focus,
            faces,
            video: format == Format::Video,
        },
    })
}

/// The box around the large faces together (boxes as x, y, width, height).
fn large_faces(faces: &[[f32; 4]]) -> Option<egui::Rect> {
    let largest = faces.iter().map(|b| b[2] * b[3]).fold(0.0, f32::max);
    let large: Vec<&[f32; 4]> = faces
        .iter()
        .filter(|b| b[2] * b[3] > largest * 0.3)
        .collect();
    if large.is_empty() {
        return None;
    }
    let edge = |at: fn(&[f32; 4]) -> f32, pick: fn(f32, f32) -> f32, start: f32| {
        large.iter().map(|b| at(b)).fold(start, pick)
    };
    let left = edge(|b| b[0], f32::min, 1.0);
    let right = edge(|b| b[0] + b[2], f32::max, 0.0);
    let top = edge(|b| b[1], f32::min, 1.0);
    let bottom = edge(|b| b[1] + b[3], f32::max, 0.0);
    Some(egui::Rect::from_min_max(
        egui::pos2(left, top),
        egui::pos2(right, bottom),
    ))
}

/// Where a video's best `length` seconds start: sharp and – `lively` – with much movement, or
/// with little. The first and the last half second don't count, there the camera shakes.
pub fn best_part(looks: &[playback::Movement], duration: f64, length: f64, lively: bool) -> f64 {
    const EDGE: f64 = 0.5;
    let last = duration - EDGE - length;
    if last <= EDGE {
        return ((duration - length) / 2.0).max(0.0);
    }
    let middle = (duration - length) / 2.0;
    let most = |of: fn(&playback::Movement) -> f32| {
        looks.iter().map(of).fold(0.0, f32::max).max(f32::EPSILON)
    };
    let (change, detail) = (most(|l| l.change), most(|l| l.detail));
    let score = |from: f64| -> Option<f32> {
        let part: Vec<&playback::Movement> = looks
            .iter()
            .filter(|l| l.at >= from && l.at <= from + length)
            .collect();
        if part.len() < 2 {
            return None;
        }
        let count = part.len() as f32;
        let moves = part.iter().map(|l| l.change).sum::<f32>() / count / change;
        let sharp = part.iter().map(|l| l.detail).sum::<f32>() / count / detail;
        // One jump far above the rest is a jolt or a cover, not movement.
        let jolt = part.iter().map(|l| l.change).fold(0.0, f32::max) / change - moves;
        let wanted = if lively { moves } else { 1.0 - moves };
        Some(wanted + 0.7 * sharp - 0.4 * jolt)
    };
    let mut best = (f32::MIN, middle);
    let mut from = EDGE;
    while from <= last {
        if let Some(score) = score(from)
            && score > best.0
        {
            best = (score, from);
        }
        from += 0.25;
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::Movement;

    #[test]
    fn the_best_part_moves_or_rests() {
        // Still until 6 s, moving until 12 s, still again.
        let looks: Vec<Movement> = (0..108)
            .map(|i| {
                let at = f64::from(i) / 6.0;
                Movement {
                    at,
                    change: if (6.0..12.0).contains(&at) { 0.2 } else { 0.02 },
                    detail: 0.1,
                }
            })
            .collect();
        let lively = best_part(&looks, 18.0, 4.0, true);
        assert!((5.9..=8.1).contains(&lively), "{lively}");
        let calm = best_part(&looks, 18.0, 4.0, false);
        assert!(calm < 2.1 || calm > 11.9, "{calm}");
        assert_eq!(best_part(&[], 18.0, 4.0, true), 7.0, "unknown: the middle");
        assert_eq!(best_part(&looks, 3.0, 4.0, true), 0.0, "a short one whole");
    }

    /// Videos coming up are looked through first, each once; photos never.
    #[test]
    fn the_videos_coming_up_are_looked_through_first() {
        let mut state = State {
            wanted: vec![3, 4, 5, 6],
            ..State::default()
        };
        let is_video = |shot: usize| shot != 4;
        assert_eq!(next_look(&state, is_video), Some(5));
        state.movement.insert(5, Vec::new());
        state.movement.insert(6, Vec::new());
        assert_eq!(next_look(&state, is_video), Some(3), "the one shown last");
        state.movement.insert(3, Vec::new());
        assert_eq!(next_look(&state, is_video), None);
    }

    #[test]
    fn faces_draw_the_focus() {
        assert_eq!(large_faces(&[]), None);
        let faces = large_faces(&[[0.6, 0.2, 0.2, 0.2], [0.0, 0.9, 0.01, 0.01]]).unwrap();
        let focus = faces.center();
        assert!((focus.x - 0.7).abs() < 1e-5 && (focus.y - 0.3).abs() < 1e-5);
    }
}
