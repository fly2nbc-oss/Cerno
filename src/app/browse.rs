//! Opening a folder, building the view (sort, filter, pending deletions) and moving
//! through it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use eframe::egui::{self, ViewportCommand};

use crate::analysis::manifest::Pack;
use crate::i18n;
use crate::library::{self, Library};
use crate::ui::viewer;
use crate::view::{self, Facts, FilterKind, Percentiles, View, ViewOptions};

use super::layer::Layer;
use super::notice::Notice;
use super::{CLIP_OFFER_SHOWN, CernoApp};

/// The open folder.
/// What a folder – or the pinned photos of every folder – brought to show
/// (`CernoApp::take_library`).
pub(super) struct Taken {
    pub(super) dir: Option<PathBuf>,
    pub(super) collection: bool,
    /// Every file found, riders too, as the listing had them.
    pub(super) scanned: Arc<Vec<PathBuf>>,
    pub(super) stamps: Vec<Option<crate::db::FileStamp>>,
    /// The files kept online only (`crate::cloud`), riders too.
    pub(super) cloud: HashSet<PathBuf>,
    /// The photos to show, riders taken out.
    pub(super) paths: Vec<PathBuf>,
    pub(super) pairs: crate::pairs::Pairs,
    /// The photo to start at.
    pub(super) start: Option<PathBuf>,
    /// Without `start`: the folder starts where it was left, if *Continue at the last photo*
    /// is on (CER-84).
    pub(super) resume: bool,
    /// An `.originals` folder or a file in it was opened: its photos show (`show_aside`).
    pub(super) aside: Option<PathBuf>,
    /// Its index in `scanned`, for the analysis.
    pub(super) index: usize,
    pub(super) started: Instant,
}

pub(super) struct Folder {
    pub(super) dir: Option<PathBuf>,
    /// The pinned photos of every folder are open instead of a folder (CER-74): `dir` is
    /// their common folder, or `None` when they lie on different drives.
    pub(super) collection: bool,
    /// Where the collection was opened from – the photo shown, else the folder: switching the
    /// collection off goes back there.
    pub(super) before_pins: Option<PathBuf>,
    /// Every photo of the folder, in name order.
    pub(super) all: Arc<Vec<PathBuf>>,
    /// What sorting and filtering look at, and the analysis works on: `all`, plus the deleted
    /// photos while the 🗑 box is ticked (`sync_library`).
    pub(super) library: Arc<Vec<PathBuf>>,
    /// Index into `library`.
    pub(super) all_index: HashMap<PathBuf, usize>,
    /// The open folder includes nested folders.
    pub(super) subfolders: bool,
    /// RAW + JPG of one name are one photo (*RAW+JPG as one photo*, on by default).
    pub(super) pair_mode: bool,
    /// A Live Photo's picture and clip are one photo (*Live Photos as one photo*, on by
    /// default).
    pub(super) live_mode: bool,
    /// A folder reopens at the photo where it was left (*Continue at the last photo*, on by
    /// default, CER-84).
    pub(super) resume: bool,
    /// The RAWs and Live Photo clips riding along with the open folder's photos.
    pub(super) pairs: crate::pairs::Pairs,
    /// What the pairs' RAW sidecars say, for the note where they differ.
    pub(super) raw_marks: super::pairs::RawMarks,
    /// The folders opened last, newest first (CER-76).
    pub(super) recent: Vec<PathBuf>,
    /// Whether each of them is still there – `None` until the look at them answered.
    pub(super) recent_there: Option<Vec<bool>>,
    /// That look, on a thread of its own (`recent::look`).
    pub(super) recent_look: Option<std::sync::mpsc::Receiver<Vec<bool>>>,
}

impl Folder {
    /// No folder yet; the saved switches.
    pub(super) fn restore(db: &crate::db::Db) -> Self {
        let recent = db
            .setting(crate::recent::SETTING)
            .map(|text| crate::recent::parse(&text))
            .unwrap_or_default();
        // Not on this thread: a network drive that is gone answers only after seconds.
        let recent_look = (!recent.is_empty()).then(|| crate::recent::look(recent.clone()));
        Self {
            dir: None,
            collection: false,
            before_pins: None,
            all: Arc::new(Vec::new()),
            library: Arc::new(Vec::new()),
            all_index: HashMap::new(),
            subfolders: db.setting("subfolders").as_deref() == Some("1"),
            pair_mode: db.setting(super::pairs::SETTING).as_deref() != Some("0"),
            live_mode: db.setting(super::pairs::LIVE_SETTING).as_deref() != Some("0"),
            resume: db.setting(crate::resume::SETTING).as_deref() != Some("0"),
            pairs: crate::pairs::Pairs::default(),
            raw_marks: super::pairs::RawMarks::default(),
            recent,
            recent_there: None,
            recent_look,
        }
    }

