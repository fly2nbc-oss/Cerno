//! The photo show as a file, from the app's side: the export card (`E` on the show's card),
//! what it remembers, the one that runs in the background and how it ends.

use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use eframe::egui::{self, Rect, ViewportCommand};

use crate::playback::{self, Codec};
use crate::show::export::{Export, Job, Size, free_file};
use crate::show::library::Known;
use crate::ui::overlays;
use crate::ui::show_export as card;
use crate::ui::video_controls::clock;
use crate::{external, i18n, library, rename};

use super::CernoApp;
use super::menu::ConfirmAction;
use super::notice::Notice;
use super::show::{Card, choice};

const SIZE: &str = "show_export_size";
const CODEC: &str = "show_export_codec";
const FOLDER: &str = "show_export_folder";

const CODECS: [Codec; 2] = [Codec::H264, Codec::Hevc];

/// What is remembered, what the system can write, and the export that runs.
pub(super) struct Exports {
    size: Size,
    codec: Codec,
    folder: Option<PathBuf>,
    /// As `CODECS`; `None` until it is known.
    can: Option<[bool; 2]>,
    asking: Option<mpsc::Receiver<[bool; 2]>>,
    running: Option<Export>,
    /// The last file written.
    written: Option<PathBuf>,
}

impl Exports {
    pub(super) fn restore(db: &crate::db::Db) -> Self {
        let number = |key| db.setting(key).and_then(|at| at.parse::<usize>().ok());
        Self {
            size: number(SIZE)
                .and_then(|at| Size::ALL.get(at).copied())
                .unwrap_or_default(),
            codec: number(CODEC)
                .and_then(|at| CODECS.get(at).copied())
                .unwrap_or_default(),
            folder: db
                .setting(FOLDER)
                .filter(|dir| !dir.is_empty())
                .map(PathBuf::from),
            can: None,
            asking: None,
            running: None,
            written: None,
        }
    }

    /// The format chosen, or the other one where this system can't write it.
    fn codec(&self) -> Codec {
        match self.can {
            Some([true, false]) => Codec::H264,
            Some([false, true]) => Codec::Hevc,
            _ => self.codec,
        }
    }

    pub(super) fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// The files an export still needs; without a path: whether one runs.
    pub(super) fn needs(&self, path: Option<&Path>) -> bool {
        self.running
            .as_ref()
            .is_some_and(|export| path.is_none_or(|path| export.needs.contains(path)))
    }

    /// Broken off; its unfinished file is gone afterwards.
    pub(super) fn stop(&mut self) {
        self.running = None;
    }
}

/// A title as a file name: what a file system refuses becomes a space.
fn name_of(title: &str) -> String {
    let allowed = |c: char| !c.is_control() && !"<>:\"/\\|?*".contains(c);
    let name: String = title
        .chars()
        .map(|c| if allowed(c) { c } else { ' ' })
        .collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name.trim_end_matches(['.', ' ']).to_owned();
    if rename::check(&name).is_ok() {
        name
    } else {
        i18n::t().cmd_show.to_owned()
    }
}

/// `38 % · 2 min left`.
fn progress(export: &Export) -> String {
    let t = i18n::t();
    if export.cancelled() {
        return t.export_stopping.to_owned();
    }
    let left = export.left().map(|left| {
        let seconds = left.as_secs();
        if seconds >= 90 {
            format!("{} min", (seconds + 30) / 60)
        } else {
            // Tens: single seconds only flicker.
            format!("{} s", (seconds / 10 + 1) * 10)
        }
    });
    (t.export_progress)((export.done() * 100.0) as usize, left.as_deref())
}

impl CernoApp {
    /// Asks once what this system can write; GStreamer may still load, so on a thread.
    pub(super) fn ask_encoders(&mut self, ctx: &egui::Context) {
        let exports = &mut self.show.exports;
        if exports.can.is_some() || exports.asking.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("cerno-encoders".into())
            .spawn(move || {
                let _ = tx.send(CODECS.map(playback::can_encode));
                wake.request_repaint();
            });
        exports.asking = spawned.ok().map(|_| rx);
    }

    /// `E` on the show's card.
    pub(super) fn open_export(card: &mut Card) {
        card.export = Some(name_of(&card.title));
    }

