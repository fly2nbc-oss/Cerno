//! The gamepad in the app (CER-93): starting its reader once the first photo is there, the hint
//! the first time one is recognised, and which [`Command`] a button gives where. The buttons
//! themselves and the thread are in `crate::gamepad`.
//!
//! A button does what its key does, through the same commands: the photo's buttons rest wherever
//! the photo's keys do – while a card, a list, crop and straighten or a mode of the keys is open
//! or text is typed – and there it does nothing rather than something else.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Rect, vec2};

use crate::db::Db;
use crate::gamepad::{Act, Buttons, Event, Reader};
use crate::i18n;
use crate::loader::Lookup;
use crate::metadata::Rating;
use crate::theme::text;
use crate::ui::viewer;

use super::CernoApp;
use super::command::{Advance, Command, Source, ZoomKeys};
use super::filter_mode::Action;
use super::folders::Action as FolderAction;
use super::layer::Layer;
use super::notice::Notice;

/// The setting: a mark given with the gamepad moves on to the next photo (on by default).
const ADVANCE: &str = "gamepad_advance";
/// The hint about the first gamepad ever recognised was shown.
const TOLD: &str = "gamepad_told";

/// The reader starts this long after the first photo, behind ExifTool – or, on the start screen,
/// this long after Cerno did.
const START_AFTER: Duration = Duration::from_secs(2);
const START_WITHOUT_PHOTO: Duration = Duration::from_secs(5);

/// A press older than this is not carried out: the window stood still meanwhile (a folder
/// dialog), and nobody presses buttons for a photo to come.
const STALE: Duration = Duration::from_millis(500);

/// After the window got the focus back, presses count again this much later: the one that closed
/// what lay over it (a game bar) is not Cerno's.
const SETTLE: Duration = Duration::from_millis(300);

/// After stars or a rejection the next photo comes this much later: time to see the mark, and to
/// press again if it was the wrong one (the owner's decision G3 of 2026-12-29).
pub(super) const MOVE_ON_AFTER: Duration = Duration::from_millis(600);

/// The right stick pushed all the way moves the enlarged photo by this many widths of the photo
/// area a second.
const LOOK_SPEED: f32 = 0.9;

/// A card that opens by itself takes `A` only this much later: the press was meant for the photo.
const CARD_SETTLES: Duration = Duration::from_millis(500);

/// Hints, the countdown and the help's gamepad page grow while the gamepad is in use: their text
/// is this share of the window's height, at most `MAX_SCALE` times as large as at the desk.
const HINT_SHARE: f32 = 0.024;
const MAX_SCALE: f32 = 2.5;

/// Starts the thread; the tests have none ([`super::Parts`]).
pub(super) type Start = fn(&egui::Context) -> Option<Reader>;

pub(super) struct Gamepad {
    start: Start,
    /// The thread that reads it, once started.
    pub(super) reader: Option<Reader>,
    pub(super) started: bool,
    /// Those connected, by the reader's number.
    connected: BTreeSet<usize>,
    buttons: Buttons,
    /// Since when the window has the focus.
    focused: Option<Instant>,
    /// *Settings*: a mark moves on, like a key with Shift.
    pub(super) advance: bool,
    /// The first gamepad's hint: shown once, ever.
    told: bool,
    /// The photo to show at 100 % once it is known where to look ([`CernoApp::aim_gamepad_zoom`]).
    aim: Option<PathBuf>,
    /// The gamepad was used last, not the keyboard or the mouse.
    in_use: bool,
    /// How much larger hints are drawn now (1 at the desk).
    pub(super) scale: f32,
    /// The photo just marked, and when the next one comes ([`MOVE_ON_AFTER`]).
    pub(super) move_on: Option<(PathBuf, Instant)>,
    /// Where the right stick points, and on which gamepad.
    look: Option<(usize, [f32; 2])>,
    /// Since when a card is open.
    pub(super) card_since: Option<Instant>,
}

impl Gamepad {
    pub(super) fn restore(db: &Db, start: Start) -> Self {
        Self {
            start,
            reader: None,
            started: false,
            connected: BTreeSet::new(),
            buttons: Buttons::default(),
            focused: None,
            advance: db.setting(ADVANCE).as_deref() != Some("0"),
            told: db.setting(TOLD).is_some(),
            aim: None,
            in_use: false,
            scale: 1.0,
            move_on: None,
            look: None,
            card_since: None,
        }
    }

