//! Editing the current photo in another program: the remembered one (`E`), one the system
//! offers for its type, one picked by hand, or the system's chooser. The first original goes
//! to `.originals` before, and the photo reloads as soon as the other program saves it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, Instant};

use anyhow::Result;
use eframe::egui;

use crate::db::{Db, FileStamp};
use crate::external::{self, Editor};
use crate::filelock::FileLocks;
use crate::i18n;
use crate::library;
use crate::loader::Lookup;
use crate::metadata::Description;

use super::CernoApp;
use super::gate::Change;
use super::notice::Notice;

/// Setting that holds the remembered program.
pub(super) const SETTING: &str = "external_editor";
/// How long a photo opened elsewhere is watched for saves.
const WATCH_FOR: Duration = Duration::from_secs(2 * 60 * 60);
/// How often it is looked at.
const CHECK_EVERY: Duration = Duration::from_secs(1);
/// The system's programs are asked this long after the first photo shows (`poll_editors`).
const EDITORS_AFTER: Duration = Duration::from_secs(2);

/// Edit elsewhere's state.
pub(super) struct External {
    /// The program `E` opens photos in (remembered).
    pub(super) remembered: Option<Editor>,
    /// The programs the system offers, per file extension (asked once).
    pub(super) editors: HashMap<String, Vec<Editor>>,
    /// The programs for the start photo's type, asked on a thread (`poll_editors`).
    pub(super) coming: Option<mpsc::Receiver<(String, Vec<Editor>)>>,
    pub(super) asked: bool,
    /// Photos opened in another program, watched for saves.
    pub(super) watched: Vec<Watched>,
    /// A program being started (its original kept first).
    pub(super) launching: Option<mpsc::Receiver<Launched>>,
    pub(super) checked: Instant,
}

impl External {
    /// The remembered program; nothing asked or watched yet.
    pub(super) fn restore(db: &Db) -> Self {
        Self {
            remembered: db
                .setting(SETTING)
                .and_then(|text| Editor::from_setting(&text)),
            editors: HashMap::new(),
            coming: None,
            asked: false,
            watched: Vec::new(),
            launching: None,
            checked: Instant::now(),
        }
    }
}

/// A photo opened in another program, and how it looked then.
pub(super) struct Watched {
    path: PathBuf,
    stamp: Option<FileStamp>,
    /// Cerno's own writes (a star) change the file too; they bump this.
    generation: u64,
    /// The comment and keywords the photo had when the program got it: what a save that
    /// drops them gets back, when the photo has long left the loader by then (CER-92).
    description: Description,
    until: Instant,
}

/// A program being started (`None`: the system's chooser), off the UI thread: keeping the
/// original copies the whole file and waits for the file lock.
pub(super) struct Launched {
    path: PathBuf,
    editor: Option<Editor>,
    /// The file's stamp, write generation and comment and keywords just before the program
    /// got it.
    result: Result<(Option<FileStamp>, u64, Description)>,
}

impl CernoApp {
    /// `E`: the remembered program – without one, the menu at "Edit elsewhere".
    pub(super) fn edit_elsewhere(&mut self) {
        if self.view.get(self.current).is_none() {
            return;
        }
        match self.external.remembered.clone() {
            Some(editor) => self.open_in(editor),
            None => self.open_editors_list(),
        }
    }

    /// *Show in Explorer* (ticket CER-55, U6): the current photo's file selected in the file
    /// manager – with the RAW riding along, which is the same photo here.
    pub(super) fn reveal_current(&mut self) {
        let Some(path) = self.view.get(self.current).cloned() else {
            return;
        };
        if let Some(reason) = self.reveal_block(Some(&path)) {
            self.notice = Some(Notice::hint(reason));
            return;
        }
        if let Err(err) = external::reveal(&self.reveal_targets(&path)) {
            self.notice = Some(Notice::error(format!("{err:#}")));
        }
    }

    /// The photo's file, and a RAW that rides along with it (also when both are deleted).
    pub(super) fn reveal_targets(&self, path: &Path) -> Vec<PathBuf> {
        let rider = self
            .folder
            .pairs
            .companion(path)
            .or_else(|| self.deleted.companion(path));
        std::iter::once(path)
            .chain(rider)
            .map(Path::to_path_buf)
            .collect()
    }

