//! Copy and move of the photos on screen, and deletion with the countdown.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::i18n;
use crate::library;
use crate::originals;
use crate::rename;
use crate::transfer::{Mode as TransferMode, Outcome as TransferOutcome};

use super::CernoApp;
use super::gate::Change;
use super::notice::Notice;

fn same_folder(open: &Path, dest: &Path) -> bool {
    match (open.canonicalize(), dest.canonicalize()) {
        (Ok(open), Ok(dest)) => open == dest,
        _ => open == dest,
    }
}

impl CernoApp {
    /// Copies or moves every photo the filter currently shows. Choosing the folder is the
    /// confirmation – no extra question. The folder dialog blocks, like opening a folder; the
    /// files themselves move on a background thread once pending rating writes have finished.
    pub(super) fn begin_transfer(&mut self, ctx: &egui::Context, mode: TransferMode) {
        let t = i18n::t();
        if self.view.is_empty() {
            self.notice = Some(Notice::hint(t.no_match));
            return;
        }
        if self.transfers.is_busy() {
            self.notice = Some(Notice::hint(t.transfer_busy));
            return;
        }
        if !self.allowed(Change::Transfer, None) {
            return;
        }
        let title = match mode {
            TransferMode::Copy => t.transfer_copy_cmd,
            TransferMode::Move => t.transfer_move_cmd,
            TransferMode::Rename => t.rename_title,
        };
        let mut dialog = rfd::FileDialog::new().set_title(title);
        if let Some(dir) = &self.folder.dir {
            dialog = dialog.set_directory(dir);
        }
        let Some(dest) = dialog.pick_folder() else {
            return;
        };
        if self
            .folder
            .dir
            .as_deref()
            .is_some_and(|dir| same_folder(dir, &dest))
        {
            self.notice = Some(Notice::hint(t.transfer_same_folder));
            return;
        }
        // The selected photos shown, else every photo shown; deleted ones (the 🗑 box) stay
        // where they are.
        let sources = self.bulk_targets();
        if sources.is_empty() {
            self.notice = Some(Notice::hint(t.no_match));
            return;
        }
        // A pair's RAW rides along with its JPEG.
        let riders: HashMap<PathBuf, PathBuf> = sources
            .iter()
            .filter_map(|jpeg| {
                Some((
                    jpeg.clone(),
                    self.folder.pairs.companion(jpeg)?.to_path_buf(),
                ))
            })
            .collect();
        // Marks not written yet are tried once more first; the job waits for that try.
        let involved: Vec<PathBuf> = sources.iter().chain(riders.values()).cloned().collect();
        self.retry_before(&involved);
        // A playing video keeps its file open; the job waits until it is closed.
        self.stop_video();
        self.transfers.push(mode, sources, riders, dest);
        self.poll_transfer(ctx);
    }