    pub(super) fn draw_export(
        &mut self,
        ctx: &egui::Context,
        window: Rect,
        card: &mut Card,
        known: &[Known],
        waiting: bool,
    ) {
        let t = i18n::t();
        let Some(mut name) = card.export.take() else {
            return;
        };
        let exports = &self.show.exports;
        let codec = exports.codec();
        let can = exports.can.unwrap_or([true; 2]);
        let folder = exports
            .folder
            .clone()
            .or_else(crate::paths::video_dir)
            .or_else(|| self.folder.dir.clone())
            .unwrap_or_default();
        let name_error = rename::check(name.trim())
            .err()
            .map(super::rename::invalid_text);
        let blocked = if can == [false; 2] {
            Some(t.export_no_encoder.to_owned())
        } else if waiting {
            Some(t.show_listening.to_owned())
        } else if card.plan.slots.is_empty() {
            Some(t.no_match.to_owned())
        } else {
            name_error.clone()
        };
        let seconds = card.plan.seconds;
        let mut view = card::View {
            name: &mut name,
            name_error,
            folder: &folder,
            sizes: Size::ALL
                .iter()
                .zip(t.export_size_hints)
                .map(|(size, hint)| choice(size.label(), hint, *size == exports.size, true))
                .collect(),
            codecs: CODECS
                .iter()
                .zip(["H.264", "HEVC"])
                .zip(t.export_codec_hints)
                .zip(can)
                .map(|(((which, label), hint), can)| {
                    let hint = if can { hint } else { t.export_no_codec };
                    choice(label, hint, *which == codec, can)
                })
                .collect(),
            line: (t.export_line)(
                &clock(Duration::from_secs_f64(seconds)),
                exports.size.fps() as usize,
                &i18n::size(exports.size.bytes(codec, seconds)),
            ),
            blocked,
            running: exports
                .running
                .as_ref()
                .map(|export| (export.done(), progress(export))),
            written: exports.written.is_some(),
        };
        let out = card::show(ctx, window, &mut view);
        card.export = (!out.back).then_some(name);
        let exports = &mut self.show.exports;
        if let Some((at, size)) = out.size.and_then(|at| Some((at, *Size::ALL.get(at)?))) {
            exports.size = size;
            self.db.put_setting(SIZE, &at.to_string());
        }
        if let Some((at, codec)) = out.codec.and_then(|at| Some((at, *CODECS.get(at)?))) {
            exports.codec = codec;
            self.db.put_setting(CODEC, &at.to_string());
        }
        if out.cancel
            && let Some(running) = &exports.running
        {
            running.cancel();
        }
        if out.reveal
            && let Some(file) = exports.written.clone()
            && let Err(err) = external::reveal(&[file])
        {
            self.notice = Some(Notice::error(format!("{err:#}")));
        }
        if out.pick_folder {
            let dialog = rfd::FileDialog::new().set_title(t.export_folder);
            if let Some(dir) = dialog.set_directory(&folder).pick_folder() {
                self.db.put_setting(FOLDER, &dir.to_string_lossy());
                self.show.exports.folder = Some(dir);
            }
        }
        if out.start {
            self.start_export(ctx, card, known, &folder);
        }
    }

    /// Writes the show in the background; the card goes, so the photos can be looked at on.
    fn start_export(&mut self, ctx: &egui::Context, card: &mut Card, known: &[Known], dir: &Path) {
        let name = card.export.take().unwrap_or_default();
        let exports = &self.show.exports;
        if exports.is_running() {
            return;
        }
        let job = Job {
            plan: Arc::clone(&card.plan),
            style: self.show.style,
            title: card.title.clone(),
            sources: card.sources.clone(),
            shots: card.shots.clone(),
            music: self.playlist(card, known),
            speaks: self.show.video_sound,
            size: exports.size,
            codec: exports.codec(),
            file: free_file(dir, name.trim()),
            files: Arc::clone(&self.files),
            db: Arc::clone(&self.db),
        };
        match Export::start(ctx, job) {
            Ok(export) => {
                self.show.exports.running = Some(export);
                card.leave = true;
            }
            Err(err) => {
                self.notice = Some(Notice::error((i18n::t().export_failed)(&err.to_string())))
            }
        }
    }