    pub(super) fn is_connected(&self) -> bool {
        !self.connected.is_empty()
    }

    #[cfg(test)]
    pub(super) fn next_repeat(&self) -> Option<Duration> {
        self.buttons.next_repeat(Instant::now())
    }

    /// What the buttons asked for since the last frame. Every event is taken, also one nothing
    /// will come of: a press under a card must not act once the card closes.
    fn take(&mut self, focused: bool, now: Instant) -> Vec<Act> {
        let mut acts = Vec::new();
        if let Some(reader) = &self.reader {
            reader.set_focused(focused);
        }
        if !focused {
            self.focused = None;
            self.look = None;
            self.move_on = None;
            self.buttons.clear();
        }
        let since = focused.then(|| *self.focused.get_or_insert(now));
        loop {
            match self.reader.as_ref().map(Reader::next) {
                None | Some(Ok(None)) => break,
                // The thread is gone (a panic in the driver's code): nothing is held any more.
                Some(Err(())) => {
                    self.reader = None;
                    self.connected.clear();
                    self.look = None;
                    self.buttons.clear();
                    break;
                }
                Some(Ok(Some(Event::Connected(pad)))) => {
                    self.connected.insert(pad);
                }
                Some(Ok(Some(Event::Disconnected(pad)))) => {
                    self.connected.remove(&pad);
                    self.buttons.forget(pad);
                    self.look = self.look.filter(|(of, _)| *of != pad);
                }
                Some(Ok(Some(Event::Look { pad, towards }))) => {
                    let moved = focused && towards != [0.0, 0.0];
                    self.look = moved.then_some((pad, towards));
                }
                Some(Ok(Some(Event::Button {
                    pad,
                    button,
                    pressed: false,
                    ..
                }))) => self.buttons.release(pad, button),
                Some(Ok(Some(Event::Button {
                    pad, button, at, ..
                }))) => {
                    let Some(since) = since else {
                        continue;
                    };
                    let act = self.buttons.press(pad, button, at);
                    let stale = now.saturating_duration_since(at) > STALE;
                    if !stale && at.saturating_duration_since(since) >= SETTLE {
                        acts.extend(act);
                    } else {
                        self.buttons.hush();
                    }
                }
            }
        }
        acts.extend(self.buttons.repeated(now));
        acts
    }
}

/// Where a button is pressed, as far as it matters to what it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// The photo, the grid, the scenes, compare, four-up, split view.
    Photos,
    /// The faces grid: like the arrow keys, the triggers and the stick browse; marks rest.
    Faces,
    /// The photo show: the triggers and the stick change the picture, `A` pauses, `B` ends it.
    Show,
    /// The help: the triggers and the stick turn its pages.
    Help,
    /// The gamepad's quick menu.
    Menu,
    /// A question, the marks not saved, the settings: `A` chooses, `B` goes back.
    Card,
    FilterMode,
    FolderMode,
    /// A card with a field, a list, crop and straighten, a text field, the start screen: nothing.
    Elsewhere,
}

/// The command for `act` over the photos or the faces grid; marks and `A` are not among them
/// (`gamepad_mark`, `gamepad_enter`).
fn command(place: Place, act: Act) -> Option<Command> {
    match (place, act) {
        (Place::Photos | Place::Faces, Act::Left) => Some(Command::Prev),
        (Place::Photos | Place::Faces, Act::Right) => Some(Command::Next),
        (Place::Faces, Act::Back) => Some(Command::FaceGrid),
        (Place::Photos, Act::Up) => Some(Command::Row { down: false }),
        (Place::Photos, Act::Down) => Some(Command::Row { down: true }),
        (Place::Photos, Act::Compare) => Some(Command::Compare),
        (Place::Photos, Act::Grid) => Some(Command::ToggleGrid),
        (Place::Photos, Act::Pin) => Some(Command::Pin(Advance::No)),
        (Place::Photos, Act::Undo) => Some(Command::Undo),
        (Place::Photos, Act::Back) => Some(Command::Escape),
        _ => None,
    }
}