    pub(super) fn poll_transfer(&mut self, ctx: &egui::Context) {
        let videos_open = !self.videos_released();
        let writer = self.writer.status();
        let writes_pending = writer.pending > 0
            || writer.retrying()
            || videos_open
            || self
                .edits
                .thread
                .as_ref()
                .is_some_and(|thread| !thread.is_finished());
        let repaint = ctx.clone();
        let waiting = self
            .transfers
            .kick(writes_pending, move || repaint.request_repaint());
        if let Some(outcome) = self.transfers.poll() {
            self.finish_transfer(ctx, outcome);
        }
        // While it waits for rating writes, and while it runs: the progress moves on its own.
        if waiting || self.transfers.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn finish_transfer(&mut self, ctx: &egui::Context, outcome: TransferOutcome) {
        if outcome.mode == TransferMode::Rename {
            self.finish_rename(ctx, &outcome);
            return;
        }
        let t = i18n::t();
        let (name, err) = outcome
            .failed
            .first()
            .map(|(path, err)| (library::file_name_lossy(path), err.clone()))
            .unwrap_or_default();
        let text = (t.transfer_done)(
            outcome.mode == TransferMode::Move,
            outcome.done.len(),
            outcome.skipped.len(),
            &name,
            &err,
        );
        self.notice = Some(if outcome.failed.is_empty() {
            Notice::hint(text)
        } else {
            Notice::error(text)
        });
        if outcome.mode == TransferMode::Move && !outcome.done.is_empty() {
            self.retarget_moved(&outcome);
            let gone: HashSet<&PathBuf> = outcome.done.iter().map(|(src, _)| src).collect();
            for (src, _) in &outcome.done {
                self.marks.ratings.remove(src);
                self.marks.labels.remove(src);
                self.marks.descriptions.remove(src);
                self.folder.pairs.forget(src);
            }
            if self
                .viewer
                .pinned
                .as_ref()
                .is_some_and(|path| gone.contains(path))
            {
                self.viewer.pinned = None;
            }
            let all: Vec<PathBuf> = self
                .folder
                .all
                .iter()
                .filter(|path| !gone.contains(*path))
                .cloned()
                .collect();
            self.folder.all = Arc::new(all);
            self.sync_library();
            self.rebuild_view(ctx, None);
            // The pinned photos stay pinned where they went: the collection is gathered again.
            if self.folder.collection {
                self.gather_pins(ctx);
            }
        }
    }

    /// Files moved or renamed: what knows them by path follows – step by step in an order
    /// that never puts one photo's state onto another's: two photos swapping names go through
    /// a temporary name here too (CER-92).
    pub(super) fn retarget_moved(&mut self, outcome: &TransferOutcome) {
        if !outcome.moves() {
            return;
        }
        let moves: Vec<(PathBuf, PathBuf)> = outcome
            .done
            .iter()
            .chain(&outcome.riders)
            .cloned()
            .collect();
        let steps: Vec<(PathBuf, PathBuf)> = rename::order(&moves)
            .into_iter()
            .map(|step| (step.from, step.to))
            .collect();
        self.listed_follow(&steps);
        for (src, dest) in &steps {
            // Marks not written yet follow too, and are written there.
            self.writer.moved(src.clone(), dest.clone());
            // The kept original follows into `.originals` at the destination first.
            if let Err(err) = originals::follow(&self.db, src, dest) {
                log::warn!("kept original of {}: {err:#}", src.display());
            }
            if let Err(err) = self
                .db
                .retarget_path(&src.to_string_lossy(), &dest.to_string_lossy())
            {
                log::warn!("index: {err:#}");
            }
            // Moved into a folder that is shown too (subfolders): still among the best.
            if self.browse.top_pick.remove(src) {
                self.browse.top_pick.insert(dest.clone());
            }
            if let Some(aside) = &mut self.browse.filter_aside {
                aside.follow(src, dest);
            }
            self.marks.journal.follow(src, dest);
            self.selection.follow(src, dest);
        }
        // The index moved the marks made in Cerno along.
        self.reload_pins();
    }

    /// The photos on screen are set aside into `.originals` with the usual countdown – no question, `Esc`
    /// brings them all back, like `Delete` for a single photo.
    pub(super) fn delete_selection(&mut self, ctx: &egui::Context) {
        let shown = self.bulk_targets();
        if shown.is_empty() {
            self.notice = Some(Notice::hint(i18n::t().no_match));
            return;
        }
        if !self.allowed(Change::Delete, None) {
            return;
        }
        let now = Instant::now();
        for path in shown {
            self.queue_deletion(path, now);
        }
        self.rebuild_view(ctx, None);
    }

    /// Queues a photo for the countdown – a pair's RAW rides along, uncounted.
    /// Marks not written yet are tried once more meanwhile.
    fn queue_deletion(&mut self, path: PathBuf, now: Instant) {
        let rider = self.folder.pairs.companion(&path).map(Path::to_path_buf);
        let mut involved = vec![path.clone()];
        involved.extend(rider.clone());
        self.retry_before(&involved);
        if let Some(raw) = rider {
            self.deletions.push_rider(raw);
        }
        self.deletions.push(path, now);
    }

    /// All rejected photos are set aside – with the usual countdown, `Esc` brings them back.
    pub(super) fn delete_rejected(&mut self, ctx: &egui::Context) {
        if !self.allowed(Change::Delete, None) {
            return;
        }
        let now = Instant::now();
        for path in self.rejected() {
            self.queue_deletion(path, now);
        }
        self.rebuild_view(ctx, None);
    }

    /// Hides the photo at once; it moves into `.originals` when the countdown runs out.
    fn delete(&mut self, ctx: &egui::Context, path: PathBuf, keep: Option<PathBuf>) {
        self.queue_deletion(path, Instant::now());
        self.rebuild_view(ctx, keep);
    }

    /// `Del`: the photo shown – or, while selected photos are shown, those, as *Delete
    /// selection* does (CER-92, E1; the countdown names how many). `F2` stays with the photo
    /// shown.
    pub(super) fn delete_current(&mut self, ctx: &egui::Context) {
        if !self.selected_shown().is_empty() {
            self.delete_selection(ctx);
            return;
        }
        self.delete_photo(ctx);
    }

    /// The Edit tab's *Delete*: the photo shown alone, selected photos or not – the tab acts
    /// on the photo shown.
    pub(super) fn delete_photo(&mut self, ctx: &egui::Context) {
        let Some(path) = self.view.get(self.current).cloned() else {
            return;
        };
        if !self.allowed(Change::Delete, Some(&path)) {
            return;
        }
        let keep = self.neighbour(self.current, &[&path]);
        self.delete(ctx, path, keep);
    }

    /// Esc while the countdown runs: every waiting photo comes back.
    pub(super) fn undo_deletions(&mut self, ctx: &egui::Context) {
        if self.deletions.cancel() > 0 {
            self.rebuild_view(ctx, None);
        }
    }

    /// A photo was really set aside at `aside`: it teaches the taste model what the user
    /// doesn't like. Its first original stays in `.originals`, and so does the index row
    /// pointing at it; its own row moves along, so it can come back (`deleted`).
    pub(super) fn forget_deleted(&self, path: &Path, aside: &Path) {
        if let Err(err) = self
            .db
            .record_deletion(&path.to_string_lossy(), &aside.to_string_lossy())
        {
            log::warn!("index: {err:#}");
        }
    }

    /// Starts due deletions and applies finished ones.
    pub(super) fn process_deletions(&mut self, ctx: &egui::Context) {
        let repaint = ctx.clone();
        // A stopped video's file must be closed before it is set aside (Windows refuses to
        // move an open file); the countdown is long enough that this hardly ever waits.
        if self.videos_released() {
            self.deletions
                .tick(Instant::now(), move || repaint.request_repaint());
        } else {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        if let Some(done) = self.deletions.poll() {
            if !done.deleted.is_empty() {
                let gone: HashSet<&PathBuf> = done.deleted.iter().map(|(from, _)| from).collect();
                let all: Vec<PathBuf> = self
                    .folder
                    .all
                    .iter()
                    .filter(|p| !gone.contains(p))
                    .cloned()
                    .collect();
                for (path, aside) in &done.deleted {
                    // A deleted photo takes no marks: those not written are dropped.
                    self.writer.forget(path.clone());
                    self.folder.pairs.forget(path);
                    self.marks.ratings.remove(path);
                    self.marks.labels.remove(path);
                    self.marks.descriptions.remove(path);
                    self.forget_deleted(path, aside);
                    self.add_deleted(path.clone(), aside.clone());
                }
                self.analyzer.taste_changed();
                // The index moved their marks made in Cerno into `.originals` with them.
                self.reload_pins();
                self.folder.all = Arc::new(all);
                self.sync_library();
            }
            if let Some((path, err)) = done.failed.first() {
                self.notice = Some(Notice::error((i18n::t().delete_failed)(
                    done.failed.len(),
                    &library::file_name_lossy(path),
                    err,
                )));
            }
            self.rebuild_view(ctx, None);
        }
        if self.deletions.countdown(Instant::now()).is_some() {
            // Animates the countdown bar and makes sure it fires without input.
            ctx.request_repaint();
        }
    }
}
