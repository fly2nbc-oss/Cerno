//! Deleted photos: they lie in the `.originals` folder beside their folder (`originals`). The
//! filter bar's 🗑 box shows them, `Ctrl+Z` and the menus put them back. Found on a thread when
//! a folder opens and kept up to date by deleting and putting back – never read per frame.
//! While shown they are part of the library the analysis and the loader see (thumbnails,
//! scores); otherwise they cost nothing. A deleted RAW + JPG pair is one photo here too, paired
//! by the names they had (never with a live photo), and goes back together.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use eframe::egui;

use crate::i18n;
use crate::library;
use crate::originals;
use crate::pairs::{self, Pairs};
use crate::view::FilterKind;

use super::CernoApp;
use super::browse::index_of;
use super::gate::Change;
use super::notice::Notice;
use super::pairs::Modes;

/// What a restore worker did: (where it lay, where it came from, where it is now), and what
/// failed; a pair's RAW with the place its JPEG got.
#[derive(Default)]
struct Restored {
    done: Vec<(PathBuf, PathBuf, PathBuf)>,
    failed: Vec<(PathBuf, String)>,
    riders: Vec<Rider>,
}

/// A deleted pair's RAW that went back with its JPEG.
struct Rider {
    aside: PathBuf,
    original: PathBuf,
    to: PathBuf,
    /// Where its JPEG is now.
    primary: PathBuf,
}

/// One photo to put back: where it lies, where it came from, and its RAW if it is a pair.
struct Job {
    aside: PathBuf,
    original: PathBuf,
    rider: Option<(PathBuf, PathBuf)>,
}

#[derive(Default)]
pub(super) struct Deleted {
    /// Where each photo lies now → where it came from.
    from: HashMap<PathBuf, PathBuf>,
    /// Where they lie, in the order of their original names – a pair's RAW not among them.
    paths: Vec<PathBuf>,
    /// The deleted pairs: the RAW lying beside each deleted JPEG.
    pairs: Pairs,
    /// The scan of the open folder's `.originals`.
    scan: Option<mpsc::Receiver<Vec<originals::Deleted>>>,
    /// Waiting to go back: a playing video closes its file first. Each knows where it goes,
    /// so it outlasts another folder's scan (CER-92).
    queued: Vec<Job>,
    /// Where to go when the photo put back leaves the view.
    after: Option<PathBuf>,
    restoring: Option<mpsc::Receiver<Restored>>,
}

impl Deleted {
    pub(super) fn contains(&self, path: &Path) -> bool {
        self.from.contains_key(path)
    }

    /// The RAW lying beside a deleted JPEG of a pair.
    pub(super) fn companion(&self, aside: &Path) -> Option<&Path> {
        self.pairs.companion(aside)
    }

    pub(super) fn original_of(&self, path: &Path) -> Option<&Path> {
        self.from.get(path).map(PathBuf::as_path)
    }

    /// The deleted photo at `opened`, however its name was typed; a pair's RAW by its JPEG.
    fn find(&self, opened: &Path) -> Option<PathBuf> {
        let aside = self
            .from
            .keys()
            .find(|aside| originals::same_file(aside, opened))?;
        let photo = self.pairs.primary_of(aside).unwrap_or(aside);
        Some(photo.to_path_buf())
    }