    /// The folders opened last, with whether each is there (`true` until the look answered).
    pub(super) fn recent_folders(&mut self) -> Vec<(PathBuf, bool)> {
        if let Some(look) = &self.recent_look
            && let Ok(there) = look.try_recv()
        {
            self.recent_there = Some(there);
            self.recent_look = None;
        }
        self.recent
            .iter()
            .enumerate()
            .map(|(i, path)| {
                let there = self
                    .recent_there
                    .as_ref()
                    .and_then(|there| there.get(i).copied())
                    .unwrap_or(true);
                (path.clone(), there)
            })
            .collect()
    }

    /// `dir` was opened: first in the list, which is saved at once.
    fn remember(&mut self, db: &crate::db::Db, dir: &Path) {
        let list = crate::recent::remember(&self.recent, dir);
        if list == self.recent {
            return;
        }
        // Each kept folder keeps what the look found; the one just opened is there.
        let there = self.recent_there.as_ref().map(|there| {
            list.iter()
                .map(|path| {
                    path.as_path() == dir
                        || self
                            .recent
                            .iter()
                            .position(|old| old == path)
                            .and_then(|at| there.get(at).copied())
                            .unwrap_or(true)
                })
                .collect()
        });
        self.recent_there = there;
        db.put_setting(crate::recent::SETTING, &crate::recent::format(&list));
        self.recent = list;
    }
}

/// What the view was built from and with, kept between frames.
pub(super) struct Browse {
    /// The photo "similar photos" (`M`) is about and its CLIP embedding, while that filter is
    /// on. The embedding stays even if the photo is deleted meanwhile.
    pub(super) similar_to: Option<(PathBuf, Arc<[f32]>)>,
    /// The photos Top N picked (`view::pick_top`), kept until a filter changes or "Refresh
    /// order": picking again after every mark would slip the next photo into a rejected one's
    /// place unnoticed. Empty while Top N is off.
    pub(super) top_pick: HashSet<PathBuf>,
    /// The options `top_pick` was made for, sort aside (`ViewOptions::top_key`): another sort
    /// keeps it.
    pub(super) top_pick_for: Option<ViewOptions>,
    /// Score board version the view was built from.
    pub(super) view_version: u64,
    /// When the view was last built (quiet refreshes are spaced out).
    pub(super) view_built: Instant,
    /// Sorted sharpness values of the folder, for percentiles (board version, values).
    pub(super) percentiles: (u64, Arc<Percentiles>),
    /// `has_videos` for this list of the folder.
    pub(super) videos_in: (Weak<Vec<PathBuf>>, bool),
    /// The folder's cameras for the camera box (`cameras`): board version, list, entries.
    pub(super) cameras: (u64, Weak<Vec<PathBuf>>, Arc<Vec<view::CameraEntry>>),
    /// The filter `Shift+F` set aside, while every photo shows.
    pub(super) filter_aside: Option<super::filter_aside::FilterAside>,
    /// A photo's keywords changed in this session since the view was built: while keywords
    /// filter, *Refresh order* offers to show what they let through now (`order_stale`).
    pub(super) keywords_changed: bool,
}

impl Default for Browse {
    fn default() -> Self {
        Self {
            similar_to: None,
            top_pick: HashSet::new(),
            top_pick_for: None,
            view_version: 0,
            view_built: Instant::now(),
            percentiles: (u64::MAX, Arc::default()),
            videos_in: (Weak::new(), false),
            cameras: (u64::MAX, Weak::new(), Arc::default()),
            filter_aside: None,
            keywords_changed: false,
        }
    }
}

pub(super) fn index_of(paths: &[PathBuf]) -> HashMap<PathBuf, usize> {
    paths
        .iter()
        .enumerate()
        .map(|(i, p)| (p.clone(), i))
        .collect()
}

impl CernoApp {
    /// The start screen's folder at `at` (a click or `1`–`8`); one that is gone stays greyed
    /// out and opens nothing.
    pub(super) fn open_recent(&mut self, ctx: &egui::Context, at: usize) {
        let Some((path, there)) = self.folder.recent_folders().get(at).cloned() else {
            return;
        };
        if there {
            self.open(ctx, &path);
        }
    }

