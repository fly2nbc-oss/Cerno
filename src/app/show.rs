//! The photo show (`T`) from the app's side: the card's data and what it remembers, and the
//! show itself in full screen. Nothing is written into a photo; the show only looks.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use eframe::egui::{self, Color32, CursorIcon, FontId, Id, Key, Modifiers, Rect, ViewportCommand};

use crate::i18n;
use crate::library::{self, Format};
use crate::metadata::Rating;
use crate::playback::{self, Audio, Music};
use crate::show::draw;
use crate::show::library::{Known, Library, pieces_in};
use crate::show::music::{self, Piece};
use crate::show::plan::{LeftOut, Plan, Shot, Tempo, Wish, plan};
use crate::show::stage::{Source, Stage};
use crate::show::{Style, builtin, stage};
use crate::theme::{self, tokens};
use crate::ui::icons;
use crate::ui::show::{self as card, Choice, PieceRow};
use crate::ui::show_choose;
use crate::ui::video_controls::{self, Controls, clock};
use crate::view;

use super::CernoApp;
use super::layer::Layer;
use super::notice::Notice;
use super::show_clips::{Clips, Rolling, VIDEO_LENGTH};

const STYLE: &str = "show_style";
const TEMPO: &str = "show_tempo";
const FOLDER: &str = "show_music";
const TICKED: &str = "show_pieces";
const SOUND: &str = "show_video_sound";

/// Pieces not ticked that are listened to as well, for the proposal and their lengths.
const LISTEN_AHEAD: usize = 20;
/// What the analysis finds while the card is open is taken in this often, in seconds.
const REFRESH: f64 = 2.0;
/// The show waits this long for its first picture at most.
const FIRST_PICTURE: f64 = 4.0;
/// The preview's picture in points, for the videos in it.
const PREVIEW: [f32; 2] = [440.0, 248.0];
/// The pointer and the bar go after this long.
const RESTS: f64 = 2.0;
const VOLUME_STEP: f32 = 0.1;

/// What is remembered, the pieces' bars, and the show running.
pub(super) struct Show {
    style: Style,
    tempo: Tempo,
    folder: Option<PathBuf>,
    ticked: HashSet<PathBuf>,
    /// The videos are heard, the music steps back meanwhile.
    video_sound: bool,
    library: Option<Library>,
    /// The videos' capture times: they are not in the index, but in their files.
    video_times: HashMap<PathBuf, Option<i64>>,
    /// What was chosen by hand, for as long as Cerno runs.
    chosen: HashMap<From, Chosen>,
    running: Option<Box<Running>>,
}

/// A choice made by hand: it holds for exactly these photos.
struct Chosen {
    of: Vec<PathBuf>,
    inside: HashSet<PathBuf>,
}

impl Show {
    pub(super) fn restore(db: &crate::db::Db) -> Self {
        let tempo = db.setting(TEMPO).and_then(|id| id.parse::<usize>().ok());
        Self {
            style: db
                .setting(STYLE)
                .and_then(|id| Style::from_id(&id))
                .unwrap_or_default(),
            tempo: tempo
                .and_then(|at| Tempo::ALL.get(at).copied())
                .unwrap_or_default(),
            folder: db
                .setting(FOLDER)
                .filter(|dir| !dir.is_empty())
                .map(PathBuf::from),
            ticked: db
                .setting(TICKED)
                .unwrap_or_default()
                .lines()
                .map(PathBuf::from)
                .collect(),
            video_sound: db.setting(SOUND).as_deref() == Some("1"),
            library: None,
            video_times: HashMap::new(),
            chosen: HashMap::new(),
            running: None,
        }
    }
}

/// Where the photos come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum From {
    Selection,
    Shown,
    Pinned,
}

impl From {
    const ALL: [From; 3] = [From::Selection, From::Shown, From::Pinned];
}

/// The grid with every picture, in the show or not.
#[derive(Default)]
struct Choose {
    /// Which of them it shows, see `show_tab`.
    tab: usize,
    /// They stay while the grid shows them, in the show or not.
    shown: Vec<usize>,
    cursor: usize,
    follow: bool,
    /// The one changed last, where `Shift` + click begins.
    last: Option<usize>,
}

/// What a thread finds out about a photo or video: upright, a video's length.
struct Detail {
    portrait: bool,
    seconds: Option<f64>,
}

pub(in crate::app) struct Card {
    from: From,
    sources: Vec<Source>,
    shots: Vec<Shot>,
    /// Photos whose file is only online.
    online: usize,
    details: Option<mpsc::Receiver<Vec<Detail>>>,
    /// The first details are in: later ones only refine them.
    looked: bool,
    /// The analysis' results taken in (`ScoreBoard::version`), and when.
    board: (u64, f64),
    title: String,
    pieces: Vec<PathBuf>,
    /// Pieces dropped on the card, after the folder's.
    dropped: Vec<PathBuf>,
    /// How many of the pieces were known when the plan was made.
    known: usize,
    plan: Arc<Plan>,
    stale: bool,
    /// The piece that would let more photos in; whether all fit then.
    proposal: Option<(PathBuf, f64, bool)>,
    stage: Stage,
    /// The preview's place in the show.
    at: f64,
    /// The preview's music while it is heard, and the pieces it plays.
    hearing: Option<(Vec<(PathBuf, f64)>, Music)>,
    /// The videos playing in the preview.
    clips: Clips,
    /// The pictures were chosen by hand: nothing comes or goes on its own.
    by_hand: bool,
    choose: Option<Choose>,
    search: String,
    /// The pieces in sight: they are listened to before the others.
    seen: Vec<usize>,
    /// Start as soon as the music is known.
    start: bool,
}

/// The show in full screen.
struct Running {
    plan: Arc<Plan>,
    stage: Stage,
    music: Option<Music>,
    /// The place in the show, following the music's.
    at: f64,
    opened: f64,
    started: bool,
    paused: bool,
    muted: bool,
    /// The timeline is dragged: the music waits.
    scrubbing: bool,
    /// The pointer moved last.
    moved: f64,
    clips: Clips,
    was_fullscreen: bool,
    silent_told: bool,
    _awake: Awake,
}

/// The display stays on while it lives.
struct Awake;

impl Awake {
    fn new() -> Self {
        #[cfg(windows)]
        {
            use windows::Win32::System::Power::*;
            // SAFETY: only sets this thread's flags, taken back in `drop` on the same thread.
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED);
            }
        }
        Self
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            use windows::Win32::System::Power::*;
            // SAFETY: as in `new`.
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        }
    }
}

/// Whether a shot is a video.
fn is_video(path: &Path) -> bool {
    library::format_of(path) == Some(Format::Video)
}

/// Upright or not and a video's length, for all `sources`; off the UI thread.
fn details(db: &crate::db::Db, sources: &[Source]) -> Vec<Detail> {
    sources
        .iter()
        .map(|source| {
            if is_video(&source.path) {
                let read = crate::quicktime::read(&source.path)
                    .ok()
                    .and_then(|movie| movie.duration)
                    .or_else(|| playback::probe(&source.path).ok()?.duration);
                return Detail {
                    portrait: false,
                    seconds: read.map(|d| d.as_secs_f64()),
                };
            }
            // The index has the thumbnail's shape; a photo not analysed yet counts as wide.
            let shape = source
                .fingerprint
                .and_then(|fingerprint| db.thumbnail(fingerprint).ok().flatten())
                .and_then(|jpeg| crate::thumbs::shape(&jpeg));
            Detail {
                portrait: shape.is_some_and(|[w, h]| h > w),
                seconds: None,
            }
        })
        .collect()
}

