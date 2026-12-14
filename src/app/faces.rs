//! The faces of the current photo, for the grid of all faces (`F8`). Where they are comes from
//! the index (`Db::faces_of`); a photo analysed before 1.7 has no rows yet, and its faces are
//! looked for once more – only when the grid shows it, then stored. The pictures are cut from
//! the photo at full size on a thread, for the current photo only; nothing is analysed while
//! browsing. The info bar's faces button says how many faces the grid would show: counted from
//! the index's rows on a thread, by the grid's own rules.

use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use eframe::egui::{self, ColorImage, TextureOptions, vec2};

use crate::analysis::faces as detection;
use crate::db::{Db, FaceRow};
use crate::filelock::FileLocks;
use crate::loader::Lookup;
use crate::ui::faces::{Crop, Shown};
use crate::ui::info_bar::FaceButton;
use crate::ui::viewer;
use crate::{decode, library, metadata, view};

use super::CernoApp;

/// The longest side of a face's picture: the grid shows a single face large, sharp on a 150 %
/// display too.
const CROP_SIDE: u32 = 512;
/// A face's picture shows this much more than its box, so hair and chin are in it.
const CROP_MARGIN: f32 = 1.8;
/// The zoom to a face: its box takes this part of the photo area's height.
const ZOOM_SHARE: f32 = 0.45;
/// Never zoomed in further than this (physical pixels per image pixel).
const ZOOM_MAX: f32 = 2.0;
/// The size the analysis works at – a face below `MIN_FACE_WIDTH` there is too small.
const ANALYSIS_SIZE: u32 = 2048;

/// The faces of one photo, cut out: large enough to judge, left to right.
pub(super) struct Found {
    /// In 0..1 of the photo, parallel to `crops`.
    boxes: Vec<[f32; 4]>,
    crops: Vec<Crop>,
}

#[derive(Default)]
pub(super) struct Faces {
    /// The photo `found` (or the search in `rx`) is for.
    path: Option<PathBuf>,
    found: Option<Arc<Found>>,
    rx: Option<mpsc::Receiver<Result<Found, String>>>,
    /// `F8`: every face over the photo.
    pub(super) grid_open: bool,
    /// A face to zoom to (0..1 box), once the photo's frame is known.
    pub(super) zoom_to: Option<[f32; 4]>,
    /// The faces button's number: the photo being counted, and the last count – `None` when
    /// the index has no rows for it yet (analysed before 1.7).
    counting: Option<PathBuf>,
    count_rx: Option<mpsc::Receiver<(PathBuf, Option<Judged>)>>,
    counted: Option<(PathBuf, Option<Judged>)>,
}

/// The faces the grid would show, from the index's rows: how many, and between whose eyes the
/// split view's 100 % side looks – the largest face's, the one the eye sharpness measures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Judged {
    count: usize,
    /// 0..1 of the upright photo.
    eyes: Option<[f32; 2]>,
}

impl Judged {
    fn of(rows: &[FaceRow]) -> Self {
        let largest = rows
            .iter()
            .max_by(|a, b| (a.bbox[2] * a.bbox[3]).total_cmp(&(b.bbox[2] * b.bbox[3])));
        Self {
            count: rows.len(),
            eyes: largest.map(|face| {
                let [[rx, ry], [lx, ly], ..] = face.landmarks;
                [(rx + lx) / 2.0, (ry + ly) / 2.0]
            }),
        }
    }
}

/// What is known about the current photo's faces right now.
pub(super) enum State {
    Loading,
    Unknown,
    None,
    Ready(Arc<Found>),
}

impl State {
    pub(super) fn shown(&self) -> Shown<'_> {
        match self {
            Self::Loading => Shown::Loading,
            Self::Unknown => Shown::Unknown,
            Self::None => Shown::None,
            Self::Ready(found) => Shown::Ready {
                crops: &found.crops,
            },
        }
    }
}

impl CernoApp {
    /// `F8`: every face of the photo large over it, or the photo again.
    pub(super) fn toggle_face_grid(&mut self) {
        self.viewer.faces.grid_open = !self.viewer.faces.grid_open;
    }