    /// Opens a folder – at the photo where it was left (CER-84) – or a photo in its folder.
    pub(super) fn open(&mut self, ctx: &egui::Context, path: &Path) {
        self.open_at(ctx, path, true);
    }

    /// The open folder again (subfolders or pairs switched, the pinned photos' way back): at
    /// the top as before, not where it was left – that would also hide the switch's own hint.
    pub(super) fn reopen(&mut self, ctx: &egui::Context, path: &Path) {
        self.open_at(ctx, path, false);
    }

    fn open_at(&mut self, ctx: &egui::Context, path: &Path, resume: bool) {
        // Everything here runs on the UI thread: the log says how long a folder froze it
        // (CER-71 measures before anything moves to a worker).
        let started = Instant::now();
        let (library, index) = match Library::open(path, self.folder.subfolders) {
            Ok(opened) => opened,
            Err(err) => {
                let path = path.display().to_string();
                self.notice = Some(Notice::error((i18n::t().cannot_open)(
                    &path,
                    &err.to_string(),
                )));
                return;
            }
        };
        // RAW + JPG of one name: the RAW rides along with the JPEG; a Live Photo's clip with its
        // picture (`pairs`).
        let rules = self.folder.modes().rules();
        let (paths, pairs) = if rules.any() {
            crate::pairs::pair_up(library.paths.to_vec(), Path::to_path_buf, &rules)
        } else {
            (library.paths.to_vec(), crate::pairs::Pairs::default())
        };
        // A photo that was opened directly stays selected (a RAW by its JPEG); a folder starts
        // where it was left (`take_library`), else at the top of the (possibly sorted) view.
        let aside = std::path::absolute(path)
            .ok()
            .filter(|path| crate::originals::is_inside(path));
        let start = (aside.is_none() && path.is_file())
            .then(|| library.paths.get(index).cloned())
            .flatten();
        let Library {
            dir,
            paths: scanned,
            stamps,
            cloud,
        } = library;
        self.folder.remember(&self.db, &dir);
        self.take_library(
            ctx,
            Taken {
                dir: Some(dir),
                collection: false,
                scanned,
                stamps,
                cloud,
                paths,
                pairs,
                resume: resume && start.is_none(),
                aside,
                start,
                index,
                started,
            },
        );
    }