/// A folder's name as a title: `2026_Roadtrip` reads better without the underscore.
fn title_of(dir: &Path) -> String {
    dir.file_name()
        .map(|name| name.to_string_lossy().replace('_', " "))
        .unwrap_or_default()
}

impl CernoApp {
    /// The photos of `from`, without deleted ones.
    fn show_photos(&self, from: From) -> Vec<PathBuf> {
        match from {
            From::Selection => self.selected_shown(),
            From::Shown => self
                .view
                .iter()
                .filter(|path| !self.is_deleted(path))
                .cloned()
                .collect(),
            From::Pinned => self
                .folder
                .all
                .iter()
                .filter(|path| self.is_pinned(path) && !self.is_deleted(path))
                .cloned()
                .collect(),
        }
    }

    /// `T`: the card, with the selection or – without one – the photos shown.
    pub(super) fn open_show(&mut self, ctx: &egui::Context) {
        let Some(from) = From::ALL
            .into_iter()
            .find(|from| !self.show_photos(*from).is_empty())
        else {
            self.notice = Some(Notice::hint(i18n::t().no_match));
            return;
        };
        // The card reads its keys in this frame: this press opened it, it doesn't close it.
        ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::T));
        playback::warm_up();
        self.stop_video();
        let mut card = self.show_card(ctx, from);
        card.title = self.folder.dir.as_deref().map(title_of).unwrap_or_default();
        self.list_pieces(ctx, &mut card);
        self.layer = Layer::Show(Box::new(card));
    }

    /// The card on the photos of `from`.
    fn show_card(&mut self, ctx: &egui::Context, from: From) -> Card {
        let now = ctx.input(|i| i.time);
        let board = (self.board.version(), now);
        let (sources, mut shots, online) = self.show_shots(from);
        let chosen = self.show.chosen.get(&from).filter(|chosen| {
            chosen.of.len() == sources.len()
                && chosen.of.iter().zip(&sources).all(|(a, b)| *a == b.path)
        });
        if let Some(chosen) = chosen {
            for (shot, source) in shots.iter_mut().zip(&sources) {
                shot.by_hand = Some(chosen.inside.contains(&source.path));
            }
        }
        let by_hand = chosen.is_some();
        Card {
            from,
            stage: self.show_stage(ctx, sources.clone(), false),
            details: self.look_at(ctx, &sources),
            looked: false,
            board,
            sources,
            shots,
            online,
            title: String::new(),
            pieces: Vec::new(),
            dropped: Vec::new(),
            known: 0,
            plan: Arc::default(),
            stale: true,
            proposal: None,
            at: 0.0,
            hearing: None,
            clips: Clips::default(),
            by_hand,
            choose: None,
            search: String::new(),
            seen: Vec::new(),
            start: false,
        }
    }

    /// Takes in what the analysis found since: flaws, scores, faces, capture times.
    fn refresh_card(&mut self, ctx: &egui::Context, card: &mut Card) {
        let now = ctx.input(|i| i.time);
        let version = self.board.version();
        if version == card.board.0 {
            return;
        }
        let due = card.board.1 + REFRESH - now;
        if due > 0.0 {
            ctx.request_repaint_after(Duration::from_secs_f64(due));
            return;
        }
        card.board = (version, now);
        let (sources, mut shots, online) = self.show_shots(card.from);
        let before: HashMap<&PathBuf, &Shot> = card
            .sources
            .iter()
            .map(|source| &source.path)
            .zip(&card.shots)
            .collect();
        for (source, shot) in sources.iter().zip(&mut shots) {
            // New ones stay out of a choice made by hand.
            shot.by_hand = card.by_hand.then_some(false);
            if let Some(old) = before.get(&source.path) {
                shot.portrait = old.portrait;
                shot.video = old.video;
                shot.by_hand = old.by_hand;
            }
        }
        let same = sources.len() == card.sources.len()
            && sources
                .iter()
                .zip(&card.sources)
                .all(|(a, b)| a.path == b.path);
        if !same {
            let stage = self.show_stage(ctx, sources.clone(), false);
            stage.take_over(&card.stage);
            card.stage = stage;
        }
        card.details = self.look_at(ctx, &sources);
        (card.sources, card.shots, card.online) = (sources, shots, online);
        card.stale = true;
        // Its cells name photos by their place.
        if !same && let Some(tab) = card.choose.as_ref().map(|choose| choose.tab) {
            show_tab(card, tab);
        }
    }

    /// Looks at the photos' shapes and the videos' lengths on a thread.
    fn look_at(
        &self,
        ctx: &egui::Context,
        sources: &[Source],
    ) -> Option<mpsc::Receiver<Vec<Detail>>> {
        let (tx, rx) = mpsc::channel();
        let (db, asked, wake) = (Arc::clone(&self.db), sources.to_vec(), ctx.clone());
        std::thread::Builder::new()
            .name("cerno-show-details".into())
            .spawn(move || {
                let _ = tx.send(details(&db, &asked));
                wake.request_repaint();
            })
            .ok()
            .map(|_| rx)
    }

    /// The photos of `from` in the order they were taken, what is known of them, and how many
    /// are online only.
    fn show_shots(&mut self, from: From) -> (Vec<Source>, Vec<Shot>, usize) {
        let mut paths = self.show_photos(from);
        let before = paths.len();
        paths.retain(|path| !self.cloud.contains(path));
        let online = before - paths.len();
        let percentiles = self.percentiles();
        let mut photos: Vec<_> = paths
            .into_iter()
            .map(|path| {
                let mut facts = self.facts(&path).unwrap_or_default();
                if is_video(&path) {
                    let known = self.show.video_times.get(&path).copied();
                    facts.taken_ms = known.unwrap_or_else(|| {
                        let taken = self.capture_time_of(&path);
                        self.show.video_times.insert(path.clone(), taken);
                        taken
                    });
                }
                (facts, path)
            })
            .collect();
        // In the order they were taken; without a time last, by name.
        photos.sort_by(|(a, a_path), (b, b_path)| {
            let time = |facts: &view::Facts| facts.taken_ms.unwrap_or(i64::MAX);
            time(a).cmp(&time(b)).then_with(|| {
                library::natural_cmp(&a_path.to_string_lossy(), &b_path.to_string_lossy())
            })
        });
        let places: HashMap<&PathBuf, usize> = self
            .view
            .iter()
            .enumerate()
            .map(|(index, path)| (path, index))
            .collect();
        let place = |path: &PathBuf| places.get(path).copied();
        let series = |path: &PathBuf| {
            place(path)
                .and_then(|at| self.view.series.get(at).copied().flatten())
                .map(|series| series.id)
        };
        let embeddings: Vec<_> = photos
            .iter()
            .map(|(_, path)| self.analyzer.embedding_of(path))
            .collect();
        let scenes = view::scenes(
            &photos
                .iter()
                .zip(&embeddings)
                .map(|((facts, path), embedding)| view::ScenePhoto {
                    taken: facts.taken_ms,
                    series: series(path),
                    camera: facts.camera,
                    embedding: embedding.as_deref(),
                })
                .collect::<Vec<_>>(),
        );
        let mut shots: Vec<Shot> = photos
            .iter()
            .map(|(facts, path)| {
                let rating = self.rating_of(path, None);
                let copy = place(path)
                    .is_some_and(|at| self.view.duplicate_of.get(at).is_some_and(Option::is_some));
                let flaw = if rating == Rating::Rejected {
                    Some(LeftOut::Rejected)
                } else if facts.scores.truncated == Some(true) {
                    Some(LeftOut::Incomplete)
                } else if copy {
                    Some(LeftOut::Duplicate)
                } else if percentiles.is_blurry(&facts.scores) {
                    Some(LeftOut::Blurry)
                } else {
                    None
                };
                Shot {
                    video: is_video(path).then_some(VIDEO_LENGTH),
                    value: view::top_value(rating, facts, &percentiles).unwrap_or(0.5),
                    series: series(path),
                    flaw,
                    ..Shot::default()
                }
            })
            .collect();
        for (id, scene) in scenes.iter().enumerate() {
            for shot in &mut shots[scene.range.clone()] {
                shot.scene = id as u32;
            }
        }
        let sources: Vec<Source> = photos
            .into_iter()
            .map(|(facts, path)| Source {
                path,
                fingerprint: facts.fingerprint,
            })
            .collect();
        (sources, shots, online)
    }

    fn show_stage(&self, ctx: &egui::Context, sources: Vec<Source>, movement: bool) -> Stage {
        Stage::new(
            ctx,
            Arc::clone(&self.files),
            Arc::clone(&self.db),
            sources,
            movement,
        )
    }

    /// The pieces of the music folder and those dropped; the ticked ones are listened to first.
    /// Without any ticked the first one is.
    fn list_pieces(&mut self, ctx: &egui::Context, card: &mut Card) {
        card.pieces = match &self.show.folder {
            Some(dir) => pieces_in(dir).unwrap_or_else(|err| {
                log::warn!("photo show: {}: {err}", dir.display());
                Vec::new()
            }),
            None => Vec::new(),
        };
        // Cerno's own come last: the user's music first.
        for path in card.dropped.iter().chain(&builtin::files()) {
            if !card.pieces.contains(path) {
                card.pieces.push(path.clone());
            }
        }
        if !card
            .pieces
            .iter()
            .any(|path| self.show.ticked.contains(path))
            && let Some(first) = card.pieces.first()
        {
            self.show.ticked.insert(first.clone());
        }
        // Those ticked on top, in sight in a long list; they stay put while the card is open.
        card.pieces
            .sort_by_key(|path| !self.show.ticked.contains(path));
        card.seen.clear();
        if !card.pieces.is_empty() {
            self.show.library.get_or_insert_with(|| Library::new(ctx));
        }
        self.listen(card);
        card.stale = true;
    }

    fn listen(&self, card: &Card) {
        let Some(library) = &self.show.library else {
            return;
        };
        let (ticked, others): (Vec<_>, Vec<_>) = card
            .pieces
            .iter()
            .cloned()
            .partition(|path| self.show.ticked.contains(path));
        let seen = card.seen.iter().filter_map(|i| card.pieces.get(*i));
        let seen: Vec<PathBuf> = seen
            .filter(|path| !self.show.ticked.contains(*path))
            .cloned()
            .collect();
        let others = others.into_iter().take(LISTEN_AHEAD);
        let others: Vec<PathBuf> = others.filter(|path| !seen.contains(path)).collect();
        library.listen(ticked.into_iter().chain(seen).chain(others));
    }

    fn keep_ticked(&self, card: &Card) {
        let ticked: Vec<String> = card
            .pieces
            .iter()
            .filter(|path| self.show.ticked.contains(*path))
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        self.db.put_setting(TICKED, &ticked.join("\n"));
    }

    /// Music dropped on the card: a folder becomes the music folder, a piece joins the list.
    /// `false` when it is neither (then the drop is for the window).
    pub(super) fn drop_on_show(&mut self, ctx: &egui::Context, paths: &[PathBuf]) -> bool {
        if self.show.running.is_some() {
            return true;
        }
        if !matches!(self.layer, Layer::Show(_)) {
            return false;
        }
        let Layer::Show(mut card) = std::mem::take(&mut self.layer) else {
            return false;
        };
        let mut taken = false;
        for path in paths {
            if path.is_dir() && pieces_in(path).is_ok_and(|pieces| !pieces.is_empty()) {
                self.set_music_folder(path.clone());
                taken = true;
            } else if music::is_music(path) {
                card.dropped.push(path.clone());
                self.show.ticked.insert(path.clone());
                taken = true;
            }
        }
        if taken {
            self.list_pieces(ctx, &mut card);
            self.keep_ticked(&card);
        }
        self.layer = Layer::Show(card);
        taken
    }

    fn set_music_folder(&mut self, dir: PathBuf) {
        self.db.put_setting(FOLDER, &dir.to_string_lossy());
        self.show.folder = Some(dir);
        self.show.ticked.clear();
    }

    /// The show running: it has the window to itself.
    pub(super) fn show_runs(&self) -> bool {
        self.show.running.is_some()
    }

    /// The card, while open.
    pub(super) fn draw_show_card(&mut self, ctx: &egui::Context, window: Rect) {
        if !matches!(self.layer, Layer::Show(_)) || self.show_runs() {
            return;
        }
        let Layer::Show(mut card) = std::mem::take(&mut self.layer) else {
            return;
        };
        let known = match &self.show.library {
            Some(library) => library.known(&card.pieces),
            None => vec![Known::Waiting; card.pieces.len()],
        };
        self.refresh_card(ctx, &mut card);
        self.renew_plan(&mut card, &known);
        // The music still being listened to, or the photos looked at.
        let waiting = (card.details.is_some() && !card.looked)
            || card.pieces.iter().zip(&known).any(|(path, known)| {
                self.show.ticked.contains(path) && matches!(known, Known::Waiting)
            });
        if card.start && !waiting && !card.plan.slots.is_empty() {
            card.start = false;
            card.hearing = None;
            self.videos.releases.extend(card.clips.stop());
            self.start_show(ctx, &card, &known);
            self.layer = Layer::Show(card);
            return;
        }
        if card.choose.is_some() {
            self.choose_pictures(ctx, window, &mut card, waiting);
            self.layer = Layer::Show(card);
            return;
        }
        self.run_preview(ctx, &mut card, &known);
        let out = self.show_card_ui(ctx, window, &mut card, &known, waiting);
        let close = out.close;
        if out.hear {
            self.hear_preview(&mut card, &known);
        }
        self.show_card_chose(ctx, &mut card, out);
        if close {
            self.videos.releases.extend(card.clips.stop());
            self.show_closed();
        } else if !self.layer.is_open() {
            self.layer = Layer::Show(card);
        }
    }

    /// The files the show plays, one after the other, with their lengths.
    fn playlist(&self, card: &Card, known: &[Known]) -> Vec<(PathBuf, f64)> {
        let ticked = ticked_pieces(&self.show.ticked, &card.pieces, known);
        (0..card.plan.rounds.max(1))
            .flat_map(|_| ticked.iter())
            .map(|(path, piece)| ((*path).clone(), piece.seconds))
            .collect()
    }

    /// The preview from the start with its music, or silent again.
    fn hear_preview(&mut self, card: &mut Card, known: &[Known]) {
        if card.hearing.take().is_some() {
            return;
        }
        let files = self.playlist(card, known);
        if files.is_empty() {
            return;
        }
        match Music::new(files.clone(), self.videos.volume, Audio::Device) {
            Ok(music) => {
                music.play(true);
                card.at = 0.0;
                card.hearing = Some((files, music));
            }
            Err(err) => self.notice = Some(Notice::error(err)),
        }
    }

    /// The preview's clock: a frame on, with the music where it is heard, and round again.
    fn run_preview(&mut self, ctx: &egui::Context, card: &mut Card, known: &[Known]) {
        // Other pieces: the music begins again with them.
        if let Some((files, _)) = &card.hearing
            && *files != self.playlist(card, known)
        {
            card.hearing = None;
            self.hear_preview(card, known);
        }
        let dt = ctx.input(|i| f64::from(i.unstable_dt));
        let music = card.hearing.as_ref().map(|(_, music)| music);
        card.at = follow(card.at, dt, music);
        if card.at >= card.plan.seconds {
            card.at = 0.0;
            if let Some(music) = music {
                music.seek(0.0);
            }
        }
        if let Some(music) = music {
            music.set_volume(self.videos.volume * card.plan.sound(card.at, |_| false).0);
        }
        let scale = ctx.pixels_per_point();
        let how = Rolling {
            at: card.at,
            paused: false,
            target: PREVIEW.map(|side| (side * scale).round() as u32),
            speaks: false,
            volume: 0.0,
        };
        let gone = card
            .clips
            .roll(ctx, &card.plan, &card.stage, &card.shots, &how);
        self.videos.releases.extend(gone);
        let _ = self.videos_released();
    }

    /// What the card holds is let go; the pieces' bars stay for the next time.
    fn show_closed(&mut self) {
        if let Some(library) = &self.show.library {
            library.listen(std::iter::empty());
        }
    }

    fn renew_plan(&mut self, card: &mut Card, known: &[Known]) {
        if let Some(rx) = &card.details {
            match rx.try_recv() {
                Ok(details) => {
                    for (shot, detail) in card.shots.iter_mut().zip(details) {
                        shot.portrait = detail.portrait;
                        if let Some(seconds) = detail.seconds.filter(|_| shot.video.is_some()) {
                            shot.video = Some(seconds);
                        }
                    }
                    card.details = None;
                    card.looked = true;
                    card.stale = true;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    card.details = None;
                    card.looked = true;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let ready = known
            .iter()
            .filter(|known| !matches!(known, Known::Waiting))
            .count();
        if !card.stale && ready == card.known {
            return;
        }
        card.known = ready;
        card.stale = false;
        let ticked = ticked_pieces(&self.show.ticked, &card.pieces, known);
        let even;
        let pieces: Vec<&Piece> = if ticked.is_empty() {
            even = Piece::even(card.shots.len());
            vec![&even]
        } else {
            ticked.iter().map(|(_, piece)| piece.as_ref()).collect()
        };
        let wish = Wish {
            style: self.show.style,
            tempo: self.show.tempo,
            whole: card.from != From::Shown,
        };
        let new = Arc::new(plan(&card.shots, &pieces, &wish));
        let gone = card.clips.follow(&new, &card.stage);
        self.videos.releases.extend(gone);
        card.plan = new;
        card.proposal = None;
        if card.plan.missing <= 0.0 || ticked.is_empty() {
            return;
        }
        // The shortest piece that is long enough, else the longest.
        let others: Vec<(&PathBuf, &Arc<Piece>)> = card
            .pieces
            .iter()
            .zip(known)
            .filter(|(path, _)| !self.show.ticked.contains(*path))
            .filter_map(|(path, known)| match known {
                Known::Ready(piece) if !piece.bars.is_empty() => Some((path, piece)),
                _ => None,
            })
            .collect();
        let length = |(_, piece): &&(&PathBuf, &Arc<Piece>)| piece.seconds;
        let by_length = |a: &&(&PathBuf, &Arc<Piece>), b: &&(&PathBuf, &Arc<Piece>)| {
            length(a).total_cmp(&length(b))
        };
        let best = others
            .iter()
            .filter(|other| length(other) >= card.plan.missing * 0.95)
            .min_by(by_length)
            .or_else(|| others.iter().max_by(by_length));
        if let Some((path, piece)) = best {
            let mut more = pieces.clone();
            more.push(piece);
            let all = plan(&card.shots, &more, &wish).missing <= 0.0;
            card.proposal = Some(((*path).clone(), piece.seconds, all));
        }
    }

    fn show_card_ui(
        &mut self,
        ctx: &egui::Context,
        window: Rect,
        card: &mut Card,
        known: &[Known],
        waiting: bool,
    ) -> card::Output {
        let t = i18n::t();
        let line = show_line(card, waiting);
        let videos = card.shots.iter().any(|shot| shot.video.is_some());
        let note = if let Some((path, seconds, all)) = &card.proposal {
            let length = clock(Duration::from_secs_f64(*seconds));
            Some((t.show_suggest)(&stem(path), &length, *all))
        } else if card.plan.rounds > 1 {
            Some((t.show_rounds)(card.plan.rounds))
        } else if card.online > 0 {
            Some((t.show_online)(card.online))
        } else {
            None
        };
        // A photo each of different scenes, without a flaw: they stay the same for the card.
        let mut scenes = HashSet::new();
        let samples = card.shots.iter().zip(&card.sources);
        let samples = samples
            .filter(|(shot, _)| shot.flaw.is_none() && shot.video.is_none())
            .filter(|(shot, _)| scenes.insert(shot.scene))
            .take(4)
            .filter_map(|(_, source)| self.thumbs.get_or_request(&source.path))
            .collect();
        let heard = !self.playlist(card, known).is_empty();
        let at = card.at;
        let mut view = card::View {
            from: From::ALL
                .iter()
                .enumerate()
                .map(|(i, from)| {
                    let count = self.show_photos(*from).len();
                    let label = format!("{} · {count}", t.show_from[i]);
                    choice(&label, t.show_from_hints[i], card.from == *from, count > 0)
                })
                .collect(),
            styles: Style::ALL
                .iter()
                .zip(t.show_styles.iter().zip(t.show_style_hints))
                .map(|(style, (label, hint))| choice(label, hint, self.show.style == *style, true))
                .collect(),
            tempos: Tempo::ALL
                .iter()
                .zip(t.show_tempos)
                .map(|(tempo, label)| choice(label, t.show_tempo, self.show.tempo == *tempo, true))
                .collect(),
            sounds: [false, true]
                .into_iter()
                .zip(t.show_sounds)
                .map(|(on, label)| {
                    let hint = if !videos {
                        t.show_no_videos
                    } else {
                        t.show_sound_hint
                    };
                    let on = self.show.video_sound == on;
                    choice(label, hint, on, videos)
                })
                .collect(),
            folder: self.show.folder.as_deref(),
            pieces: card
                .pieces
                .iter()
                .zip(known)
                .map(|(path, known)| PieceRow {
                    name: stem(path),
                    hint: match known {
                        Known::Ready(piece) => piece.bpm.map(|bpm| format!("{bpm:.0} BPM")),
                        _ => None,
                    },
                    artist: builtin::artist(path),
                    info: match known {
                        Known::Waiting => "…".to_owned(),
                        Known::Ready(piece) => clock(Duration::from_secs_f64(piece.seconds)),
                        Known::Failed => t.show_unplayable.to_owned(),
                    },
                    ticked: self.show.ticked.contains(path),
                    readable: !matches!(known, Known::Failed),
                })
                .collect(),
            line,
            note,
            proposes: card.proposal.is_some(),
            samples,
            search: &mut card.search,
            at,
            seconds: card.plan.seconds,
            hearing: heard.then_some(card.hearing.is_some()),
            title: &mut card.title,
            blocked: (card.plan.slots.is_empty() && !waiting).then_some(t.no_match),
        };
        let (plan, stage, sources) = (&card.plan, &card.stage, &card.sources);
        let (shots, clips) = (&card.shots, &card.clips);
        let (style, thumbs) = (self.show.style, &self.thumbs);
        let out = card::show(ctx, window, &mut view, |ui, picture, strip| {
            let painter = ui.painter().with_clip_rect(picture);
            painter.rect_filled(picture, theme::radius::MD, Color32::BLACK);
            let ppp = ui.ctx().pixels_per_point();
            let target = [
                (picture.width() * ppp).round().max(1.0) as u32,
                (picture.height() * ppp).round().max(1.0) as u32,
            ];
            if let Some(slot) = plan.at(at) {
                stage.want(plan, slot, target);
            }
            paint_sprites(&painter, plan, style, at, picture, stage, |shot| {
                clips.texture(plan, shot)
            });
            paint_strip(ui, strip, plan, at, |shot| {
                let thumb = thumbs.get_or_request(&sources[shot].path);
                (thumb, shots[shot].video.is_some())
            });
        });
        // The preview runs.
        if !card.plan.slots.is_empty() {
            ctx.request_repaint();
        }
        out
    }

    /// The grid with every picture: which of them are in the show.
    fn choose_pictures(
        &mut self,
        ctx: &egui::Context,
        window: Rect,
        card: &mut Card,
        waiting: bool,
    ) {
        let t = i18n::t();
        let Some(choose) = &card.choose else { return };
        let inside = in_show(card);
        let videos = card.shots.iter().filter(|shot| shot.video.is_some());
        let all = card.shots.len();
        let counts = [all, inside.len(), all - inside.len(), videos.count()];
        let why: HashMap<usize, LeftOut> = card.plan.left_out.iter().copied().collect();
        let cell = |index: usize| {
            let Some(&shot) = choose.shown.get(index) else {
                return show_choose::Cell::default();
            };
            let what = &card.shots[shot];
            let why = why.get(&shot).and_then(|why| match why {
                LeftOut::ByHand => what.flaw,
                _ => Some(*why),
            });
            let path = &card.sources[shot].path;
            show_choose::Cell {
                name: library::file_name_lossy(path),
                inside: inside.contains(&shot),
                why: why.map(|why| t.show_reasons[why as usize]),
                video: what.video.map(|s| clock(Duration::from_secs_f64(s))),
                thumb: self.thumbs.get_or_request(path),
            }
        };
        let view = show_choose::View {
            tabs: t
                .show_choose_tabs
                .iter()
                .zip(counts)
                .enumerate()
                .map(|(i, (label, count))| {
                    let label = format!("{label} · {count}");
                    choice(&label, "", choose.tab == i, count > 0)
                })
                .collect(),
            line: show_line(card, waiting),
            by_hand: card.by_hand,
            waiting,
            count: choose.shown.len(),
            cursor: choose.cursor,
            follow: choose.follow,
            cell: &cell,
        };
        let out = show_choose::show(ctx, window, &view);
        let changed = out.change.and_then(|(index, up_to)| {
            let last = choose.last.filter(|_| up_to);
            let from = last.unwrap_or(index);
            // All up to here become what the last one became.
            let now = inside.contains(choose.shown.get(from)?);
            let put_in = if last.is_some() { now } else { !now };
            let range = from.min(index)..=from.max(index);
            Some((choose.shown.get(range)?.to_vec(), put_in))
        });
        if let Some(choose) = &mut card.choose {
            choose.follow = false;
            choose.cursor = out.cursor.unwrap_or(choose.cursor);
            if let Some((index, _)) = out.change {
                choose.last = Some(index);
            }
        }
        if let Some((shots, put_in)) = changed {
            self.choose_by_hand(card, &shots, put_in);
        }
        if out.auto {
            card.by_hand = false;
            self.show.chosen.remove(&card.from);
            for shot in &mut card.shots {
                shot.by_hand = None;
            }
            card.stale = true;
        }
        if let Some(tab) = out.tab {
            show_tab(card, tab);
        }
        if out.done {
            card.choose = None;
        }
    }

    /// Puts `shots` in or takes them out. From the first change on the choice is the user's:
    /// all others stay where they are.
    fn choose_by_hand(&mut self, card: &mut Card, shots: &[usize], put_in: bool) {
        if !card.by_hand {
            card.by_hand = true;
            let inside = in_show(card);
            for (index, shot) in card.shots.iter_mut().enumerate() {
                shot.by_hand = Some(inside.contains(&index));
            }
        }
        for shot in shots {
            card.shots[*shot].by_hand = Some(put_in);
        }
        card.stale = true;
        let of: Vec<PathBuf> = card.sources.iter().map(|s| s.path.clone()).collect();
        let inside = of.iter().zip(&card.shots);
        let inside = inside.filter(|(_, shot)| shot.by_hand == Some(true));
        let inside = inside.map(|(path, _)| path.clone()).collect();
        self.show.chosen.insert(card.from, Chosen { of, inside });
    }

    fn show_card_chose(&mut self, ctx: &egui::Context, card: &mut Card, out: card::Output) {
        if let Some(from) = out.from.and_then(|i| From::ALL.get(i)) {
            let mut other = self.show_card(ctx, *from);
            other.title = std::mem::take(&mut card.title);
            other.pieces = std::mem::take(&mut card.pieces);
            other.dropped = std::mem::take(&mut card.dropped);
            other.search = std::mem::take(&mut card.search);
            self.videos.releases.extend(card.clips.stop());
            *card = other;
        }
        if let Some(style) = out.style.and_then(|i| Style::ALL.get(i)) {
            self.show.style = *style;
            self.db.put_setting(STYLE, style.id());
            card.stale = true;
        }
        if let Some((i, tempo)) = out.tempo.and_then(|i| Some((i, Tempo::ALL.get(i)?))) {
            self.show.tempo = *tempo;
            self.db.put_setting(TEMPO, &i.to_string());
            card.stale = true;
        }
        if let Some(sound) = out.sound {
            self.show.video_sound = sound == 1;
            self.db.put_flag(SOUND, sound == 1);
        }
        let added = out
            .add
            .then(|| card.proposal.take())
            .flatten()
            .map(|(path, _, _)| path);
        let toggled = out.piece.and_then(|i| card.pieces.get(i).cloned());
        if let Some(path) = added.or(toggled) {
            if !self.show.ticked.remove(&path) {
                self.show.ticked.insert(path);
            }
            self.keep_ticked(card);
            self.listen(card);
            card.stale = true;
        }
        if out.choose {
            card.hearing = None;
            self.videos.releases.extend(card.clips.stop());
            show_tab(card, 0);
            // It opens where the preview is.
            let slot = card.plan.at(card.at).and_then(|i| card.plan.slots.get(i));
            if let (Some(choose), Some(slot)) = (&mut card.choose, slot) {
                choose.cursor = slot.shots[0];
            }
        }
        if let Some(to) = out.seek {
            // The start of the picture there, so it is seen whole.
            let slot = card.plan.at(to).and_then(|i| card.plan.slots.get(i));
            card.at = slot.map_or(to, |slot| slot.start);
            if let Some((_, music)) = &card.hearing {
                music.seek(card.at);
            }
        }
        if !out.seen.is_empty() && card.seen != out.seen {
            card.seen = out.seen;
            self.listen(card);
        }
        if out.pick_folder {
            let mut dialog = rfd::FileDialog::new().set_title(i18n::t().show_folder_pick);
            let start = self.show.folder.clone().or_else(crate::paths::music_dir);
            if let Some(dir) = start {
                dialog = dialog.set_directory(dir);
            }
            if let Some(dir) = dialog.pick_folder() {
                self.set_music_folder(dir);
                self.list_pieces(ctx, card);
                self.keep_ticked(card);
            }
        }
        card.start |= out.start;
    }

    fn start_show(&mut self, ctx: &egui::Context, card: &Card, known: &[Known]) {
        let files = self.playlist(card, known);
        let music = if files.is_empty() {
            None
        } else {
            match Music::new(files, self.videos.volume, Audio::Device) {
                Ok(music) => Some(music),
                Err(err) => {
                    self.notice = Some(Notice::error(err));
                    None
                }
            }
        };
        let (now, was_fullscreen) =
            ctx.input(|i| (i.time, i.viewport().fullscreen.unwrap_or(false)));
        if !was_fullscreen {
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));
        }
        log::info!(
            "photo show: {} pictures in {:.0} s, {:?}",
            card.plan.photos(),
            card.plan.seconds,
            self.show.style
        );
        self.show.running = Some(Box::new(Running {
            plan: Arc::clone(&card.plan),
            stage: self.show_stage(ctx, card.sources.clone(), true),
            music,
            at: 0.0,
            opened: now,
            started: false,
            paused: false,
            muted: false,
            scrubbing: false,
            moved: f64::NEG_INFINITY,
            clips: Clips::default(),
            was_fullscreen,
            silent_told: false,
            _awake: Awake::new(),
        }));
        ctx.request_repaint();
    }

    /// Back to the card – or, when something else took its place, to that.
    pub(super) fn end_show(&mut self, ctx: &egui::Context) {
        let Some(mut running) = self.show.running.take() else {
            return;
        };
        self.videos.releases.extend(running.clips.stop());
        if !running.was_fullscreen {
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        }
        if let Layer::Show(card) = &mut self.layer {
            card.at = 0.0;
        }
    }

    /// Cerno ends: the show's files are closed with the videos'.
    pub(super) fn stop_show_for_exit(&mut self) {
        if let Some(mut running) = self.show.running.take() {
            self.videos.releases.extend(running.clips.stop());
        }
        if let Layer::Show(card) = &mut self.layer {
            self.videos.releases.extend(card.clips.stop());
        }
        self.show.library = None;
    }

    /// `Space`, the gamepad's `A`.
    pub(super) fn pause_show(&mut self) {
        if let Some(running) = &mut self.show.running {
            running.pause();
        }
    }

    /// The next picture, or the one before.
    pub(super) fn skip_show(&mut self, ctx: &egui::Context, on: bool) {
        let Some(running) = &mut self.show.running else {
            return;
        };
        let now = running.plan.at(running.at).unwrap_or(0);
        let slots = &running.plan.slots;
        if on && now + 1 >= slots.len() {
            self.end_show(ctx);
            return;
        }
        // A moment into a picture "back" is its start.
        let into = slots.get(now).is_some_and(|s| running.at - s.start > 1.5);
        let to = if on {
            now + 1
        } else if into {
            now
        } else {
            now.saturating_sub(1)
        };
        let to = slots.get(to).map_or(0.0, |slot| slot.start);
        self.jump_show(to, true);
    }

    fn jump_show(&mut self, to: f64, exact: bool) {
        let Some(running) = &mut self.show.running else {
            return;
        };
        running.at = to.clamp(0.0, running.plan.seconds);
        running.scrubbing = !exact;
        if exact && let Some(music) = &running.music {
            music.seek(running.at);
        }
        self.videos.releases.extend(running.clips.stop());
    }

    /// One frame of the show: it has the window to itself.
    pub(super) fn run_show(&mut self, ui: &mut egui::Ui, window: Rect) {
        let ctx = ui.ctx().clone();
        // Something needs an answer (Cerno is being closed): the show makes way.
        if !matches!(self.layer, Layer::Show(_)) {
            self.end_show(&ctx);
            return;
        }
        self.pressed.tabs.clear();
        self.pressed.details_cycles.clear();
        self.show_keys(&ctx);
        // A photo read meanwhile must not stutter.
        self.analyzer.pause();
        let _ = self.videos_released();
        let ppp = ctx.pixels_per_point();
        let target = [
            (window.width() * ppp).round().max(1.0) as u32,
            (window.height() * ppp).round().max(1.0) as u32,
        ];
        let (now, dt) = ctx.input(|i| (i.time, f64::from(i.unstable_dt)));
        let volume = self.videos.volume;
        let speaks = self.show.video_sound;
        let style = self.show.style;
        let Layer::Show(card) = &self.layer else {
            return;
        };
        let Some(running) = &mut self.show.running else {
            return;
        };
        let slot = running.plan.at(running.at).unwrap_or(0);
        running.stage.want(&running.plan, slot, target);
        if !running.started {
            let first = running.plan.slots.first();
            let ready = first.is_none_or(|slot| running.stage.settled(&slot.shots));
            if ready || now - running.opened > FIRST_PICTURE {
                running.started = true;
                if let Some(music) = &running.music {
                    music.play(!running.paused);
                }
            }
        } else if !running.paused && !running.scrubbing {
            running.at = follow(running.at, dt, running.music.as_ref());
        }
        if running.at >= running.plan.seconds {
            self.end_show(&ctx);
            return;
        }
        let is_video = |shot: usize| card.shots.get(shot).is_some_and(|s| s.video.is_some());
        let (music_level, voice) = running
            .plan
            .sound(running.at, |shot| speaks && is_video(shot));
        let loud = if running.muted { 0.0 } else { volume };
        if let Some(music) = &running.music {
            music.set_volume(loud * music_level);
            if music.silent() && !running.silent_told {
                running.silent_told = true;
                self.notice = Some(Notice::hint(i18n::t().show_silent));
            }
        }
        let how = Rolling {
            at: running.at,
            paused: running.paused,
            target,
            speaks,
            volume: loud * voice,
        };
        let gone = running
            .clips
            .roll(&ctx, &running.plan, &running.stage, &card.shots, &how);
        self.videos.releases.extend(gone);

        ui.painter().rect_filled(window, 0.0, Color32::BLACK);
        let clips = &running.clips;
        let plan = &running.plan;
        paint_sprites(
            &ui.painter().with_clip_rect(window),
            plan,
            style,
            running.at,
            window,
            &running.stage,
            |shot| clips.texture(plan, shot),
        );
        paint_title(ui, window, style, &card.title, running.at, plan);

        // The bar while the pointer moves; the show itself has nothing on it.
        if ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_down())
            && now - running.opened > 0.5
        {
            running.moved = now;
        }
        let rests = now - running.moved > RESTS && !running.paused;
        let controls = Controls {
            playing: !running.paused,
            position: Duration::from_secs_f64(running.at),
            duration: Some(Duration::from_secs_f64(running.plan.seconds)),
            volume,
            muted: running.muted,
            opacity: if rests { 0.0 } else { 1.0 },
            arrows: true,
            end: Some(i18n::t().show_end),
        };
        let out = video_controls::show(ui, window, &controls, Id::unique("photo-show"));
        if out.hovered {
            running.moved = now;
        } else if rests {
            ctx.set_cursor_icon(CursorIcon::None);
        }
        if out.mute {
            running.muted = !running.muted;
        }
        if out.toggle {
            running.pause();
        }
        if let Some((to, exact)) = out.seek {
            self.jump_show(to.as_secs_f64(), exact);
        }
        if let Some(volume) = out.volume {
            self.set_show_volume(volume);
        }
        if out.end {
            self.end_show(&ctx);
        }
        ctx.request_repaint();
    }

    fn set_show_volume(&mut self, volume: f32) {
        self.set_video_volume(Some(volume.clamp(0.0, 1.0)), None);
        if let Some(running) = &mut self.show.running {
            running.muted = false;
        }
    }

    fn show_keys(&mut self, ctx: &egui::Context) {
        let key = |key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        if key(Key::Space) {
            self.pause_show();
        }
        if key(Key::ArrowRight) {
            self.skip_show(ctx, true);
        }
        if key(Key::ArrowLeft) {
            self.skip_show(ctx, false);
        }
        if key(Key::Home) {
            self.jump_show(0.0, true);
        }
        let step = f32::from(i8::from(key(Key::ArrowUp)) - i8::from(key(Key::ArrowDown)));
        if step != 0.0 {
            self.set_show_volume(self.videos.volume + step * VOLUME_STEP);
        }
        if key(Key::Escape) || key(Key::T) || key(Key::F11) {
            self.end_show(ctx);
        }
    }
}

