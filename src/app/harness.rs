//! The whole app without a window, for tests: an index in memory, a writer without its thread,
//! a deletion that only records, ExifTool as found. Nothing touches the user's files, index,
//! models or programs: the photos are copies of the test fixture in a temp folder, and keys
//! that open dialogs, switch the language (`i18n::set` is not for tests) or reopen the folder
//! (that would start the analysis) are refused.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use eframe::App as _;
use eframe::egui::{self, Event, Key, Modifiers, RawInput, Rect, pos2, vec2};

use super::layer::Layer;
use super::{CernoApp, Parts, exiftool, keys};
use crate::db::Db;
use crate::filelock::FileLocks;
use crate::gamepad as pad;
use crate::metadata::Rating;
use crate::rating::RatingWriter;
use crate::ui::help::Page;

/// A window of this size: wide enough for every bar.
const SCREEN: [f32; 2] = [1280.0, 860.0];

/// A file dropped on the window: only its path is asked for.
#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|err| err.to_string())
    }
}

pub(super) struct Harness {
    pub(super) app: CernoApp,
    pub(super) ctx: egui::Context,
    pub(super) dir: PathBuf,
    time: f64,
    /// Dropped on the window in the next frame.
    dropped: Option<PathBuf>,
    /// The window's size in points: `SCREEN`, or a narrow one (`with_screen`).
    pub(super) screen: [f32; 2],
    /// The window reports full screen from the next frame on.
    pub(super) fullscreen: bool,
    /// The mouse pointer the last frame asked for.
    pub(super) cursor: egui::CursorIcon,
    /// The window has the keyboard focus.
    pub(super) focused: bool,
}

fn no_writer(_: egui::Context, _: Arc<Db>, _: Arc<FileLocks>) -> RatingWriter {
    RatingWriter::detached()
}

/// Deleting only says where the photo went; nothing moves.
fn recorder(path: &Path) -> Result<PathBuf, String> {
    Ok(path.with_extension("aside"))
}

impl Harness {
    /// The app on `photos` copies of `tests/fixtures/tiny.jpg` (`IMG_1.jpg` …), the first one
    /// current. The first-start question about updates counts as answered.
    pub(super) fn new(photos: usize) -> Self {
        Self::with(photos, true)
    }

    /// The same, with the update question still to come.
    pub(super) fn asking_about_updates(photos: usize) -> Self {
        Self::with(photos, false)
    }