    /// Shows what `open` (a folder) or `open_pins` (the pinned photos of every folder) found.
    pub(super) fn take_library(&mut self, ctx: &egui::Context, taken: Taken) {
        let Taken {
            dir,
            collection,
            scanned,
            stamps,
            cloud,
            paths,
            pairs,
            start,
            resume,
            aside,
            index,
            started,
        } = taken;
        // Before anything of the folder being left changes: where it was left, and a comment
        // still in its field – written with this folder's pairs, so its RAW gets it too.
        self.leave_folder();
        self.commit_comment();
        let left = resume
            .then(|| self.left_at(dir.as_deref().filter(|_| !collection)?))
            .flatten();
        // Before the loader and the analysis hear of the new photos.
        self.cloud.replace(cloud);
        self.cloud_watch.forget();
        // Marks that could not be written are tried again with every folder.
        if !self.writer.status().unsaved.is_empty() {
            self.writer.retry(None);
        }
        // An error (e.g. the index could not be opened at start) stays until it is read.
        if !self.notice.as_ref().is_some_and(|notice| notice.error) {
            let t = i18n::t();
            self.notice = if collection {
                Some(Notice::hint(if paths.is_empty() {
                    t.pins_none
                } else {
                    t.pins_hint
                }))
            } else {
                scanned.is_empty().then(|| {
                    let dir = dir.as_deref().unwrap_or(Path::new(""));
                    Notice::hint((t.no_photos_in)(&dir.display().to_string()))
                })
            };
            // No dialog at start: once the first folder with photos is open, a quiet hint says
            // where the models are downloaded – all of them while CLIP is missing, else V2.5.
            if !scanned.is_empty() {
                self.offer_models();
            }
        }
        let start = start.map(|opened| {
            pairs
                .primary_of(&opened)
                .map_or(opened.clone(), Path::to_path_buf)
        });
        let scan_time = started.elapsed();
        let paths = Arc::new(paths);
        // The selection lasts while its folder is open (CER-89, E3): another folder or the
        // collection ends it, the same one opened again (`Ctrl+U`, a switch) keeps what is
        // still there.
        if dir != self.folder.dir || collection != self.folder.collection {
            self.selection.clear();
            self.options.selected = false;
        } else {
            self.selection.retain(&paths);
        }
        self.folder.all_index = index_of(&paths);
        self.folder.pairs = pairs;
        self.folder.all = paths;
        self.folder.library = Arc::clone(&self.folder.all);
        self.folder.dir = dir;
        self.folder.collection = collection;
        self.load_camera_offsets();
        self.scan_raw_marks();
        // Found in the background; the 🗑 box shows them once they are known.
        self.scan_deleted(aside.is_some());
        self.viewer.pinned = None;
        self.viewer.quad = None;
        self.end_split();
        // A filter set aside lapses with its folder (`Shift+F`, the user's decision): every
        // photo of the new one shows, and that is what is saved from now on.
        if self.browse.filter_aside.take().is_some() {
            self.save_options();
        }
        // "Similar photos" was about a photo of the previous folder, Top N picked from it, the
        // deleted photos lay beside it.
        self.options.similar = false;
        self.options.filter.set(FilterKind::Deleted, false);
        self.options.name_list = false;
        self.options.keywords = false;
        // The cameras are this folder's.
        self.options.camera = None;
        self.name_list.forget();
        self.layer.close_if(Layer::is_name_list);
        self.keywords.forget();
        self.layer.close_if(Layer::is_keywords);
        self.browse.similar_to = None;
        self.options.top = None;
        self.browse.top_pick.clear();
        self.browse.top_pick_for = None;
        // `Ctrl+Z` takes back what was done since the folder opened.
        self.marks.journal.clear();
        self.cancel_edit();
        self.thumbs.clear();
        // Only needed when the view depends on scores; the analysis fills the board anyway,
        // and on big folders the lookups would delay the first frame.
        let preloading = Instant::now();
        if self.view_options().depends_on_scores()
            && let Some(dir) = &self.folder.dir
        {
            let stamps = library::stamps_for(&scanned, &stamps, &self.folder.all);
            self.analyzer.preload(dir, &self.folder.all, &stamps);
        }
        let preloaded = preloading.elapsed();
        self.analyzer
            .set_library(Arc::clone(&self.folder.all), index);
        self.view = View::default();
        let building = Instant::now();
        let (start, hint) = match aside.map(|opened| self.show_aside(&opened)) {
            Some((at, hint)) => (at, Some(hint)),
            None => (start, None),
        };
        // Built once, then started at the right photo: the loader decodes that one first.
        let mut view = self.build_view();
        if let Some(opened) = &start
            && !view.contains(opened)
            && !self.notice.as_ref().is_some_and(|notice| notice.error)
            && self.set_filter_aside_for(opened)
        {
            view = self.build_view();
        }
        // After the filter's own hint: this one says what shows.
        if hint.is_some() && !self.notice.as_ref().is_some_and(|notice| notice.error) {
            self.notice = hint;
        }
        let left = left.filter(|_| !self.options.filter.contains(FilterKind::Deleted));
        let resumed = left.and_then(|left| self.resume_index(&view, left));
        let keep = start.or_else(|| resumed.and_then(|at| view.get(at).cloned()));
        self.set_view(ctx, view, keep);
        if let Some(at) = resumed.filter(|&at| at > 0 && at == self.current)
            && self.notice.is_none()
        {
            let name = self.view.get(at).map(|path| self.photo_name(path));
            self.notice = name.map(|name| {
                Notice::hint((i18n::t().resume_notice)(&name, at + 1, self.view.len()))
            });
        }
        log::info!(
            "open: {} files (subfolders {}), scan {} ms, index {} ms, view {} ms, {} ms in all",
            self.folder.all.len(),
            if self.folder.subfolders { "on" } else { "off" },
            scan_time.as_millis(),
            preloaded.as_millis(),
            building.elapsed().as_millis(),
            started.elapsed().as_millis()
        );
    }

    /// Subfolders on or off (`Ctrl+U`, the settings menu); the current folder opens again.
    pub(super) fn toggle_subfolders(&mut self, ctx: &egui::Context) {
        if self.folder.collection {
            self.notice = Some(Notice::hint(i18n::t().pins_folder_only));
            return;
        }
        self.folder.subfolders = !self.folder.subfolders;
        self.db.put_flag("subfolders", self.folder.subfolders);
        if let Some(dir) = self.folder.dir.clone() {
            self.reopen(ctx, &dir);
        }
        // An error or "no photos here" from opening says more.
        if self.notice.is_none() {
            let t = i18n::t();
            self.notice = Some(Notice::hint(if self.folder.subfolders {
                t.subfolders_on
            } else {
                t.subfolders_off
            }));
        }
    }