impl Running {
    fn pause(&mut self) {
        self.paused = !self.paused;
        if let Some(music) = self.music.as_ref().filter(|_| self.started) {
            music.play(!self.paused);
        }
        self.clips.toggle();
    }
}

fn choice(label: &str, hint: &'static str, on: bool, enabled: bool) -> Choice {
    Choice {
        label: label.to_owned(),
        hint,
        on,
        enabled,
    }
}

/// The shots in the show.
fn in_show(card: &Card) -> HashSet<usize> {
    let slots = card.plan.slots.iter();
    slots.flat_map(|slot| &slot.shots).copied().collect()
}

/// `2:44 · 58 of 1516 photos · 14 of 168 videos`.
fn show_line(card: &Card, waiting: bool) -> String {
    let t = i18n::t();
    if waiting {
        return t.show_listening.to_owned();
    }
    let is_video = |shot: &usize| card.shots[*shot].video.is_some();
    let inside = in_show(card);
    let videos = inside.iter().filter(|shot| is_video(shot)).count();
    let all = (0..card.shots.len()).filter(is_video).count();
    (t.show_line)(
        &clock(Duration::from_secs_f64(card.plan.seconds)),
        inside.len() - videos,
        card.shots.len() - all,
        videos,
        all,
    )
}

/// The grid on one of its tabs: every picture, those in the show, those out of it, the videos.
fn show_tab(card: &mut Card, tab: usize) {
    let inside = in_show(card);
    let shown = (0..card.shots.len())
        .filter(|shot| match tab {
            0 => true,
            1 => inside.contains(shot),
            2 => !inside.contains(shot),
            _ => card.shots[*shot].video.is_some(),
        })
        .collect();
    card.choose = Some(Choose {
        tab,
        shown,
        cursor: 0,
        follow: true,
        last: None,
    });
}