    /// Every frame: what the system can write, an export that ended, the window's close.
    pub(super) fn poll_export(&mut self, ctx: &egui::Context) {
        let t = i18n::t();
        let exports = &mut self.show.exports;
        if let Some(can) = exports.asking.as_ref().and_then(|rx| rx.try_recv().ok()) {
            exports.can = Some(can);
            exports.asking = None;
        }
        let Some(export) = &exports.running else {
            return;
        };
        if let Some(outcome) = export.outcome() {
            let file = export.file.clone();
            let name = library::file_name_lossy(&file);
            exports.running = None;
            self.notice = Some(match outcome {
                Ok(Some(bytes)) => {
                    let dir = file.parent().map(|dir| dir.display().to_string());
                    exports.written = Some(file);
                    let dir = dir.unwrap_or_default();
                    Notice::hint((t.export_done)(&name, &i18n::size(bytes), &dir))
                }
                Ok(None) => Notice::hint(t.export_cancelled),
                Err(err) => Notice::error((t.export_failed)(&err)),
            });
        } else if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.ask(ConfirmAction::QuitExport, false);
        }
    }

    /// The export is given up, then the window closes as always.
    pub(super) fn quit_export(&mut self, ctx: &egui::Context) {
        self.show.exports.stop();
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// The export's progress over the photo.
    pub(super) fn draw_export_progress(&self, ui: &egui::Ui, centre: egui::Pos2) {
        let Some(export) = &self.show.exports.running else {
            return;
        };
        let t = i18n::t();
        let text = format!("{} – {}", t.cmd_show, progress(export));
        if overlays::export_progress(ui, centre, text, export.done(), t.export_cancel) {
            export.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Key, Modifiers};

    use super::super::harness::Harness;
    use super::super::layer::Layer;
    use super::*;

    const NONE: Modifiers = Modifiers::NONE;

    /// `E` opens the export card, the arrows choose size and format (remembered), `Esc` goes
    /// back; `Enter` writes in the background while the photos show again.
    #[test]
    fn the_show_is_exported_from_its_card() {
        #[cfg(feature = "video")]
        let _turn = playback::test_lock();
        let mut h = Harness::new(3);
        let out = h.dir.join("videos");
        std::fs::create_dir_all(&out).expect("folder");
        h.app.show.exports.folder = Some(out.clone());
        h.app.show.exports.can = Some([true; 2]);
        let name = |h: &Harness| match &h.app.layer {
            Layer::Show(card) => card.export.clone(),
            _ => panic!("no card"),
        };
        h.press(Key::T, NONE);
        h.press(Key::E, NONE);
        assert!(name(&h).is_some_and(|name| !name.is_empty()));
        // In the smallest window the choices scroll and the buttons stay in sight.
        h.screen = [640.0, 420.0];
        for _ in 0..4 {
            h.frame(Vec::new());
        }
        let id = egui::Id::unique("show-export").with("height");
        let height = h.ctx.data(|d| d.get_temp::<f32>(id)).expect("a card");
        assert!((200.0..323.5).contains(&height), "{height}");
        h.press(Key::ArrowLeft, NONE);
        h.press(Key::ArrowDown, NONE);
        let kept = Exports::restore(&h.app.db);
        assert_eq!((kept.size, kept.codec), (Size::Small, Codec::Hevc));
        h.press(Key::ArrowDown, NONE);
        assert_eq!(h.app.show.exports.codec, Codec::H264);
        h.press(Key::Escape, NONE);
        assert_eq!((h.layer(), name(&h)), ("show", None));

        h.press(Key::E, NONE);
        for _ in 0..400 {
            h.press(Key::Enter, NONE);
            if h.app.show.exports.is_running() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(h.layer(), "none", "the photos show again");
        // Its photos stay where they are, marks go in; the window's close is asked about.
        let path = h.app.view[0].clone();
        assert!(h.app.show.exports.needs(Some(&path)));
        let told = h.close_window();
        if h.app.show.exports.is_running() {
            assert!(told.contains(&ViewportCommand::CancelClose));
            assert_eq!(h.layer(), "confirm");
            h.press(Key::Escape, NONE);
        }
        // Broken off, nothing is left in the folder.
        h.app.show.exports.stop();
        assert_eq!(std::fs::read_dir(&out).expect("folder").count(), 0);
    }

    #[test]
    fn a_title_becomes_a_file_name() {
        assert_eq!(name_of("2026 Roadtrip"), "2026 Roadtrip");
        assert_eq!(name_of(" Was? Wo: hier/dort. "), "Was Wo hier dort");
        // Tests never switch the language.
        assert_eq!(name_of(""), "Photo show");
        assert_eq!(name_of("CON"), "Photo show");
    }
}