    /// The hint once, while CLIP is missing: one download fetches every missing model.
    fn offer_models(&mut self) {
        // ExifTool first: without it no star is saved. The models' hint comes next time.
        if self.offer_exiftool_once() {
            return;
        }
        let t = i18n::t();
        let missing = self.analyzer.status().missing();
        let size = i18n::size(missing.iter().map(|pack| pack.bytes()).sum());
        let shown = |key| self.db.setting(key).as_deref() == Some("1");
        if missing.contains(&Pack::Clip) && !shown(CLIP_OFFER_SHOWN) {
            self.notice = Some(Notice::hint((t.aesthetics_offer)(&size)));
            self.db.put_setting(CLIP_OFFER_SHOWN, "1");
        }
    }

    /// Re-applies sorting, filtering and pending deletions, staying on `keep` (or the current
    /// photo) if it is still shown.
    pub(super) fn rebuild_view(&mut self, ctx: &egui::Context, keep: Option<PathBuf>) {
        let view = self.build_view();
        self.set_view(ctx, view, keep);
    }

    pub(super) fn build_view(&self) -> View {
        view::build(
            &self.folder.library,
            self.view_options(),
            |p| self.facts(p),
            &self.marks.ratings,
            &self.marks.labels,
            |p| self.deletions.is_hidden(p),
        )
    }

    pub(super) fn set_view(&mut self, ctx: &egui::Context, view: View, keep: Option<PathBuf>) {
        let before = self.view.get(self.current).cloned();
        let keep = keep.or_else(|| before.clone());
        // Comparing needs the pinned photo plus at least one other.
        if self
            .viewer
            .pinned
            .as_ref()
            .is_some_and(|p| !view.contains(p))
            || view.len() < 2
        {
            self.viewer.pinned = None;
        }
        let pinned = self
            .viewer
            .pinned
            .as_ref()
            .and_then(|p| view.iter().position(|q| q == p));
        let current = keep
            .and_then(|k| view.iter().position(|p| *p == k))
            .unwrap_or(0);
        self.current = view::skip_pinned(view.len(), current, pinned, 1).unwrap_or(current);
        self.view = view;
        // Built with `view_options`: no second build when the scene view opens or closes.
        self.viewer.scene_state.ordered = self.viewer.scenes;
        if self.view.get(self.current) != before.as_ref() {
            self.start_whole();
        }
        self.browse.view_version = self.board.version();
        self.browse.view_built = Instant::now();
        self.browse.keywords_changed = false;
        if let Some(start) = self.viewer.quad {
            self.viewer.quad = (self.view.len() >= 2)
                .then(|| view::quad_start(start, self.current, self.view.len()));
        }
        self.loader.set_library(
            Arc::clone(&self.view.paths),
            self.current,
            self.others_on_screen(),
        );
        self.sync_analyzer();
        self.update_title(ctx);
        // A copy or move finished, a filter changed …: the geometry belongs to the other photo.
        if let Some(session) = &self.edits.session
            && self.view.get(self.current) != Some(&session.path)
        {
            self.cancel_edit();
            self.notice = Some(Notice::hint(i18n::t().edit_cancelled));
        }
    }

    /// Name order without filters: new scores cannot move a photo, but they bring the
    /// fingerprints and capture times behind duplicate marks and series. Refresh them quietly,
    /// at most every 2 s. (With a score-dependent sort or filter the filter bar offers "Refresh
    /// order" instead – rebuilding there would move photos under the user.)
    ///
    /// With the same photos in the same order only the marks are swapped: a full rebuild
    /// would restart the loader (discarding decodes in flight) and pause the analysis.
    pub(super) fn refresh_marks(&mut self, ctx: &egui::Context) {
        const EVERY: Duration = Duration::from_secs(2);
        if self.view_options().depends_on_scores()
            || self.board.version() == self.browse.view_version
        {
            return;
        }
        let since = self.browse.view_built.elapsed();
        if since < EVERY {
            ctx.request_repaint_after(EVERY - since);
            return;
        }
        let version = self.board.version();
        let view = self.build_view();
        if *view.paths == *self.view.paths {
            self.view = view;
            self.browse.view_version = version;
            self.browse.view_built = Instant::now();
        } else {
            self.set_view(ctx, view, None);
        }
    }