    /// The deleted photo that lay at `original`.
    fn came_from(&self, original: &Path) -> Option<PathBuf> {
        self.paths
            .iter()
            .find(|aside| self.original_of(aside) == Some(original))
            .cloned()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    fn set(&mut self, found: Vec<originals::Deleted>, pair: Modes) {
        self.from = found.into_iter().map(|d| (d.aside, d.original)).collect();
        self.arrange(pair);
    }

    fn add(&mut self, aside: PathBuf, original: PathBuf, pair: Modes) {
        self.from.insert(aside, original);
        self.arrange(pair);
    }

    fn remove(&mut self, aside: &Path) {
        self.from.remove(aside);
        self.paths.retain(|p| p != aside);
        self.pairs.forget(aside);
    }

    /// In the order of their original names; pairs by those names too.
    fn arrange(&mut self, pair: Modes) {
        let from = &self.from;
        let mut all: Vec<PathBuf> = from.keys().cloned().collect();
        all.sort_by(|a, b| {
            let name = |p: &PathBuf| from.get(p).unwrap_or(p).to_string_lossy().into_owned();
            library::natural_cmp(&name(a), &name(b)).then_with(|| a.cmp(b))
        });
        let rules = pair.rules();
        (self.paths, self.pairs) = if rules.any() {
            pairs::pair_up(
                all,
                |p| from.get(p).cloned().unwrap_or_else(|| p.to_path_buf()),
                &rules,
            )
        } else {
            (all, Pairs::default())
        };
    }
}

impl CernoApp {
    /// Opening a folder: its deleted photos are looked for on a thread (a big `.originals`
    /// must not delay the first photo) – with `now` before this returns: they are what was
    /// asked for (`show_aside`).
    pub(super) fn scan_deleted(&mut self, now: bool) {
        // Photos on their way back keep going, and the index hears of them, whichever folder
        // is open by then (CER-92).
        let deleted = std::mem::take(&mut self.deleted);
        self.deleted.queued = deleted.queued;
        self.deleted.restoring = deleted.restoring;
        // The pinned photos of every folder: the 🗑 box is a folder's.
        let Some(dir) = self.folder.dir.clone().filter(|_| !self.folder.collection) else {
            return;
        };
        let (db, subfolders) = (Arc::clone(&self.db), self.folder.subfolders);
        let cloud = Arc::clone(&self.cloud);
        let look = move || {
            let started = std::time::Instant::now();
            let found = originals::deleted_in(&db, &library::folders(&dir, subfolders));
            // Shown through the 🗑 box like the folder's photos: online-only ones are read
            // only when opened (CER-83).
            cloud.extend(
                found
                    .iter()
                    .filter(|deleted| crate::cloud::at(&deleted.aside))
                    .map(|deleted| deleted.aside.clone()),
            );
            log::info!(
                "deleted photos: {} in {} ms",
                found.len(),
                started.elapsed().as_millis()
            );
            found
        };
        if now {
            self.deleted.set(look(), self.folder.modes());
            return;
        }
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("cerno-deleted".into())
            .spawn(move || {
                let _ = tx.send(look());
            });
        match spawned {
            Ok(_) => self.deleted.scan = Some(rx),
            Err(err) => log::warn!("deleted photos: {err}"),
        }
    }

    /// `opened` – an `.originals` folder or a file in it – was opened: its photos show, not the
    /// folder's others. The 🗑 box alone is ticked, a saved filter goes aside (`Shift+F` brings
    /// it back). A kept original never shows; the photo it belongs to does. The photo to start
    /// at, and the hint that says what shows.
    pub(super) fn show_aside(&mut self, opened: &Path) -> (Option<PathBuf>, Notice) {
        let t = i18n::t();
        let mut start = self.deleted.find(opened);
        if start.is_none()
            && let Some(photo) = originals::photo_of(&self.db, opened)
        {
            if self.folder.all_index.contains_key(&photo) {
                let hint = Notice::hint((t.aside_kept)(&self.photo_name(&photo)));
                return (Some(photo), hint);
            }
            // The edited photo was deleted as well.
            start = self.deleted.came_from(&photo);
        }
        if !self.has_deleted() {
            return (None, Notice::hint(t.aside_none));
        }
        if self.options.is_filtered() {
            self.set_filter_aside(None);
        }
        self.options.filter.set(FilterKind::Deleted, true);
        self.sync_library();
        (start, Notice::hint((t.aside_opened)(self.deleted_count())))
    }

    /// Whether `path` is a deleted photo (in `.originals`).
    pub(super) fn is_deleted(&self, path: &Path) -> bool {
        self.deleted.contains(path)
    }

    /// Whether the open folder has deleted photos – the 🗑 box is greyed out otherwise.
    pub(super) fn has_deleted(&self) -> bool {
        !self.deleted.is_empty()
    }

    /// A folder is open with something to look at: photos, or only deleted ones that can be
    /// put back – then the filter bar, the filter mode and the menu stay, not the start screen
    /// (CER-92).
    pub(super) fn folder_open(&self) -> bool {
        !self.folder.all.is_empty() || (!self.folder.collection && self.has_deleted())
    }

    /// How many deleted photos the open folder has (riders not counted).
    pub(super) fn deleted_count(&self) -> usize {
        self.deleted.paths.len()
    }