impl CernoApp {
    /// Starts the reader when it is time, and shows the hint about the first gamepad ever once no
    /// other notice is up.
    pub(super) fn poll_gamepad(&mut self, ctx: &egui::Context) {
        if !self.gamepad.started {
            // A folder's first photo comes first, whatever it takes; without a folder there is
            // none to wait for.
            let due = match self.startup.first_photo {
                Some(shown) => START_AFTER.saturating_sub(shown.elapsed()),
                None if self.folder_open() => return,
                None => START_WITHOUT_PHOTO.saturating_sub(self.startup.started.elapsed()),
            };
            if due.is_zero() {
                self.gamepad.started = true;
                self.gamepad.reader = (self.gamepad.start)(ctx);
            } else {
                ctx.request_repaint_after(due);
            }
        }
        // Not under a card or the help, nor behind another window: it is said only once.
        if self.gamepad.is_connected()
            && !self.gamepad.told
            && self.notice.is_none()
            && !self.layer.is_open()
            && ctx.input(|i| i.focused)
        {
            self.gamepad.told = true;
            self.db.put_flag(TOLD, true);
            self.notice = Some(Notice::hint(i18n::t().pad_found));
        }
    }

    /// Carries out this frame's buttons, each where the one before left things.
    pub(super) fn handle_gamepad(
        &mut self,
        ctx: &egui::Context,
        window: Rect,
        frames: &[viewer::Frame],
    ) {
        let now = Instant::now();
        let focused = ctx.input(|i| i.focused);
        if self.layer.is_card() {
            self.gamepad.card_since.get_or_insert(now);
        } else {
            self.gamepad.card_since = None;
        }
        if ctx.input(|i| {
            i.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key { pressed: true, .. }
                        | egui::Event::PointerButton { pressed: true, .. }
                )
            })
        }) {
            self.gamepad.in_use = false;
            // The keyboard or the mouse took over: no photo changes on its own.
            self.gamepad.move_on = None;
        }
        let acts = self.gamepad.take(focused, now);
        self.gamepad.in_use |= !acts.is_empty();
        self.gamepad.scale = if self.gamepad.in_use && self.gamepad.is_connected() {
            (window.height() * HINT_SHARE / text::BODY).clamp(1.0, MAX_SCALE)
        } else {
            1.0
        };
        for act in acts {
            self.guarded(ctx, "gamepad button", |app| {
                app.gamepad_act(ctx, act, frames);
            });
        }
        self.gamepad_look(ctx, frames);
        self.gamepad_move_on(ctx, now, frames);
        // Only while a direction is held.
        if let Some(wait) = self.gamepad.buttons.next_repeat(now) {
            ctx.request_repaint_after(wait);
        }
    }

    fn gamepad_act(&mut self, ctx: &egui::Context, act: Act, frames: &[viewer::Frame]) {
        let place = self.gamepad_place(ctx);
        let now = Instant::now();
        // Whatever is pressed after a mark says where to go itself.
        self.gamepad.move_on = None;
        match (place, act) {
            (Place::Menu, _) => self.pad_menu_act(ctx, act, Source::Gamepad, frames),
            (Place::Photos, Act::Menu) => self.layer = Layer::PadMenu(0),
            (Place::Photos, Act::Enter) => self.gamepad_enter(ctx, frames),
            (Place::Photos, Act::Stars(_) | Act::Reject) => self.gamepad_mark(ctx, act, frames),
            (Place::Card, _) => self.gamepad_card_act(ctx, act, now),
            (Place::Show, Act::Left | Act::Right) => self.skip_show(ctx, act == Act::Right),
            (Place::Show, Act::Enter) => self.pause_show(),
            (Place::Show, Act::Back) => self.end_show(ctx),
            (Place::Help, _) => {
                if let Layer::Help(page) = self.layer {
                    match act {
                        Act::Left => self.layer = Layer::Help(page.prev()),
                        Act::Right => self.layer = Layer::Help(page.next()),
                        Act::Back => self.layer = Layer::None,
                        _ => {}
                    }
                }
            }
            (Place::FilterMode, Act::Back) => self.handle_filter_keys(ctx, &[Action::Escape]),
            (Place::FolderMode, Act::Back) => {
                self.handle_folder_keys(ctx, &[FolderAction::Escape]);
            }
            _ => {
                if let Some(command) = command(place, act) {
                    self.run(ctx, command, Source::Gamepad, frames);
                }
            }
        }
    }

    /// `A`: further in – from the grid or the scenes to the photo, on the photo to 100 %.
    fn gamepad_enter(&mut self, ctx: &egui::Context, frames: &[viewer::Frame]) {
        if self.viewer.grid {
            self.set_grid(false);
        } else {
            let zoom = Command::Zoom(ZoomKeys {
                toggle: true,
                ..ZoomKeys::default()
            });
            self.run(ctx, zoom, Source::Gamepad, frames);
        }
    }

    /// Stars and rejecting: the same button again takes the mark away; a mark given brings the
    /// next photo a moment later ([`MOVE_ON_AFTER`]).
    fn gamepad_mark(&mut self, ctx: &egui::Context, act: Act, frames: &[viewer::Frame]) {
        let Some(path) = self.view.get(self.current).cloned() else {
            return;
        };
        let wanted = match act {
            Act::Stars(n) => Rating::Stars(n),
            _ => Rating::Rejected,
        };
        let rating = if self.rating_of_current() == wanted {
            Rating::Unrated
        } else {
            wanted
        };
        let command = Command::SetRating(rating, Advance::No);
        self.run(ctx, command, Source::Gamepad, frames);
        // Refused (a file being moved, no ExifTool): the reason is on the photo, so it stays.
        if self.gamepad.advance && rating == wanted && self.rating_of_current() == wanted {
            self.gamepad.move_on = Some((path, Instant::now() + MOVE_ON_AFTER));
        }
    }

    fn rating_of_current(&self) -> Rating {
        let image = match self.loader.get(self.current) {
            Lookup::Ready(image) => Some(image),
            _ => None,
        };
        self.view
            .get(self.current)
            .map(|path| self.rating_of(path, image.as_deref()))
            .unwrap_or_default()
    }

    /// The next photo, once the mark was up long enough – unless another photo is shown by now or
    /// something opened over it.
    fn gamepad_move_on(&mut self, ctx: &egui::Context, now: Instant, frames: &[viewer::Frame]) {
        let Some((path, due)) = &self.gamepad.move_on else {
            return;
        };
        if self.view.get(self.current) != Some(path) || self.gamepad_place(ctx) != Place::Photos {
            self.gamepad.move_on = None;
        } else if now < *due {
            ctx.request_repaint_after(due.saturating_duration_since(now));
        } else {
            self.gamepad.move_on = None;
            self.run(ctx, Command::Next, Source::Gamepad, frames);
        }
    }

    /// The right stick moves the part of an enlarged photo that is seen.
    fn gamepad_look(&mut self, ctx: &egui::Context, frames: &[viewer::Frame]) {
        let Some((_, [x, y])) = self.gamepad.look else {
            return;
        };
        if self.viewer.grid
            || !self.viewer.zoom.is_zoomed()
            || self.gamepad_place(ctx) != Place::Photos
        {
            return;
        }
        let Some(frame) = frames.last() else {
            return;
        };
        self.gamepad.in_use = true;
        // Looking right moves the photo left; a slow frame doesn't jump.
        let step = LOOK_SPEED * frame.area.width() * ctx.input(|i| i.stable_dt).min(0.05);
        self.viewer.zoom.pan(frame, vec2(-x, y) * step);
        ctx.request_repaint();
    }

    /// A button over a question, the marks not saved or the settings: `A` is the card's `Enter`,
    /// `B` its `Esc`. What can't be brought back only the mouse or the keyboard confirm.
    fn gamepad_card_act(&mut self, ctx: &egui::Context, act: Act, now: Instant) {
        let settled = self
            .gamepad
            .card_since
            .is_some_and(|since| now.saturating_duration_since(since) >= CARD_SETTLES);
        let key = if act == Act::Back {
            egui::Key::Escape
        } else if act == Act::Enter && settled && !self.asks_for_danger() {
            egui::Key::Enter
        } else {
            return;
        };
        // The card reads its keys when it is drawn, later in this frame.
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
    }

    /// Who has the keys now – in the order `handle_keys` asks.
    fn gamepad_place(&self, ctx: &egui::Context) -> Place {
        if ctx.egui_wants_keyboard_input() || egui::Popup::is_any_open(ctx) {
            return Place::Elsewhere;
        }
        match self.layer {
            Layer::None => {}
            Layer::Help(_) => return Place::Help,
            Layer::PadMenu(_) => return Place::Menu,
            Layer::Show(_) if self.show_runs() => return Place::Show,
            Layer::Confirm { .. } | Layer::Unsaved { .. } | Layer::Settings(_) | Layer::Show(_) => {
                return Place::Card;
            }
            _ => return Place::Elsewhere,
        }
        if !self.folder_open() || self.edits.session.is_some() {
            Place::Elsewhere
        } else if self.viewer.faces.grid_open {
            Place::Faces
        } else if self.filter_mode.is_on() {
            Place::FilterMode
        } else if self.folder_tab.is_on() && self.folders_shown() {
            Place::FolderMode
        } else {
            Place::Photos
        }
    }

    /// 100 % from the gamepad, or the whole photo again. A gamepad has no pointer to zoom at, as
    /// `Z` does: the photo's face or sharpest spot is looked at, as in the split view.
    pub(super) fn gamepad_zoom(&mut self, ctx: &egui::Context) {
        if self.current_video().is_some() {
            self.notice = Some(Notice::hint(i18n::t().video_no_zoom));
        } else if self.viewer.zoom.is_zoomed() {
            self.viewer.zoom.fit();
        } else {
            self.gamepad.aim = self.view.get(self.current).cloned();
            ctx.request_repaint();
        }
    }

    /// Zooms where [`Self::gamepad_zoom`] asked once the photo is decoded and its faces are
    /// looked up; another photo, the grid or a zoom made meanwhile ends the wish.
    pub(super) fn aim_gamepad_zoom(&mut self, ctx: &egui::Context, frames: &[viewer::Frame]) {
        if self.gamepad.aim.is_none() {
            return;
        }
        if self.gamepad.aim.as_ref() != self.view.get(self.current)
            || self.viewer.grid
            || self.viewer.zoom.is_zoomed()
            || self.edits.session.is_some()
        {
            self.gamepad.aim = None;
            return;
        }
        let (Some(frame), Lookup::Ready(image)) = (frames.last(), self.loader.get(self.current))
        else {
            return;
        };
        let Some(eyes) = self.split_eyes(ctx) else {
            return;
        };
        let [x, y] = eyes.or(image.focus).unwrap_or([0.5, 0.5]);
        self.viewer.zoom.toggle(frame, None);
        self.viewer.zoom.centre_on(frame, vec2(x, y));
        self.gamepad.aim = None;
    }

    /// *Settings*: whether a mark given with the gamepad moves on.
    pub(super) fn toggle_gamepad_advance(&mut self) {
        self.gamepad.advance = !self.gamepad.advance;
        self.db.put_flag(ADVANCE, self.gamepad.advance);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_is_its_keys_command() {
        for (act, wanted) in [
            (Act::Left, Command::Prev),
            (Act::Right, Command::Next),
            (Act::Up, Command::Row { down: false }),
            (Act::Down, Command::Row { down: true }),
            (Act::Compare, Command::Compare),
            (Act::Grid, Command::ToggleGrid),
            (Act::Pin, Command::Pin(Advance::No)),
            (Act::Undo, Command::Undo),
            (Act::Back, Command::Escape),
        ] {
            assert_eq!(command(Place::Photos, act), Some(wanted));
        }
    }

    /// Where the photo's keys rest, so do its buttons.
    #[test]
    fn marks_belong_to_the_photos() {
        for act in [
            Act::Stars(5),
            Act::Reject,
            Act::Pin,
            Act::Menu,
            Act::Enter,
            Act::Grid,
            Act::Undo,
            Act::Compare,
            Act::Up,
        ] {
            for place in [
                Place::Faces,
                Place::Help,
                Place::Menu,
                Place::Card,
                Place::FilterMode,
                Place::FolderMode,
                Place::Elsewhere,
            ] {
                assert_eq!(command(place, act), None, "{place:?} {act:?}");
            }
        }
        assert_eq!(command(Place::Faces, Act::Right), Some(Command::Next));
        assert_eq!(command(Place::Elsewhere, Act::Back), None);
    }
}