    pub(super) fn pinned_index(&self) -> Option<usize> {
        let pinned = self.viewer.pinned.as_ref()?;
        self.view.iter().position(|p| p == pinned)
    }

    /// The deleted photos are about this folder: the 🗑 box is never saved. A filter set aside
    /// is saved as it was (`saved_options`).
    pub(super) fn save_options(&self) {
        let options = self.saved_options();
        let mut filter = options.filter;
        filter.set(FilterKind::Deleted, false);
        self.db.put_setting("sort", options.sort.id());
        self.db.put_setting("filter", &filter.id());
        self.db.put_flag("hide_rejected", options.hide_rejected);
        self.db.put_setting("media", options.media.id());
    }

    pub(super) fn pick_folder(&mut self, ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new().set_title(i18n::t().open_folder);
        if let Some(dir) = &self.folder.dir {
            dialog = dialog.set_directory(dir);
        }
        if let Some(dir) = dialog.pick_folder() {
            self.open(ctx, &dir);
        }
    }

    pub(super) fn change_options(
        &mut self,
        ctx: &egui::Context,
        change: impl FnOnce(&mut ViewOptions),
    ) {
        change(&mut self.options);
        self.options_changed(ctx);
    }

    /// New sort or filter: saved, and the view is built again. "Similar photos" switched off
    /// (also by "Show all") forgets the photo it was about; Top N picks again when a filter
    /// changed – another sort only shows the same photos in another order. A filter set while
    /// one is aside (`Shift+F`) discards that one; another sort keeps it.
    pub(super) fn options_changed(&mut self, ctx: &egui::Context) {
        if self.options.is_filtered() {
            self.browse.filter_aside = None;
        }
        if !self.options.similar {
            self.browse.similar_to = None;
        }
        if !self.options.name_list {
            self.name_list.drop_applied();
        }
        if !self.options.keywords {
            self.keywords.drop_applied();
        }
        self.save_options();
        if self.browse.top_pick_for != self.options.top_key() {
            self.pick_top();
        }
        // The 🗑 box adds the deleted photos to what is looked at, or takes them away.
        self.sync_library();
        self.rebuild_view(ctx, None);
    }

    /// "Refresh order": the view built again with the scores known now – and Top N picked
    /// again, the only time besides a filter change.
    pub(super) fn refresh_order(&mut self, ctx: &egui::Context) {
        self.pick_top();
        self.rebuild_view(ctx, None);
    }

    fn pick_top(&mut self) {
        let picked = match self.options.top {
            Some(n) => view::pick_top(
                &self.folder.all,
                self.options,
                |p| self.facts(p),
                &self.marks.ratings,
                &self.marks.labels,
                |p| self.deletions.is_hidden(p),
                usize::from(n),
            ),
            None => HashSet::new(),
        };
        self.browse.top_pick = picked;
        self.browse.top_pick_for = self.options.top_key();
    }

    /// `M`: only the photos like the current one – in compare mode like the pinned one – or
    /// all again. It needs the photo's CLIP embedding; when no other photo is close enough,
    /// the filter stays off and a hint says so. Photos without an embedding yet stay out until
    /// "Refresh order" (the analysis brings them along with their scores).
    pub(super) fn toggle_similar(&mut self, ctx: &egui::Context) {
        if self.options.similar {
            self.change_options(ctx, |o| o.similar = false);
            return;
        }
        let t = i18n::t();
        let Some(path) = self
            .viewer
            .pinned
            .clone()
            .or_else(|| self.view.get(self.current).cloned())
        else {
            return;
        };
        let Some(reference) = self.analyzer.embedding_of(&path) else {
            self.notice = Some(Notice::hint(if self.analyzer.clip_model_missing() {
                t.similar_needs_model
            } else {
                t.similar_not_analysed
            }));
            return;
        };
        let any = self.folder.all.iter().any(|other| {
            *other != path
                && self
                    .analyzer
                    .similarity(other, &reference)
                    .is_some_and(|s| s >= view::SIMILAR_MIN)
        });
        if !any {
            self.notice = Some(Notice::hint((t.similar_none)(view::SIMILAR_MIN * 100.0)));
            return;
        }
        self.browse.similar_to = Some((path, reference));
        self.change_options(ctx, |o| o.similar = true);
    }