    fn with(photos: usize, update_asked: bool) -> Self {
        static RUN: AtomicUsize = AtomicUsize::new(0);
        let ctx = crate::theme::test_context();
        keys::keep_zoom_keys(&ctx);
        let db = Db::open_in_memory().expect("an index in memory");
        if update_asked {
            db.put_setting("update_asked", "1");
        }
        let parts = Parts {
            db: Arc::new(db),
            notice: None,
            remover: recorder,
            writer: no_writer,
            exiftool: exiftool::ExifToolSetup::found,
            gamepad: |_| None,
        };
        let mut app = CernoApp::assemble(&ctx, parts, Instant::now());
        let dir = std::env::temp_dir().join(format!(
            "cerno-harness-{}-{}",
            std::process::id(),
            RUN.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("temp folder");
        let paths: Vec<PathBuf> = (1..=photos)
            .map(|n| {
                let path = dir.join(format!("IMG_{n}.jpg"));
                std::fs::copy("tests/fixtures/tiny.jpg", &path).expect("fixture copy");
                path
            })
            .collect();
        // What `open` does for the view, without `Library::open` and the analysis (it would
        // load the models).
        let paths = Arc::new(paths);
        app.folder.all_index = paths
            .iter()
            .enumerate()
            .map(|(index, path)| (path.clone(), index))
            .collect();
        app.folder.all = Arc::clone(&paths);
        app.folder.library = paths;
        app.folder.dir = Some(dir.clone());
        app.rebuild_view(&ctx, None);
        Self {
            app,
            ctx,
            dir,
            time: 0.0,
            dropped: None,
            screen: SCREEN,
            fullscreen: false,
            cursor: egui::CursorIcon::Default,
            focused: true,
        }
    }

    /// The same harness in a window of `width` × `height` points from the next frame on.
    pub(super) fn with_screen(mut self, width: f32, height: f32) -> Self {
        self.screen = [width, height];
        self
    }

    /// One frame with these events, through the input hook like eframe's (`Tab`).
    pub(super) fn frame(&mut self, events: Vec<Event>) {
        self.window_frame(events, false);
    }

    /// One frame in which the window's × (or `Alt+F4`) asks to close it; what the app told the
    /// window (`CancelClose`, `Close`).
    pub(super) fn close_window(&mut self) -> Vec<egui::ViewportCommand> {
        self.window_frame(Vec::new(), true)
    }

    /// One frame; `close`: the window is asked to close. What the app told the window.
    pub(super) fn window_frame(
        &mut self,
        events: Vec<Event>,
        close: bool,
    ) -> Vec<egui::ViewportCommand> {
        self.time += 1.0 / 60.0;
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(self.screen[0], self.screen[1]),
            )),
            time: Some(self.time),
            focused: self.focused,
            events,
            ..Default::default()
        };
        if let Some(path) = self.dropped.take() {
            raw.dropped_files.push(Arc::new(Dropped(path)));
        }
        if self.fullscreen {
            raw.viewports
                .entry(egui::ViewportId::ROOT)
                .or_default()
                .fullscreen = Some(true);
        }
        if close {
            raw.viewports
                .entry(egui::ViewportId::ROOT)
                .or_default()
                .events
                .push(egui::ViewportEvent::Close);
        }
        self.app.raw_input_hook(&self.ctx, &mut raw);
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(raw, |ui| app.run_frame(ui));
        output.textures_delta.clear();
        self.cursor = output.platform_output.cursor_icon;
        output
            .viewport_output
            .remove(&egui::ViewportId::ROOT)
            .map(|viewport| viewport.commands)
            .unwrap_or_default()
    }

    /// One frame in which `path` is dropped on the window.
    pub(super) fn drop_on_window(&mut self, path: &Path) {
        self.dropped = Some(path.to_path_buf());
        self.frame(Vec::new());
    }

    /// The whole window.
    pub(super) fn window(&self) -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(self.screen[0], self.screen[1]))
    }

    /// Two frames: an `Area` shows from its second one (egui measures it first).
    pub(super) fn settle(&mut self) {
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    /// A click at `at`: the pointer moves there, presses, lets go – a frame each.
    pub(super) fn click_at(&mut self, at: egui::Pos2) {
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
    }

    /// One key with these modifiers, pressed and released in one frame.
    pub(super) fn press(&mut self, key: Key, modifiers: Modifiers) {
        self.frame(presses(&[(key, modifiers)]));
    }

    /// Plugs a gamepad in: what is sent arrives in the next frame, as from the reader's thread.
    pub(super) fn plug_in_gamepad(&mut self) -> std::sync::mpsc::Sender<pad::Event> {
        let (tx, reader) = pad::Reader::channel();
        // The real start, due 2 s after the first photo, would put its own in the place.
        self.app.gamepad.started = true;
        self.app.gamepad.reader = Some(reader);
        tx.send(pad::Event::Connected(0)).expect("a reader");
        self.frame(Vec::new());
        tx
    }

    /// The moment between a gamepad's mark and the next photo, without waiting for it.
    pub(super) fn pass_the_marks_pause(&mut self) {
        if let Some((_, due)) = &mut self.app.gamepad.move_on {
            *due -= crate::app::gamepad::MOVE_ON_AFTER;
        }
        self.settle();
    }

    /// One frame with these gamepad buttons going down (`true`) or up. They come a second from
    /// now: after the moment in which a window that got the focus back takes none.
    pub(super) fn gamepad(
        &mut self,
        tx: &std::sync::mpsc::Sender<pad::Event>,
        buttons: &[(pad::Button, bool)],
    ) {
        for &(button, pressed) in buttons {
            tx.send(pad::Event::Button {
                pad: 0,
                button,
                pressed,
                at: Instant::now() + std::time::Duration::from_secs(1),
            })
            .expect("a reader");
        }
        self.frame(Vec::new());
    }

    /// The current photo's mark as the app shows it (the session's, before the writer).
    pub(super) fn rating_of(&self, index: usize) -> Option<Rating> {
        let path = self.app.view.get(index)?;
        self.app.marks.ratings.get(path).copied()
    }

    /// What lies over the window and takes the keyboard.
    pub(super) fn layer(&self) -> &'static str {
        match &self.app.layer {
            Layer::None => "none",
            Layer::Help(_) => "help",
            Layer::List(_) => "list",
            Layer::Settings(_) => "settings",
            Layer::PadMenu(_) => "pad menu",
            Layer::Confirm { .. } => "confirm",
            Layer::NameList(_) => "name list",
            Layer::Keywords(_) => "keywords",
            Layer::CameraTime(_) => "camera time",
            Layer::Rename(_) => "rename",
            Layer::Show(_) => "show",
            Layer::Unsaved { .. } => "unsaved",
        }
    }

    /// The help page's tab, while it is open.
    pub(super) fn help_page(&self) -> Option<Page> {
        match self.app.layer {
            Layer::Help(page) => Some(page),
            _ => None,
        }
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Key events for one frame. Refuses the keys that reach the user's system: `Ctrl+O` (folder
/// dialog), `Ctrl+L` (`i18n::set`), `Ctrl+U` (reopens the folder and starts the analysis).
pub(super) fn presses(keys: &[(Key, Modifiers)]) -> Vec<Event> {
    let mut events = Vec::new();
    for &(key, modifiers) in keys {
        assert!(
            !(modifiers.command && matches!(key, Key::O | Key::L | Key::U)),
            "{key:?} with Ctrl is not for tests"
        );
        events.push(Event::ModifiersChanged(modifiers));
        for pressed in [true, false] {
            events.push(Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers,
            });
        }
    }
    // egui reads the modifiers as they are at the end of the frame; the next frame starts
    // without any (`RawInput::modifiers`).
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::command::{Advance, Command, Source};
    use crate::app::editing::EditSession;
    use crate::app::menu::ConfirmAction;
    use crate::ui::filter_bar::Slot;
    use crate::ui::settings::Section;
    use crate::view::FilterKind;

    const NONE: Modifiers = Modifiers::NONE;

    #[test]
    fn the_harness_shows_the_first_photo() {
        let mut h = Harness::new(3);
        h.settle();
        assert_eq!(h.app.view.len(), 3);
        assert_eq!(h.app.current, 0);
        assert_eq!(h.layer(), "none");
        h.press(Key::ArrowRight, NONE);
        assert_eq!(h.app.current, 1);
    }

    /// A card takes the keyboard: no mark, no Tab.
    #[test]
    fn a_card_swallows_marks_and_tab() {
        let mut h = Harness::new(3);
        h.settle();
        h.app.layer = Layer::Settings(Section::Models);
        h.settle();
        let details = h.app.bars.details;
        h.frame(presses(&[
            (Key::X, NONE),
            (Key::Num3, NONE),
            (Key::Tab, NONE),
        ]));
        assert_eq!(h.rating_of(0), None);
        assert_eq!(h.app.bars.details, details);
        assert_eq!(h.layer(), "settings");
    }

    /// The gamepad (CER-93): the D-pad gives 2 to 5 stars and X rejects; a moment later the next
    /// photo comes. The same button again takes the mark away and stays, and so does another mark.
    #[test]
    fn a_gamepads_marks_move_on() {
        use pad::Button::{Down, Left, Right, RightTrigger, Select, Up, West};
        let mut h = Harness::new(8);
        h.settle();
        let tx = h.plug_in_gamepad();
        let tap = |h: &mut Harness, button| h.gamepad(&tx, &[(button, true), (button, false)]);
        for (at, (button, rating)) in [
            (Right, Rating::Stars(2)),
            (Down, Rating::Stars(3)),
            (Left, Rating::Stars(4)),
            (Up, Rating::Stars(5)),
            (West, Rating::Rejected),
        ]
        .into_iter()
        .enumerate()
        {
            tap(&mut h, button);
            assert_eq!((h.app.current, h.rating_of(at)), (at, Some(rating)));
            h.pass_the_marks_pause();
            assert_eq!(h.app.current, at + 1, "{button:?} moves on");
        }
        // The wrong one, then the right one: one photo.
        tap(&mut h, Up);
        tap(&mut h, Down);
        assert_eq!((h.app.current, h.rating_of(5)), (5, Some(Rating::Stars(3))));
        tap(&mut h, Down);
        assert_eq!(h.rating_of(5), Some(Rating::Unrated));
        h.pass_the_marks_pause();
        assert_eq!(h.app.current, 5, "a mark taken away stays");
        // Browsing on meanwhile is one step, not two.
        tap(&mut h, Up);
        tap(&mut h, RightTrigger);
        h.pass_the_marks_pause();
        assert_eq!(h.app.current, 6);
        // *Back* undoes: to the photo, its mark gone; nothing moves on after it.
        tap(&mut h, Select);
        assert_eq!((h.app.current, h.rating_of(5)), (5, Some(Rating::Unrated)));
        // A key pressed meanwhile: no photo changes on its own.
        tap(&mut h, Up);
        h.press(Key::Num3, NONE);
        h.pass_the_marks_pause();
        assert_eq!((h.app.current, h.rating_of(5)), (5, Some(Rating::Stars(3))));

        h.app
            .run(&h.ctx.clone(), Command::GamepadAdvance, Source::Menu, &[]);
        assert_eq!(h.app.db.setting("gamepad_advance").as_deref(), Some("0"));
        tap(&mut h, West);
        h.pass_the_marks_pause();
        assert_eq!((h.app.current, h.rating_of(5)), (5, Some(Rating::Rejected)));
    }

    /// Browsing: both triggers and the left stick; Y pins and stays, again takes the pin away.
    #[test]
    fn a_gamepad_browses_and_pins() {
        use pad::Button::{LeftTrigger, North, RightTrigger, StickLeft, StickRight};
        let mut h = Harness::new(4);
        h.settle();
        let tx = h.plug_in_gamepad();
        let tap = |h: &mut Harness, button| h.gamepad(&tx, &[(button, true), (button, false)]);
        for (button, at) in [
            (RightTrigger, 1),
            (StickRight, 2),
            (LeftTrigger, 1),
            (StickLeft, 0),
        ] {
            tap(&mut h, button);
            assert_eq!(h.app.current, at, "{button:?}");
        }
        let first = h.app.view[0].clone();
        tap(&mut h, North);
        assert!(h.app.is_pinned(&first));
        tap(&mut h, North);
        assert!(!h.app.is_pinned(&first));
        assert_eq!(h.app.current, 0);
    }

    /// The quick menu: rows with the left stick, no button marks the photo below, a switch leaves
    /// it open. Deleting is there and nowhere else, with the countdown *B* or *Back* end.
    #[test]
    fn a_gamepads_quick_menu() {
        use pad::Button::{East, Select, South, Start, StickUp, Up, West};
        let mut h = Harness::new(4);
        h.settle();
        let tx = h.plug_in_gamepad();
        let tap = |h: &mut Harness, button| h.gamepad(&tx, &[(button, true), (button, false)]);
        for back in [East, Select] {
            tap(&mut h, Start);
            assert_eq!(h.layer(), "pad menu");
            tap(&mut h, Up);
            tap(&mut h, West);
            h.press(Key::X, NONE);
            assert_eq!(h.rating_of(0), None);
            tap(&mut h, South);
            assert_eq!((h.layer(), h.app.view.len()), ("none", 3));
            assert!(h.app.deletions.countdown(Instant::now()).is_some());
            tap(&mut h, back);
            assert_eq!(h.app.view.len(), 4, "{back:?} brings it back");
        }
        // Up from the first row is the last: the buttons' page.
        tap(&mut h, Start);
        tap(&mut h, StickUp);
        tap(&mut h, South);
        assert_eq!(h.help_page(), Some(Page::Gamepad));
        tap(&mut h, East);
        assert_eq!(h.layer(), "none");
        for close in [Start, East] {
            tap(&mut h, Start);
            tap(&mut h, close);
            assert_eq!(h.layer(), "none");
        }
    }

    /// Every card is as high as its content, not as the window, and in the smallest window the
    /// content that has no list of its own beyond it still fits.
    #[test]
    fn cards_are_as_high_as_their_content() {
        type Open = fn(&mut CernoApp);
        let cards: [(&str, &str, Open); 7] = [
            ("rename", "rename-card", |app| app.open_rename(false)),
            ("rename all", "rename-card", |app| app.open_rename(true)),
            ("name list", "name-list", |app| app.open_name_list()),
            ("keywords", "keyword-filter", |app| app.open_keywords()),
            ("camera time", "camera-time", |app| app.open_camera_time()),
            ("unsaved", "unsaved", |app| {
                app.layer = Layer::Unsaved { exiting: true };
            }),
            ("settings", "settings", |app| {
                app.open_settings(Section::Data);
            }),
        ];
        for (name, id, open) in cards {
            for (screen, most) in [([1600.0, 1200.0], 560.0), ([640.0, 420.0], 323.5_f32)] {
                let mut h = Harness::new(40);
                h.screen = screen;
                h.settle();
                open(&mut h.app);
                assert!(h.app.layer.is_open(), "{name}");
                h.settle();
                let id = egui::Id::unique(id).with("height");
                let height = h.ctx.data(|d| d.get_temp::<f32>(id));
                let height = height.expect("a card");
                // The settings keep one height, in a small window all there is.
                let most = if name == "settings" {
                    most.max(325.0)
                } else {
                    most
                };
                assert!(
                    (60.0..most).contains(&height),
                    "{name} {screen:?}: {height}"
                );
            }
        }
    }

    /// A question: `A` is its `Enter` – but not in its first moment, and never for what can't be
    /// brought back; `B` closes it.
    #[test]
    fn a_gamepad_answers_a_question() {
        use pad::Button::{East, South};
        let mut h = Harness::new(3);
        h.settle();
        let tx = h.plug_in_gamepad();
        let tap = |h: &mut Harness, button| {
            h.gamepad(&tx, &[(button, true), (button, false)]);
            h.settle();
        };
        let settled = |h: &mut Harness| {
            h.app.gamepad.card_since =
                Instant::now().checked_sub(std::time::Duration::from_secs(1));
        };
        let ask = |h: &mut Harness, action| {
            h.app.ask(action, None);
            h.settle();
        };
        ask(&mut h, ConfirmAction::UpdateCheck);
        tap(&mut h, South);
        assert_eq!(h.layer(), "confirm", "too early");
        settled(&mut h);
        tap(&mut h, East);
        assert_eq!((h.layer(), h.rating_of(0)), ("none", None));
        assert_eq!(h.app.db.setting("update_check").as_deref(), Some("0"));
        ask(&mut h, ConfirmAction::UpdateCheck);
        settled(&mut h);
        tap(&mut h, South);
        assert_eq!(h.layer(), "none");
        assert_eq!(h.app.db.setting("update_check").as_deref(), Some("1"));

        ask(&mut h, ConfirmAction::ClearPins);
        settled(&mut h);
        tap(&mut h, South);
        assert_eq!(h.layer(), "confirm", "only the mouse or the keyboard");
        tap(&mut h, East);
        assert_eq!(h.layer(), "none");
    }

    /// Without the focus the gamepad belongs to another program: nothing happens, then or
    /// later, and nothing is held when the focus comes back.
    #[test]
    fn a_gamepad_rests_without_the_focus() {
        use pad::Button::{North, RightTrigger, Up};
        let mut h = Harness::new(4);
        h.settle();
        let tx = h.plug_in_gamepad();
        h.gamepad(&tx, &[(RightTrigger, true)]);
        assert_eq!(h.app.current, 1);
        h.focused = false;
        h.gamepad(&tx, &[(Up, true), (North, true)]);
        h.focused = true;
        h.settle();
        assert_eq!((h.app.current, h.rating_of(1)), (1, None));
        assert!(h.app.gamepad.next_repeat().is_none(), "nothing is held");

        // The press that brought the focus back – right after it – is not for the photo.
        h.focused = false;
        h.settle();
        h.focused = true;
        tx.send(pad::Event::Button {
            pad: 0,
            button: Up,
            pressed: true,
            at: Instant::now(),
        })
        .expect("a reader");
        h.settle();
        assert_eq!((h.app.current, h.rating_of(1)), (1, None));
    }

    /// Buttons pressed while the window stood still (a folder dialog) are not made up for.
    #[test]
    fn old_presses_are_dropped() {
        let mut h = Harness::new(3);
        h.settle();
        let tx = h.plug_in_gamepad();
        let Some(at) = Instant::now().checked_sub(std::time::Duration::from_secs(5)) else {
            return;
        };
        for button in [pad::Button::Up, pad::Button::RightTrigger] {
            tx.send(pad::Event::Button {
                pad: 0,
                button,
                pressed: true,
                at,
            })
            .expect("a reader");
        }
        h.settle();
        assert_eq!((h.app.current, h.rating_of(0)), (0, None));
    }

    /// A card, a list, a text field, crop and straighten and the filter mode keep the photo's
    /// buttons out, and a press made meanwhile doesn't act afterwards.
    #[test]
    fn a_gamepad_rests_where_the_photos_keys_do() {
        use pad::Button::{East, LeftShoulder, North, RightTrigger, Up, West};
        let every = [
            (Up, true),
            (Up, false),
            (North, true),
            (North, false),
            (RightTrigger, true),
            (RightTrigger, false),
            (LeftShoulder, true),
            (LeftShoulder, false),
            (West, true),
            (West, false),
        ];
        type Open = fn(&mut Harness);
        let opens: [(&str, Open, Open); 5] = [
            (
                "card",
                |h| h.app.layer = Layer::Settings(Section::Models),
                |h| h.app.layer = Layer::None,
            ),
            (
                "list",
                |h| h.app.open_a_list(),
                |h| h.app.layer = Layer::None,
            ),
            (
                "crop",
                |h| {
                    let path = h.app.view.first().cloned().expect("a photo");
                    h.app.edits.session = Some(EditSession::editing(path));
                },
                |h| h.app.edits.session = None,
            ),
            (
                "filter mode",
                |h| h.app.toggle_filter_mode(),
                |h| h.app.toggle_filter_mode(),
            ),
            (
                "text field",
                |h| {
                    h.ctx
                        .memory_mut(|m| m.request_focus(egui::Id::unique("a field")));
                },
                |h| {
                    h.ctx
                        .memory_mut(|m| m.surrender_focus(egui::Id::unique("a field")));
                },
            ),
        ];
        for (what, open, close) in opens {
            let mut h = Harness::new(3);
            h.settle();
            let tx = h.plug_in_gamepad();
            open(&mut h);
            h.gamepad(&tx, &every);
            close(&mut h);
            h.settle();
            assert_eq!(h.app.current, 0, "{what}");
            assert_eq!(h.app.view.len(), 3, "{what}");
            assert_eq!(h.rating_of(0), None, "{what}");
            assert!(h.app.viewer.pinned.is_none(), "{what}");
        }

        // *B* ends the filter mode, as `Esc` does; the next press is the photo's.
        let mut h = Harness::new(3);
        h.settle();
        let tx = h.plug_in_gamepad();
        h.app.toggle_filter_mode();
        h.gamepad(&tx, &[(East, true), (East, false)]);
        assert!(!h.app.filter_mode.is_on());
        h.gamepad(&tx, &[(RightTrigger, true), (RightTrigger, false)]);
        assert_eq!(h.app.current, 1);
    }

    /// The help's pages turn with the left stick and close with *B*; marks rest.
    #[test]
    fn a_gamepad_turns_the_helps_pages() {
        use pad::Button::{East, StickLeft, StickRight, Up};
        let mut h = Harness::new(3);
        h.settle();
        let tx = h.plug_in_gamepad();
        h.app.open_help();
        h.gamepad(&tx, &[(StickRight, true), (StickRight, false)]);
        h.gamepad(&tx, &[(StickRight, true), (StickRight, false)]);
        assert_eq!(h.help_page(), Some(Page::Tips));
        h.settle();
        h.gamepad(&tx, &[(StickLeft, true), (StickLeft, false), (Up, true)]);
        assert_eq!(h.help_page(), Some(Page::Gamepad));
        h.gamepad(&tx, &[(East, true), (East, false)]);
        assert_eq!(h.layer(), "none");
        assert_eq!((h.app.current, h.rating_of(0)), (0, None));
    }

    /// RB shows the grid, where the left stick goes by rows too and A opens the photo; LB
    /// compares, *B* ends one thing at a time; over the faces grid the triggers browse.
    #[test]
    fn a_gamepad_goes_through_the_views() {
        use pad::Button::{East, LeftShoulder, RightShoulder, RightTrigger};
        use pad::Button::{South, StickDown, StickUp};
        let mut h = Harness::new(40);
        h.settle();
        let tx = h.plug_in_gamepad();
        let tap = |h: &mut Harness, button| h.gamepad(&tx, &[(button, true), (button, false)]);
        tap(&mut h, StickDown);
        assert_eq!(h.app.current, 0, "one photo has no rows");
        tap(&mut h, RightShoulder);
        h.settle();
        let columns = h.app.viewer.grid_columns;
        tap(&mut h, StickDown);
        assert!(columns > 1);
        assert_eq!(h.app.current, columns);
        tap(&mut h, South);
        assert!(!h.app.viewer.grid && !h.app.viewer.zoom.is_zoomed());
        assert_eq!(h.app.current, columns);
        tap(&mut h, RightShoulder);
        h.settle();
        tap(&mut h, StickUp);
        assert_eq!(h.app.current, 0);
        tap(&mut h, LeftShoulder);
        assert!(h.app.viewer.pinned.is_some() && !h.app.viewer.grid);
        tap(&mut h, East);
        assert!(h.app.viewer.pinned.is_none());

        h.app.viewer.faces.grid_open = true;
        let at = h.app.current;
        tap(&mut h, RightTrigger);
        assert_eq!(h.app.current, at + 1);
        tap(&mut h, East);
        assert!(!h.app.viewer.faces.grid_open);
    }

    /// The first gamepad ever says so once; the settings' switch is greyed out without one.
    #[test]
    fn the_first_gamepad_is_announced_once() {
        let mut h = Harness::new(2);
        h.settle();
        let row = |h: &Harness| {
            h.app
                .settings_switches(Section::Marking)
                .into_iter()
                .find(|row| row.action == Command::GamepadAdvance)
                .expect("the row is always there")
        };
        assert!(row(&h).disabled.is_some());
        h.app.notice = None;
        // Under a card the hint waits: nobody would read it there.
        h.app.layer = Layer::Settings(Section::Models);
        let tx = h.plug_in_gamepad();
        h.settle();
        assert_eq!(h.app.notice_on_screen(), None);
        h.app.layer = Layer::None;
        h.settle();
        let t = crate::i18n::t();
        assert_eq!(h.app.notice_on_screen(), Some(t.pad_found));
        assert!(row(&h).disabled.is_none());
        h.app.notice = None;
        tx.send(pad::Event::Disconnected(0)).expect("a reader");
        h.settle();
        assert!(row(&h).disabled.is_some());
        tx.send(pad::Event::Connected(0)).expect("a reader");
        h.settle();
        assert_eq!(h.app.notice_on_screen(), None, "once");
        // The reader's thread is gone: so is the gamepad.
        drop(tx);
        h.settle();
        assert!(row(&h).disabled.is_some());
    }

    /// The gamepad's zoom looks at the photo's sharpest spot (or its faces), not at a pointer it
    /// doesn't have, and the same button shows the whole photo again.
    #[test]
    fn a_gamepad_zooms_and_back() {
        use pad::Button::South;
        let mut h = Harness::new(2);
        h.settle();
        let tx = h.plug_in_gamepad();
        h.gamepad(&tx, &[(South, true), (South, false)]);
        // The photo is decoded on a thread.
        for _ in 0..500 {
            if h.app.viewer.zoom.is_zoomed() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.frame(Vec::new());
        }
        assert!(h.app.viewer.zoom.is_zoomed());
        // The right stick looks around, as long as it points somewhere.
        h.app.viewer.zoom.scale = Some(4000.0);
        h.settle();
        let look = |h: &mut Harness, towards| {
            tx.send(pad::Event::Look { pad: 0, towards })
                .expect("a reader");
            h.frame(Vec::new());
            h.app.viewer.zoom.center
        };
        let start = h.app.viewer.zoom.center;
        let right = look(&mut h, [1.0, 0.0]);
        assert!(
            right.x > start.x && right.y == start.y,
            "{start:?} {right:?}"
        );
        let up = look(&mut h, [0.0, 1.0]);
        assert!(up.y < right.y);
        let rest = look(&mut h, [0.0, 0.0]);
        h.settle();
        assert_eq!(h.app.viewer.zoom.center, rest);
        h.gamepad(&tx, &[(South, true), (South, false)]);
        h.settle();
        assert!(!h.app.viewer.zoom.is_zoomed());
    }

    /// `F8` closes the faces grid before anything else reads the frame's keys.
    #[test]
    fn g_and_x_in_one_frame_only_close_the_faces_grid() {
        let mut h = Harness::new(3);
        h.settle();
        h.app.viewer.faces.grid_open = true;
        h.frame(presses(&[(Key::F8, NONE), (Key::X, NONE)]));
        assert!(!h.app.viewer.faces.grid_open);
        assert_eq!(h.rating_of(0), None);
    }

    /// `F8` opens and closes the faces grid; over it `F5`, `F6` and `F7` go to the
    /// photo, the grid and the scenes, as the view switcher's parts do – also when the faces
    /// grid lies over the grid.
    #[test]
    fn the_view_keys_work_over_the_faces_grid() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::F8, NONE);
        assert!(h.app.viewer.faces.grid_open);
        h.press(Key::F8, NONE);
        assert!(!h.app.viewer.faces.grid_open);
        h.press(Key::F6, NONE);
        h.press(Key::F8, NONE);
        assert!(h.app.viewer.faces.grid_open && h.app.viewer.grid);
        h.press(Key::F6, NONE);
        assert!(
            !h.app.viewer.faces.grid_open && h.app.viewer.grid,
            "F6: the grid"
        );
        h.press(Key::F8, NONE);
        h.press(Key::F7, NONE);
        assert!(!h.app.viewer.faces.grid_open && h.app.viewer.scenes, "F7");
        h.press(Key::F8, NONE);
        h.press(Key::F5, NONE);
        assert!(
            !h.app.viewer.faces.grid_open && !h.app.viewer.grid,
            "F5: the photo"
        );
    }

    /// Over the faces grid the arrows, `Space` and `End` move to another photo and the grid
    /// stays open for its faces; marks still pause.
    #[test]
    fn the_faces_grid_browses_and_stays_open() {
        let mut h = Harness::new(4);
        h.settle();
        h.app.viewer.faces.grid_open = true;
        h.press(Key::ArrowRight, NONE);
        assert_eq!(h.app.current, 1);
        h.press(Key::Space, NONE);
        assert_eq!(h.app.current, 2);
        h.press(Key::ArrowLeft, NONE);
        assert_eq!(h.app.current, 1);
        h.press(Key::End, NONE);
        assert_eq!(h.app.current, 3);
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(3), None);
        assert!(h.app.viewer.faces.grid_open);
    }

    /// Help over the faces grid keeps its arrows for its tabs.
    #[test]
    fn help_over_the_faces_grid_keeps_the_arrows() {
        let mut h = Harness::new(3);
        h.settle();
        h.app.viewer.faces.grid_open = true;
        h.app.open_help();
        h.settle();
        h.press(Key::ArrowRight, NONE);
        assert_eq!(h.app.current, 0);
        assert_eq!(h.layer(), "help");
    }

    #[test]
    fn help_takes_its_keys_and_ignores_marks() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::H, NONE);
        assert_eq!(h.layer(), "help");
        h.press(Key::ArrowRight, NONE);
        assert_eq!(h.help_page(), Some(Page::Gamepad));
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), None);
        assert_eq!(h.app.current, 0);
        h.press(Key::Escape, NONE);
        assert_eq!(h.layer(), "none");
        h.press(Key::H, NONE);
        h.press(Key::H, NONE);
        assert_eq!(h.layer(), "none");
    }

    /// Navigation runs before marks: the digit rates the photo the arrow went to.
    #[test]
    fn an_arrow_and_a_digit_in_one_frame_rate_the_next_photo() {
        let mut h = Harness::new(3);
        h.settle();
        h.frame(presses(&[(Key::ArrowRight, NONE), (Key::Num3, NONE)]));
        assert_eq!(h.app.current, 1);
        assert_eq!(h.rating_of(1), Some(Rating::Stars(3)));
        assert_eq!(h.rating_of(0), None);
    }

    /// Compare mode needs the photo: the grid steps aside first.
    #[test]
    fn c_in_the_grid_leaves_the_grid_first() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::F6, NONE);
        assert!(h.app.viewer.grid);
        h.press(Key::C, NONE);
        assert!(!h.app.viewer.grid);
        assert!(h.app.viewer.pinned.is_some());
        h.press(Key::Escape, NONE);
        assert!(h.app.viewer.pinned.is_none());
    }

    /// The session's mark of `path`.
    fn mark_of(h: &Harness, path: &Path) -> Option<Rating> {
        h.app.marks.ratings.get(path).copied()
    }

    /// `A` keeps the left photo and ends the comparison on it.
    #[test]
    fn a_keeps_the_left_photo_and_ends_the_comparison() {
        let mut h = Harness::new(3);
        h.settle();
        let paths = h.app.view.paths.clone();
        h.press(Key::C, NONE);
        h.press(Key::A, NONE);
        assert!(h.app.viewer.pinned.is_none());
        assert_eq!(h.app.view.get(h.app.current), Some(&paths[0]));
        assert_eq!(mark_of(&h, &paths[1]), Some(Rating::Rejected));
    }

    /// `Shift+A` rejects the right photo: the left one stays pinned and the next comes in on
    /// the right, at the same zoom. `Shift+D` rejects the left one: the right one moves to the
    /// left. At the end of the view the comparison ends on the winner, with a hint (CER-64).
    #[test]
    fn shift_a_and_shift_d_keep_the_winner_and_bring_the_next() {
        let shift = Modifiers::SHIFT;
        let mut h = Harness::new(4);
        h.settle();
        let paths = h.app.view.paths.clone();
        h.press(Key::C, NONE);
        assert_eq!(h.app.viewer.pinned.as_ref(), Some(&paths[0]));
        assert_eq!(h.app.current, 1);
        h.app.viewer.zoom.scale = Some(1.0);

        h.press(Key::A, shift);
        assert_eq!(mark_of(&h, &paths[1]), Some(Rating::Rejected));
        assert_eq!(
            h.app.viewer.pinned.as_ref(),
            Some(&paths[0]),
            "the winner stays"
        );
        assert_eq!(h.app.view.get(h.app.current), Some(&paths[2]));
        assert_eq!(h.app.viewer.zoom.scale, Some(1.0), "the shared zoom stays");

        h.press(Key::D, shift);
        assert_eq!(mark_of(&h, &paths[0]), Some(Rating::Rejected));
        assert_eq!(
            h.app.viewer.pinned.as_ref(),
            Some(&paths[2]),
            "the right one moves left"
        );
        assert_eq!(h.app.view.get(h.app.current), Some(&paths[3]));
        assert_eq!(h.app.viewer.zoom.scale, Some(1.0));

        // Nothing follows the last photo: the comparison ends on the winner.
        h.press(Key::A, shift);
        assert_eq!(mark_of(&h, &paths[3]), Some(Rating::Rejected));
        assert!(h.app.viewer.pinned.is_none());
        assert_eq!(h.app.view.get(h.app.current), Some(&paths[2]));
        assert!(
            h.app
                .notice
                .as_ref()
                .is_some_and(|notice| notice.text == "No more photos – the comparison ends")
        );
        // `Ctrl+Z` takes the last rejection back; compare mode stays ended.
        h.press(Key::Z, Modifiers::COMMAND);
        assert_eq!(mark_of(&h, &paths[3]), Some(Rating::Unrated));
        assert!(h.app.viewer.pinned.is_none());
    }

    /// A photo already rejected is out of the running: `Shift+A` passes over it.
    #[test]
    fn shift_a_passes_over_rejected_photos() {
        let mut h = Harness::new(4);
        h.settle();
        let paths = h.app.view.paths.clone();
        h.press(Key::End, NONE);
        h.press(Key::ArrowLeft, NONE);
        h.press(Key::X, NONE);
        assert_eq!(mark_of(&h, &paths[2]), Some(Rating::Rejected));
        h.press(Key::Home, NONE);
        h.press(Key::C, NONE);
        h.press(Key::A, Modifiers::SHIFT);
        assert_eq!(h.app.viewer.pinned.as_ref(), Some(&paths[0]));
        assert_eq!(h.app.view.get(h.app.current), Some(&paths[3]));
    }

    /// Frames until the loader has decoded the current photo (at most a few seconds).
    fn wait_for_photo(h: &mut Harness) {
        for _ in 0..500 {
            h.frame(Vec::new());
            if matches!(
                h.app.loader.get(h.app.current),
                crate::loader::Lookup::Ready(_)
            ) {
                h.frame(Vec::new());
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the photo was not decoded");
    }

    /// CER-83: browsing passes an online-only photo over, the grid's cursor on it fetches
    /// nothing; opened, it loads with the hint, and once it is local its flag goes. `attrib +O`
    /// stands in for a cloud placeholder.
    #[cfg(windows)]
    #[test]
    fn online_only_photos_load_only_when_opened() {
        use crate::loader::Lookup;
        let mut h = Harness::new(3);
        let paths = h.app.view.paths.clone();
        let online = paths[1].clone();
        crate::cloud::test_support::set_offline(&online, true).unwrap();
        h.app
            .cloud
            .replace(std::collections::HashSet::from([online.clone()]));
        // The neighbour after it is prefetched, it is not.
        for _ in 0..500 {
            h.frame(Vec::new());
            if matches!(h.app.loader.get(2), Lookup::Ready(_)) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(matches!(h.app.loader.get(2), Lookup::Ready(_)));
        assert!(matches!(h.app.loader.get(1), Lookup::Pending));

        h.press(Key::F6, NONE);
        h.press(Key::ArrowRight, NONE);
        assert_eq!(h.app.current, 1);
        for _ in 0..20 {
            h.frame(Vec::new());
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(matches!(h.app.loader.get(1), Lookup::Pending), "not opened");
        assert_eq!(h.app.cloud_watch.hinted, None);

        // Opened: while it is read (held here, so the frame sees it loading) the hint shows.
        // The provider then keeps it on the disk.
        crate::cloud::test_support::set_offline(&online, false).unwrap();
        let files = Arc::clone(&h.app.files);
        let held = files.hold(&online);
        h.press(Key::F5, NONE);
        assert_eq!(h.app.cloud_watch.hinted.as_ref(), Some(&online));
        assert!(
            h.app
                .notice
                .as_ref()
                .is_some_and(|notice| notice.text == crate::i18n::t().cloud_loading)
        );
        drop(held);
        wait_for_photo(&mut h);
        assert!(!h.app.cloud.contains(&online), "local now");
    }

    /// `Alt+C` shows the photo whole and at 100 %: both sides follow the arrows, marks act on
    /// the one photo, the 100 % side is aimed at each new photo and keeps its scale. `Esc`
    /// ends it before the zoom, and the single photo is whole again (CER-49).
    #[test]
    fn alt_c_shows_the_photo_whole_and_at_100_percent() {
        let alt = Modifiers::ALT;
        let mut h = Harness::new(3);
        wait_for_photo(&mut h);
        let paths = h.app.view.paths.clone();
        h.press(Key::C, alt);
        assert!(h.app.viewer.split);
        assert_eq!(h.app.viewer.zoom.scale, Some(1.0));
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
        let slots = h.app.slots(area);
        assert_eq!(slots.len(), 2, "the same photo twice");
        assert!(
            !slots[0].zooms() && slots[1].zooms(),
            "whole left, 100 % right"
        );
        wait_for_photo(&mut h);
        assert_eq!(h.app.viewer.split_aim.as_ref(), Some(&paths[0]), "aimed");

        h.press(Key::ArrowRight, NONE);
        assert!(h.app.viewer.split, "it follows the arrows");
        assert_eq!(h.app.current, 1);
        assert_eq!(h.app.viewer.zoom.scale, Some(1.0), "the scale stays");
        wait_for_photo(&mut h);
        assert_eq!(
            h.app.viewer.split_aim.as_ref(),
            Some(&paths[1]),
            "aimed again"
        );

        h.press(Key::X, NONE);
        assert_eq!(mark_of(&h, &paths[1]), Some(Rating::Rejected));
        assert!(h.app.viewer.split);

        h.press(Key::Escape, NONE);
        assert!(!h.app.viewer.split, "Esc ends it first");
        assert_eq!(h.app.viewer.zoom.scale, None, "whole again");
        assert_eq!(h.app.slots(area).len(), 1);
    }

    /// On the split view's whole side a press centres the 100 % side there and a drag moves it
    /// along, stopping at the image's edge; neither zooms, and the next photo is aimed again.
    #[test]
    fn the_whole_side_moves_the_100_percent_side() {
        let mut h = Harness::new(3);
        wait_for_photo(&mut h);
        h.press(Key::C, Modifiers::ALT);
        wait_for_photo(&mut h);
        let paths = h.app.view.paths.clone();
        assert_eq!(h.app.viewer.split_aim.as_ref(), Some(&paths[0]), "aimed");
        // The 16 px fixture: far larger than the right half only at a high scale.
        h.app.viewer.zoom.scale = Some(100.0);
        h.frame(Vec::new());
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN[0], SCREEN[1]));
        let slots = h.app.slots(h.app.layout(window).area);
        let ctx = h.ctx.clone();
        let whole = h.app.frame_of(&ctx, &slots[0]).expect("the whole side");
        let photo = crate::ui::viewer::Zoom::default().image_rect(&whole);
        let at = |x: f32, y: f32| photo.min + photo.size() * vec2(x, y);
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let near = |h: &Harness, x: f32, y: f32| {
            let center = h.app.viewer.zoom.center;
            assert!(
                (center - vec2(x, y)).length() < 0.01,
                "{center:?}, not ({x}, {y})"
            );
        };
        h.frame(vec![Event::PointerMoved(at(0.25, 0.5))]);
        h.frame(vec![button(at(0.25, 0.5), true)]);
        near(&h, 0.25, 0.5);
        h.frame(vec![Event::PointerMoved(at(0.7, 0.35))]);
        near(&h, 0.7, 0.35);
        // Into the corner: the view stops where the image's edge meets it.
        h.frame(vec![Event::PointerMoved(at(0.0, 0.0))]);
        let corner = h.app.viewer.zoom.center;
        assert!(corner.x > 0.05 && corner.y > 0.05, "{corner:?}");
        h.frame(vec![button(at(0.0, 0.0), false)]);
        assert_eq!(h.app.viewer.zoom.scale, Some(100.0), "a drag never zooms");
        assert!(h.app.viewer.split);
        // The spot stays until the next photo, which is aimed again.
        h.settle();
        assert_eq!(h.app.viewer.zoom.center, corner);
        h.press(Key::ArrowRight, Modifiers::NONE);
        wait_for_photo(&mut h);
        assert_eq!(h.app.viewer.split_aim.as_ref(), Some(&paths[1]));
        assert_ne!(h.app.viewer.zoom.center, corner, "aimed again");
    }

    /// The split view, compare mode, the four-up view and the grid exclude each other; the
    /// menu bar's row switches it like `Alt+C`.
    #[test]
    fn the_split_view_makes_way_and_takes_over() {
        let (shift, alt) = (Modifiers::SHIFT, Modifiers::ALT);
        let mut h = Harness::new(5);
        h.settle();
        h.press(Key::C, alt);
        h.press(Key::C, NONE);
        assert!(!h.app.viewer.split && h.app.viewer.pinned.is_some());
        h.press(Key::C, alt);
        assert!(h.app.viewer.split && h.app.viewer.pinned.is_none());
        h.press(Key::C, shift);
        assert!(!h.app.viewer.split && h.app.viewer.quad.is_some());
        h.press(Key::C, alt);
        assert!(h.app.viewer.split && h.app.viewer.quad.is_none());
        h.press(Key::F6, NONE);
        assert!(!h.app.viewer.split && h.app.viewer.grid);
        h.press(Key::C, alt);
        assert!(
            h.app.viewer.split && !h.app.viewer.grid,
            "the grid steps aside"
        );
        let ctx = h.ctx.clone();
        h.app.run(&ctx, Command::Crop, Source::Menu, &[]);
        assert!(!h.app.viewer.split, "cropping needs the photo alone");
        h.press(Key::Escape, NONE);
        h.app.run(&ctx, Command::Split, Source::Menu, &[]);
        assert!(h.app.viewer.split);
        h.app.run(&ctx, Command::Split, Source::Menu, &[]);
        assert!(!h.app.viewer.split);
    }

    /// The scene view and the split view end each other as the grid and the split view do:
    /// `F7` ends the split view, `Alt+C` leaves the scenes for the photo.
    #[test]
    fn the_split_view_and_the_scenes_end_each_other() {
        let alt = Modifiers::ALT;
        let mut h = Harness::new(5);
        h.settle();
        h.press(Key::C, alt);
        assert!(h.app.viewer.split);
        h.press(Key::F7, NONE);
        assert!(!h.app.viewer.split && h.app.viewer.scenes && h.app.viewer.grid);
        h.press(Key::C, alt);
        assert!(
            h.app.viewer.split && !h.app.viewer.scenes && !h.app.viewer.grid,
            "the scenes step aside"
        );
        // The view switcher's scenes part too.
        let ctx = h.ctx.clone();
        h.app.run(
            &ctx,
            Command::ShowView(crate::ui::info_bar::View::Scenes),
            Source::Mouse,
            &[],
        );
        assert!(!h.app.viewer.split && h.app.viewer.scenes);
    }

    /// The filter mode's pill stands at the top of the photo area, centred under the filter
    /// bar; a notice goes below it; while the first box's list is open below the box the pill
    /// steps aside and the notice takes its place.
    #[test]
    fn the_filter_pill_stands_under_the_filter_bar_and_makes_way() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::F, Modifiers::COMMAND);
        h.settle();
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN[0], SCREEN[1]));
        let layout = h.app.layout(window);
        let bar = layout.toolbar.expect("the filter bar shows");
        let area = layout.area;
        let painter = h.ctx.layer_painter(egui::LayerId::background());
        let stack = h.app.top_stack(&painter, area);
        let (_, _, pill) = stack.pill.clone().expect("the pill");
        assert!(pill.top() >= bar.bottom(), "{pill:?} under {bar:?}");
        assert!(pill.top() - area.top() < 20.0, "at the top: {pill:?}");
        assert!((pill.center().x - area.center().x).abs() < 0.5, "centred");
        h.app.notice = Some(super::super::notice::Notice::hint("A hint"));
        let stack = h.app.top_stack(&painter, area);
        let notice = stack.notice.expect("the notice");
        assert!(notice.top() >= pill.bottom() + 8.0 - 0.01, "below the pill");
        assert_eq!(stack.bottom(), Some(notice.bottom()));
        // The first box's list below the box: the pill steps aside, the notice moves up.
        h.press(Key::Home, NONE);
        h.press(Key::Space, NONE);
        h.settle();
        assert_eq!(h.layer(), "list");
        let stack = h.app.top_stack(&painter, area);
        assert!(stack.pill.is_none());
        assert!(
            stack
                .notice
                .is_some_and(|n| (n.top() - pill.top()).abs() < 0.5)
        );
        h.press(Key::Escape, NONE);
        h.settle();
        assert!(h.app.top_stack(&painter, area).pill.is_some(), "back");
    }

    /// In the scene view the sort box is greyed out: in the filter mode `Space` on it names
    /// the reason and opens no list; outside the scenes it opens its list again.
    #[test]
    fn the_scene_view_greys_the_sort_box_out() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::F7, NONE);
        assert!(h.app.viewer.scenes);
        h.press(Key::F, Modifiers::COMMAND);
        h.press(Key::End, NONE);
        assert_eq!(h.app.filter_mode.cursor, Some(Slot::Sort));
        h.press(Key::Space, NONE);
        h.settle();
        assert_eq!(h.layer(), "none", "no list");
        let reason = crate::i18n::Lang::En.texts().sort_in_scenes;
        assert!(
            h.app
                .notice
                .as_ref()
                .is_some_and(|notice| notice.text == reason)
        );
        h.press(Key::Escape, NONE);
        h.press(Key::F7, NONE);
        assert!(!h.app.viewer.scenes);
        h.press(Key::F, Modifiers::COMMAND);
        h.press(Key::Space, NONE);
        h.settle();
        assert_eq!(h.layer(), "list");
    }

    /// A deletion counting down comes first: `Esc` brings the photo back.
    #[test]
    fn escape_brings_a_deletion_back_first() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::C, NONE);
        h.press(Key::Delete, NONE);
        assert_eq!(h.app.view.len(), 2);
        h.press(Key::Escape, NONE);
        assert_eq!(h.app.view.len(), 3);
        assert!(
            h.app.viewer.pinned.is_some(),
            "compare mode is the next Esc"
        );
    }

    /// A question asked from the settings goes back to their section.
    #[test]
    fn a_question_from_the_settings_returns_to_them() {
        let mut h = Harness::new(1);
        h.settle();
        h.app.layer = Layer::Settings(Section::Models);
        h.app.ask(ConfirmAction::ResetTaste, Some(Section::Models));
        assert_eq!(h.layer(), "confirm");
        h.settle();
        h.press(Key::Escape, NONE);
        assert_eq!(h.layer(), "settings");
    }

    /// `Ctrl+,` opens the settings and closes them again, `↑` / `↓` go through the sections; the
    /// photo's keys rest meanwhile, and over another card nothing opens.
    #[test]
    fn the_settings_open_and_close_with_their_key() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::Comma, Modifiers::COMMAND);
        assert!(matches!(h.app.layer, Layer::Settings(Section::General)));
        h.press(Key::ArrowDown, NONE);
        h.press(Key::ArrowDown, NONE);
        assert!(matches!(h.app.layer, Layer::Settings(Section::Marking)));
        h.press(Key::ArrowUp, NONE);
        assert!(matches!(h.app.layer, Layer::Settings(Section::Photos)));
        h.press(Key::X, NONE);
        assert_eq!((h.app.current, h.rating_of(0)), (0, None));
        h.press(Key::Comma, Modifiers::COMMAND);
        assert_eq!(h.layer(), "none");
        h.press(Key::Comma, Modifiers::COMMAND);
        h.press(Key::Escape, NONE);
        assert_eq!(h.layer(), "none");
        h.app.ask(ConfirmAction::ClearPins, None);
        h.settle();
        h.press(Key::Comma, Modifiers::COMMAND);
        assert_eq!(h.layer(), "confirm");
    }

    /// Every setting is in the window once; the menu keeps the two used while sorting photos.
    #[test]
    fn the_settings_hold_every_switch() {
        let h = Harness::new(1);
        let switches: Vec<Command> = Section::ALL
            .into_iter()
            .flat_map(|section| h.app.settings_switches(section))
            .map(|row| row.action)
            .collect();
        for command in [
            Command::Resume,
            Command::UpdateCheck,
            Command::Pairs,
            Command::LivePairs,
            Command::AutoAdvance,
            Command::GamepadAdvance,
        ] {
            let count = switches.iter().filter(|c| **c == command).count();
            assert_eq!(count, 1, "{command:?}");
        }
    }

    /// The first photo showed a while ago: the update question may come.
    fn photo_shown_a_while(h: &mut Harness) {
        h.settle();
        h.app.startup.first_photo =
            Some(std::time::Instant::now() - std::time::Duration::from_secs(5));
    }

    /// The question never covers the start screen or the first photo (the owner's decision of
    /// 2027-01-01): it comes a few seconds after the first photo showed.
    #[test]
    fn the_update_question_waits_for_a_photo() {
        let mut h = Harness::asking_about_updates(0);
        h.settle();
        assert_eq!(h.layer(), "none");
        // Headless no photo is drawn: the folder alone doesn't bring the question.
        let mut h = Harness::asking_about_updates(1);
        h.settle();
        assert_eq!(h.layer(), "none");
        photo_shown_a_while(&mut h);
        h.settle();
        assert_eq!(h.layer(), "confirm");
    }

    /// The first-start question waits while the help page is open.
    #[test]
    fn the_update_question_waits_for_the_help_page() {
        let mut h = Harness::asking_about_updates(1);
        photo_shown_a_while(&mut h);
        h.app.layer = Layer::Help(Page::Keys);
        h.settle();
        assert_eq!(h.layer(), "help");
        h.app.layer = Layer::None;
        h.settle();
        assert!(matches!(
            h.app.layer,
            Layer::Confirm {
                action: ConfirmAction::UpdateCheck,
                ..
            }
        ));
    }

    /// The menu bar's *Crop and straighten* ends the four-up view first, like `R`.
    #[test]
    fn cropping_from_the_menu_ends_the_four_up_view() {
        let mut h = Harness::new(5);
        h.settle();
        for command in [Command::Crop, Command::Crop] {
            h.press(Key::C, Modifiers::SHIFT);
            assert!(h.app.viewer.quad.is_some());
            let ctx = h.ctx.clone();
            h.app.run(&ctx, command, Source::Menu, &[]);
            assert!(h.app.viewer.quad.is_none(), "{command:?}");
            h.settle();
        }
    }

    /// The first-start question waits for a straighten or crop session to end.
    #[test]
    fn the_update_question_waits_for_an_edit_session() {
        let mut h = Harness::asking_about_updates(1);
        photo_shown_a_while(&mut h);
        let path = h.app.view.paths.first().cloned().expect("a photo");
        h.app.edits.session = Some(EditSession::editing(path));
        h.settle();
        assert_eq!(h.layer(), "none");
        h.app.edits.session = None;
        h.settle();
        assert_eq!(h.layer(), "confirm");
    }

    /// The faces grid covers the photo only: help opens over it and leaves it open.
    #[test]
    fn help_over_the_faces_grid_leaves_it_open() {
        let mut h = Harness::new(1);
        h.settle();
        h.app.viewer.faces.grid_open = true;
        h.app.open_help();
        h.settle();
        assert!(h.app.viewer.faces.grid_open);
        assert_eq!(h.layer(), "help");
    }

    /// An open list takes the keyboard: `X` marks nothing, `Esc` closes only the list.
    #[test]
    fn an_open_list_ignores_marks() {
        let mut h = Harness::new(3);
        h.settle();
        h.app.open_a_list();
        h.settle();
        assert_eq!(h.layer(), "list");
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), None);
        h.press(Key::Escape, NONE);
        assert_eq!(h.layer(), "none");
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), Some(Rating::Rejected));
    }

    /// `F10` switches the menu bar like `F`, `Tab` and `F4` the other bars: it stays while
    /// the photos change, takes no key, and is saved.
    #[test]
    fn f10_switches_the_menu_bar_and_it_stays() {
        let mut h = Harness::new(3);
        h.settle();
        assert!(!h.app.bars.side_bar);
        h.press(Key::F10, NONE);
        assert!(h.app.bars.side_bar);
        assert_eq!(h.app.db.setting("side_bar").as_deref(), Some("1"));
        h.press(Key::ArrowRight, NONE);
        h.press(Key::X, NONE);
        assert_eq!(h.app.current, 1, "the bar takes no key");
        assert_eq!(h.rating_of(1), Some(Rating::Rejected));
        assert!(h.app.bars.side_bar, "it stays while browsing");
        h.press(Key::F10, NONE);
        assert!(!h.app.bars.side_bar);
    }

    /// The details panel's tabs are *Values | Edit | Description* (CER-89): `Ctrl+Tab` reaches
    /// *Edit*, whose rows act on the photo shown like the menu's did and take no key.
    #[test]
    fn the_edit_tab_acts_on_the_photo() {
        use crate::ui::details::{DetailsTab, TABS_HEIGHT};
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::Tab, NONE);
        h.press(Key::Tab, Modifiers::COMMAND);
        assert_eq!(h.app.bars.details_tab, DetailsTab::Edit);
        assert_eq!(h.app.db.setting("details_tab").as_deref(), Some("edit"));
        h.settle();
        let panel = h.app.layout(h.window()).details.expect("the details panel");
        // Below the tabs: 4 px, the stars (a label over their segments, 56), the colours (28),
        // then *Reject*.
        let reject = pos2(
            panel.center().x,
            panel.top() + TABS_HEIGHT + 4.0 + 56.0 + 28.0 + 14.0,
        );
        h.click_at(reject);
        assert_eq!(h.rating_of(0), Some(Rating::Rejected));
        assert!(
            h.ctx.memory(|m| m.focused().is_none()),
            "a click takes no egui focus"
        );
        h.press(Key::ArrowRight, NONE);
        assert_eq!(h.app.current, 1, "the tab takes no key");
        h.press(Key::Tab, Modifiers::COMMAND);
        assert_eq!(h.app.bars.details_tab, DetailsTab::Description);
    }

    /// The left bar's tabs are *Folders | Menu*, and *Open folder* is the folder tab's first
    /// line (CER-89); the menu starts with *Photos shown*.
    #[test]
    fn the_folder_tab_comes_first_and_opens_folders() {
        use crate::ui::folders::Tab;
        assert_eq!(Tab::ALL, [Tab::Folders, Tab::Menu]);
        let mut h = Harness::new(1);
        h.settle();
        let bar = h.app.side_bar_content();
        assert!(bar.top.is_empty(), "no Open folder in the menu");
        assert_eq!(
            bar.sections.first().map(|s| s.id),
            Some(super::super::menu::VISIBLE)
        );
        assert!(!h.app.edit_tab_content().top.is_empty());
    }

    /// The grid and the scenes each keep their cell size (CER-89): the folder bar's buttons
    /// and `Ctrl` + wheel set the size of the view shown, the index keeps both, the next
    /// start takes them.
    #[test]
    fn the_cell_sizes_are_kept_apart() {
        use super::super::photos::{GRID_STEP, SCENE_STEP, Viewer};
        use crate::ui::grid::DEFAULT_STEP;
        let mut h = Harness::new(3);
        h.settle();
        assert_eq!(h.app.viewer.grid_step, DEFAULT_STEP);
        h.press(Key::F6, NONE);
        h.settle();
        let area = h.app.layout(h.window()).area;
        let bar = Rect::from_min_size(area.min, vec2(area.width(), crate::ui::folders::BAR));
        h.click_at(crate::ui::folders::size_centre(bar, 2));
        assert_eq!(h.app.viewer.grid_step, 2);
        assert_eq!(
            h.app.viewer.scene_step, DEFAULT_STEP,
            "the scenes keep theirs"
        );
        assert_eq!(h.app.db.setting(GRID_STEP).as_deref(), Some("2"));
        // The scene view shows the same bar, with its own size.
        h.press(Key::F7, NONE);
        h.settle();
        assert_eq!(h.app.viewer.cell_step(), DEFAULT_STEP);
        h.click_at(crate::ui::folders::size_centre(bar, 0));
        assert_eq!(h.app.viewer.scene_step, 0);
        assert_eq!(h.app.viewer.grid_step, 2, "the grid keeps its own");
        assert_eq!(h.app.db.setting(SCENE_STEP).as_deref(), Some("0"));
        h.app.resize_grid(-1);
        assert_eq!(h.app.viewer.scene_step, 0, "the smallest stays");
        let next = Viewer::restore(&h.app.db);
        assert_eq!((next.grid_step, next.scene_step), (2, 0));
        h.app.db.put_setting(GRID_STEP, "9");
        assert_eq!(
            Viewer::restore(&h.app.db).grid_step,
            DEFAULT_STEP,
            "an unknown size is the default"
        );
    }

    /// `F9` shows the left bar on its folder tab, `F10` on its menu tab; each again hides it.
    /// `Ctrl+F9` is the folder mode: the frame starts on the open folder, the arrows move it
    /// and the photo's keys rest, `Enter` opens the folder and ends the mode, `Alt+↑` opens
    /// the parent folder, `Esc` ends it (CER-88).
    #[test]
    fn the_folder_mode_opens_folders_from_the_keyboard() {
        use super::super::folders::Spot;
        use crate::folders::{Kind, Tree};
        use crate::ui::folders::Tab;
        let ctrl = Modifiers::COMMAND;
        let mut h = Harness::new(3);
        let (a, b) = (h.dir.join("A"), h.dir.join("B"));
        std::fs::create_dir_all(&a).expect("A");
        std::fs::create_dir_all(&b).expect("B");
        std::fs::copy("tests/fixtures/tiny.jpg", b.join("IMG_9.jpg")).expect("photo in B");
        let tree = Tree::with(
            vec![(h.dir.clone(), Kind::Drive)],
            crate::folders::subfolders,
            false,
        );
        h.app.folder_tab.use_tree(tree);
        h.settle();
        h.press(Key::F9, NONE);
        assert!(h.app.bars.side_bar && h.app.bars.left_tab == Tab::Folders);
        h.press(Key::F10, NONE);
        assert!(h.app.bars.side_bar && h.app.bars.left_tab == Tab::Menu);
        h.press(Key::F10, NONE);
        assert!(!h.app.bars.side_bar, "F10 on the menu tab hides it");
        assert_eq!(
            h.app.db.setting(super::super::folders::SETTING).as_deref(),
            Some("menu")
        );
        h.press(Key::F9, ctrl);
        assert!(h.app.folders_shown(), "the mode shows the tab");
        assert_eq!(h.app.folder_tab.frame, Some(Spot::Folder(h.dir.clone())));
        h.settle();
        h.press(Key::ArrowDown, NONE);
        assert_eq!(h.app.folder_tab.frame, Some(Spot::Folder(a.clone())));
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), None, "the photo's keys rest");
        assert_eq!(h.app.current, 0);
        h.press(Key::ArrowDown, NONE);
        h.press(Key::Enter, NONE);
        assert!(!h.app.folder_tab.is_on(), "Enter ends the mode");
        assert!(
            h.app
                .folder
                .dir
                .as_deref()
                .is_some_and(|dir| crate::folders::same(dir, &b)),
            "B is open: {:?}",
            h.app.folder.dir
        );
        assert_eq!(h.app.view.len(), 1);
        // Again it starts where it ended; `Alt+↑` opens the parent and the mode stays.
        h.press(Key::F9, ctrl);
        assert_eq!(h.app.folder_tab.frame, Some(Spot::Folder(b.clone())));
        h.press(Key::ArrowUp, Modifiers::ALT);
        assert!(h.app.folder_tab.is_on());
        assert!(
            h.app
                .folder
                .dir
                .as_deref()
                .is_some_and(|dir| crate::folders::same(dir, &h.dir))
        );
        assert_eq!(h.app.view.len(), 3);
        h.press(Key::Escape, NONE);
        assert!(!h.app.folder_tab.is_on());
        assert!(h.app.folders_shown(), "the tab stays");
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(h.app.current), Some(Rating::Rejected));
        h.press(Key::F9, NONE);
        assert!(!h.app.bars.side_bar, "F9 on the folder tab hides it");
    }

    /// `I` opens the settings on *About Cerno* and closes them there; from another section and
    /// from the help it goes there.
    #[test]
    fn i_jumps_to_about_cerno() {
        let about = |h: &Harness| matches!(h.app.layer, Layer::Settings(Section::About));
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::I, NONE);
        assert!(about(&h));
        h.press(Key::I, NONE);
        assert_eq!(h.layer(), "none");
        h.press(Key::H, NONE);
        assert_eq!(h.help_page(), Some(Page::Keys));
        h.press(Key::I, NONE);
        assert!(about(&h));
        h.press(Key::ArrowUp, NONE);
        assert!(!about(&h));
        h.press(Key::I, NONE);
        assert!(about(&h));
        h.press(Key::Escape, NONE);
        assert_eq!(h.layer(), "none");
        assert_eq!(h.rating_of(0), None, "I marks nothing");
    }

    /// `Ctrl+K` and `Ctrl+M` are gone (the menu bar is for the mouse).
    #[test]
    fn ctrl_k_and_ctrl_m_do_nothing() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::K, Modifiers::COMMAND);
        h.press(Key::M, Modifiers::COMMAND);
        h.settle();
        assert!(!h.app.bars.side_bar);
        assert_eq!(h.layer(), "none");
        assert!(!h.app.options.similar);
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), Some(Rating::Rejected));
    }

    /// `E` without a remembered program opens the programs' list over the photo – not the
    /// menu bar; `Esc` closes it and the keys reach the photo again.
    #[test]
    fn e_without_a_program_opens_the_list_over_the_photo() {
        let mut h = Harness::new(3);
        // The system is not asked for its programs here.
        h.app.external.editors.insert("jpg".into(), Vec::new());
        h.settle();
        h.press(Key::E, NONE);
        h.settle();
        assert_eq!(h.layer(), "list");
        assert!(!h.app.bars.side_bar, "the menu bar stays off");
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), None, "the list has the keyboard");
        h.press(Key::Escape, NONE);
        assert_eq!(h.layer(), "none");
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), Some(Rating::Rejected));
    }

    /// The stars row of the menu bar rates like the info bar's stars (no moving on).
    #[test]
    fn the_stars_row_rates_without_moving_on() {
        let mut h = Harness::new(3);
        h.app.marks.auto_advance = true;
        h.settle();
        let ctx = h.ctx.clone();
        h.app.run(
            &ctx,
            Command::SetRating(Rating::Stars(4), Advance::No),
            Source::Menu,
            &[],
        );
        assert_eq!(h.rating_of(0), Some(Rating::Stars(4)));
        assert_eq!(h.app.current, 0);
    }

    /// What the writer reports: `unsaved` files not written, `asked` tries asked for, of
    /// which `done` have run.
    fn report(h: &Harness, unsaved: &[usize], asked: usize, done: usize) {
        use crate::rating::{UnsavedMark, WriterStatus};
        let unsaved = unsaved
            .iter()
            .map(|&n| UnsavedMark {
                path: h.app.folder.all[n].clone(),
                error: "locked by another program".to_owned(),
            })
            .collect();
        h.app.writer.report(WriterStatus {
            unsaved,
            retry_asked: asked,
            retry_done: done,
            ..WriterStatus::default()
        });
    }

    /// Nothing waiting, nothing failed: the window closes at once (ticket CER-57).
    #[test]
    fn a_clean_close_is_not_held() {
        let mut h = Harness::new(2);
        h.settle();
        let told = h.close_window();
        assert!(!told.contains(&egui::ViewportCommand::CancelClose));
        assert_eq!(h.layer(), "none");
    }

    /// Marks not written hold the close: the writer tries again first; still not written, the
    /// card asks – `Enter` tries once more, and once everything is written the window closes
    /// on its own. `Esc` stays in Cerno.
    #[test]
    fn closing_with_marks_not_saved_tries_again_and_asks() {
        let mut h = Harness::new(2);
        h.settle();
        report(&h, &[0], 0, 0);
        h.frame(Vec::new());
        let told = h.close_window();
        assert!(told.contains(&egui::ViewportCommand::CancelClose));
        assert_eq!(h.app.writer.status().retry_asked, 1, "tried again");
        assert_eq!(h.layer(), "none", "the try runs first");

        // The try ran, the file is still locked: the card asks.
        report(&h, &[0], 1, 1);
        h.settle();
        assert_eq!(h.layer(), "unsaved");
        assert!(matches!(h.app.layer, Layer::Unsaved { exiting: true }));
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), None, "the card has the keyboard");
        h.press(Key::Enter, NONE);
        assert_eq!(h.app.writer.status().retry_asked, 2, "Enter tries again");

        // Written now: Cerno closes as asked.
        report(&h, &[], 2, 2);
        let told = h.window_frame(Vec::new(), false);
        assert!(told.contains(&egui::ViewportCommand::Close));
        assert_eq!(h.layer(), "none");
        let told = h.close_window();
        assert!(
            !told.contains(&egui::ViewportCommand::CancelClose),
            "that close goes through"
        );

        // Another time: `Esc` on the card stays in Cerno, and a new close asks again.
        let mut h = Harness::new(2);
        h.settle();
        report(&h, &[1], 0, 0);
        h.close_window();
        report(&h, &[1], 1, 1);
        h.settle();
        assert_eq!(h.layer(), "unsaved");
        h.press(Key::Escape, NONE);
        assert_eq!(h.layer(), "none");
        let told = h.close_window();
        assert!(told.contains(&egui::ViewportCommand::CancelClose));
    }

    /// The card of the marks not written closes on its own once its try wrote them all.
    #[test]
    fn the_card_closes_once_everything_is_written() {
        let mut h = Harness::new(2);
        h.settle();
        report(&h, &[0, 1], 0, 0);
        h.app.show_unsaved();
        h.settle();
        assert!(matches!(h.app.layer, Layer::Unsaved { exiting: false }));
        h.press(Key::Enter, NONE);
        assert_eq!(h.app.writer.status().retry_asked, 1);
        h.settle();
        assert_eq!(h.layer(), "unsaved", "still trying");
        report(&h, &[], 1, 1);
        h.settle();
        assert_eq!(h.layer(), "none");
        assert!(
            h.app
                .notice
                .as_ref()
                .is_some_and(|notice| notice.text == "All marks saved.")
        );
    }

    /// The filter bar shows in this frame's layout.
    fn bar_shown(h: &Harness) -> bool {
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN[0], SCREEN[1]));
        h.app.layout(window).toolbar.is_some()
    }

    /// `Ctrl+F` shows the filter bar although it is off and takes the keys: the arrows move
    /// the frame, not the photo; `4` ticks 4★ and rates nothing; `Del` does nothing, Backspace
    /// shows all and nothing is deleted; `Esc` ends the mode, the bar goes again and the keys
    /// are the photo's.
    #[test]
    fn the_filter_mode_takes_the_keys_until_esc() {
        let ctrl = Modifiers::COMMAND;
        let mut h = Harness::new(3);
        h.settle();
        assert!(!h.app.bars.toolbar && !bar_shown(&h));
        h.press(Key::F, ctrl);
        assert!(h.app.filter_mode.is_on());
        assert!(bar_shown(&h), "the bar shows for the mode");
        assert!(!h.app.bars.toolbar, "its switch stays off");
        h.press(Key::ArrowRight, NONE);
        assert_eq!(h.app.current, 0, "the arrows move the frame");
        assert_eq!(h.app.filter_mode.cursor, Some(Slot::Camera));
        h.press(Key::Num4, NONE);
        assert!(h.app.options.filter.contains(FilterKind::Stars(4)));
        assert_eq!(
            h.app.filter_mode.cursor,
            Some(Slot::Filter(FilterKind::Stars(4)))
        );
        assert_eq!(h.rating_of(0), None, "the digit rated nothing");
        h.press(Key::X, NONE);
        assert!(h.app.options.filter.contains(FilterKind::Rejected));
        h.press(Key::Delete, NONE);
        assert!(h.app.options.is_filtered(), "Del does nothing in the mode");
        assert!(h.app.deletions.countdown(Instant::now()).is_none());
        h.press(Key::Backspace, NONE);
        assert!(!h.app.options.is_filtered(), "Backspace shows all");
        assert_eq!(h.app.view.len(), 3, "and deletes nothing");
        assert!(h.app.deletions.countdown(Instant::now()).is_none());
        h.press(Key::Space, NONE);
        assert!(
            h.app.options.filter.contains(FilterKind::Rejected),
            "Space ticks the box"
        );
        h.press(Key::Space, NONE);
        assert!(!h.app.options.is_filtered(), "and unticks it");
        h.press(Key::Escape, NONE);
        assert!(!h.app.filter_mode.is_on());
        assert!(!bar_shown(&h), "the bar goes with the mode");
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), Some(Rating::Rejected));
        // It starts where it ended; Ctrl+F ends it too.
        h.press(Key::F, ctrl);
        assert_eq!(
            h.app.filter_mode.cursor,
            Some(Slot::Filter(FilterKind::Rejected))
        );
        h.press(Key::F, ctrl);
        assert!(!h.app.filter_mode.is_on());
    }

    /// `Space` on a choice box opens its list below it: it takes the keys, a pick closes it and
    /// the mode goes on; `Esc` closes only the list.
    #[test]
    fn a_choice_box_opens_its_list() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::F, Modifiers::COMMAND);
        h.settle();
        h.press(Key::Space, NONE);
        h.settle();
        assert_eq!(h.layer(), "list");
        h.press(Key::X, NONE);
        assert_eq!(h.rating_of(0), None);
        assert!(
            !h.app.options.filter.contains(FilterKind::Rejected),
            "the list has the keys"
        );
        h.press(Key::Escape, NONE);
        assert_eq!(h.layer(), "none");
        assert!(h.app.filter_mode.is_on(), "Esc closed only the list");
        // Photos and videos is ticked; one down is photos only.
        h.press(Key::Enter, NONE);
        h.settle();
        assert_eq!(h.layer(), "list");
        h.press(Key::ArrowDown, NONE);
        h.press(Key::Enter, NONE);
        assert_eq!(h.app.options.media, crate::view::Media::Photos);
        assert_eq!(h.layer(), "none", "a pick closes the list");
        assert!(h.app.filter_mode.is_on());
        // The sort's list, from the last box.
        h.press(Key::End, NONE);
        h.settle();
        h.press(Key::Space, NONE);
        h.settle();
        h.press(Key::ArrowDown, NONE);
        h.press(Key::Enter, NONE);
        assert_ne!(h.app.options.sort, crate::view::SortKey::Name);
    }

    /// A straighten session takes the keys from the filter mode and ends it.
    #[test]
    fn an_edit_session_ends_the_filter_mode() {
        let mut h = Harness::new(1);
        h.settle();
        h.press(Key::F, Modifiers::COMMAND);
        assert!(h.app.filter_mode.is_on());
        let path = h.app.view.paths.first().cloned().expect("a photo");
        h.app.edits.session = Some(EditSession::editing(path));
        h.press(Key::Num4, NONE);
        assert!(!h.app.filter_mode.is_on());
        assert!(!h.app.options.filter.contains(FilterKind::Stars(4)));
    }

    /// `Alt+1` is the menu bar, `Alt+2` the details, `Alt+0` every bar – beside `F10`, `Tab`
    /// and `Shift+Tab`.
    #[test]
    fn alt_digits_switch_the_bars() {
        let alt = Modifiers::ALT;
        let mut h = Harness::new(2);
        h.settle();
        h.press(Key::Num1, alt);
        assert!(h.app.bars.side_bar);
        h.press(Key::Num2, alt);
        assert_ne!(h.app.bars.details, crate::ui::details::DetailsMode::Off);
        h.press(Key::Num0, alt);
        assert!(!h.app.bars.side_bar && !h.app.bars.toolbar && !h.app.bars.filmstrip);
        assert_eq!(h.app.bars.details, crate::ui::details::DetailsMode::Off);
        h.press(Key::Num0, alt);
        assert!(h.app.bars.side_bar && h.app.bars.toolbar && h.app.bars.filmstrip);
        assert_eq!(h.rating_of(0), None, "no Alt digit rates");
        assert_eq!(h.app.current, 0);
    }

    /// In the filter mode `Esc` first brings back a deletion counting down, as everywhere
    /// (`escape_target`); the mode stays on, and the next `Esc` ends it.
    #[test]
    fn escape_in_the_filter_mode_brings_a_deletion_back_first() {
        let mut h = Harness::new(3);
        h.settle();
        h.press(Key::Delete, NONE);
        assert_eq!(h.app.view.len(), 2);
        h.press(Key::F, Modifiers::COMMAND);
        assert!(h.app.filter_mode.is_on());
        h.press(Key::Escape, NONE);
        assert!(h.app.deletions.countdown(Instant::now()).is_none());
        assert_eq!(h.app.view.len(), 3, "the photo is back");
        assert!(h.app.filter_mode.is_on(), "the mode is the next Esc");
        h.press(Key::Escape, NONE);
        assert!(!h.app.filter_mode.is_on());
        // `Ctrl+F` ends the mode at once, whatever counts down.
        h.press(Key::Delete, NONE);
        h.press(Key::F, Modifiers::COMMAND);
        h.press(Key::F, Modifiers::COMMAND);
        assert!(!h.app.filter_mode.is_on());
        assert!(h.app.deletions.countdown(Instant::now()).is_some());
    }

    /// `Ctrl+F` over the faces grid closes the grid: the arrows then move the mode's frame,
    /// not the photo.
    #[test]
    fn ctrl_f_closes_the_faces_grid() {
        let mut h = Harness::new(3);
        h.settle();
        h.app.viewer.faces.grid_open = true;
        h.press(Key::F, Modifiers::COMMAND);
        assert!(!h.app.viewer.faces.grid_open);
        assert!(h.app.filter_mode.is_on());
        h.press(Key::ArrowRight, NONE);
        assert_eq!(h.app.current, 0, "the photo stays");
        assert_eq!(h.app.filter_mode.cursor, Some(Slot::Camera));
    }

    /// The selection (CER-89): `S` selects without moving, `Shift+S` selects and moves on,
    /// `Ctrl` + click and `Shift` + click leave the current photo where it is, the actions on
    /// many take the selected photos shown, the box shows only them, and `Esc` – last in its
    /// chain – lets them go with the box.
    #[test]
    fn the_selection_picks_what_the_actions_on_many_take() {
        let mut h = Harness::new(6);
        h.app.marks.auto_advance = true;
        h.settle();
        let name = |h: &Harness, i: usize| h.dir.join(format!("IMG_{i}.jpg"));
        assert_eq!(
            h.app.bulk_targets().len(),
            6,
            "nothing selected: every photo shown"
        );
        h.press(Key::S, NONE);
        assert_eq!(h.app.current, 0, "S never moves on, auto advance or not");
        assert!(h.app.is_selected(&name(&h, 1)));
        h.press(Key::S, Modifiers::SHIFT);
        assert_eq!(h.app.current, 1, "Shift+S: selected (already) and on");
        assert!(h.app.is_selected(&name(&h, 1)));
        // Ctrl + click: one cell in or out; Shift + click: from the last one; the cursor stays.
        let ctx = h.ctx.clone();
        h.app.click(
            &ctx,
            Command::SelectAt {
                index: 1,
                range: false,
            },
        );
        assert!(h.app.is_selected(&name(&h, 2)));
        h.app.click(
            &ctx,
            Command::SelectAt {
                index: 1,
                range: false,
            },
        );
        assert!(!h.app.is_selected(&name(&h, 2)));
        h.app.click(
            &ctx,
            Command::SelectAt {
                index: 4,
                range: true,
            },
        );
        assert_eq!(h.app.current, 1, "the current photo stays");
        assert_eq!(
            h.app.bulk_targets(),
            [1, 2, 3, 4, 5].map(|i| name(&h, i)),
            "from the photo clicked last to this one, in the view's order"
        );
        assert_eq!(h.app.selected_hidden(), 0);
        // The box: only the selected photos; the current one stays current.
        h.app.toggle_selected_filter(&ctx);
        assert_eq!(h.app.view.len(), 5);
        assert_eq!(h.app.view.get(h.app.current), Some(&name(&h, 2)));
        // `Esc` lets every photo go and the box with them.
        h.press(Key::Escape, NONE);
        assert!(!h.app.has_selection());
        assert!(!h.app.options.selected);
        assert_eq!(h.app.view.len(), 6);
        // `Ctrl+A`: every photo shown – and nothing else (no compare `A`).
        h.press(Key::A, Modifiers::COMMAND);
        assert_eq!(h.app.bulk_targets().len(), 6);
        assert!(h.app.marks.ratings.is_empty(), "nothing rejected");
        // A plain click picks another photo: `Shift` + click runs from it, not from the
        // photo clicked with `Ctrl` before.
        h.press(Key::Escape, NONE);
        h.app.click(
            &ctx,
            Command::SelectAt {
                index: 0,
                range: false,
            },
        );
        h.app.click(&ctx, Command::PickInGrid(2));
        h.app.click(
            &ctx,
            Command::SelectAt {
                index: 4,
                range: true,
            },
        );
        assert_eq!(h.app.bulk_targets(), [1, 3, 4, 5].map(|i| name(&h, i)));
    }

    /// A photo hidden by a filter stays selected but is no target: the rows say how many.
    #[test]
    fn hidden_selected_photos_are_counted_and_left_alone() {
        let mut h = Harness::new(3);
        h.settle();
        h.app.click(&h.ctx.clone(), Command::SelectAll);
        h.app.options.filter.set(FilterKind::Rejected, true);
        h.press(Key::X, NONE);
        h.app.rebuild_view(&h.ctx.clone(), None);
        assert_eq!(h.app.view.len(), 1);
        assert_eq!(h.app.selected_shown().len(), 1);
        assert_eq!(h.app.selected_hidden(), 2);
        assert_eq!(h.app.bulk_targets().len(), 1);
    }

    /// `Ctrl+A` while a selected photo is hidden: the notice counts it as the info bar does.
    /// With only hidden photos selected, *Pin selection* is greyed out with the reason.
    #[test]
    fn select_all_counts_the_hidden_ones_too() {
        let mut h = Harness::new(3);
        h.app.marks.auto_advance = false;
        h.settle();
        h.press(Key::S, NONE);
        h.press(Key::ArrowRight, NONE);
        h.press(Key::X, NONE);
        // Only the rejected photo shows: the selected first one is hidden.
        h.app.options.filter.set(FilterKind::Rejected, true);
        h.app.rebuild_view(&h.ctx.clone(), None);
        assert_eq!(h.app.view.len(), 1);
        let pin_row = |h: &Harness| {
            h.app
                .bulk_rows()
                .into_iter()
                .find(|row| row.action == Command::PinSelection)
                .and_then(|row| row.disabled)
        };
        assert_eq!(pin_row(&h), Some(crate::i18n::t().selection_all_hidden));
        h.press(Key::A, Modifiers::COMMAND);
        let notice = h.app.notice.as_ref().map(|n| n.text.clone());
        assert_eq!(notice, Some((crate::i18n::t().selected_count)(1, 1)));
        assert_eq!(pin_row(&h), None);
        h.app.options.filter.set(FilterKind::Rejected, false);
        h.app.rebuild_view(&h.ctx.clone(), None);
        assert_eq!(h.app.selected_shown().len(), 2, "both stay selected");
    }

    /// `V` marks in Cerno alone, `Shift+V` marks and moves on (a marked photo is only passed),
    /// the box shows the marked photos, `Ctrl+Z` takes the newest mark back, and the index
    /// keeps them all (CER-74).
    #[test]
    fn v_marks_in_cerno_alone() {
        use crate::view::FilterKind;
        let mut h = Harness::new(3);
        h.app.marks.auto_advance = false;
        h.settle();
        h.press(Key::V, NONE);
        assert_eq!(h.app.current, 0);
        assert!(h.app.is_pinned(&h.dir.join("IMG_1.jpg")));
        h.press(Key::V, Modifiers::SHIFT);
        assert_eq!(h.app.current, 1, "already marked: only moves on");
        assert_eq!(h.app.pins.len(), 1);
        h.press(Key::V, Modifiers::SHIFT);
        assert_eq!(h.app.current, 2);
        assert_eq!(h.app.pins.len(), 2);
        assert_eq!(super::super::pins::load(&h.app.db), h.app.pins);
        h.app.options.filter.set(FilterKind::Pinned, true);
        h.app.rebuild_view(&h.ctx, None);
        assert_eq!(h.app.view.len(), 2);
        h.press(Key::Z, Modifiers::COMMAND);
        assert!(!h.app.is_pinned(&h.dir.join("IMG_2.jpg")));
        assert_eq!(h.app.view.len(), 1, "the box follows at once");
        assert_eq!(super::super::pins::load(&h.app.db), h.app.pins);
        // The mark goes off again with `V`.
        h.press(Key::V, NONE);
        assert!(h.app.pins.is_empty());
    }

    /// The pinned photos of every folder open as one collection: names below their common
    /// folder, a RAW beside a pinned JPEG rides along, `Ctrl+U` stays put, a photo unpinned
    /// leaves, and opening a folder ends it.
    #[test]
    fn the_pinned_photos_of_every_folder_open_as_one() {
        let mut h = Harness::new(3);
        h.app.marks.auto_advance = false;
        h.settle();
        let other = h.dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let far = other.join("IMG_9.jpg");
        std::fs::copy("tests/fixtures/tiny.jpg", &far).unwrap();
        let raw = other.join("IMG_9.dng");
        std::fs::write(&raw, b"raw").unwrap();
        for path in [h.dir.join("IMG_2.jpg"), far.clone()] {
            h.app.db.set_pin(&path.to_string_lossy(), true).unwrap();
        }
        h.app.reload_pins();
        h.app.open_pins(&h.ctx.clone());
        h.settle();
        assert!(h.app.folder.collection);
        assert_eq!(h.app.view.len(), 2);
        assert_eq!(h.app.folder.dir.as_deref(), Some(h.dir.as_path()));
        assert_eq!(h.app.folder.pairs.companion(&far), Some(raw.as_path()));
        assert_eq!(h.app.photo_name(&far), "other/IMG_9.jpg");
        let subfolders = h.app.folder.subfolders;
        // What `Ctrl+U` runs (the key itself is refused in tests).
        h.app.toggle_subfolders(&h.ctx.clone());
        assert!(h.app.folder.collection);
        assert_eq!(h.app.folder.subfolders, subfolders);
        h.press(Key::V, NONE);
        assert_eq!(h.app.view.len(), 1, "unpinned: out of the collection");
        assert_eq!(h.app.pins.len(), 1);
        // Off again: the folder it was opened from comes back.
        h.app.open_pins(&h.ctx.clone());
        assert!(!h.app.folder.collection);
        assert_eq!(h.app.view.len(), 3);
    }

    /// `Alt+V` opens the pinned photos of every folder and closes them again; `Ctrl+Shift+V`
    /// asks before unpinning them all – with nothing pinned it only says so (CER-81).
    #[test]
    fn alt_v_and_ctrl_shift_v_reach_every_pin() {
        let mut h = Harness::new(3);
        h.app.marks.auto_advance = false;
        h.settle();
        let ctrl_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        h.press(Key::V, ctrl_shift);
        assert_eq!(h.layer(), "none", "nothing pinned: no question");
        h.press(Key::V, NONE);
        h.press(Key::V, Modifiers::ALT);
        assert!(h.app.folder.collection);
        assert_eq!(h.app.view.len(), 1);
        h.press(Key::V, Modifiers::ALT);
        assert!(!h.app.folder.collection);
        assert_eq!(h.app.view.len(), 3);
        h.press(Key::V, ctrl_shift);
        assert_eq!(h.layer(), "confirm");
        assert_eq!(h.app.pins.len(), 1, "asked first");
    }

    /// A wheel turn of three notches up (`+3`) or down at `at`, with the pointer there.
    fn wheel_at(at: egui::Pos2, notches: f32) -> Vec<Event> {
        use eframe::egui::{MouseWheelSource, MouseWheelUnit, TouchPhase};
        vec![
            Event::PointerMoved(at),
            Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta: vec2(0.0, notches),
                phase: TouchPhase::Move,
                source: MouseWheelSource::Unknown,
                modifiers: NONE,
            },
        ]
    }

    fn press_at(at: egui::Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: NONE,
        }
    }

    /// A narrow window with the details panel over the photo (CER-92): a double click or the
    /// wheel on the panel zooms nothing, a click there takes no focus, and the navigator and the
    /// right browse arrow stand left of the panel, where a click reaches them.
    #[test]
    fn the_details_panel_over_the_photo_keeps_its_input() {
        use crate::ui::details::DetailsMode;
        let mut h = Harness::new(3).with_screen(760.0, 600.0);
        h.app.set_details(DetailsMode::On);
        wait_for_photo(&mut h);
        h.settle();
        let layout = h.app.layout(h.window());
        let panel = layout.details.expect("the details panel");
        assert!(panel.left() < layout.area.right(), "it lies over the photo");
        let clear = Rect::from_min_max(layout.area.min, pos2(panel.left(), layout.area.bottom()));
        // The wheel on the photo zooms: the test can see it.
        h.frame(wheel_at(clear.center(), 3.0));
        // egui spreads a wheel turn over a few frames.
        for _ in 0..30 {
            h.frame(Vec::new());
        }
        assert!(
            h.app.viewer.zoom.is_zoomed(),
            "the wheel on the photo zooms"
        );
        h.app.viewer.zoom = Default::default();
        h.settle();
        for at in [
            panel.center(),
            pos2(panel.left() + 20.0, panel.bottom() - 10.0),
        ] {
            h.frame(vec![Event::PointerMoved(at)]);
            for _ in 0..2 {
                h.frame(vec![press_at(at, true)]);
                h.frame(vec![press_at(at, false)]);
            }
            assert!(!h.app.viewer.zoom.is_zoomed(), "{at:?}: a double click");
            assert!(h.ctx.memory(|m| m.focused().is_none()), "{at:?}: no focus");
            h.frame(wheel_at(at, 3.0));
            for _ in 0..30 {
                h.frame(Vec::new());
            }
            assert!(!h.app.viewer.zoom.is_zoomed(), "{at:?}: the wheel");
        }
        // Zoomed in, the navigator stands in the corner left of the panel: a press on it moves
        // the view.
        h.app.viewer.zoom = crate::ui::viewer::Zoom {
            scale: Some(60.0),
            ..Default::default()
        };
        h.settle();
        let navigator = crate::ui::navigator::place(clear, 1.0);
        let at = navigator.min + navigator.size() * 0.3;
        h.click_at(at);
        assert_ne!(h.app.viewer.zoom.center, vec2(0.5, 0.5), "the navigator");
        h.app.viewer.zoom = Default::default();
        h.settle();
        // The right arrow left of the panel, not under it.
        let arrow = pos2(
            clear.right() - crate::ui::overlays::ARROW_INSET,
            clear.center().y,
        );
        h.click_at(arrow);
        assert_eq!(h.app.current, 1, "the right arrow");
    }

    /// The grid and the scenes in a narrow window with the details panel over them (CER-92):
    /// their cells, scroll bar and wheel stay left of the panel – a click, a frame drawn or the
    /// wheel on the panel reach no cell.
    #[test]
    fn the_grid_stays_clear_of_the_details_panel() {
        use crate::ui::details::DetailsMode;
        let mut h = Harness::new(120).with_screen(760.0, 600.0);
        h.app.set_details(DetailsMode::On);
        h.press(Key::F6, NONE);
        h.settle();
        let layout = h.app.layout(h.window());
        let panel = layout.details.expect("the details panel");
        assert!(panel.left() < layout.area.right(), "it lies over the grid");
        let top = layout.area.top() + crate::ui::folders::BAR;
        // A cell under the panel's left edge, were the grid under it.
        h.click_at(pos2(panel.left() + 30.0, top + 80.0));
        assert_eq!(h.app.current, 0, "a click on the panel");
        // A frame drawn from the panel over the cells left of it.
        let (from, to) = (
            pos2(panel.left() + 10.0, panel.bottom() - 40.0),
            pos2(layout.area.left() + 30.0, top + 40.0),
        );
        h.frame(vec![Event::PointerMoved(from)]);
        h.frame(vec![press_at(from, true)]);
        for step in 1..=10 {
            h.frame(vec![Event::PointerMoved(
                from + (to - from) * (step as f32 / 10.0),
            )]);
        }
        h.frame(vec![press_at(to, false)]);
        h.settle();
        assert!(h.app.selected_shown().is_empty(), "a frame from the panel");
        // The wheel: on the panel it scrolls nothing, on the grid it does.
        let probe = pos2(layout.area.left() + 40.0, top + 60.0);
        let picked = |h: &mut Harness| {
            h.click_at(probe);
            h.app.current
        };
        let first = picked(&mut h);
        h.frame(wheel_at(panel.center(), -3.0));
        for _ in 0..30 {
            h.frame(Vec::new());
        }
        assert_eq!(picked(&mut h), first, "the wheel on the panel");
        h.frame(wheel_at(probe, -3.0));
        for _ in 0..30 {
            h.frame(Vec::new());
        }
        assert_ne!(picked(&mut h), first, "the wheel on the grid");
        // The scenes take the grid's way.
        h.press(Key::F7, NONE);
        h.settle();
        let current = h.app.current;
        h.click_at(pos2(panel.left() + 30.0, top + 80.0));
        assert_eq!(
            h.app.current, current,
            "a click on the panel over the scenes"
        );
    }

    /// Two photos side by side or four in two rows share what the details panel leaves in a
    /// narrow window – none lies under it; the single photo keeps the whole area (CER-92).
    #[test]
    fn several_photos_stay_clear_of_the_details_panel() {
        use crate::ui::details::DetailsMode;
        let mut h = Harness::new(5).with_screen(760.0, 600.0);
        h.app.set_details(DetailsMode::On);
        wait_for_photo(&mut h);
        let layout = h.app.layout(h.window());
        let panel = layout.details.expect("the details panel");
        assert_eq!(h.app.photo_areas(layout.area), [layout.area], "one photo");
        for (key, modifiers, count) in [
            (Key::C, Modifiers::ALT, 2),
            (Key::C, Modifiers::ALT, 1),
            (Key::C, Modifiers::SHIFT, 4),
            (Key::Escape, NONE, 1),
            (Key::C, NONE, 2),
            (Key::Escape, NONE, 1),
        ] {
            h.press(key, modifiers);
            h.settle();
            let areas = h.app.photo_areas(h.app.layout(h.window()).area);
            assert_eq!(areas.len(), count, "{key:?} {modifiers:?}");
            if count > 1 {
                for area in areas {
                    assert!(
                        area.right() <= panel.left(),
                        "{key:?}: {area:?} under the panel"
                    );
                }
            }
        }
    }

    /// The photo's width no bar lies over: `area` up to the details panel lying over it.
    fn clear_width(layout: &super::super::frame::Layout) -> f32 {
        let right = layout
            .details
            .map_or(layout.area.right(), |panel| panel.left());
        right.min(layout.area.right()) - layout.area.left()
    }

    /// A narrow window keeps `MIN_PHOTO` of the photo clear with the menu bar, the details
    /// panel or both on: below `NARROW` the panel lies over the photo, and where both bars
    /// would leave too little the one switched on last shows, the other only gives way. The
    /// bars never overlap (CER-92, E2).
    #[test]
    fn a_narrow_window_keeps_room_for_the_photo() {
        use crate::app::frame::{MIN_PHOTO, MIN_WINDOW, NARROW};
        use crate::ui::details::DetailsMode;
        use crate::ui::icons::Panel;
        let mut h = Harness::new(2);
        h.settle();
        for (side, details) in [(true, true), (true, false), (false, true)] {
            h.app.bars.side_bar = side;
            h.app.set_details(if details {
                DetailsMode::On
            } else {
                DetailsMode::Off
            });
            for width in [MIN_WINDOW[0], 760.0, NARROW, 1280.0] {
                let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, MIN_WINDOW[1]));
                let layout = h.app.layout(window);
                let case = format!("{width}, menu bar {side}, details {details}");
                assert!(
                    clear_width(&layout) >= MIN_PHOTO,
                    "{case}: {:?}",
                    layout.area
                );
                assert!(layout.area.height() > 0.0, "{case}");
                if let (Some(bar), Some(panel)) = (layout.side_bar, layout.details) {
                    assert!(bar.max.x <= panel.min.x, "{case}: the bars overlap");
                }
                let gave = |panel| layout.gave_way == Some(panel);
                assert_eq!(
                    layout.side_bar.is_some() || gave(Panel::Left),
                    side,
                    "{case}"
                );
                assert_eq!(
                    layout.details.is_some() || gave(Panel::Right),
                    details,
                    "{case}"
                );
                if layout.details.is_some() {
                    assert_eq!(layout.cover.is_some(), width < NARROW, "{case}: over");
                }
            }
        }
    }

    /// At 640 points the menu bar and the details panel take turns: the one switched on last
    /// shows; `F10`, `Ctrl+F9`, `Ctrl+Tab`, `Tab` and the bar's button bring the other back
    /// instead of switching it off, and both stay on; the folder mode ends when its tab gives
    /// way (CER-92).
    #[test]
    fn the_bars_take_turns_in_a_narrow_window() {
        use crate::app::frame::MIN_WINDOW;
        use crate::ui::details::DetailsMode;
        use crate::ui::icons::Panel;
        let mut h = Harness::new(2).with_screen(MIN_WINDOW[0], 600.0);
        h.settle();
        h.app.bars.side_bar = true;
        h.app.set_details(DetailsMode::On);
        h.settle();
        let shows = |h: &Harness| {
            let layout = h.app.layout(h.window());
            (layout.side_bar.is_some(), layout.details.is_some())
        };
        assert_eq!(shows(&h), (false, true), "the panel, switched on last");
        h.press(Key::F10, NONE);
        h.settle();
        assert_eq!(shows(&h), (true, false), "F10 brings the menu bar");
        h.press(Key::Tab, Modifiers::COMMAND);
        h.settle();
        assert_eq!(shows(&h), (false, true), "Ctrl+Tab brings the panel");
        assert_eq!(
            h.app.bars.details_tab,
            crate::ui::details::DetailsTab::Values
        );
        h.app
            .click(&h.ctx.clone(), Command::TogglePanel(Panel::Left));
        h.settle();
        assert_eq!(shows(&h), (true, false), "the menu bar's button");
        h.press(Key::Tab, NONE);
        h.settle();
        assert_eq!(shows(&h), (false, true), "Tab brings the panel");
        assert!(h.app.bars.side_bar, "the menu bar stays on");
        assert_eq!(h.app.db.setting("side_bar").as_deref(), Some("1"));
        // The folder mode brings the folder tab; it ends when the tab gives way.
        h.press(Key::F9, Modifiers::COMMAND);
        h.settle();
        assert_eq!(shows(&h), (true, false), "Ctrl+F9 brings the folder tab");
        assert!(h.app.folder_tab.is_on());
        h.press(Key::Tab, Modifiers::COMMAND);
        h.settle();
        assert_eq!(shows(&h), (false, true));
        assert!(
            !h.app.folder_tab.is_on(),
            "the folder mode ends out of sight"
        );
        // A wider window has room for both again.
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 600.0));
        let layout = h.app.layout(window);
        assert!(layout.side_bar.is_some() && layout.details.is_some());
    }

    /// `Del` with selected photos shown sets them aside together, the photo on screen not
    /// among them; `Esc` brings all back. Without a selection it takes the photo shown
    /// (CER-92, E1).
    #[test]
    fn delete_takes_the_selection_shown() {
        let mut h = Harness::new(4);
        h.app.marks.auto_advance = false;
        h.settle();
        h.press(Key::S, Modifiers::SHIFT);
        h.press(Key::S, Modifiers::SHIFT);
        assert_eq!(h.app.selected_shown().len(), 2);
        h.press(Key::Delete, NONE);
        assert_eq!(h.app.view.len(), 2, "both selected ones went");
        let left: Vec<String> = h
            .app
            .view
            .iter()
            .map(|p| crate::library::file_name_lossy(p))
            .collect();
        assert_eq!(left, ["IMG_3.jpg", "IMG_4.jpg"]);
        assert_eq!(
            h.app.deletions.countdown(Instant::now()).map(|(n, _)| n),
            Some(2)
        );
        h.press(Key::Escape, NONE);
        assert_eq!(h.app.view.len(), 4);

        h.app.selection.clear();
        h.press(Key::Delete, NONE);
        assert_eq!(h.app.view.len(), 3, "the photo shown alone");
    }

    /// The details panel's Edit tab acts on the photo shown: its *Delete* row takes that photo
    /// alone while others are selected; `Del` still takes the selection (CER-92).
    #[test]
    fn the_edit_tabs_delete_row_takes_the_photo_shown() {
        use crate::ui::side_bar::Item;
        let mut h = Harness::new(4);
        h.app.marks.auto_advance = false;
        h.settle();
        h.press(Key::S, Modifiers::SHIFT);
        h.press(Key::S, Modifiers::SHIFT);
        assert_eq!(h.app.selected_shown().len(), 2);
        let names = |h: &Harness| -> Vec<String> {
            h.app
                .view
                .iter()
                .map(|p| crate::library::file_name_lossy(p))
                .collect()
        };
        assert_eq!(
            h.app.view.get(h.app.current),
            Some(&h.dir.join("IMG_3.jpg"))
        );
        let delete = h
            .app
            .edit_tab_content()
            .top
            .into_iter()
            .find_map(|item| match item {
                Item::Row(row) if row.label == crate::i18n::t().selection_delete => {
                    Some(row.action)
                }
                _ => None,
            })
            .expect("the Edit tab's Delete row");
        let ctx = h.ctx.clone();
        h.app.click(&ctx, delete);
        assert_eq!(names(&h), ["IMG_1.jpg", "IMG_2.jpg", "IMG_4.jpg"]);
        assert_eq!(h.app.selected_shown().len(), 2, "the selection stays");
        h.press(Key::Escape, NONE);
        assert_eq!(h.app.view.len(), 4);

        h.press(Key::Delete, NONE);
        assert_eq!(
            names(&h),
            ["IMG_3.jpg", "IMG_4.jpg"],
            "Del takes the selection"
        );
    }

    /// *Unpin all* inside the collection leaves no photo behind to act on: back to the photo
    /// and folder it was opened from, as `Alt+V` off does (CER-92, E4).
    #[test]
    fn unpinning_all_in_the_collection_goes_back() {
        let mut h = Harness::new(3);
        h.app.marks.auto_advance = false;
        h.settle();
        h.press(Key::ArrowRight, NONE);
        h.press(Key::V, NONE);
        h.press(Key::V, Modifiers::ALT);
        assert!(h.app.folder.collection);
        let ctx = h.ctx.clone();
        h.app.clear_pins(&ctx);
        assert!(!h.app.folder.collection, "the collection ended");
        assert_eq!(h.app.view.len(), 3);
        assert!(
            h.app
                .view
                .get(h.app.current)
                .is_some_and(|p| p.ends_with("IMG_2.jpg"))
        );
        assert!(h.app.pins.is_empty());
        let hint = h.app.notice.as_ref().map(|n| n.text.clone());
        assert_eq!(hint.as_deref(), Some(crate::i18n::t().pins_cleared));
    }

    /// When the folder the collection was opened from is gone, *Unpin all* leaves the
    /// collection empty rather than showing photos no longer pinned, and the error saying why
    /// stays (CER-92).
    #[test]
    fn unpinning_all_when_the_way_back_is_gone_empties_the_collection() {
        let mut h = Harness::new(3);
        h.app.marks.auto_advance = false;
        h.settle();
        h.press(Key::V, NONE);
        h.press(Key::V, Modifiers::ALT);
        assert!(h.app.folder.collection);
        h.app.folder.before_pins = Some(h.dir.join("gone").join("IMG_1.jpg"));
        let ctx = h.ctx.clone();
        h.app.clear_pins(&ctx);
        assert!(h.app.folder.collection, "still the collection");
        assert!(h.app.view.is_empty(), "no photo no longer pinned");
        assert!(h.app.pins.is_empty());
        assert!(
            h.app.notice.as_ref().is_some_and(|n| n.error),
            "the error stays"
        );
        h.settle();
        assert!(h.app.view.is_empty());
    }

    /// On the start screen `1`–`8` open the folders opened last – a gone one opens nothing,
    /// and the digits mark nothing there; the folder opened comes first in the list (CER-76).
    #[test]
    fn digits_on_the_start_screen_open_the_folders_opened_last() {
        let mut h = Harness::new(0);
        let gone = h.dir.join("gone");
        let other = h.dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::copy("tests/fixtures/tiny.jpg", other.join("IMG_7.jpg")).unwrap();
        h.app.folder.recent = vec![gone.clone(), other.clone()];
        h.app.folder.recent_there = Some(vec![false, true]);
        h.app.folder.recent_look = None;
        h.settle();
        h.press(Key::Num1, NONE);
        assert!(h.app.folder.all.is_empty(), "a gone folder opens nothing");
        h.press(Key::Num3, NONE);
        assert!(h.app.folder.all.is_empty(), "no third folder");
        h.press(Key::Num2, NONE);
        assert_eq!(h.app.folder.all.len(), 1);
        assert_eq!(h.app.folder.recent.first(), h.app.folder.dir.as_ref());
        assert_eq!(h.app.folder.recent.len(), 2);
        assert_eq!(
            h.app.folder.recent_folders()[1],
            (gone, false),
            "still greyed out"
        );
        assert_eq!(
            h.app.db.setting(crate::recent::SETTING),
            Some(crate::recent::format(&h.app.folder.recent))
        );
    }

    /// *Refresh order* is reachable from the keyboard: with new scores under a score-dependent
    /// order the filter mode's `End` and `←` reach it, and `Enter` refreshes the order (CER-92,
    /// E6).
    #[test]
    fn the_filter_mode_reaches_refresh_order() {
        use crate::view::SortKey;
        let mut h = Harness::new(3);
        let ctx = h.ctx.clone();
        h.app.change_options(&ctx, |o| o.sort = SortKey::Taken);
        // An hour apart: no series, which would order its photos by sharpness.
        const HOUR: i64 = 3_600_000;
        for (n, hours) in [(1, 3), (2, 1), (3, 2)] {
            h.app
                .board
                .put_taken(&h.dir.join(format!("IMG_{n}.jpg")), hours * HOUR);
        }
        h.settle();
        assert!(h.app.order_stale(), "new capture times arrived");
        let order = |h: &Harness| -> Vec<String> {
            h.app
                .view
                .iter()
                .map(|p| crate::library::file_name_lossy(p))
                .collect()
        };
        assert_eq!(order(&h), ["IMG_1.jpg", "IMG_2.jpg", "IMG_3.jpg"]);

        h.press(Key::F, Modifiers::COMMAND);
        assert!(h.app.filter_mode.is_on());
        h.press(Key::End, NONE);
        assert_eq!(h.app.filter_mode.cursor, Some(Slot::Sort));
        h.press(Key::ArrowLeft, NONE);
        assert_eq!(h.app.filter_mode.cursor, Some(Slot::Refresh));
        h.press(Key::Enter, NONE);
        assert!(!h.app.order_stale(), "the order is fresh");
        assert_eq!(order(&h), ["IMG_2.jpg", "IMG_3.jpg", "IMG_1.jpg"]);
        assert!(h.app.filter_mode.is_on(), "the mode stays");
        h.settle();
        assert_eq!(
            h.app.filter_mode.cursor,
            Some(Slot::Similar),
            "the box went, the frame steps back one"
        );
    }
}