    /// The faces part of the info bar's view switcher: what the faces grid would show for the
    /// current photo. The number is the grid's own once it has cut the faces out, else counted
    /// from the index's rows on a thread – started once the photo is decoded, since the
    /// grid's rules (large enough, no box between two heads) are measured at its size.
    pub(super) fn face_button(&mut self, ctx: &egui::Context) -> FaceButton {
        let Some(path) = self.view.get(self.current).cloned() else {
            return FaceButton::Unknown;
        };
        if library::format_of(&path) == Some(library::Format::Video) {
            return FaceButton::Video;
        }
        let known = self.board.get(&path);
        match known.and_then(|k| k.scores.faces) {
            None => return FaceButton::Unknown,
            Some(0) => return FaceButton::None,
            Some(_) => {}
        }
        let shown = |count: Option<usize>| match count {
            Some(0) => FaceButton::OnlySmall,
            count => FaceButton::Found(count),
        };
        if self.viewer.faces.path.as_ref() == Some(&path)
            && let Some(found) = &self.viewer.faces.found
        {
            return shown(Some(found.crops.len()));
        }
        match self.judged_faces(ctx, &path) {
            Some(judged) => shown(judged.map(|judged| judged.count)),
            None => FaceButton::Found(None),
        }
    }

    /// The current photo's faces by the grid's rules, from the index's rows: `None` while they
    /// are counted (or the photo is not decoded yet), `Some(None)` without rows (analysed
    /// before 1.7). Counted on a thread once per photo.
    fn judged_faces(&mut self, ctx: &egui::Context, path: &Path) -> Option<Option<Judged>> {
        if let Some(rx) = &self.viewer.faces.count_rx {
            match rx.try_recv() {
                Ok(counted) => {
                    self.viewer.faces.count_rx = None;
                    self.viewer.faces.counted = Some(counted);
                }
                Err(mpsc::TryRecvError::Empty) => {}
                // The thread is gone without an answer: no rows, rather than waiting forever.
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.viewer.faces.count_rx = None;
                    if let Some(counting) = self.viewer.faces.counting.clone() {
                        self.viewer.faces.counted = Some((counting, None));
                    }
                }
            }
        }
        if let Some((counted, judged)) = &self.viewer.faces.counted
            && counted == path
        {
            return Some(*judged);
        }
        if self.viewer.faces.counting.as_deref() != Some(path)
            && let Lookup::Ready(image) = self.loader.get(self.current)
        {
            self.viewer.faces.counting = Some(path.to_path_buf());
            self.viewer.faces.count_rx = Some(count_faces(
                ctx.clone(),
                Arc::clone(&self.db),
                path.to_path_buf(),
                self.board.get(path).and_then(|k| k.fingerprint),
                image.original_size,
            ));
        }
        None
    }

    /// Between whose eyes the split view's 100 % side looks on the current photo: `None` while
    /// that is not known yet, `Some(None)` when it has no face to look at (a video, none found,
    /// not analysed yet, only faces too small to judge).
    pub(super) fn split_eyes(&mut self, ctx: &egui::Context) -> Option<Option<[f32; 2]>> {
        let Some(path) = self.view.get(self.current).cloned() else {
            return Some(None);
        };
        if library::format_of(&path) == Some(library::Format::Video) {
            return Some(None);
        }
        match self.board.get(&path).and_then(|k| k.scores.faces) {
            None | Some(0) => Some(None),
            Some(_) => self
                .judged_faces(ctx, &path)
                .map(|judged| judged.and_then(|judged| judged.eyes)),
        }
    }

    /// The current photo's faces: from what the analysis knows, the cut-out pictures once
    /// they are ready – a search starts the first time they are asked for.
    pub(super) fn faces_of_current(&mut self, ctx: &egui::Context) -> State {
        let Some(path) = self.view.get(self.current).cloned() else {
            return State::Unknown;
        };
        if library::format_of(&path) == Some(library::Format::Video) {
            return State::Unknown;
        }
        let known = self.board.get(&path);
        match known.and_then(|k| k.scores.faces) {
            None => return State::Unknown,
            Some(0) => return State::None,
            Some(_) => {}
        }
        // Online only (CER-83): the loader fetches it for the faces grid; the faces are cut
        // out once it is local.
        if self.cloud.contains(&path) {
            return State::Loading;
        }
        if self.viewer.faces.path.as_ref() != Some(&path) {
            self.viewer.faces.path = Some(path.clone());
            self.viewer.faces.found = None;
            self.viewer.faces.rx = Some(search(
                ctx.clone(),
                Arc::clone(&self.db),
                Arc::clone(&self.files),
                path,
                known.and_then(|k| k.fingerprint),
            ));
        }
        match &self.viewer.faces.found {
            Some(found) => State::Ready(Arc::clone(found)),
            None if self.viewer.faces.rx.is_some() => State::Loading,
            None => State::None,
        }
    }

    /// A finished search, if its photo is still the current one.
    pub(super) fn poll_faces(&mut self) {
        let Some(rx) = &self.viewer.faces.rx else {
            return;
        };
        match rx.try_recv() {
            Ok(result) => {
                self.viewer.faces.rx = None;
                match result {
                    Ok(found) => self.viewer.faces.found = Some(Arc::new(found)),
                    Err(err) => log::warn!("faces: {err}"),
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => self.viewer.faces.rx = None,
        }
    }

    /// A face was clicked in the grid: zoom to it (the grid closes, the single
    /// photo shows).
    pub(super) fn zoom_to_face(&mut self, index: usize) {
        let Some(found) = &self.viewer.faces.found else {
            return;
        };
        let Some(face) = found.boxes.get(index).copied() else {
            return;
        };
        self.viewer.faces.grid_open = false;
        if self.viewer.grid {
            self.set_grid(false);
        }
        self.viewer.faces.zoom_to = Some(face);
    }

    /// Applies a face zoom once the photo's frame is known: the face's box takes about half
    /// the area's height, centred – at least the whole photo, at most 200 %.
    pub(super) fn apply_face_zoom(&mut self, frames: &[viewer::Frame]) {
        let Some(frame) = frames.last() else {
            return;
        };
        let Some([x, y, w, h]) = self.viewer.faces.zoom_to.take() else {
            return;
        };
        let ih = frame.image_size[1] as f32;
        let area_h = frame.area.height() * frame.pixels_per_point;
        let wanted = area_h * ZOOM_SHARE / (h * ih).max(1.0);
        let fit = frame.fit_scale();
        self.viewer.zoom.scale = Some(wanted.clamp(fit, ZOOM_MAX.max(fit)));
        self.viewer.zoom.center = vec2(x + w / 2.0, y + h / 2.0);
    }

    /// The photo was changed (an edit, another program's save): its faces are looked for
    /// again the next time they show.
    pub(super) fn forget_faces(&mut self, path: &Path) {
        // Turned or saved by another program: the split view looks at it anew.
        if self.viewer.split_aim.as_deref() == Some(path) {
            self.viewer.split_aim = None;
        }
        if self.viewer.faces.path.as_deref() == Some(path) {
            self.viewer.faces = Faces {
                grid_open: self.viewer.faces.grid_open,
                ..Faces::default()
            };
        }
    }
}

/// The faces the grid would show for `path` (upright, `size` at full size), from the index's
/// rows on a thread: the grid's rules without decoding the photo. `None` without rows.
fn count_faces(
    ctx: egui::Context,
    db: Arc<Db>,
    path: PathBuf,
    fingerprint: Option<u64>,
    size: [u32; 2],
) -> mpsc::Receiver<(PathBuf, Option<Judged>)> {
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("cerno-face-count".into())
        .spawn(move || {
            let rows = fingerprint.and_then(|fp| match db.faces_of(fp) {
                Ok(rows) => rows,
                Err(err) => {
                    log::warn!("faces: counting {}: {err:#}", path.display());
                    None
                }
            });
            let judged = rows.map(|rows| Judged::of(&judged(rows, size)));
            let _ = tx.send((path, judged));
            ctx.request_repaint();
        });
    if let Err(err) = spawned {
        log::warn!("faces: {err}");
    }
    rx
}

/// The rows the grid shows, left to right: without a box between two heads, large enough to
/// judge at the analysis size (`size` is the upright photo's full size).
fn judged(rows: Vec<FaceRow>, size: [u32; 2]) -> Vec<FaceRow> {
    let [aw, ah] = decode::fit_within(size, [ANALYSIS_SIZE, ANALYSIS_SIZE]);
    // Stored before 1.9.0, a box between two neighbours would show both people twice.
    let mut rows: Vec<FaceRow> = detection::rows_without_bridges(rows, aw, ah)
        .into_iter()
        .filter(|row| detection::measurable(row.bbox[2], aw))
        .collect();
    rows.sort_by(|a, b| a.bbox[0].total_cmp(&b.bbox[0]));
    rows
}

/// Looks for the faces of `path` on a thread and cuts them out.
fn search(
    ctx: egui::Context,
    db: Arc<Db>,
    files: Arc<FileLocks>,
    path: PathBuf,
    fingerprint: Option<u64>,
) -> mpsc::Receiver<Result<Found, String>> {
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("cerno-faces".into())
        .spawn(move || {
            let found =
                cut_out(&ctx, &db, &files, &path, fingerprint).map_err(|e| format!("{e:#}"));
            let _ = tx.send(found);
            ctx.request_repaint();
        });
    if let Err(err) = spawned {
        log::warn!("faces: {err}");
    }
    rx
}

fn cut_out(
    ctx: &egui::Context,
    db: &Db,
    files: &FileLocks,
    path: &Path,
    fingerprint: Option<u64>,
) -> anyhow::Result<Found> {
    use anyhow::Context as _;
    let format = library::format_of(path).context("unsupported file type")?;
    let bytes = files.read(path)?;
    let meta = metadata::read_for(path, &bytes);
    let full = decode::catch_panic(|| {
        decode::decode_for_display(&bytes, format, meta.orientation, [u32::MAX, u32::MAX])
    })?;
    drop(bytes);
    let [aw, ah] = decode::fit_within([full.width, full.height], [ANALYSIS_SIZE, ANALYSIS_SIZE]);
    let stored = match fingerprint {
        Some(fp) => db.faces_of(fp)?,
        None => None,
    };
    let rows: Vec<FaceRow> = match stored {
        Some(rows) => rows,
        None => {
            // Analysed before 1.7: looked for once more, at the analysis size, and kept.
            let small = decode::resize_rgb(full.rgb.clone(), full.width, full.height, aw, ah)?;
            let found = detection::FaceDetector::load()?.detect(&small, aw, ah)?;
            let rows = detection::rows(&found, &small, aw, ah);
            if let Some(fp) = fingerprint {
                db.put_face_rows(fp, &rows)?;
            }
            rows
        }
    };
    let mut boxes = Vec::new();
    let mut crops = Vec::new();
    for row in judged(rows, [full.width, full.height]) {
        let picture = crop(&full, row.bbox)?;
        let texture = ctx.load_texture("face", picture, TextureOptions::LINEAR);
        boxes.push(row.bbox);
        crops.push(Crop {
            texture,
            eyes_blurry: row.eyes.is_some_and(|eyes| eyes < view::BLURRY_EYES_MAX),
        });
    }
    Ok(Found { boxes, crops })
}

/// A square around the face, `CROP_MARGIN` times its box, inside the photo, at most
/// `CROP_SIDE` pixels.
fn crop(full: &decode::DecodedImage, bbox: [f32; 4]) -> anyhow::Result<ColorImage> {
    let (w, h) = (full.width as f32, full.height as f32);
    let [x, y, bw, bh] = bbox;
    let side = (bw * w).max(bh * h) * CROP_MARGIN;
    let side = side.min(w).min(h).max(1.0);
    let cx = (x + bw / 2.0) * w;
    let cy = (y + bh / 2.0) * h;
    let left = (cx - side / 2.0).clamp(0.0, w - side) as u32;
    let top = (cy - side / 2.0).clamp(0.0, h - side) as u32;
    let side = side as u32;
    let mut rgb = Vec::with_capacity((side * side * 3) as usize);
    for row in top..top + side {
        let start = ((row * full.width + left) * 3) as usize;
        rgb.extend_from_slice(&full.rgb[start..start + (side * 3) as usize]);
    }
    let out = side.min(CROP_SIDE);
    let rgb = decode::resize_rgb(rgb, side, side, out, out)?;
    Ok(ColorImage::from_rgb([out as usize, out as usize], &rgb))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The faces button counts what the grid shows: no box between two heads, none too small
    /// at the analysis size, left to right – and the photo's size decides what is too small.
    #[test]
    fn the_count_follows_the_grids_rules() {
        // Pixels of the analysis image of a 4000 × 2000 photo (2048 × 1024) → 0..1.
        let (w, h) = (2048.0, 1024.0);
        let row = |score, x: f32, side: f32, eyes: [[f32; 2]; 2]| FaceRow {
            score,
            bbox: [x / w, 100.0 / h, side / w, side / h],
            landmarks: [
                eyes[0],
                eyes[1],
                [x + side / 2.0, 125.0],
                [x + side * 0.3, 132.0],
                [x + side * 0.7, 132.0],
            ]
            .map(|[px, py]| [px / w, py / h]),
            eyes: None,
        };
        let mother = row(0.85, 100.0, 40.0, [[110.0, 115.0], [128.0, 115.0]]);
        let child = row(0.80, 150.0, 40.0, [[160.0, 115.0], [178.0, 115.0]]);
        // One eye of each: the box between the two heads.
        let bridge = row(0.65, 125.0, 40.0, [[128.0, 115.0], [153.0, 115.0]]);
        let tiny = row(0.90, 600.0, 20.0, [[605.0, 108.0], [615.0, 108.0]]);
        assert_eq!(
            judged(vec![tiny, child, bridge, mother], [4000, 2000]),
            vec![mother, child]
        );
        // Upright, the same boxes are half as wide at the analysis size: 20 px, too small.
        assert!(judged(vec![mother, child], [2000, 4000]).is_empty());
    }

    /// The split view looks between the eyes of the largest face; without faces nowhere.
    #[test]
    fn the_split_view_looks_between_the_largest_faces_eyes() {
        let face = |x: f32, side: f32| FaceRow {
            score: 0.9,
            bbox: [x, 0.2, side, side],
            landmarks: [
                [x + 0.3 * side, 0.3],
                [x + 0.7 * side, 0.32],
                [0.0; 2],
                [0.0; 2],
                [0.0; 2],
            ],
            eyes: Some(100.0),
        };
        let judged = Judged::of(&[face(0.1, 0.1), face(0.5, 0.2)]);
        assert_eq!(judged.count, 2);
        let [x, y] = judged.eyes.expect("eyes");
        assert!(
            (x - 0.6).abs() < 1e-5 && (y - 0.31).abs() < 1e-5,
            "{x}, {y}"
        );
        assert_eq!(
            Judged::of(&[]),
            Judged {
                count: 0,
                eyes: None
            }
        );
    }

    fn image(width: u32, height: u32) -> decode::DecodedImage {
        let rgb = (0..width * height)
            .flat_map(|i| [(i % width) as u8, (i / width) as u8, 0])
            .collect();
        decode::DecodedImage {
            width,
            height,
            rgb,
            original_size: [width, height],
        }
    }

    /// A face's picture is a square of its box plus margin – shifted inside at an edge, cut at
    /// the photo's short side, at most `CROP_SIDE` large.
    #[test]
    fn a_face_is_cut_out_as_a_square_inside_the_photo() {
        let photo = image(200, 100);
        let middle = crop(&photo, [0.45, 0.4, 0.1, 0.2]).expect("crop");
        assert_eq!(middle.size, [36, 36], "20 px box × 1.8");
        // The top left pixel of the picture is where the square starts in the photo.
        let corner = crop(&photo, [0.0, 0.0, 0.05, 0.1]).expect("crop");
        assert_eq!(
            corner.pixels[0],
            egui::Color32::from_rgb(0, 0, 0),
            "pushed inside"
        );
        let huge = crop(&photo, [0.0, 0.0, 1.0, 1.0]).expect("crop");
        assert_eq!(huge.size, [100, 100], "no larger than the short side");
        let big = image(2000, 1500);
        assert_eq!(
            crop(&big, [0.2, 0.2, 0.5, 0.5]).expect("crop").size,
            [CROP_SIDE as usize; 2]
        );
    }
}