    /// The photo "similar photos" is about, while that filter is on, and how alike `path` is.
    pub(super) fn similarity_to_reference(&self, path: &Path) -> Option<f32> {
        let (_, reference) = self
            .browse
            .similar_to
            .as_ref()
            .filter(|_| self.options.similar)?;
        self.analyzer.similarity(path, reference)
    }

    /// Moves to `index`, stepping over the pinned photo in `direction` in compare mode.
    pub(super) fn go_to(&mut self, ctx: &egui::Context, index: usize, direction: isize) {
        let Some(last) = self.view.len().checked_sub(1) else {
            return;
        };
        let Some(index) = view::skip_pinned(
            self.view.len(),
            index.min(last),
            self.pinned_index(),
            direction,
        ) else {
            return;
        };
        if index != self.current {
            self.current = index;
            // Timed only where one photo shows alone: in the grid or compare mode it is never
            // drawn as such, and the log line would come at the return with the whole stay.
            self.startup.step = self
                .single_photo_shows()
                .then(|| (index, std::time::Instant::now()));
            self.start_whole();
            self.loader.set_current(index);
            self.sync_quad();
            self.sync_analyzer();
            self.update_title(ctx);
        }
    }

    /// The current photo shows alone: not the grid, the scene view or the faces grid, not
    /// compare mode, the four-up or the split view.
    pub(super) fn single_photo_shows(&self) -> bool {
        let viewer = &self.viewer;
        !viewer.grid
            && !viewer.scenes
            && !viewer.faces.grid_open
            && viewer.pinned.is_none()
            && viewer.quad.is_none()
            && !viewer.split
    }

    /// Another photo is current: in the single view it starts whole, not at the zoom the last
    /// one had (the user's wish of 2026-10-05). Compare mode and the four-up view keep their
    /// shared zoom – it is what lines the photos up. The split view keeps its scale and aims
    /// its 100 % side at the new photo once that is decoded (`aim_split`).
    fn start_whole(&mut self) {
        if self.viewer.pinned.is_none() && self.viewer.quad.is_none() && !self.viewer.split {
            self.viewer.zoom = viewer::Zoom::default();
        }
        // A face zoom asked for the last photo does not apply to this one.
        self.viewer.faces.zoom_to = None;
    }

    /// Tells the analysis where the user is (in full-folder terms) and pauses it briefly – not
    /// in the grid, which decodes no big photo and whose cursor moves fast.
    fn sync_analyzer(&self) {
        if let Some(&index) = self
            .view
            .get(self.current)
            .and_then(|p| self.folder.all_index.get(p))
        {
            if self.viewer.grid {
                self.analyzer.set_current_quietly(index);
            } else {
                self.analyzer.set_current(index);
            }
        }
    }

    fn update_title(&self, ctx: &egui::Context) {
        let title = match self.view.get(self.current) {
            Some(path) if self.folder.collection => format!(
                "{} – {} – Cerno",
                self.photo_name(path),
                i18n::t().pins_title
            ),
            Some(path) => format!("{} – Cerno", self.photo_name(path)),
            None => "Cerno".to_owned(),
        };
        ctx.send_viewport_cmd(ViewportCommand::Title(title));
    }

    /// What sorting, filtering and the UI know about a photo. A deleted photo the analysis
    /// hasn't reached yet is known to be deleted, which is all the 🗑 box needs.
    /// A photo's capture time only, with its camera's clock set right – what `facts` gives as
    /// `taken_ms`, without the prediction and similarity it also works out.
    pub(super) fn taken_ms(&self, path: &Path) -> Option<i64> {
        let known = self.board.get(path)?;
        self.camera_time.corrected(known.taken_ms, known.camera)
    }

    pub(super) fn facts(&self, path: &Path) -> Option<Facts> {
        let deleted = self.is_deleted(path);
        let listed = self.is_listed(path);
        let tagged = self.is_tagged(path);
        let pinned = self.is_pinned(path);
        let selected = self.is_selected(path);
        let Some(known) = self.board.get(path) else {
            return (deleted || listed || tagged || pinned || selected).then(|| Facts {
                deleted,
                listed,
                tagged,
                pinned,
                selected,
                ..Facts::default()
            });
        };
        Some(Facts {
            rating: known.rating,
            label: known.label,
            // A camera whose clock was off counts with the time set right.
            taken_ms: self.camera_time.corrected(known.taken_ms, known.camera),
            camera: known.camera,
            serial: known.serial,
            fingerprint: known.fingerprint,
            scores: known.scores,
            personal: self.analyzer.personal(path),
            similarity: self.similarity_to_reference(path),
            top: self.browse.top_pick.contains(path),
            deleted,
            listed,
            tagged,
            pinned,
            selected,
        })
    }