    /// Asks the system for the current photo's programs on a thread, a moment after the first
    /// photo shows: the shell can take a while, and the first menu or `E` would wait for it.
    pub(super) fn poll_editors(&mut self, ctx: &egui::Context) {
        if let Some(coming) = &self.external.coming {
            match coming.try_recv() {
                Ok((extension, editors)) => {
                    self.external.editors.entry(extension).or_insert(editors);
                    self.external.coming = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.external.coming = None,
            }
            return;
        }
        let Some(shown) = self.startup.first_photo.filter(|_| !self.external.asked) else {
            return;
        };
        let waited = shown.elapsed();
        if waited < EDITORS_AFTER {
            ctx.request_repaint_after(EDITORS_AFTER - waited);
            return;
        }
        self.external.asked = true;
        let Some(path) = self.view.get(self.current).cloned() else {
            return;
        };
        let wanted = extension(&path);
        if self.external.editors.contains_key(&wanted) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("cerno-editors".into())
            .spawn(move || {
                let _ = tx.send((wanted, external::editors_for(&path)));
                ctx.request_repaint();
            });
        if spawned.is_ok() {
            self.external.coming = Some(rx);
        }
    }

    /// Asks the system once per file type which programs it offers.
    pub(super) fn prepare_editors(&mut self) {
        let Some(path) = self.view.get(self.current) else {
            return;
        };
        self.external
            .editors
            .entry(extension(path))
            .or_insert_with(|| external::editors_for(path));
    }

    /// The programs for the current photo's type, as asked (see `prepare_editors`).
    pub(super) fn editors_for_current(&self) -> &[Editor] {
        self.view
            .get(self.current)
            .and_then(|path| self.external.editors.get(&extension(path)))
            .map_or(&[], Vec::as_slice)
    }

    /// One of the system's programs, by its place in `editors_for_current`.
    pub(super) fn open_in_listed(&mut self, index: usize) {
        if let Some(editor) = self.editors_for_current().get(index).cloned() {
            self.open_in(editor);
        }
    }

    /// Opens the current photo in `editor`; once it started, `E` means that program.
    pub(super) fn open_in(&mut self, editor: Editor) {
        self.launch(Some(editor));
    }

    /// "Other program …": an executable picked in the file dialog, remembered like the others.
    pub(super) fn pick_editor(&mut self) {
        let mut dialog = rfd::FileDialog::new().set_title(i18n::t().external_pick_title);
        if cfg!(windows) {
            dialog = dialog.add_filter("exe", &["exe"]);
        }
        if let Some(program) = dialog.pick_file() {
            self.open_in(Editor::program(&program));
        }
    }

    /// The system's own chooser – what is picked there is not remembered.
    pub(super) fn edit_with_chooser(&mut self) {
        self.launch(None);
    }

    /// One action at a time, then a worker keeps the first original in `.originals` (without
    /// that copy the program does not start) and starts the program.
    fn launch(&mut self, editor: Option<Editor>) {
        let Some(path) = self.view.get(self.current).cloned() else {
            return;
        };
        if self.external.launching.is_some() || !self.allowed(Change::External, Some(&path)) {
            return;
        }
        // A video playing here would keep its file open in the other program's way.
        self.stop_video();
        let image = match self.loader.get(self.current) {
            Lookup::Ready(image) => Some(image),
            _ => None,
        };
        let known = self.description_of(&path, image.as_deref());
        let (tx, rx) = mpsc::channel();
        let db = Arc::clone(&self.db);
        let files = Arc::clone(&self.files);
        std::thread::spawn(move || {
            let result = keep_and_start(&db, &files, &path, editor.as_ref(), known);
            let _ = tx.send(Launched {
                path,
                editor,
                result,
            });
        });
        self.external.launching = Some(rx);
    }

    /// The started program (or why not), then the photos opened elsewhere: for one another
    /// program has saved, the index forgets the old version and the writer puts back the marks
    /// the save dropped; then it is reloaded and analysed again. Cerno's own writes are told
    /// apart by the write generation.
    pub(super) fn poll_external(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.external.launching {
            match rx.try_recv() {
                Ok(launched) => {
                    self.external.launching = None;
                    self.launched(launched);
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => self.external.launching = None,
            }
        }
        if self.external.watched.is_empty() {
            return;
        }
        if self.external.checked.elapsed() < CHECK_EVERY {
            ctx.request_repaint_after(CHECK_EVERY);
            return;
        }
        self.external.checked = Instant::now();
        let now = Instant::now();
        self.external.watched.retain(|w| w.until > now);
        let mut saved = Vec::new();
        for watched in &mut self.external.watched {
            // Mid-write the file already differs while the generation is still the old one:
            // a busy photo waits, and so does one whose write started or ended meanwhile.
            let (generation, ours) = self.files.last_write(&watched.path);
            let stamp = FileStamp::of(&watched.path).ok();
            if self.files.busy(&watched.path) || self.files.generation(&watched.path) != generation
            {
                continue;
            }
            if stamp.is_some()
                && stamp != watched.stamp
                && saved_by_another(watched.generation, generation, stamp, ours)
            {
                saved.push((watched.path.clone(), watched.description.clone()));
            }
            // A write of Cerno's that left the stamp as it was still counts (CER-92): else
            // the program's next save would look like it.
            if stamp.is_some() {
                watched.stamp = stamp;
            }
            watched.generation = generation;
        }
        for (path, description) in saved {
            self.saved_elsewhere(&path, description);
        }
        ctx.request_repaint_after(CHECK_EVERY);
    }

    fn launched(&mut self, launched: Launched) {
        let Launched {
            path,
            editor,
            result,
        } = launched;
        let t = i18n::t();
        match result {
            Ok((stamp, generation, description)) => {
                self.external.watched.retain(|w| w.path != path);
                self.external.watched.push(Watched {
                    path,
                    stamp,
                    generation,
                    description,
                    until: Instant::now() + WATCH_FOR,
                });
                if let Some(editor) = editor {
                    self.db.put_setting(SETTING, &editor.to_setting());
                    self.notice = Some(Notice::hint((t.external_opened)(&editor.name)));
                    self.external.remembered = Some(editor);
                }
            }
            Err(err) => {
                self.notice = Some(Notice::error((t.external_failed)(&format!("{err:#}"))));
            }
        }
    }

    /// Another program saved `path`: the writer gets the marks Cerno showed until now (read
    /// before anything reloads), and only once they are back is the photo reloaded
    /// (`reload_saved`) – a reload first would show the file without them. `started`: the
    /// comment and keywords when the program got the photo, for one no longer loaded.
    fn saved_elsewhere(&mut self, path: &Path, started: Description) {
        let image = self
            .view
            .iter()
            .position(|candidate| candidate == path)
            .and_then(|index| match self.loader.get(index) {
                Lookup::Ready(image) => Some(image),
                _ => None,
            });
        let rating = self.rating_of(path, image.as_deref());
        let label = self.label_of(path, image.as_deref());
        let description = self
            .description_of(path, image.as_deref())
            .unwrap_or(started);
        if let Err(err) = self.db.forget_file(&path.to_string_lossy()) {
            log::warn!("index: {err:#}");
        }
        log::info!("changed elsewhere: {}", path.display());
        self.writer
            .keep_marks(path.to_path_buf(), rating, label, description);
    }

    /// The writer is done with a photo another program saved: the new version is shown and
    /// analysed again.
    pub(super) fn reload_saved(&mut self, path: &Path) {
        self.refresh_edited(path);
        let name = library::file_name_lossy(path);
        self.notice = Some(Notice::hint((i18n::t().external_reloaded)(&name)));
    }
}

/// The watched file differs from how it was last seen: another program saved it unless
/// Cerno wrote since (`generation` moved) and the file is still as that write left it
/// (`ours`) – a save after Cerno's own write is the program's too (CER-92).
fn saved_by_another(
    seen: u64,
    generation: u64,
    stamp: Option<FileStamp>,
    ours: Option<FileStamp>,
) -> bool {
    generation == seen || stamp != ours
}

/// Keeps the first original, notes how the file looks, then starts the program.
fn keep_and_start(
    db: &Db,
    files: &FileLocks,
    path: &Path,
    editor: Option<&Editor>,
    known: Option<Description>,
) -> Result<(Option<FileStamp>, u64, Description)> {
    let seen = {
        let _held = files.hold(path);
        crate::originals::keep(db, path)?;
        // Not shown yet (still loading): read from the file – a sidecar's where it has one.
        let description = known.unwrap_or_else(|| {
            if crate::sidecar::applies(path) {
                crate::metadata::read_sidecar(path).description
            } else {
                std::fs::read(path)
                    .map(|bytes| crate::metadata::read(&bytes).description)
                    .unwrap_or_default()
            }
        });
        (
            FileStamp::of(path).ok(),
            files.generation(path),
            description,
        )
    };
    match editor {
        Some(editor) => external::open(editor, path)?,
        None => external::choose(path)?,
    }
    Ok(seen)
}

/// The lower-case extension that keys `CernoApp::editors`.
pub(super) fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The watcher's question for each poll: did another program save? `A`, `B`: the file's
    /// stamps; `A'`: how a write of Cerno's left it (CER-92).
    #[test]
    fn a_save_after_cernos_own_write_is_the_programs() {
        let stamp = |size| Some(FileStamp { size, mtime_ns: 1 });
        let (a, a2, b) = (stamp(1), stamp(2), stamp(3));
        // Seen at generation 0; the program saved, Cerno wrote nothing: its save.
        assert!(saved_by_another(0, 0, b, None));
        // Cerno wrote (generation 1) and the file is as that write left it: Cerno's.
        assert!(!saved_by_another(0, 1, a2, a2));
        // Cerno wrote and the program saved after it, both between two polls: the program's.
        assert!(saved_by_another(0, 1, b, a2));
        // (A, 0) → (A, 1) → (B, 1): Cerno's write left A as it was and was taken in, so the
        // program's save to B is the program's.
        assert!(saved_by_another(1, 1, b, a));
    }
}