/// The show's place a frame later: the clock runs on its own and leans on the music's, so
/// nothing jumps between two reports of the sound output.
fn follow(at: f64, dt: f64, music: Option<&Music>) -> f64 {
    let on = at + dt.clamp(0.0, 0.25);
    match music.filter(|music| !music.ended()) {
        Some(music) => {
            let heard = music.position();
            if (heard - on).abs() > 0.2 {
                heard
            } else {
                on + (heard - on) * 0.1
            }
        }
        None => on,
    }
}

/// The pieces ticked and known, in the list's order.
fn ticked_pieces<'a>(
    ticked: &HashSet<PathBuf>,
    pieces: &'a [PathBuf],
    known: &[Known],
) -> Vec<(&'a PathBuf, Arc<Piece>)> {
    pieces
        .iter()
        .zip(known)
        .filter(|(path, _)| ticked.contains(*path))
        .filter_map(|(path, known)| match known {
            Known::Ready(piece) if !piece.bars.is_empty() => Some((path, Arc::clone(piece))),
            _ => None,
        })
        .collect()
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The pictures of a moment; `video` gives a playing video's frame.
fn paint_sprites(
    painter: &egui::Painter,
    plan: &Plan,
    style: Style,
    at: f64,
    room: Rect,
    stage: &Stage,
    video: impl Fn(usize) -> Option<egui::TextureHandle>,
) {
    let mut loaded: HashMap<usize, Option<Arc<stage::Loaded>>> = HashMap::new();
    let near = plan.at(at).unwrap_or(0);
    let around = near.saturating_sub(3)..(near + 4).min(plan.slots.len());
    for slot in plan.slots.get(around).unwrap_or_default() {
        for shot in &slot.shots {
            loaded.insert(*shot, stage.get(*shot));
        }
    }
    let known = |shot: usize| loaded.get(&shot).and_then(Option::as_ref);
    for sprite in draw::sprites(plan, style, at, room, |shot| known(shot).map(|l| l.picture)) {
        let Some(loaded) = known(sprite.shot) else {
            continue;
        };
        let texture = video(sprite.shot).unwrap_or_else(|| loaded.texture.clone());
        painter.image(
            texture.id(),
            sprite.rect,
            sprite.uv,
            Color32::WHITE.gamma_multiply(sprite.alpha),
        );
    }
}

/// The next half minute as thumbnails, as wide as each picture shows.
fn paint_strip(
    ui: &egui::Ui,
    room: Rect,
    plan: &Plan,
    at: f64,
    thumb: impl Fn(usize) -> (Option<egui::TextureHandle>, bool),
) {
    let painter = ui.painter().with_clip_rect(room);
    let Some(now) = plan.at(at) else { return };
    let scale = f64::from(room.width()) / card::STRIP_SECONDS;
    for slot in &plan.slots[now..] {
        let from = room.left() + ((slot.start - at) * scale) as f32;
        let to = room.left() + ((slot.end - at) * scale) as f32 - 2.0;
        if from > room.right() {
            break;
        }
        let rect = Rect::from_min_max(egui::pos2(from, room.top()), egui::pos2(to, room.bottom()));
        painter.rect_filled(rect, theme::radius::SM, tokens::SURFACE_MUTED);
        let Some((texture, video)) = slot.shots.first().map(|shot| thumb(*shot)) else {
            continue;
        };
        if let Some(texture) = texture {
            card::cover(&painter, rect, &texture);
        }
        if video {
            icons::play(&painter, rect.center(), 9.0);
        }
    }
}

/// The title over the first pictures.
fn paint_title(ui: &egui::Ui, window: Rect, style: Style, title: &str, at: f64, plan: &Plan) {
    const SHOWS: f64 = 4.5;
    let title = title.trim();
    if title.is_empty() || at > SHOWS || plan.seconds < SHOWS * 2.0 {
        return;
    }
    let alpha = ((at - 0.5) / 0.6).min((SHOWS - at) / 0.8).clamp(0.0, 1.0) as f32;
    let large = style == Style::Pulse;
    let (share, anchor, place) = if large {
        (0.11, egui::Align2::CENTER_CENTER, window.center())
    } else {
        let edge = window.height() * 0.07;
        let corner = window.left_bottom() + egui::vec2(edge, -edge);
        (0.045, egui::Align2::LEFT_BOTTOM, corner)
    };
    // As wide as the window allows.
    let painter = ui.painter();
    let mut size = window.height() * share;
    let font = |size| FontId::new(size, theme::semibold());
    let width = painter
        .layout_no_wrap(title.to_owned(), font(size), Color32::WHITE)
        .size()
        .x;
    size *= (window.width() * 0.86 / width.max(1.0)).min(1.0);
    // A soft shade round the letters, readable on a bright sky: rings, each fainter outside.
    let shade = Color32::from_black_alpha((16.0 * alpha) as u8);
    for ring in [0.02, 0.05, 0.08] {
        for step in 0..8 {
            let shift = egui::Vec2::angled(step as f32 * std::f32::consts::FRAC_PI_4);
            painter.text(
                place + shift * size * ring,
                anchor,
                title,
                font(size),
                shade,
            );
        }
    }
    let light = Color32::WHITE.gamma_multiply(alpha);
    painter.text(place, anchor, title, font(size), light);
}

#[cfg(test)]
mod tests {
    use super::super::harness::Harness;
    use super::*;

    fn card(h: &Harness) -> &Card {
        match &h.app.layer {
            Layer::Show(card) => card,
            _ => panic!("no card"),
        }
    }

    /// Frames until `done`, the threads get their time.
    fn wait(h: &mut Harness, done: impl Fn(&Harness) -> bool) {
        for _ in 0..400 {
            h.frame(Vec::new());
            if done(h) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("not done");
    }

    #[test]
    fn t_opens_the_card_and_enter_runs_the_show_without_music() {
        let mut h = Harness::new(5);
        h.press(Key::T, Modifiers::NONE);
        assert_eq!(h.layer(), "show");
        wait(&mut h, |h| card(h).details.is_none());
        assert_eq!(card(&h).plan.photos(), 5);
        assert_eq!(card(&h).from, From::Shown);
        h.press(Key::Enter, Modifiers::NONE);
        wait(&mut h, |h| {
            h.app.show.running.as_ref().is_some_and(|r| r.started)
        });
        let slot = |h: &Harness| {
            let running = h.app.show.running.as_ref().expect("running");
            running.plan.at(running.at)
        };
        h.press(Key::ArrowRight, Modifiers::NONE);
        assert_eq!(slot(&h), Some(1));
        h.press(Key::ArrowLeft, Modifiers::NONE);
        assert_eq!(slot(&h), Some(0));
        // Marks rest, `Space` pauses.
        h.press(Key::Num5, Modifiers::NONE);
        assert_eq!(h.rating_of(0), None);
        h.press(Key::Space, Modifiers::NONE);
        let at = |h: &Harness| h.app.show.running.as_ref().map(|r| r.at);
        let paused = at(&h);
        h.settle();
        assert_eq!(at(&h), paused);
        // `Esc` goes back to the card, again to the photo.
        h.press(Key::Escape, Modifiers::NONE);
        assert!(!h.app.show_runs());
        assert_eq!(h.layer(), "show");
        h.press(Key::Escape, Modifiers::NONE);
        assert_eq!(h.layer(), "none");
    }

    #[test]
    fn the_show_ends_on_its_own() {
        let mut h = Harness::new(2);
        h.press(Key::T, Modifiers::NONE);
        h.press(Key::Enter, Modifiers::NONE);
        wait(&mut h, |h| h.app.show_runs());
        if let Some(running) = &mut h.app.show.running {
            running.started = true;
            running.at = running.plan.seconds - 0.01;
        }
        h.settle();
        assert!(!h.app.show_runs());
        assert_eq!(h.layer(), "show");
    }

    /// The selection comes whole, the photos shown lose the rejected one – until it is
    /// ticked in the list.
    #[test]
    fn a_rejected_photo_stays_out_until_ticked() {
        let mut h = Harness::new(4);
        h.press(Key::X, Modifiers::NONE);
        h.press(Key::T, Modifiers::NONE);
        h.settle();
        assert_eq!(card(&h).plan.left_out, vec![(0, LeftOut::Rejected)]);
        // In the grid a click puts it in; the others stay as they are.
        h.press(Key::L, Modifiers::NONE);
        h.press(Key::Home, Modifiers::NONE);
        h.press(Key::Space, Modifiers::NONE);
        h.settle();
        assert_eq!(card(&h).plan.photos(), 4);
        h.press(Key::ArrowRight, Modifiers::NONE);
        h.press(Key::Space, Modifiers::NONE);
        h.settle();
        assert_eq!(card(&h).plan.left_out, vec![(1, LeftOut::ByHand)]);
        h.press(Key::Enter, Modifiers::NONE);
        assert!(card(&h).choose.is_none() && !h.app.show_runs());
        // It is still chosen when the card opens again, and `Shift` takes all up to a click.
        h.press(Key::Escape, Modifiers::NONE);
        h.press(Key::T, Modifiers::NONE);
        h.settle();
        assert_eq!(card(&h).plan.left_out, vec![(1, LeftOut::ByHand)]);
        h.press(Key::L, Modifiers::NONE);
        h.press(Key::Home, Modifiers::NONE);
        h.press(Key::ArrowRight, Modifiers::NONE);
        h.press(Key::Space, Modifiers::NONE);
        h.press(Key::Space, Modifiers::NONE);
        h.press(Key::End, Modifiers::NONE);
        h.press(Key::Space, Modifiers::SHIFT);
        h.settle();
        assert_eq!(card(&h).plan.photos(), 1);
        h.press(Key::Home, Modifiers::NONE);
        h.press(Key::ArrowRight, Modifiers::NONE);
        h.press(Key::Space, Modifiers::NONE);
        h.press(Key::End, Modifiers::NONE);
        h.press(Key::Space, Modifiers::SHIFT);
        h.press(Key::Escape, Modifiers::NONE);
        h.settle();
        assert_eq!(card(&h).plan.photos(), 4);
        let ctx = h.ctx.clone();
        // A click on the line of the whole show goes there.
        let to = card(&h).plan.slots[2].start;
        let Layer::Show(mut open) = std::mem::take(&mut h.app.layer) else {
            panic!("no card");
        };
        let seek = card::Output {
            seek: Some(to + 0.1),
            ..Default::default()
        };
        h.app.show_card_chose(&ctx, &mut open, seek);
        assert_eq!(open.at, to);
        h.app.layer = Layer::Show(open);
        h.press(Key::Escape, Modifiers::NONE);

        h.press(Key::A, Modifiers::COMMAND);
        h.press(Key::T, Modifiers::NONE);
        h.settle();
        assert_eq!(card(&h).from, From::Selection);
        assert_eq!(card(&h).plan.photos(), 4, "a selection comes whole");
    }

    /// Two pieces known: the ticked one is too short, the other is proposed and added.
    #[test]
    fn a_longer_piece_is_proposed() {
        let mut h = Harness::new(40);
        let dir = h.dir.join("music");
        std::fs::create_dir_all(&dir).expect("folder");
        for name in ["a.mp3", "b.mp3"] {
            std::fs::write(dir.join(name), b"no music").expect("file");
        }
        let library = Library::new(&h.ctx);
        library.put(&dir.join("a.mp3"), Piece::even(5));
        library.put(&dir.join("b.mp3"), Piece::even(50));
        h.app.show.library = Some(library);
        h.app.show.folder = Some(dir.clone());
        h.press(Key::T, Modifiers::NONE);
        wait(&mut h, |h| card(h).details.is_none());
        h.settle();
        assert!(!card(&h).plan.left_out.is_empty());
        let proposal = card(&h).proposal.clone().expect("a proposal");
        assert_eq!((proposal.0, proposal.2), (dir.join("b.mp3"), true));
        let ctx = h.ctx.clone();
        let Layer::Show(mut open) = std::mem::take(&mut h.app.layer) else {
            panic!("no card");
        };
        let add = card::Output {
            add: true,
            ..Default::default()
        };
        h.app.show_card_chose(&ctx, &mut open, add);
        h.app.layer = Layer::Show(open);
        h.settle();
        assert_eq!(card(&h).plan.photos(), 40);
        // The style is remembered.
        h.press(Key::ArrowRight, Modifiers::NONE);
        assert_eq!(Show::restore(&h.app.db).style, Style::Glide);
        assert_eq!(Show::restore(&h.app.db).ticked.len(), 2);
    }
}