    /// The name the info bar and the title show: relative to the open folder, and for a
    /// deleted photo the one it had there.
    pub(super) fn photo_name(&self, path: &Path) -> String {
        let path = self.deleted.original_of(path).unwrap_or(path);
        self.folder
            .dir
            .as_ref()
            .map(|dir| library::display_name(dir, path))
            .unwrap_or_else(|| {
                // The pinned photos on different drives: the whole path says where.
                if self.folder.collection {
                    path.display().to_string()
                } else {
                    library::file_name_lossy(path)
                }
            })
    }

    /// Whether the folder has a video (the filter bar's *Videos only*), looked up once per
    /// list – `format_of` allocates, and the bar asks in every frame. The `Weak` keeps the
    /// list's address from being reused by the next one.
    pub(super) fn has_videos(&mut self) -> bool {
        if !std::sync::Weak::ptr_eq(&self.browse.videos_in.0, &Arc::downgrade(&self.folder.all)) {
            let any = self
                .folder
                .all
                .iter()
                .any(|p| library::format_of(p) == Some(library::Format::Video));
            self.browse.videos_in = (Arc::downgrade(&self.folder.all), any);
        }
        self.browse.videos_in.1
    }

    /// Sharpness percentiles of the folder, recomputed when scores changed – shared, not
    /// copied for every frame.
    pub(super) fn percentiles(&mut self) -> Arc<Percentiles> {
        let version = self.board.version();
        if self.browse.percentiles.0 != version {
            let board = &self.board;
            let scores: Vec<_> = self
                .folder
                .all
                .iter()
                .filter_map(|p| board.get(p).map(|k| k.scores))
                .collect();
            self.browse.percentiles = (version, Arc::new(Percentiles::from_scores(scores.iter())));
        }
        Arc::clone(&self.browse.percentiles.1)
    }

    /// The photo to show after the one at `index` disappears: the next one, otherwise the
    /// previous one – never the pinned photo or one in `exclude`.
    pub(super) fn neighbour(&self, index: usize, exclude: &[&PathBuf]) -> Option<PathBuf> {
        let usable = |p: &&PathBuf| !exclude.contains(p) && Some(*p) != self.viewer.pinned.as_ref();
        let after = self.view.get(index + 1..).unwrap_or_default();
        let before = self.view.get(..index).unwrap_or_default();
        after
            .iter()
            .find(usable)
            .or_else(|| before.iter().rev().find(usable))
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Key, Modifiers};

    use super::super::harness::Harness;

    /// A step is timed for the `browse:` log line only where the photo shows alone: in the
    /// grid, the scene view or the four-up view nothing is timed, and a step not drawn yet
    /// when the grid opens is dropped – it would be logged at the return, with the whole stay.
    #[test]
    fn only_a_step_in_the_single_view_is_timed() {
        let mut h = Harness::new(6);
        h.settle();
        let ctx = h.ctx.clone();
        h.app.go_to(&ctx, 1, 1);
        assert_eq!(h.app.startup.step.map(|(index, _)| index), Some(1));

        h.press(Key::F6, Modifiers::NONE);
        assert!(h.app.viewer.grid);
        assert!(h.app.startup.step.is_none(), "dropped when the grid opens");
        h.app.go_to(&ctx, 2, 1);
        assert!(h.app.startup.step.is_none(), "the grid");
        h.press(Key::F6, Modifiers::NONE);

        h.press(Key::F7, Modifiers::NONE);
        assert!(h.app.viewer.scenes);
        h.app.go_to(&ctx, 3, 1);
        assert!(h.app.startup.step.is_none(), "the scene view");
        h.press(Key::F7, Modifiers::NONE);

        h.press(Key::C, Modifiers::SHIFT);
        assert!(h.app.viewer.quad.is_some());
        h.app.go_to(&ctx, 4, 1);
        assert!(h.app.startup.step.is_none(), "the four-up view");
        h.press(Key::C, Modifiers::SHIFT);

        assert!(h.app.single_photo_shows());
        h.app.go_to(&ctx, 0, -1);
        assert_eq!(h.app.startup.step.map(|(index, _)| index), Some(0));
    }
}