    /// The photos sorting and filtering look at: the folder, and its deleted photos while the
    /// 🗑 box is ticked. The analysis follows, so the deleted ones get thumbnails and scores.
    pub(super) fn sync_library(&mut self) {
        let shown = self.options.filter.contains(FilterKind::Deleted) && self.has_deleted();
        let library = if shown {
            let mut all = self.folder.all.to_vec();
            all.extend(self.deleted.paths.iter().cloned());
            Arc::new(all)
        } else {
            Arc::clone(&self.folder.all)
        };
        let current = self.view.get(self.current).cloned();
        self.folder.all_index = index_of(&library);
        let index = current
            .and_then(|path| self.folder.all_index.get(&path).copied())
            .unwrap_or(0);
        if *library != *self.folder.library {
            self.analyzer.set_library(Arc::clone(&library), index);
        }
        self.folder.library = library;
    }

    /// A deletion was carried out: the photo now lies at `aside` – among the 🗑 box's photos
    /// when it was the open folder's; another folder's comes up when that one opens again.
    pub(super) fn add_deleted(&mut self, original: PathBuf, aside: PathBuf) {
        if self.in_open_folder(&original) {
            self.deleted.add(aside, original, self.folder.modes());
        }
    }

    /// Whether `path` lies in the open folder – in a subfolder too while those are shown; never
    /// in the pinned photos' collection.
    pub(super) fn in_open_folder(&self, path: &Path) -> bool {
        let (Some(dir), Some(parent)) = (self.folder.dir.as_deref(), path.parent()) else {
            return false;
        };
        !self.folder.collection
            && (parent == dir || (self.folder.subfolders && parent.starts_with(dir)))
    }

    /// `Ctrl+Z` or the menu on a deleted photo: it goes back into its folder.
    pub(super) fn restore_current(&mut self) {
        let Some(path) = self.view.get(self.current).cloned() else {
            return;
        };
        if !self.is_deleted(&path) {
            return;
        }
        self.deleted.after = self.neighbour(self.current, &[&path]);
        self.restore(vec![path]);
    }

    /// The deleted photos the filter shows go back ("Put back (n photos)").
    pub(super) fn restore_shown(&mut self) {
        let paths: Vec<PathBuf> = self
            .view
            .iter()
            .filter(|path| self.is_deleted(path))
            .cloned()
            .collect();
        self.deleted.after = self
            .view
            .iter()
            .find(|path| !self.is_deleted(path))
            .cloned();
        self.restore(paths);
    }

    /// The deleted photos the view shows.
    pub(super) fn deleted_shown(&self) -> usize {
        self.view
            .iter()
            .filter(|path| self.is_deleted(path))
            .count()
    }

    fn restore(&mut self, mut paths: Vec<PathBuf>) {
        // Like every change to a photo, through the gate (`Change::Restore`).
        paths.retain(|path| self.menu_block(Change::Restore, Some(path)).is_none());
        if paths.is_empty() {
            return;
        }
        // A playing video keeps its file open; it goes back once the file is closed.
        if self
            .current_video()
            .is_some_and(|video| paths.iter().any(|path| path == video))
        {
            self.stop_video();
        }
        for path in paths {
            if self.deleted.queued.iter().any(|job| job.aside == path) {
                continue;
            }
            if let Some(job) = self.job_for(path) {
                self.deleted.queued.push(job);
            }
        }
    }

    /// The scan's result and finished restores; starts queued ones once no video holds them.
    pub(super) fn poll_deleted(&mut self, ctx: &egui::Context) {
        if let Some(found) = self.deleted.scan.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.deleted.scan = None;
            self.deleted.set(found, self.folder.modes());
            if self.options.filter.contains(FilterKind::Deleted) {
                self.sync_library();
                self.rebuild_view(ctx, None);
            }
        }
        if let Some(rx) = &self.deleted.restoring {
            match rx.try_recv() {
                Ok(done) => {
                    self.deleted.restoring = None;
                    self.apply_restored(ctx, done);
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => self.deleted.restoring = None,
            }
        }
        if self.deleted.restoring.is_none()
            && !self.deleted.queued.is_empty()
            && self.videos_released()
        {
            self.start_restore(ctx);
        } else if !self.deleted.queued.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }

