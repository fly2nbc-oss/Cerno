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

use eframe::egui::{self, vec2};

use crate::db::Db;
use crate::gamepad::{Act, Buttons, Event, Reader};
use crate::i18n;
use crate::loader::Lookup;
use crate::metadata::Rating;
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
        }
    }

    pub(super) fn is_connected(&self) -> bool {
        !self.connected.is_empty()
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
                    self.buttons.clear();
                    break;
                }
                Some(Ok(Some(Event::Connected(pad)))) => {
                    self.connected.insert(pad);
                }
                Some(Ok(Some(Event::Disconnected(pad)))) => {
                    self.connected.remove(&pad);
                    self.buttons.forget(pad);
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
    /// The faces grid: like the arrow keys, the D-pad browses; marks rest.
    Faces,
    /// The help: the D-pad turns its pages.
    Help,
    FilterMode,
    FolderMode,
    /// A card, a list, crop and straighten, a text field, the start screen: nothing.
    Elsewhere,
}

/// The command for `act` over the photos or the faces grid.
fn command(place: Place, act: Act, advance: Advance) -> Option<Command> {
    match (place, act) {
        (Place::Photos | Place::Faces, Act::Left) => Some(Command::Prev),
        (Place::Photos | Place::Faces, Act::Right) => Some(Command::Next),
        (Place::Faces, Act::Back) => Some(Command::FaceGrid),
        (Place::Photos, act) => Some(match act {
            Act::Left => Command::Prev,
            Act::Right => Command::Next,
            Act::Up => Command::Row { down: false },
            Act::Down => Command::Row { down: true },
            Act::Stars(n) => Command::SetRating(Rating::Stars(n), advance),
            // Like `Shift+X` and `X`: moving on it always rejects, staying it toggles.
            Act::Reject if advance == Advance::Yes => {
                Command::SetRating(Rating::Rejected, Advance::Yes)
            }
            Act::Reject => Command::ToggleReject(advance),
            Act::Zoom => Command::Zoom(ZoomKeys {
                toggle: true,
                ..ZoomKeys::default()
            }),
            Act::Compare => Command::Compare,
            Act::Undo => Command::Undo,
            Act::Back => Command::Escape,
            Act::Delete => Command::DeleteCurrent,
        }),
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
    pub(super) fn handle_gamepad(&mut self, ctx: &egui::Context, frames: &[viewer::Frame]) {
        let now = Instant::now();
        let focused = ctx.input(|i| i.focused);
        for act in self.gamepad.take(focused, now) {
            self.guarded(ctx, "gamepad button", |app| {
                app.gamepad_act(ctx, act, frames);
            });
        }
        // Only while a direction is held.
        if let Some(wait) = self.gamepad.buttons.next_repeat(now) {
            ctx.request_repaint_after(wait);
        }
    }

    fn gamepad_act(&mut self, ctx: &egui::Context, act: Act, frames: &[viewer::Frame]) {
        let place = self.gamepad_place(ctx);
        match (place, act) {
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
                let advance = if self.gamepad.advance {
                    Advance::Yes
                } else {
                    Advance::No
                };
                if let Some(command) = command(place, act, advance) {
                    self.run(ctx, command, Source::Gamepad, frames);
                }
            }
        }
    }

    /// Who has the keys now – in the order `handle_keys` asks.
    fn gamepad_place(&self, ctx: &egui::Context) -> Place {
        if ctx.egui_wants_keyboard_input() || egui::Popup::is_any_open(ctx) {
            return Place::Elsewhere;
        }
        match self.layer {
            Layer::None => {}
            Layer::Help(_) => return Place::Help,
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
        let photos = |act, advance| command(Place::Photos, act, advance);
        for (act, wanted) in [
            (Act::Left, Command::Prev),
            (Act::Right, Command::Next),
            (Act::Up, Command::Row { down: false }),
            (Act::Down, Command::Row { down: true }),
            (Act::Compare, Command::Compare),
            (Act::Undo, Command::Undo),
            (Act::Back, Command::Escape),
            (Act::Delete, Command::DeleteCurrent),
        ] {
            assert_eq!(photos(act, Advance::Yes), Some(wanted));
        }
        assert_eq!(
            photos(Act::Stars(3), Advance::Yes),
            Some(Command::SetRating(Rating::Stars(3), Advance::Yes))
        );
        assert_eq!(
            photos(Act::Reject, Advance::Yes),
            Some(Command::SetRating(Rating::Rejected, Advance::Yes))
        );
        assert_eq!(
            photos(Act::Reject, Advance::No),
            Some(Command::ToggleReject(Advance::No))
        );
    }

    /// Where the photo's keys rest, so do its buttons.
    #[test]
    fn marks_and_deleting_belong_to_the_photos() {
        for act in [
            Act::Stars(5),
            Act::Reject,
            Act::Delete,
            Act::Undo,
            Act::Zoom,
            Act::Compare,
            Act::Up,
        ] {
            for place in [
                Place::Faces,
                Place::Help,
                Place::FilterMode,
                Place::FolderMode,
                Place::Elsewhere,
            ] {
                assert_eq!(command(place, act, Advance::Yes), None, "{place:?} {act:?}");
            }
        }
        assert_eq!(
            command(Place::Faces, Act::Right, Advance::Yes),
            Some(Command::Next)
        );
        assert_eq!(command(Place::Elsewhere, Act::Back, Advance::Yes), None);
    }
}