    /// Where a deleted photo goes back to (a pair's RAW with it).
    fn job_for(&self, aside: PathBuf) -> Option<Job> {
        let original = self.deleted.original_of(&aside)?.to_path_buf();
        let rider = self.deleted.pairs.companion(&aside).and_then(|raw| {
            let from = self.deleted.original_of(raw)?;
            Some((raw.to_path_buf(), from.to_path_buf()))
        });
        Some(Job {
            aside,
            original,
            rider,
        })
    }

    fn take_queued(&mut self) -> Vec<Job> {
        std::mem::take(&mut self.deleted.queued)
    }

    fn start_restore(&mut self, ctx: &egui::Context) {
        let jobs = self.take_queued();
        let files = Arc::clone(&self.files);
        let repaint = ctx.clone();
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("cerno-restore".into())
            .spawn(move || {
                let _ = tx.send(run_restores(&files, jobs));
                repaint.request_repaint();
            });
        match spawned {
            Ok(_) => self.deleted.restoring = Some(rx),
            Err(err) => self.notice = Some(Notice::error(err.to_string())),
        }
    }

    /// The photos are back: the index follows, they join the folder again in name order, and
    /// their deletion no longer teaches the taste model.
    fn apply_restored(&mut self, ctx: &egui::Context, restored: Restored) {
        let t = i18n::t();
        let mut all = self.folder.all.to_vec();
        let mut renamed = 0;
        for (aside, original, to) in &restored.done {
            self.cloud.rename(aside, to);
            if let Err(err) = self.db.record_restore(
                &aside.to_string_lossy(),
                &to.to_string_lossy(),
                &original.to_string_lossy(),
            ) {
                log::warn!("index: {err:#}");
            }
            if to != original {
                renamed += 1;
            }
            self.deleted.remove(aside);
            self.thumbs.invalidate(aside);
            // Back in a folder left meanwhile: only the index follows (CER-92).
            if self.in_open_folder(to) {
                all.push(to.clone());
            }
        }
        // Marks made in Cerno came back with them (`record_restore`).
        self.reload_pins();
        // A pair's RAW is back beside its JPEG and rides along again.
        for rider in &restored.riders {
            if let Err(err) = self.db.record_restore(
                &rider.aside.to_string_lossy(),
                &rider.to.to_string_lossy(),
                &rider.original.to_string_lossy(),
            ) {
                log::warn!("index: {err:#}");
            }
            self.deleted.remove(&rider.aside);
            if !self.in_open_folder(&rider.to) {
                continue;
            }
            // A RAW or a Live Photo's clip, as it rode before.
            if library::format_of(&rider.to) == Some(library::Format::Video) {
                if self.folder.live_mode {
                    self.folder
                        .pairs
                        .insert_motion(rider.primary.clone(), rider.to.clone());
                }
            } else if self.folder.pair_mode {
                self.folder
                    .pairs
                    .insert(rider.primary.clone(), rider.to.clone());
            }
        }
        if let Some(dir) = &self.folder.dir {
            library::sort(dir, &mut all);
        }
        // A RAW put back alone beside its JPEG pairs with it now; the hint reads the sidecars
        // of the pairs back.
        let rules = self.folder.modes().rules();
        if rules.any() {
            let (paired, found) = pairs::pair_up(all, Path::to_path_buf, &rules);
            all = paired;
            self.folder.pairs.extend(found);
        }
        self.folder.all = Arc::new(all);
        if !restored.done.is_empty() {
            self.analyzer.taste_changed();
            self.scan_raw_marks();
        }
        // Nothing deleted is left: the 🗑 box would only show an empty view – asked only of
        // the folder the photos went back to, once its own scan is in.
        let here = restored
            .done
            .iter()
            .any(|(_, _, to)| self.in_open_folder(to));
        if here
            && self.deleted.scan.is_none()
            && self.deleted.is_empty()
            && self.options.filter.contains(FilterKind::Deleted)
        {
            self.options.filter.set(FilterKind::Deleted, false);
            self.save_options();
        }
        self.sync_library();
        // The photo back stays the current one where the view still shows it.
        let back = restored.done.first().map(|(_, _, to)| to.clone());
        let after = self.deleted.after.take();
        let view = self.build_view();
        let keep = back
            .filter(|to| restored.done.len() == 1 && view.contains(to))
            .or(after);
        self.set_view(ctx, view, keep);
        self.notice = Some(match restored.failed.first() {
            Some((path, err)) => Notice::error((t.restore_failed)(
                restored.failed.len(),
                &library::file_name_lossy(path),
                err,
            )),
            None => {
                let name = restored
                    .done
                    .first()
                    .map(|(_, _, to)| self.photo_name(to))
                    .unwrap_or_default();
                Notice::hint((t.restored)(restored.done.len(), renamed, &name))
            }
        });
    }

    /// On exit: a restore still running finishes, one still queued is carried out (the video
    /// that held it is stopped by now), and both are recorded.
    pub(super) fn finish_restores(&mut self) {
        let mut finished = Vec::new();
        if let Some(rx) = self.deleted.restoring.take()
            && let Ok(restored) = rx.recv_timeout(std::time::Duration::from_secs(5))
        {
            finished.push(restored);
        }
        let queued = self.take_queued();
        if !queued.is_empty() {
            finished.push(run_restores(&self.files, queued));
        }
        for restored in &finished {
            let riders = restored
                .riders
                .iter()
                .map(|r| (&r.aside, &r.original, &r.to));
            for (aside, original, to) in restored
                .done
                .iter()
                .map(|(a, o, t)| (a, o, t))
                .chain(riders)
            {
                if let Err(err) = self.db.record_restore(
                    &aside.to_string_lossy(),
                    &to.to_string_lossy(),
                    &original.to_string_lossy(),
                ) {
                    log::warn!("index: {err:#}");
                }
            }
        }
    }
}

/// Puts each photo back (`originals::restore`), holding it while it moves. A pair's RAW
/// follows its JPEG under the JPEG's new name (`IMG_1 (2).CR3` beside `IMG_1 (2).jpg`), or the
/// next free one when that is taken.
fn run_restores(files: &crate::filelock::FileLocks, jobs: Vec<Job>) -> Restored {
    let mut out = Restored::default();
    for job in jobs {
        let held = files.hold_write(&job.aside);
        let result = originals::restore(&job.aside, &job.original);
        drop(held);
        let to = match result {
            Ok(to) => to,
            Err(err) => {
                out.failed.push((job.aside, format!("{err:#}")));
                continue;
            }
        };
        if let Some((raw, raw_original)) = job.rider {
            let beside = to.with_extension(raw_original.extension().unwrap_or_default());
            let _held = files.hold_write(&raw);
            match originals::restore(&raw, &beside) {
                Ok(raw_to) => {
                    if raw_to != beside {
                        log::warn!(
                            "RAW back as {}: {} is taken",
                            raw_to.display(),
                            beside.display()
                        );
                    }
                    out.riders.push(Rider {
                        aside: raw,
                        original: raw_original,
                        to: raw_to,
                        primary: to.clone(),
                    });
                }
                Err(err) => out.failed.push((raw, format!("{err:#}"))),
            }
        }
        out.done.push((job.aside, job.original, to));
    }
    out
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use super::super::harness::Harness;
    use crate::originals;

    /// A folder whose only photos were deleted is no start screen: the filter bar, the filter
    /// mode and the menu stay, and a button in the middle shows the deleted photos, so they can
    /// be put back without a file manager (CER-92).
    #[test]
    fn a_folder_with_only_deleted_photos_shows_the_way_back() {
        let mut h = Harness::new(0);
        let original = h.dir.join("IMG_9.jpg");
        let aside = h.dir.join(".originals").join("IMG_9.jpg");
        std::fs::create_dir_all(aside.parent().expect("a folder")).expect("the folder");
        std::fs::copy("tests/fixtures/tiny.jpg", &aside).expect("the deleted photo");
        h.app.add_deleted(original, aside.clone());
        h.settle();
        assert!(h.app.folder_open());
        assert!(h.app.layout(h.window()).toolbar.is_some(), "the filter bar");
        assert!(!h.app.side_bar_content().sections.is_empty(), "the menu");
        h.press(eframe::egui::Key::F, eframe::egui::Modifiers::COMMAND);
        assert!(h.app.filter_mode.is_on(), "the filter mode");
        h.press(eframe::egui::Key::F, eframe::egui::Modifiers::COMMAND);

        // The button sits under the message in the middle of what the folder bar leaves.
        let mut area = h.app.layout(h.window()).area;
        area.min.y = h.app.folder_tab.bar_bottom.expect("the folder bar");
        h.click_at(area.center() + eframe::egui::vec2(0.0, 28.0));
        assert_eq!(*h.app.view.paths, [aside], "the deleted photo shows");
    }

    /// `.originals` with a deleted photo, a pair deleted together and the kept original of
    /// IMG_1, beside three photos.
    fn with_originals() -> (Harness, PathBuf) {
        let h = Harness::new(3);
        let aside = h.dir.join(".originals");
        std::fs::create_dir_all(&aside).expect("the folder");
        for name in ["IMG_1.jpg", "IMG_8.jpg", "IMG_9.jpg", "IMG_9.arw"] {
            std::fs::copy("tests/fixtures/tiny.jpg", aside.join(name)).expect("a photo");
        }
        let key = |path: PathBuf| path.to_string_lossy().into_owned();
        h.app
            .db
            .push_backup(
                &key(h.dir.join("IMG_1.jpg")),
                &key(aside.join("IMG_1.jpg")),
                1,
            )
            .expect("the row");
        (h, aside)
    }

    /// Opening `.originals` shows its deleted photos, not the folder's others – a photo in it
    /// opens at that one, a pair's RAW at its JPEG. The saved filter waits aside, and another
    /// folder ends it all.
    #[test]
    fn opening_originals_shows_the_deleted_photos() {
        use crate::view::FilterKind;
        let (mut h, aside) = with_originals();
        let ctx = h.ctx.clone();
        let both = [aside.join("IMG_8.jpg"), aside.join("IMG_9.jpg")];
        h.app
            .change_options(&ctx, |o| o.toggle_filter(FilterKind::Stars(4)));
        for (opened, at) in [
            (aside.clone(), 0),
            (aside.join("IMG_8.jpg"), 0),
            (aside.join("IMG_9.jpg"), 1),
            (aside.join("IMG_9.arw"), 1),
        ] {
            h.app.open(&ctx, &h.dir.clone());
            h.app.change_options(&ctx, |o| {
                o.clear_filters();
                o.toggle_filter(FilterKind::Stars(4));
            });
            h.app.open(&ctx, &opened);
            assert_eq!(*h.app.view.paths, both, "{}", opened.display());
            assert_eq!(h.app.current, at, "{}", opened.display());
            assert_eq!(h.app.folder.dir.as_ref(), Some(&h.dir));
            let hint = h.app.notice.as_ref().map(|n| n.text.clone());
            assert_eq!(hint, Some((crate::i18n::t().aside_opened)(2)));
            // What is saved is the filter of before, never the 🗑 box.
            h.app.save_options();
            let before = h.app.saved_options().filter;
            assert!(before.contains(FilterKind::Stars(4)));
            assert_eq!(h.app.db.setting("filter"), Some(before.id()));
        }
        h.app.toggle_filter_aside(&ctx);
        assert!(h.app.options.filter.contains(FilterKind::Stars(4)));
        assert!(!h.app.options.filter.contains(FilterKind::Deleted));

        h.app.open(&ctx, &aside);
        h.app.open(&ctx, &h.dir.clone());
        assert!(!h.app.options.filter.contains(FilterKind::Deleted));
        assert_eq!(h.app.view.len(), 3);
    }

    /// A kept original opens the photo it belongs to and says so; without a deleted photo the
    /// folder shows, with a hint.
    #[test]
    fn a_kept_original_opens_its_photo() {
        let (mut h, aside) = with_originals();
        let ctx = h.ctx.clone();
        h.app.open(&ctx, &aside.join("IMG_1.jpg"));
        assert_eq!(
            h.app.view.get(h.app.current),
            Some(&h.dir.join("IMG_1.jpg"))
        );
        assert_eq!(h.app.view.len(), 3);
        let hint = |h: &Harness| h.app.notice.as_ref().map(|n| n.text.clone());
        let t = crate::i18n::t();
        assert_eq!(hint(&h), Some((t.aside_kept)("IMG_1.jpg")));

        for name in ["IMG_8.jpg", "IMG_9.jpg", "IMG_9.arw"] {
            std::fs::remove_file(aside.join(name)).expect("gone");
        }
        h.app.open(&ctx, &aside);
        assert_eq!(h.app.view.len(), 3);
        assert_eq!(hint(&h).as_deref(), Some(t.aside_none));
    }

    /// The button shows the deleted photos for sure: a filter saved from before – a colour,
    /// Top N – goes off with it (they would hide them all), the sort stays (CER-92).
    #[test]
    fn the_way_back_ends_the_filters_that_would_hide_it() {
        use crate::metadata::Label;
        use crate::view::{FilterKind, SortKey};
        let mut h = Harness::new(0);
        let ctx = h.ctx.clone();
        let original = h.dir.join("IMG_9.jpg");
        let aside = h.dir.join(".originals").join("IMG_9.jpg");
        std::fs::create_dir_all(aside.parent().expect("a folder")).expect("the folder");
        std::fs::copy("tests/fixtures/tiny.jpg", &aside).expect("the deleted photo");
        h.app.add_deleted(original, aside.clone());
        h.app.change_options(&ctx, |o| {
            o.sort = SortKey::Taken;
            o.filter.set(FilterKind::Colour(Label::Red), true);
            o.top = Some(10);
        });
        h.settle();

        let mut area = h.app.layout(h.window()).area;
        area.min.y = h.app.folder_tab.bar_bottom.expect("the folder bar");
        h.click_at(area.center() + eframe::egui::vec2(0.0, 28.0));
        assert_eq!(*h.app.view.paths, [aside], "the deleted photo shows");
        assert!(h.app.options.top.is_none(), "Top N went off");
        assert!(
            !h.app
                .options
                .filter
                .contains(FilterKind::Colour(Label::Red))
        );
        assert!(h.app.options.filter.contains(FilterKind::Deleted));
        assert_eq!(h.app.options.sort, SortKey::Taken, "the sort stays");
    }

    /// A photo put back while another folder opens – the job still waiting for its turn, or
    /// already running: it goes back all the same, the index and its pin follow, and only its
    /// own folder shows it, once (CER-92).
    #[test]
    fn a_photo_put_back_while_another_folder_opens_comes_back() {
        for running in [false, true] {
            let mut h = Harness::new(3);
            let ctx = h.ctx.clone();
            let b = h.dir.join("B");
            std::fs::create_dir_all(&b).unwrap();
            std::fs::copy("tests/fixtures/tiny.jpg", b.join("IMG_9.jpg")).unwrap();
            let photo = h.dir.join("IMG_2.jpg");
            let key = |path: &PathBuf| path.to_string_lossy().into_owned();
            h.app.db.set_pin(&key(&photo), true).unwrap();
            let aside = originals::set_aside(&photo).unwrap();
            h.app
                .db
                .record_deletion(&key(&photo), &key(&aside))
                .unwrap();
            let all: Vec<PathBuf> = h
                .app
                .folder
                .all
                .iter()
                .filter(|p| **p != photo)
                .cloned()
                .collect();
            h.app.folder.all = Arc::new(all);
            h.app.scan_deleted(false);
            let until = Instant::now() + Duration::from_secs(5);
            while !h.app.is_deleted(&aside) && Instant::now() < until {
                h.frame(Vec::new());
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(h.app.is_deleted(&aside), "the scan found it");

            h.app.restore(vec![aside.clone()]);
            if running {
                h.frame(Vec::new());
                assert!(h.app.deleted.restoring.is_some(), "under way");
            }
            h.app.open(&ctx, &b);
            let until = Instant::now() + Duration::from_secs(5);
            while (h.app.deleted.restoring.is_some() || !h.app.deleted.queued.is_empty())
                && Instant::now() < until
            {
                h.frame(Vec::new());
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(photo.exists() && !aside.exists(), "running: {running}");
            assert_eq!(
                h.app.db.pins().unwrap(),
                vec![key(&photo)],
                "the pin follows"
            );
            assert!(!h.app.folder.all.contains(&photo), "not B's");

            h.app.open(&ctx, &h.dir.clone());
            let shown = h.app.folder.all.iter().filter(|p| **p == photo).count();
            assert_eq!(shown, 1, "running: {running}");
            let _ = std::fs::remove_dir_all(&h.dir);
        }
    }
}
