//! The keyboard. `read_keys` turns one frame's input into a `KeyInput` (pure, tested);
//! `handle_keys` decides who gets the keys (cards, menus, help, an edit session) and carries
//! them out.

use eframe::egui::{self, Key};

use crate::i18n;
use crate::metadata::{Label, Rating};
use crate::ui::folders::Tab;
use crate::ui::icons::Panel;
use crate::ui::info_bar::View;
use crate::ui::settings::Section;
use crate::ui::viewer;

use super::CernoApp;
use super::command::{Advance, Command, Source, ZoomKeys};
use super::filter_mode::Action;
use super::folders::Action as FolderAction;
use super::layer::Layer;
use super::notice::Notice;
use crate::ui::filter_bar::Step;
use crate::view::FilterKind;

/// `0` clears the stars, `1`–`5` set them.
const STAR_KEYS: [(Key, Rating); 6] = [
    (Key::Num0, Rating::Unrated),
    (Key::Num1, Rating::Stars(1)),
    (Key::Num2, Rating::Stars(2)),
    (Key::Num3, Rating::Stars(3)),
    (Key::Num4, Rating::Stars(4)),
    (Key::Num5, Rating::Stars(5)),
];

/// `6`–`9` set the colour label. Purple has no digit; it lives in the menu bar.
const LABEL_KEYS: [(Key, Label); 4] = [
    (Key::Num6, Label::Red),
    (Key::Num7, Label::Yellow),
    (Key::Num8, Label::Green),
    (Key::Num9, Label::Blue),
];

/// `1`–`8` on the start screen: the folders opened last (`recent::MAX`).
const RECENT_KEYS: [(Key, usize); crate::recent::MAX] = [
    (Key::Num1, 0),
    (Key::Num2, 1),
    (Key::Num3, 2),
    (Key::Num4, 3),
    (Key::Num5, 4),
    (Key::Num6, 5),
    (Key::Num7, 6),
    (Key::Num8, 7),
];

/// What the keys of one frame ask for.
#[cfg_attr(test, derive(Debug, Default, PartialEq))]
struct KeyInput {
    next: bool,
    prev: bool,
    /// Page Down / Page Up: one photo on, in the grid one screen.
    page_down: bool,
    page_up: bool,
    /// `↓`/`↑`: a row in the grid and the four-up view.
    down: bool,
    up: bool,
    first: bool,
    last: bool,
    rating: Option<Rating>,
    /// `Shift+0…5`: rate and move on.
    rate_and_next: Option<Rating>,
    /// `X` (toggles), `Shift+X` rejects and moves on.
    reject: bool,
    reject_and_next: bool,
    /// `V` marks in Cerno alone (toggles), `Shift+V` marks and moves on.
    pin: bool,
    pin_and_next: bool,
    /// `Alt+V`: the pinned photos of every folder, or back (CER-81).
    open_pins: bool,
    show: bool,
    /// `Ctrl+Shift+V`: unpin all – asks first. (`Ctrl+V` alone never arrives: egui-winit makes
    /// it a paste.)
    clear_pins: bool,
    /// `S` selects the current photo or lets it go, `Shift+S` selects and moves on, `Ctrl+A`
    /// selects every photo shown (CER-89).
    select: bool,
    select_and_next: bool,
    select_all: bool,
    label: Option<Label>,
    /// `Shift+6…9`: set the colour and move on.
    label_and_next: Option<Label>,
    delete: bool,
    compare: bool,
    /// `Shift+C`: the four-up view.
    quad: bool,
    /// `Alt+C`: the split view, whole and 100 % – the compare family on `C` (`C` two photos,
    /// `Shift+C` four).
    split: bool,
    keep_left: bool,
    keep_right: bool,
    /// `Shift+A` / `Shift+D`: keep, and the next photo comes in on the right.
    keep_left_and_next: bool,
    keep_right_and_next: bool,
    /// `Enter`: in the grid, open the photo; on the description tab, the keyword field.
    play: bool,
    /// Plain `Space` (with repeats; on a video only a fresh press plays or pauses).
    space: bool,
    /// The video keys (fresh presses): `Space`, `Alt+←`/`Alt+→`, `,`/`.`, `↑`/`↓`.
    video: super::video::VideoKeys,
    /// `F8`: every face over the photo. (The details panel's tabs are `Ctrl+Tab`, taken in
    /// `raw_input_hook`.)
    face_grid: bool,
    /// `E`: edit the photo in the remembered program (or choose one).
    edit_elsewhere: bool,
    /// `O`: the next check overlay (sharp edges, clipping, off).
    overlay: bool,
    /// `M`: only photos like this one, or all again.
    similar: bool,
    toggle_fullscreen: bool,
    escape: bool,
    /// `F` or `Alt+3`: the filter bar.
    toggle_toolbar: bool,
    /// `Shift+F`: the whole filter aside – every photo – or back.
    filter_aside: bool,
    /// `F4` or `Alt+4`: the filmstrip (on `F9` until CER-88).
    toggle_filmstrip: bool,
    /// `F9`: the left bar's folder tab (CER-88).
    toggle_folders: bool,
    /// `Ctrl+F9`: the folder mode.
    folder_mode: bool,
    /// `F5`: the single photo, from the grid, the scene view or the faces grid.
    show_photo: bool,
    /// `F6`: the grid, or back to the photo.
    toggle_grid: bool,
    /// `F7`: the scene view, or back to the photo.
    toggle_scenes: bool,
    help: bool,
    /// `I`: the settings' *About Cerno* (version, licence, reporting a problem).
    about: bool,
    language: bool,
    /// `Ctrl+,`: the settings, or away again.
    settings: bool,
    /// `F10` or `Alt+1`: the left bar's menu tab.
    toggle_side_bar: bool,
    /// `Alt+2`: the details panel (`Tab` is taken in `raw_input_hook`).
    toggle_details: bool,
    /// `Alt+0`: every bar (like `Shift+Tab`).
    all_panels: bool,
    /// `Ctrl+F`: the filter mode.
    filter_mode: bool,
    toggle_zoom: bool,
    /// `+`/`−`, with or without Ctrl.
    zoom_in: bool,
    zoom_out: bool,
    /// `Ctrl+0`: the whole photo.
    zoom_fit: bool,
    /// `Ctrl+1`: 100 %.
    zoom_actual: bool,
    open: bool,
    /// `Ctrl+U`: subfolders on or off.
    subfolders: bool,
    crop: bool,
    rotate_cw: bool,
    rotate_ccw: bool,
    /// `Ctrl+Z`: the kept original comes back.
    undo: bool,
    /// `F2`: rename this photo; `Shift+F2` every photo shown.
    rename: bool,
    rename_all: bool,
}

/// A digit key, found by its place on the keyboard: the typed character depends on the layout
/// – with Shift (`!`, `"`, `§`, `=` …) and on AZERTY even without (`&`, `é`, `"`, `'`, `-` …).
/// Without a physical key (headless tests) the logical one counts. `shift`: only with Shift
/// alone, otherwise only without any modifier. Key repeats don't count.
fn digit_key<T: Copy>(events: &[egui::Event], keys: &[(Key, T)], shift: bool) -> Option<T> {
    events.iter().find_map(|event| match event {
        egui::Event::Key {
            key,
            physical_key,
            pressed: true,
            repeat: false,
            modifiers,
        } if (shift && modifiers.shift_only()) || (!shift && modifiers.is_none()) => {
            let place = physical_key.unwrap_or(*key);
            keys.iter()
                .find(|(k, _)| *k == place)
                .map(|(_, value)| *value)
        }
        _ => None,
    })
}

/// `Shift+0…5`: rate and move on.
fn shifted_digit(events: &[egui::Event]) -> Option<Rating> {
    digit_key(events, &STAR_KEYS, true)
}

fn shifted_label(events: &[egui::Event]) -> Option<Label> {
    digit_key(events, &LABEL_KEYS, true)
}

/// `Ctrl` and a digit, by the digit's place on the keyboard (see [`digit_key`]).
fn ctrl_digit(events: &[egui::Event], digit: Key) -> bool {
    events.iter().any(|event| {
        matches!(event, egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers }
            if modifiers.command_only() && physical_key.unwrap_or(*key) == digit)
    })
}

/// `Alt` alone and a digit, by the digit's place on the keyboard (see [`digit_key`]). Not with
/// `Ctrl` too: `AltGr` is `Ctrl+Alt` on German and French layouts and types `}`, `@` … there.
fn alt_digit(events: &[egui::Event], digit: Key) -> bool {
    events.iter().any(|event| {
        matches!(event, egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers }
            if *modifiers == egui::Modifiers::ALT && physical_key.unwrap_or(*key) == digit)
    })
}

/// `Ctrl+Plus`, `Ctrl+Minus` and `Ctrl+0` zoom the photo: egui would otherwise take them
/// (and the key events) for the size of the whole interface.
pub(super) fn keep_zoom_keys(ctx: &egui::Context) {
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
}

/// `key` pressed now without modifiers – not a repeat of a held key.
fn fresh(events: &[egui::Event], key: Key) -> bool {
    fresh_with(events, key, egui::Modifiers::NONE)
}

/// `key` pressed now with exactly `modifiers` – not a repeat of a held key.
fn fresh_with(events: &[egui::Event], key: Key, with: egui::Modifiers) -> bool {
    fresh_if(events, key, |modifiers| modifiers == with)
}

/// `key` pressed now with modifiers `with` accepts – not a repeat of a held key.
fn fresh_if(events: &[egui::Event], key: Key, with: impl Fn(egui::Modifiers) -> bool) -> bool {
    events.iter().any(|event| {
        matches!(event, egui::Event::Key { key: k, pressed: true, repeat: false, modifiers, .. }
            if *k == key && with(*modifiers))
    })
}

/// −1, 0 or +1 from a pair of keys.
fn axis(minus: bool, plus: bool) -> i8 {
    i8::from(plus) - i8::from(minus)
}

/// One frame's keys. Digits count by their place on the keyboard (see [`digit_key`]).
fn read_keys(i: &egui::InputState) -> KeyInput {
    let plain = i.modifiers.is_none();
    let rate_and_next = shifted_digit(&i.events);
    let rating = digit_key(&i.events, &STAR_KEYS, false);
    let label = digit_key(&i.events, &LABEL_KEYS, false);
    KeyInput {
        // Without Ctrl: Ctrl+Left/Right turn the photo instead. Plain Space is read on its own
        // (`space`): on a video it plays and pauses; Shift+Space always moves on.
        // Alt+Left/Right jump in a video.
        next: !i.modifiers.command
            && !i.modifiers.alt
            && (i.key_pressed(Key::ArrowRight)
                || (i.modifiers.shift_only() && i.key_pressed(Key::Space))),
        prev: !i.modifiers.command
            && !i.modifiers.alt
            && [Key::ArrowLeft, Key::Backspace]
                .iter()
                .any(|k| i.key_pressed(*k)),
        page_down: !i.modifiers.command && i.key_pressed(Key::PageDown),
        page_up: !i.modifiers.command && i.key_pressed(Key::PageUp),
        down: !i.modifiers.command && i.key_pressed(Key::ArrowDown),
        up: !i.modifiers.command && i.key_pressed(Key::ArrowUp),
        first: i.key_pressed(Key::Home),
        last: i.key_pressed(Key::End),
        rating,
        rate_and_next,
        // What marks, deletes or chooses counts a fresh press only: a key held a moment too
        // long would go on with the photos moving up behind it (CER-92).
        reject: fresh(&i.events, Key::X),
        reject_and_next: fresh_with(&i.events, Key::X, egui::Modifiers::SHIFT),
        pin: fresh(&i.events, Key::V),
        pin_and_next: fresh_with(&i.events, Key::V, egui::Modifiers::SHIFT),
        // `Alt` alone, like `Alt+C`: `AltGr` is `Ctrl+Alt`.
        open_pins: i.modifiers == egui::Modifiers::ALT && i.key_pressed(Key::V),
        show: fresh(&i.events, Key::T),
        clear_pins: fresh_if(&i.events, Key::V, |m| m.command && m.shift && !m.alt),
        select: fresh(&i.events, Key::S),
        select_and_next: fresh_with(&i.events, Key::S, egui::Modifiers::SHIFT),
        select_all: i.modifiers.command_only() && i.key_pressed(Key::A),
        label,
        label_and_next: shifted_label(&i.events),
        delete: fresh(&i.events, Key::Delete),
        compare: plain && i.key_pressed(Key::C),
        quad: i.modifiers.shift_only() && i.key_pressed(Key::C),
        // `Alt` alone: `AltGr` is `Ctrl+Alt`. A letter counts by its meaning, like `C` and
        // `Shift+C` – the C key has the same place on QWERTY, QWERTZ and AZERTY.
        split: i.modifiers == egui::Modifiers::ALT && i.key_pressed(Key::C),
        keep_left: fresh(&i.events, Key::A),
        keep_right: fresh(&i.events, Key::D),
        keep_left_and_next: fresh_with(&i.events, Key::A, egui::Modifiers::SHIFT),
        keep_right_and_next: fresh_with(&i.events, Key::D, egui::Modifiers::SHIFT),
        play: plain && i.key_pressed(Key::Enter),
        space: plain && i.key_pressed(Key::Space),
        video: super::video::VideoKeys {
            toggle: fresh(&i.events, Key::Space),
            jump: axis(
                fresh_with(&i.events, Key::ArrowLeft, egui::Modifiers::ALT),
                fresh_with(&i.events, Key::ArrowRight, egui::Modifiers::ALT),
            ),
            step: axis(fresh(&i.events, Key::Comma), fresh(&i.events, Key::Period)),
            volume: axis(
                plain && i.key_pressed(Key::ArrowDown),
                plain && i.key_pressed(Key::ArrowUp),
            ),
        },
        face_grid: plain && i.key_pressed(Key::F8),
        edit_elsewhere: plain && i.key_pressed(Key::E),
        // Ctrl+O opens a folder.
        overlay: plain && i.key_pressed(Key::O),
        similar: plain && i.key_pressed(Key::M),
        // F11 full screen; F (`toggle_toolbar`) is the filter bar.
        toggle_fullscreen: i.key_pressed(Key::F11),
        escape: i.key_pressed(Key::Escape),
        toggle_toolbar: (plain && i.key_pressed(Key::F)) || alt_digit(&i.events, Key::Num3),
        filter_aside: i.modifiers.shift_only() && i.key_pressed(Key::F),
        // Not with `Alt`: `Alt+F4` closes the window.
        toggle_filmstrip: (!i.modifiers.alt && !i.modifiers.command && i.key_pressed(Key::F4))
            || alt_digit(&i.events, Key::Num4),
        toggle_folders: !i.modifiers.alt && !i.modifiers.command && i.key_pressed(Key::F9),
        folder_mode: i.modifiers.command_only() && i.key_pressed(Key::F9),
        // The views in the order of the info bar's switcher: photo, grid, scenes, faces (`F8`,
        // with `face_grid`). Without modifiers, like every view key.
        show_photo: plain && i.key_pressed(Key::F5),
        toggle_grid: plain && i.key_pressed(Key::F6),
        toggle_scenes: plain && i.key_pressed(Key::F7),
        help: i.key_pressed(Key::F1) || (plain && i.key_pressed(Key::H)),
        about: plain && i.key_pressed(Key::I),
        language: i.modifiers.command && i.key_pressed(Key::L),
        settings: fresh_if(&i.events, Key::Comma, |m| m.command_only()),
        toggle_side_bar: i.key_pressed(Key::F10) || alt_digit(&i.events, Key::Num1),
        toggle_details: alt_digit(&i.events, Key::Num2),
        all_panels: alt_digit(&i.events, Key::Num0),
        filter_mode: i.modifiers.command_only() && i.key_pressed(Key::F),
        toggle_zoom: plain && i.key_pressed(Key::Z),
        // German layouts type "=" for Shift+0, which is "rate 0 and next" here.
        zoom_in: !i.modifiers.alt
            && rate_and_next.is_none()
            && (i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals)),
        // AZERTY types "-" on the 6 key, which is the red label here.
        zoom_out: !i.modifiers.alt && label.is_none() && i.key_pressed(Key::Minus),
        zoom_fit: ctrl_digit(&i.events, Key::Num0),
        zoom_actual: ctrl_digit(&i.events, Key::Num1),
        open: i.modifiers.command && i.key_pressed(Key::O),
        subfolders: i.modifiers.command_only() && i.key_pressed(Key::U),
        crop: plain && i.key_pressed(Key::R),
        rotate_cw: i.modifiers.command && !i.modifiers.shift && i.key_pressed(Key::ArrowRight),
        rotate_ccw: i.modifiers.command && !i.modifiers.shift && i.key_pressed(Key::ArrowLeft),
        undo: i.modifiers.command && !i.modifiers.shift && i.key_pressed(Key::Z),
        rename: plain && i.key_pressed(Key::F2),
        rename_all: i.modifiers.shift_only() && i.key_pressed(Key::F2),
    }
}

/// The keys of one frame in the filter mode (`Ctrl+F`), in this order: the frame moves, `Space`
/// or `Enter` act on its box, the marking keys tick their box, Backspace shows all, `Esc` (after a
/// deletion counting down) or `Ctrl+F` end the mode. Arrows repeat while held; the rest counts fresh presses only. Digits
/// count by their place on the keyboard, as when marking.
pub(super) fn read_filter_keys(i: &egui::InputState) -> Vec<Action> {
    let plain = i.modifiers.is_none();
    let mut out = Vec::new();
    for (key, step) in [
        (Key::ArrowLeft, Step::Prev),
        (Key::ArrowRight, Step::Next),
        (Key::Home, Step::First),
        (Key::End, Step::Last),
    ] {
        if plain && i.key_pressed(key) {
            out.push(Action::Move(step));
        }
    }
    if fresh(&i.events, Key::Space) || fresh(&i.events, Key::Enter) {
        out.push(Action::Activate);
    }
    if let Some(rating) = digit_key(&i.events, &STAR_KEYS, false) {
        out.push(Action::Tick(match rating {
            Rating::Stars(n) => FilterKind::Stars(n),
            Rating::Unrated | Rating::Rejected => FilterKind::Unrated,
        }));
    }
    if let Some(label) = digit_key(&i.events, &LABEL_KEYS, false) {
        out.push(Action::Tick(FilterKind::Colour(label)));
    }
    if fresh(&i.events, Key::X) {
        out.push(Action::Tick(FilterKind::Rejected));
    }
    if fresh(&i.events, Key::V) {
        out.push(Action::Tick(FilterKind::Pinned));
    }
    if fresh(&i.events, Key::S) {
        out.push(Action::TickSelection);
    }
    // Backspace, not `Del`: `Del` means deleting everywhere else.
    if fresh(&i.events, Key::Backspace) {
        out.push(Action::ShowAll);
    }
    if i.key_pressed(Key::Escape) {
        out.push(Action::Escape);
    }
    if i.modifiers.command_only() && i.key_pressed(Key::F) {
        out.push(Action::End);
    }
    out
}

/// The keys of one frame in the folder mode (`Ctrl+F9`, CER-88): the frame moves (arrows repeat
/// while held), `→`/`←` unfold and fold, `Enter` opens, `Alt+↑` opens the parent folder, `Esc`
/// or `Ctrl+F9` end the mode, `F9` ends it and hides the tab.
pub(super) fn read_folder_keys(i: &egui::InputState) -> Vec<FolderAction> {
    let plain = i.modifiers.is_none();
    let mut out = Vec::new();
    for (key, action) in [
        (Key::ArrowUp, FolderAction::Up),
        (Key::ArrowDown, FolderAction::Down),
        (Key::Home, FolderAction::First),
        (Key::End, FolderAction::Last),
        (Key::ArrowRight, FolderAction::Unfold),
        (Key::ArrowLeft, FolderAction::Fold),
    ] {
        if plain && i.key_pressed(key) {
            out.push(action);
        }
    }
    if fresh(&i.events, Key::Enter) {
        out.push(FolderAction::Open);
    }
    if i.modifiers == egui::Modifiers::ALT && i.key_pressed(Key::ArrowUp) {
        out.push(FolderAction::Parent);
    }
    if i.key_pressed(Key::Escape) {
        out.push(FolderAction::Escape);
    }
    if i.modifiers.command_only() && i.key_pressed(Key::F9) {
        out.push(FolderAction::End);
    } else if plain && i.key_pressed(Key::F9) {
        out.push(FolderAction::Hide);
    }
    out
}

impl KeyInput {
    /// What still works over the faces grid: moving to another photo, whose faces it then
    /// shows. Plain `Space` moves on too – there is no video to play under the grid.
    fn browsing(&self) -> Vec<Command> {
        [
            (self.next || self.space, Command::Next),
            (self.prev, Command::Prev),
            (self.first, Command::First),
            (self.last, Command::Last),
        ]
        .into_iter()
        .filter_map(|(on, command)| on.then_some(command))
        .collect()
    }

    /// Over the faces grid: the view `F5`, `F6` or `F7` asks for (`F8` closes the grid).
    fn view_over_faces(&self) -> Option<View> {
        [
            (self.show_photo, View::Photo),
            (self.toggle_grid, View::Grid),
            (self.toggle_scenes, View::Scenes),
        ]
        .into_iter()
        .find_map(|(on, view)| on.then_some(view))
    }

    /// The commands of one frame's keys, in the order they are carried out: the grid and the
    /// edits, the video keys, moving, marks, compare mode, the bars, the overlay, the zoom,
    /// full screen and `Esc` last. `tabs` are the `Tab` presses (`true` with Shift).
    fn commands(&self, tabs: &[bool]) -> Vec<Command> {
        let mut out = Vec::new();
        let mut push = |on: bool, command: Command| {
            if on {
                out.push(command);
            }
        };
        push(self.show_photo, Command::ShowView(View::Photo));
        push(self.toggle_grid, Command::ToggleGrid);
        push(self.toggle_scenes, Command::ToggleScenes);
        push(self.crop, Command::Crop);
        push(self.rotate_ccw, Command::Rotate(false));
        push(self.rotate_cw, Command::Rotate(true));
        push(self.undo, Command::Undo);
        push(self.open, Command::Open);
        push(self.subfolders, Command::Subfolders);
        push(self.rename, Command::Rename { all: false });
        push(self.rename_all, Command::Rename { all: true });
        // Every frame: whether the current photo is a video is looked at here, as the zoom
        // keys' hint needs it.
        push(
            true,
            Command::Video {
                keys: self.video,
                space: self.space,
            },
        );
        push(self.next, Command::Next);
        push(self.prev, Command::Prev);
        push(self.page_down, Command::PageDown);
        push(self.page_up, Command::PageUp);
        push(self.down || self.up, Command::Row { down: self.down });
        push(self.first, Command::First);
        push(self.last, Command::Last);
        if let Some(stars) = self.rating {
            push(true, Command::SetRating(stars, Advance::Setting));
        }
        if let Some(stars) = self.rate_and_next {
            push(true, Command::SetRating(stars, Advance::Yes));
        }
        push(self.reject, Command::ToggleReject(Advance::Setting));
        push(
            self.reject_and_next,
            Command::SetRating(Rating::Rejected, Advance::Yes),
        );
        push(self.pin, Command::Pin(Advance::Setting));
        push(self.pin_and_next, Command::Pin(Advance::Yes));
        push(self.open_pins, Command::OpenPins);
        push(self.show, Command::Show);
        push(self.clear_pins, Command::ClearPins);
        push(self.select, Command::Select(Advance::No));
        push(self.select_and_next, Command::Select(Advance::Yes));
        push(self.select_all, Command::SelectAll);
        if let Some(label) = self.label {
            push(true, Command::ToggleLabel(label, Advance::Setting));
        }
        if let Some(label) = self.label_and_next {
            push(true, Command::SetLabel(Some(label), Advance::Yes));
        }
        push(self.compare, Command::Compare);
        push(self.quad, Command::Quad);
        push(self.split, Command::Split);
        push(self.keep_left, Command::KeepLeft { next: false });
        push(self.keep_left_and_next, Command::KeepLeft { next: true });
        push(self.edit_elsewhere, Command::EditElsewhere);
        push(self.similar, Command::Similar);
        push(self.keep_right, Command::KeepRight { next: false });
        push(self.keep_right_and_next, Command::KeepRight { next: true });
        push(self.play, Command::Enter);
        push(self.face_grid, Command::FaceGrid);
        push(self.delete, Command::DeleteCurrent);
        for &shift in tabs {
            push(
                true,
                if shift {
                    Command::AllPanels
                } else {
                    Command::TogglePanel(Panel::Right)
                },
            );
        }
        push(self.toggle_details, Command::TogglePanel(Panel::Right));
        push(self.all_panels, Command::AllPanels);
        push(self.toggle_toolbar, Command::TogglePanel(Panel::Top));
        push(self.filter_aside, Command::FilterAside);
        push(self.toggle_filmstrip, Command::TogglePanel(Panel::Bottom));
        push(self.toggle_side_bar, Command::LeftTab(Tab::Menu));
        push(self.toggle_folders, Command::LeftTab(Tab::Folders));
        push(self.filter_mode, Command::FilterMode);
        push(self.folder_mode, Command::FolderMode);
        push(self.overlay, Command::NextOverlay);
        let zoom = ZoomKeys {
            toggle: self.toggle_zoom,
            zoom_in: self.zoom_in,
            zoom_out: self.zoom_out,
            fit: self.zoom_fit,
            actual: self.zoom_actual,
        };
        push(zoom != ZoomKeys::default(), Command::Zoom(zoom));
        push(self.toggle_fullscreen, Command::Fullscreen);
        push(self.escape, Command::Escape);
        out
    }
}

/// Keys `raw_input_hook` took out of egui's input before egui could move the focus with them;
/// `handle_keys` reads them.
#[derive(Default)]
pub(super) struct Pressed {
    /// `Tab` presses (`true` = with Shift).
    pub(super) tabs: Vec<bool>,
    /// `Ctrl+Tab` presses (`true` = with Shift: backwards): the details panel's tabs.
    pub(super) details_cycles: Vec<bool>,
}

impl CernoApp {
    /// A folder or photo dropped on the window – not while a card is open or crop and
    /// straighten is: a card's job (a rename, a question) belongs to the folder it was opened
    /// in, and another folder's pairs would meet its photos (CER-92). An open list just closes.
    fn open_dropped(&mut self, ctx: &egui::Context, path: &std::path::Path) {
        if self.edits.session.is_some() {
            self.notice = Some(Notice::hint(super::gate::Blocked::Editing.hint()));
            return;
        }
        if self.layer.is_card() {
            self.notice = Some(Notice::hint(i18n::t().drop_card_open));
            return;
        }
        if self.layer.is_list() {
            self.layer = Layer::None;
        }
        self.open(ctx, path);
    }

    /// Carries out this frame's keys (see the help page for all).
    pub(super) fn handle_keys(&mut self, ctx: &egui::Context, frames: &[viewer::Frame]) {
        let dropped: Vec<std::path::PathBuf> = ctx.input(|i| {
            let files = i.raw.dropped_files.iter();
            files.map(|f| f.path().to_path_buf()).collect()
        });
        if let Some(path) = dropped.first()
            && !self.drop_on_show(ctx, &dropped)
        {
            self.open_dropped(ctx, path);
        }
        let tabs = std::mem::take(&mut self.pressed.tabs);
        // The faces grid closes with `F8` too – read here, before the grid draws: it would see
        // the press that opened it and close in the same frame.
        if self.viewer.faces.grid_open
            && ctx.input(|i| i.modifiers.is_none() && i.key_pressed(Key::F8))
        {
            self.viewer.faces.grid_open = false;
            return;
        }
        // The settings, a confirmation and the faces grid read their own keys – over the
        // faces grid alone the arrows, `Space`/`Backspace` and `Home`/`End` still move to
        // another photo, and the grid shows its faces.
        if self.modal_open() {
            self.pressed.details_cycles.clear();
            // The settings' own key closes them, and the language still changes over them.
            if self.layer.is_settings() {
                let keys = ctx.input(read_keys);
                let on_about = matches!(self.layer, Layer::Settings(Section::About));
                if keys.settings || (keys.about && on_about) {
                    self.layer = Layer::None;
                } else if keys.about {
                    self.open_settings(Section::About);
                } else if keys.language {
                    self.switch_language(ctx);
                }
                return;
            }
            if self.viewer.faces.grid_open
                && !self.layer.is_open()
                && !ctx.egui_wants_keyboard_input()
            {
                let keys = ctx.input(read_keys);
                // `Ctrl+F` closes the faces grid first: the filter mode's `←`/`→` move its
                // frame, not the grid's photo.
                if keys.filter_mode {
                    self.viewer.faces.grid_open = false;
                    self.toggle_filter_mode();
                    return;
                }
                // The other views' keys do what the view switcher's parts do: the faces grid
                // can lie over the grid, where `F6` toggling the grid would close it.
                if let Some(view) = keys.view_over_faces() {
                    self.show_view(view);
                    return;
                }
                let browsing = keys.browsing();
                self.execute_all(ctx, &browsing, Source::Keys, frames);
            }
            return;
        }
        // `Ctrl+Tab` also leaves a field of the description tab for the next tab.
        for backwards in std::mem::take(&mut self.pressed.details_cycles) {
            self.cycle_details_tab(backwards);
        }
        // A comment or keyword is being typed: the keys belong to its field (`Esc` leaves it).
        // Otherwise `X` would reject, digits rate and `Space` move on while typing.
        if ctx.egui_wants_keyboard_input() {
            return;
        }

        let keys = ctx.input(read_keys);

        if keys.language {
            self.switch_language(ctx);
        }
        // Over a list or the help they don't open: those come first.
        if keys.settings && !self.layer.is_open() {
            self.open_settings(Section::General);
            return;
        }
        if self.layer.is_pad_menu() {
            self.pad_menu_keys(ctx, frames);
            return;
        }
        // An open list reads its own arrows, Enter, letters and Esc (`palette`).
        if self.layer.is_list() {
            return;
        }
        // The help page is modal: only closing it, switching its page (←/→) and the language
        // work.
        if let Layer::Help(page) = self.layer {
            if keys.help || keys.escape {
                self.layer = Layer::None;
            } else if keys.about {
                self.open_settings(Section::About);
            } else if keys.next {
                self.layer = Layer::Help(page.next());
            } else if keys.prev {
                self.layer = Layer::Help(page.prev());
            }
            return;
        }
        // Also on the start screen, which only shows the first keys.
        if keys.help {
            self.open_help();
            return;
        }
        if keys.about {
            self.open_settings(Section::About);
            return;
        }
        // A straighten or crop session takes the keys; the filter mode makes way for it.
        if self.edits.session.is_some() {
            self.filter_mode.end();
            self.folder_tab.end();
            self.handle_edit_keys(ctx);
            return;
        }
        // The filter mode (`Ctrl+F`) takes the keys like an edit session: the photo's rest.
        if self.filter_mode.is_on() {
            let actions = ctx.input(read_filter_keys);
            self.handle_filter_keys(ctx, &actions);
            return;
        }
        // The folder mode (`Ctrl+F9`) the same way – while its tab shows; hidden, it ends.
        if self.folder_tab.is_on() {
            if self.folders_shown() {
                let actions = ctx.input(read_folder_keys);
                self.handle_folder_keys(ctx, &actions);
                return;
            }
            self.folder_tab.end();
        }
        // The start screen: `1`–`8` open the folders opened last (CER-76) – there is no photo
        // to mark.
        if !self.folder_open()
            && let Some(at) = ctx.input(|i| digit_key(&i.events, &RECENT_KEYS, false))
        {
            self.execute_all(ctx, &[Command::OpenRecent(at)], Source::Keys, frames);
            return;
        }
        self.execute_all(ctx, &keys.commands(&tabs), Source::Keys, frames);
    }
}

/// What can be open when `Esc` comes.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Escapable {
    pub(super) countdown: bool,
    /// The split view: its 100 % side is zoomed, so it comes before the zoom.
    pub(super) split: bool,
    pub(super) zoomed: bool,
    pub(super) grid: bool,
    pub(super) quad: bool,
    pub(super) compare: bool,
    pub(super) fullscreen: bool,
    /// Photos are selected (CER-89): they go last, after every view.
    pub(super) selection: bool,
}

/// What `Esc` ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Escape {
    Deletions,
    Split,
    Zoom,
    Quad,
    Compare,
    Grid,
    Fullscreen,
    Selection,
    Notice,
}

/// The first of: a deletion counting down (brought back), the split view (its 100 % side is
/// always zoomed – `Esc` would otherwise leave the whole photo twice), the zoom – not while the
/// grid hides the photo, its zoom is left for when it shows again –, the four-up view, compare
/// mode, the grid, full screen, the selection (CER-89: last, so `Esc` never ends it by the
/// way); else the notice goes.
pub(super) fn escape_target(open: Escapable) -> Escape {
    if open.countdown {
        Escape::Deletions
    } else if open.split {
        Escape::Split
    } else if open.zoomed && !open.grid {
        Escape::Zoom
    } else if open.quad {
        Escape::Quad
    } else if open.compare {
        Escape::Compare
    } else if open.grid {
        Escape::Grid
    } else if open.fullscreen {
        Escape::Fullscreen
    } else if open.selection {
        Escape::Selection
    } else {
        Escape::Notice
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::video::VideoKeys;

    /// The keys of one frame are carried out in a fixed order: the grid and the edits, the
    /// video keys (every frame), moving, marks, compare mode, the bars, the overlay, the zoom,
    /// full screen, `Esc`.
    #[test]
    fn commands_come_in_a_fixed_order() {
        let keys = KeyInput {
            escape: true,
            toggle_zoom: true,
            overlay: true,
            toggle_toolbar: true,
            delete: true,
            compare: true,
            rating: Some(Rating::Stars(3)),
            next: true,
            undo: true,
            toggle_grid: true,
            ..KeyInput::default()
        };
        let video = Command::Video {
            keys: VideoKeys::default(),
            space: false,
        };
        assert_eq!(
            keys.commands(&[true]),
            vec![
                Command::ToggleGrid,
                Command::Undo,
                video,
                Command::Next,
                Command::SetRating(Rating::Stars(3), Advance::Setting),
                Command::Compare,
                Command::DeleteCurrent,
                Command::AllPanels,
                Command::TogglePanel(Panel::Top),
                Command::NextOverlay,
                Command::Zoom(ZoomKeys {
                    toggle: true,
                    ..ZoomKeys::default()
                }),
                Command::Escape,
            ]
        );
        assert_eq!(KeyInput::default().commands(&[]), vec![video]);
    }

    /// `↓` and `↑` together are one step down, as before.
    #[test]
    fn both_rows_at_once_step_down() {
        let keys = KeyInput {
            down: true,
            up: true,
            ..KeyInput::default()
        };
        assert!(keys.commands(&[]).contains(&Command::Row { down: true }));
    }

    /// `Esc` ends one thing at a time, in this order; the grid keeps a zoom it hides.
    #[test]
    fn escape_ends_one_thing_at_a_time() {
        let all = Escapable {
            countdown: true,
            split: true,
            zoomed: true,
            grid: false,
            quad: true,
            compare: true,
            fullscreen: true,
            selection: true,
        };
        assert_eq!(escape_target(all), Escape::Deletions);
        let open = Escapable {
            countdown: false,
            ..all
        };
        assert_eq!(escape_target(open), Escape::Split, "before its zoomed side");
        let open = Escapable {
            split: false,
            ..open
        };
        assert_eq!(escape_target(open), Escape::Zoom);
        assert_eq!(
            escape_target(Escapable {
                grid: true,
                quad: false,
                compare: false,
                ..open
            }),
            Escape::Grid
        );
        let open = Escapable {
            zoomed: false,
            ..open
        };
        assert_eq!(escape_target(open), Escape::Quad);
        let open = Escapable {
            quad: false,
            ..open
        };
        assert_eq!(escape_target(open), Escape::Compare);
        let open = Escapable {
            compare: false,
            ..open
        };
        assert_eq!(escape_target(open), Escape::Fullscreen);
        let open = Escapable {
            fullscreen: false,
            ..open
        };
        assert_eq!(escape_target(open), Escape::Selection, "the selection last");
        assert_eq!(escape_target(Escapable::default()), Escape::Notice);
    }
    use eframe::egui::{Event, Modifiers, RawInput};

    fn key(physical: Key, logical: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key: logical,
            physical_key: Some(physical),
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    /// The keys of one headless frame, read the way `handle_keys` reads them.
    fn read(events: Vec<Event>, modifiers: Modifiers) -> KeyInput {
        let ctx = crate::theme::test_context();
        keep_zoom_keys(&ctx);
        let mut keys = None;
        let mut all = vec![Event::ModifiersChanged(modifiers)];
        all.extend(events);
        let mut output = ctx.run_ui(
            RawInput {
                events: all,
                ..Default::default()
            },
            |ui| keys = Some(ui.ctx().input(read_keys)),
        );
        output.textures_delta.clear();
        keys.expect("one frame")
    }

    /// One key cap of the English help as key presses: `Ctrl+←`, a range – `0 – 5`, `6 – 9`,
    /// `F5 – F8` – as every key in it, `Shift+…` (every digit and `X` with Shift). The mouse gives none, and neither does `Tab` – it is taken in
    /// `raw_input_hook`, before `read_keys`.
    fn presses(cap: &str) -> Vec<(Key, Modifiers)> {
        // Modifiers in any number: `Ctrl+Shift+V`.
        let (mut modifiers, mut name) = (Modifiers::NONE, cap);
        while let Some((prefix, with)) = [
            ("Ctrl+", Modifiers::COMMAND),
            ("Shift+", Modifiers::SHIFT),
            ("Alt+", Modifiers::ALT),
        ]
        .into_iter()
        .find(|(prefix, _)| name.starts_with(prefix) && name.len() > prefix.len())
        {
            name = &name[prefix.len()..];
            modifiers |= with;
        }
        let digits = |from: u8, to: u8| -> Vec<Key> {
            (from..=to)
                .filter_map(|digit| Key::from_name(&digit.to_string()))
                .collect()
        };
        let keys = match name {
            "Mouse wheel" | "Drag" | "Double-click" | "Tab" => Vec::new(),
            "…" => [digits(0, 9), vec![Key::X]].concat(),
            range if range.contains(" – ") => {
                let (from, to) = range.split_once(" – ").expect("a range");
                let number = |cap: &str| cap.trim_start_matches('F').parse::<u8>().ok();
                let (Some(a), Some(b)) = (number(from), number(to)) else {
                    panic!("no range {range}");
                };
                let prefix = if from.starts_with('F') { "F" } else { "" };
                (a..=b)
                    .map(|n| {
                        Key::from_name(&format!("{prefix}{n}"))
                            .unwrap_or_else(|| panic!("no key {prefix}{n}"))
                    })
                    .collect()
            }
            "→" => vec![Key::ArrowRight],
            "←" => vec![Key::ArrowLeft],
            "↑" => vec![Key::ArrowUp],
            "↓" => vec![Key::ArrowDown],
            "PgDn" => vec![Key::PageDown],
            "PgUp" => vec![Key::PageUp],
            "Del" => vec![Key::Delete],
            other => vec![Key::from_name(other).unwrap_or_else(|| panic!("no key {other}"))],
        };
        keys.into_iter().map(|key| (key, modifiers)).collect()
    }

    /// Every key the help names does something: `read_keys` answers each of them.
    #[test]
    fn every_key_in_the_help_is_read() {
        let t = crate::i18n::Lang::En.texts();
        let rows = t
            .help_keys
            .iter()
            .flat_map(|(_, rows)| rows.iter())
            .chain(&t.welcome_keys);
        let mut checked = 0;
        for (caps, _) in rows {
            for cap in caps.split(", ") {
                for (pressed, modifiers) in presses(cap) {
                    let input = read(vec![key(pressed, pressed, modifiers)], modifiers);
                    assert_ne!(
                        input,
                        KeyInput::default(),
                        "{cap} ({pressed:?}) does nothing"
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 50, "only {checked} keys");
    }

    /// The view and bar keys each ask for exactly one thing – no key is bound twice: the views
    /// `F5`–`F8` in the order of the info bar's switcher (since 1.16; `F2`–`F5` before),
    /// `F4` the filmstrip and `F9` / `Ctrl+F9` the folders (CER-88; `F9` was the filmstrip
    /// before), `Alt+C`, `Ctrl+F`, `Alt+1`/`2`/`3`/`4`/`0`, `Shift+A`/`D`, Page
    /// Up/Down (a screen in the grid, a scene in the scene view, a photo else – one command,
    /// `run` decides by the view). `F3`, `F`, `G` (taken by views, full screen and the faces
    /// grid until 1.16), `Shift+Z` (the split view before `Alt+C`) and `Alt+F4` (the system's)
    /// are free: they do nothing.
    #[test]
    fn the_new_keys_each_ask_for_one_thing() {
        let (plain, shift, ctrl, alt) = (
            Modifiers::NONE,
            Modifiers::SHIFT,
            Modifiers::COMMAND,
            Modifiers::ALT,
        );
        let cases = [
            (Key::F5, plain, Command::ShowView(View::Photo)),
            (Key::F6, plain, Command::ToggleGrid),
            (Key::F7, plain, Command::ToggleScenes),
            (Key::F8, plain, Command::FaceGrid),
            (Key::F11, plain, Command::Fullscreen),
            (Key::C, alt, Command::Split),
            (Key::F, ctrl, Command::FilterMode),
            (Key::Num1, alt, Command::LeftTab(Tab::Menu)),
            (Key::F10, plain, Command::LeftTab(Tab::Menu)),
            (Key::F9, plain, Command::LeftTab(Tab::Folders)),
            (Key::F9, ctrl, Command::FolderMode),
            (Key::Num2, alt, Command::TogglePanel(Panel::Right)),
            (Key::Num3, alt, Command::TogglePanel(Panel::Top)),
            (Key::F, plain, Command::TogglePanel(Panel::Top)),
            (Key::F, shift, Command::FilterAside),
            (Key::Num4, alt, Command::TogglePanel(Panel::Bottom)),
            (Key::F4, plain, Command::TogglePanel(Panel::Bottom)),
            (Key::Num0, alt, Command::AllPanels),
            (Key::A, shift, Command::KeepLeft { next: true }),
            (Key::D, shift, Command::KeepRight { next: true }),
            (Key::PageDown, plain, Command::PageDown),
            (Key::PageUp, plain, Command::PageUp),
            (Key::F2, plain, Command::Rename { all: false }),
            (Key::F2, shift, Command::Rename { all: true }),
            (Key::V, plain, Command::Pin(Advance::Setting)),
            (Key::V, shift, Command::Pin(Advance::Yes)),
            (Key::V, alt, Command::OpenPins),
            (Key::T, plain, Command::Show),
            (Key::V, ctrl | shift, Command::ClearPins),
            (Key::S, plain, Command::Select(Advance::No)),
            (Key::S, shift, Command::Select(Advance::Yes)),
            (Key::A, ctrl, Command::SelectAll),
        ];
        for (pressed, modifiers, command) in cases {
            // The video's keys go along every frame (`Command::Video`, empty here).
            let commands: Vec<Command> = read(vec![key(pressed, pressed, modifiers)], modifiers)
                .commands(&[])
                .into_iter()
                .filter(|c| !matches!(c, Command::Video { .. }))
                .collect();
            assert_eq!(commands, [command], "{pressed:?} with {modifiers:?}");
        }
        for (pressed, modifiers) in [
            (Key::F3, plain),
            (Key::F4, alt),
            (Key::G, plain),
            (Key::Questionmark, shift),
            (Key::Z, shift),
        ] {
            assert_eq!(
                read(vec![key(pressed, pressed, modifiers)], modifiers),
                KeyInput::default(),
                "{pressed:?} with {modifiers:?} is free"
            );
        }
        // The views take no modifier, renaming only Shift.
        for modifiers in [alt, ctrl] {
            assert_eq!(
                read(vec![key(Key::F2, Key::F2, modifiers)], modifiers),
                KeyInput::default(),
                "F2 with {modifiers:?}"
            );
        }
        for pressed in [Key::F5, Key::F6, Key::F7, Key::F8] {
            for modifiers in [alt, ctrl, shift] {
                assert_eq!(
                    read(vec![key(pressed, pressed, modifiers)], modifiers),
                    KeyInput::default(),
                    "{pressed:?} with {modifiers:?}"
                );
            }
        }
    }

    #[test]
    fn azerty_six_is_red_and_does_not_zoom_out() {
        let plain = Modifiers::NONE;
        let keys = read(vec![key(Key::Num6, Key::Minus, plain)], plain);
        assert_eq!(keys.label, Some(Label::Red));
        assert!(!keys.zoom_out);
        // The minus key itself (numpad) still zooms out.
        let keys = read(vec![key(Key::Minus, Key::Minus, plain)], plain);
        assert!(keys.zoom_out);
        assert_eq!(keys.label, None);
    }

    #[test]
    fn german_shift_zero_rates_and_does_not_zoom_in() {
        let shift = Modifiers::SHIFT;
        let keys = read(vec![key(Key::Num0, Key::Equals, shift)], shift);
        assert_eq!(keys.rate_and_next, Some(Rating::Unrated));
        assert!(!keys.zoom_in);
    }

    #[test]
    fn ctrl_arrows_turn_the_photo_and_do_not_step() {
        let ctrl = Modifiers::COMMAND;
        let keys = read(vec![key(Key::ArrowRight, Key::ArrowRight, ctrl)], ctrl);
        assert!(keys.rotate_cw && !keys.next);
        let plain = Modifiers::NONE;
        let keys = read(vec![key(Key::ArrowRight, Key::ArrowRight, plain)], plain);
        assert!(keys.next && !keys.rotate_cw);
        let keys = read(vec![key(Key::Z, Key::Z, ctrl)], ctrl);
        assert!(keys.undo && !keys.toggle_zoom);
    }

    /// A key held down marks, deletes or chooses once: its repeats would take the photos that
    /// move up behind it (`Del`, `X`, `V`, `S`, `A`, `D`, with and without Shift). The arrows
    /// still repeat.
    #[test]
    fn held_keys_act_once() {
        type Pick = fn(&KeyInput) -> bool;
        let cases: [(Key, Modifiers, Pick); 13] = [
            (Key::Delete, Modifiers::NONE, |k| k.delete),
            (Key::X, Modifiers::NONE, |k| k.reject),
            (Key::X, Modifiers::SHIFT, |k| k.reject_and_next),
            (Key::V, Modifiers::NONE, |k| k.pin),
            (Key::V, Modifiers::SHIFT, |k| k.pin_and_next),
            (Key::V, Modifiers::COMMAND | Modifiers::SHIFT, |k| {
                k.clear_pins
            }),
            (Key::S, Modifiers::NONE, |k| k.select),
            (Key::S, Modifiers::SHIFT, |k| k.select_and_next),
            (Key::A, Modifiers::NONE, |k| k.keep_left),
            (Key::A, Modifiers::SHIFT, |k| k.keep_left_and_next),
            (Key::D, Modifiers::NONE, |k| k.keep_right),
            (Key::D, Modifiers::SHIFT, |k| k.keep_right_and_next),
            (Key::ArrowRight, Modifiers::NONE, |k| k.next),
        ];
        for (code, modifiers, pick) in cases {
            let ctx = crate::theme::test_context();
            keep_zoom_keys(&ctx);
            let frame = |events: Vec<Event>| {
                let mut keys = None;
                let mut all = vec![Event::ModifiersChanged(modifiers)];
                all.extend(events);
                let mut output = ctx.run_ui(
                    RawInput {
                        events: all,
                        ..Default::default()
                    },
                    |ui| keys = Some(ui.ctx().input(read_keys)),
                );
                output.textures_delta.clear();
                keys.expect("one frame")
            };
            assert!(pick(&frame(vec![key(code, code, modifiers)])), "{code:?}");
            let held = pick(&frame(vec![key(code, code, modifiers)]));
            assert_eq!(held, code == Key::ArrowRight, "{code:?} {modifiers:?} held");
        }
    }

    /// Plain Space plays and pauses a video (a held key not again) and moves on elsewhere;
    /// Shift+Space always moves on. Alt+←/→, `,`/`.` and ↑/↓ are the video's; Enter is not.
    #[test]
    fn space_and_the_video_keys() {
        let plain = Modifiers::NONE;
        let keys = read(vec![key(Key::Space, Key::Space, plain)], plain);
        assert!(keys.space && keys.video.toggle && !keys.next);
        let shift = Modifiers::SHIFT;
        let keys = read(vec![key(Key::Space, Key::Space, shift)], shift);
        assert!(keys.next && !keys.space && !keys.video.toggle);
        // Held down: egui marks the second press of a key still down as a repeat.
        let ctx = crate::theme::test_context();
        let frame = |events: Vec<Event>| {
            let mut keys = None;
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| keys = Some(ui.ctx().input(read_keys)),
            );
            output.textures_delta.clear();
            keys.expect("one frame")
        };
        assert!(frame(vec![key(Key::Space, Key::Space, plain)]).video.toggle);
        let held = frame(vec![key(Key::Space, Key::Space, plain)]);
        assert!(
            held.space && !held.video.toggle,
            "a held Space does not toggle"
        );
        assert!(
            !read(vec![key(Key::Enter, Key::Enter, plain)], plain)
                .video
                .toggle,
            "Enter does not play"
        );
        let alt = Modifiers::ALT;
        let back = read(vec![key(Key::ArrowLeft, Key::ArrowLeft, alt)], alt);
        assert!(
            back.video.jump == -1 && !back.prev,
            "Alt+← jumps, it does not step"
        );
        let on = read(vec![key(Key::ArrowRight, Key::ArrowRight, alt)], alt);
        assert!(on.video.jump == 1 && !on.next);
        assert_eq!(read(vec![key(Key::L, Key::L, plain)], plain).video.jump, 0);
        assert_eq!(
            read(vec![key(Key::Comma, Key::Comma, plain)], plain)
                .video
                .step,
            -1
        );
        assert_eq!(
            read(vec![key(Key::Period, Key::Period, plain)], plain)
                .video
                .step,
            1
        );
        let up = read(vec![key(Key::ArrowUp, Key::ArrowUp, plain)], plain);
        assert_eq!(up.video.volume, 1);
        assert!(up.up, "the grid keeps its rows");
        let ctrl = Modifiers::COMMAND;
        assert_eq!(
            read(vec![key(Key::L, Key::L, ctrl)], ctrl).video.jump,
            0,
            "Ctrl+L: language"
        );
        let comma = read(vec![key(Key::Comma, Key::Comma, ctrl)], ctrl);
        assert!(comma.settings && comma.video.step == 0, "Ctrl+,: settings");
    }

    #[test]
    fn e_edits_elsewhere_only_without_modifiers() {
        let plain = Modifiers::NONE;
        assert!(read(vec![key(Key::E, Key::E, plain)], plain).edit_elsewhere);
        let ctrl = Modifiers::COMMAND;
        assert!(!read(vec![key(Key::E, Key::E, ctrl)], ctrl).edit_elsewhere);
    }

    #[test]
    fn o_switches_the_overlay_and_ctrl_o_opens_a_folder() {
        let plain = Modifiers::NONE;
        let keys = read(vec![key(Key::O, Key::O, plain)], plain);
        assert!(keys.overlay && !keys.open);
        let ctrl = Modifiers::COMMAND;
        let keys = read(vec![key(Key::O, Key::O, ctrl)], ctrl);
        assert!(keys.open && !keys.overlay);
    }

    /// `Ctrl+U` switches the subfolders; `Ctrl+0` fits, `Ctrl+1` is 100 % and `Ctrl+Plus` /
    /// `Ctrl+Minus` zoom – none of them rates, and egui's interface zoom doesn't take them.
    #[test]
    fn ctrl_keys_for_subfolders_and_zoom() {
        let (plain, ctrl) = (Modifiers::NONE, Modifiers::COMMAND);
        assert!(read(vec![key(Key::U, Key::U, ctrl)], ctrl).subfolders);
        assert!(!read(vec![key(Key::U, Key::U, plain)], plain).subfolders);
        let fit = read(vec![key(Key::Num0, Key::Num0, ctrl)], ctrl);
        assert!(fit.zoom_fit && !fit.zoom_actual);
        assert_eq!(fit.rating, None);
        // On AZERTY the 1 key types "&": its place counts.
        let actual = read(vec![key(Key::Num1, Key::Quote, ctrl)], ctrl);
        assert!(actual.zoom_actual && !actual.zoom_fit);
        assert_eq!(actual.rating, None);
        assert!(read(vec![key(Key::Plus, Key::Plus, ctrl)], ctrl).zoom_in);
        assert!(read(vec![key(Key::Minus, Key::Minus, ctrl)], ctrl).zoom_out);
        assert!(!read(vec![key(Key::Num1, Key::Num1, plain)], plain).zoom_actual);
    }

    /// `M` filters similar photos; `Ctrl+M` and `Ctrl+K` do nothing since 1.12. `F10` is the
    /// left bar's menu tab, with any modifier.
    #[test]
    fn m_filters_similar_photos_and_f10_is_the_menu_bar() {
        let plain = Modifiers::NONE;
        let keys = read(vec![key(Key::M, Key::M, plain)], plain);
        assert!(keys.similar);
        let ctrl = Modifiers::COMMAND;
        assert_eq!(
            read(vec![key(Key::M, Key::M, ctrl)], ctrl),
            KeyInput::default()
        );
        assert_eq!(
            read(vec![key(Key::K, Key::K, ctrl)], ctrl),
            KeyInput::default()
        );
        assert!(read(vec![key(Key::F10, Key::F10, plain)], plain).toggle_side_bar);
        let keys = read(vec![key(Key::F10, Key::F10, plain)], plain);
        assert!(keys.commands(&[]).contains(&Command::LeftTab(Tab::Menu)));
    }

    #[test]
    fn f6_the_grid_and_page_keys_on_their_own() {
        let plain = Modifiers::NONE;
        assert!(read(vec![key(Key::F6, Key::F6, plain)], plain).toggle_grid);
        let scenes = read(vec![key(Key::F7, Key::F7, plain)], plain);
        assert!(
            scenes.toggle_scenes && !scenes.toggle_grid,
            "F7: the scene view"
        );
        assert!(scenes.commands(&[]).contains(&Command::ToggleScenes));
        let keys = read(vec![key(Key::PageDown, Key::PageDown, plain)], plain);
        assert!(
            keys.page_down && !keys.next,
            "a page is its own step in the grid"
        );
        let keys = read(vec![key(Key::ArrowDown, Key::ArrowDown, plain)], plain);
        assert!(keys.down && !keys.next && !keys.up);
        let ctrl = Modifiers::COMMAND;
        assert!(!read(vec![key(Key::ArrowUp, Key::ArrowUp, ctrl)], ctrl).up);
    }

    #[test]
    fn shift_digits_rate_by_physical_key() {
        // German layout: Shift+3 types "§", Shift+0 types "=".
        let shift = Modifiers::SHIFT;
        assert_eq!(
            shifted_digit(&[key(Key::Num3, Key::Num3, shift)]),
            Some(Rating::Stars(3))
        );
        assert_eq!(
            shifted_digit(&[key(Key::Num0, Key::Equals, shift)]),
            Some(Rating::Unrated)
        );
        assert_eq!(
            shifted_digit(&[key(Key::Num3, Key::Num3, Modifiers::NONE)]),
            None
        );
        assert_eq!(shifted_digit(&[key(Key::Num7, Key::Slash, shift)]), None);
    }

    #[test]
    fn plain_digits_count_by_their_place_on_the_keyboard() {
        let plain = Modifiers::NONE;
        let stars = |event| digit_key(&[event], &STAR_KEYS, false);
        let label = |event| digit_key(&[event], &LABEL_KEYS, false);
        // French AZERTY: the 4 key types "'", the 6 key "-", the 3 key '"'.
        assert_eq!(
            stars(key(Key::Num4, Key::Quote, plain)),
            Some(Rating::Stars(4))
        );
        assert_eq!(
            stars(key(Key::Num3, Key::Quote, plain)),
            Some(Rating::Stars(3))
        );
        assert_eq!(label(key(Key::Num6, Key::Minus, plain)), Some(Label::Red));
        // QWERTZ / QWERTY and headless events without a physical key.
        assert_eq!(
            stars(key(Key::Num2, Key::Num2, plain)),
            Some(Rating::Stars(2))
        );
        let logical_only = Event::Key {
            key: Key::Num5,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: plain,
        };
        assert_eq!(stars(logical_only), Some(Rating::Stars(5)));
        // Shift, Ctrl and repeats are not plain digits.
        assert_eq!(stars(key(Key::Num4, Key::Num4, Modifiers::SHIFT)), None);
        assert_eq!(stars(key(Key::Num4, Key::Num4, Modifiers::COMMAND)), None);
        let repeat = Event::Key {
            key: Key::Num4,
            physical_key: Some(Key::Num4),
            pressed: true,
            repeat: true,
            modifiers: plain,
        };
        assert_eq!(stars(repeat), None);
    }

    /// `C` compares two photos, `Shift+C` shows four.
    #[test]
    fn shift_c_is_the_four_up_view() {
        let plain = Modifiers::NONE;
        let shift = Modifiers::SHIFT;
        let four = read(vec![key(Key::C, Key::C, shift)], shift);
        assert!(four.quad && !four.compare);
        let two = read(vec![key(Key::C, Key::C, plain)], plain);
        assert!(two.compare && !two.quad);
    }

    /// `A` / `D` keep a side and end the comparison; with Shift the next photo comes in.
    #[test]
    fn shift_a_and_shift_d_keep_and_move_on() {
        let (plain, shift) = (Modifiers::NONE, Modifiers::SHIFT);
        let keys = read(vec![key(Key::A, Key::A, shift)], shift);
        assert!(keys.keep_left_and_next && !keys.keep_left);
        assert_eq!(
            keys.commands(&[]).last(),
            Some(&Command::KeepLeft { next: true })
        );
        let keys = read(vec![key(Key::D, Key::D, shift)], shift);
        assert!(keys.keep_right_and_next && !keys.keep_right);
        assert_eq!(
            keys.commands(&[]).last(),
            Some(&Command::KeepRight { next: true })
        );
        let keys = read(vec![key(Key::A, Key::A, plain)], plain);
        assert!(keys.keep_left && !keys.keep_left_and_next);
        let ctrl = Modifiers::COMMAND;
        assert_eq!(
            read(vec![key(Key::D, Key::D, ctrl)], ctrl),
            KeyInput::default()
        );
    }

    /// The compare family on `C`: `C` two photos, `Shift+C` four, `Alt+C` the split view (the
    /// photo whole and at 100 %) – not with `Ctrl` too (`AltGr`). `Z` zooms, `Ctrl+Z` undoes,
    /// `Shift+Z` is free.
    #[test]
    fn alt_c_is_the_split_view() {
        let (plain, shift, ctrl, alt) = (
            Modifiers::NONE,
            Modifiers::SHIFT,
            Modifiers::COMMAND,
            Modifiers::ALT,
        );
        let split = read(vec![key(Key::C, Key::C, alt)], alt);
        assert!(split.split && !split.compare && !split.quad);
        assert!(split.commands(&[]).contains(&Command::Split));
        let alt_gr = Modifiers::ALT | Modifiers::COMMAND;
        assert_eq!(
            read(vec![key(Key::C, Key::C, alt_gr)], alt_gr),
            KeyInput::default()
        );
        let zoom = read(vec![key(Key::Z, Key::Z, plain)], plain);
        assert!(zoom.toggle_zoom && !zoom.split);
        let undo = read(vec![key(Key::Z, Key::Z, ctrl)], ctrl);
        assert!(undo.undo && !undo.split);
        assert_eq!(
            read(vec![key(Key::Z, Key::Z, shift)], shift),
            KeyInput::default()
        );
    }

    /// `F` is the filter bar, `Shift+F` sets the filter aside (or brings it back), `Ctrl+F` is
    /// the filter mode – every filter key on F since 1.16.
    #[test]
    fn shift_f_sets_the_filter_aside() {
        let (plain, shift) = (Modifiers::NONE, Modifiers::SHIFT);
        let aside = read(vec![key(Key::F, Key::F, shift)], shift);
        assert!(aside.filter_aside && !aside.toggle_toolbar);
        assert_eq!(aside.commands(&[]).last(), Some(&Command::FilterAside));
        let bar = read(vec![key(Key::F, Key::F, plain)], plain);
        assert!(bar.toggle_toolbar && !bar.filter_aside && !bar.filter_mode);
    }

    /// `F8` alone shows every face; `G` (until 1.16) and `Shift+F8` are nothing.
    #[test]
    fn f8_is_the_face_grid() {
        let plain = Modifiers::NONE;
        let shift = Modifiers::SHIFT;
        assert!(read(vec![key(Key::F8, Key::F8, plain)], plain).face_grid);
        assert!(!read(vec![key(Key::G, Key::G, plain)], plain).face_grid);
        assert!(!read(vec![key(Key::F8, Key::F8, shift)], shift).face_grid);
    }

    /// `Alt+1`–`Alt+4` and `Alt+0` switch the menu bar, the details, the filter bar, the
    /// filmstrip and every bar, by the digit's place (AZERTY types `&`, `é`, `"`, `'`, `à`);
    /// with `Ctrl` too – `AltGr` – they do nothing, and they never rate or zoom.
    #[test]
    fn alt_digits_switch_the_bars() {
        let alt = Modifiers::ALT;
        let left = read(vec![key(Key::Num1, Key::Num1, alt)], alt);
        assert!(left.toggle_side_bar && left.rating.is_none());
        assert!(left.commands(&[]).contains(&Command::LeftTab(Tab::Menu)));
        let right = read(vec![key(Key::Num2, Key::Quote, alt)], alt);
        assert!(right.toggle_details);
        assert!(
            right
                .commands(&[])
                .contains(&Command::TogglePanel(Panel::Right))
        );
        let top = read(vec![key(Key::Num3, Key::Quote, alt)], alt);
        assert!(top.toggle_toolbar && top.rating.is_none());
        assert!(
            top.commands(&[])
                .contains(&Command::TogglePanel(Panel::Top))
        );
        let bottom = read(vec![key(Key::Num4, Key::Quote, alt)], alt);
        assert!(bottom.toggle_filmstrip && bottom.rating.is_none());
        assert!(
            bottom
                .commands(&[])
                .contains(&Command::TogglePanel(Panel::Bottom))
        );
        let all = read(vec![key(Key::Num0, Key::Num0, alt)], alt);
        assert!(all.all_panels && all.rating.is_none() && !all.zoom_fit);
        assert!(all.commands(&[]).contains(&Command::AllPanels));
        let alt_gr = Modifiers::ALT | Modifiers::COMMAND;
        assert_eq!(
            read(vec![key(Key::Num0, Key::Num0, alt_gr)], alt_gr),
            KeyInput::default()
        );
        for digit in [Key::Num2, Key::Num3, Key::Num4] {
            assert_eq!(
                read(vec![key(digit, digit, alt_gr)], alt_gr),
                KeyInput::default()
            );
        }
    }

    /// `Ctrl+F` is the filter mode; full screen is `F11` alone since 1.16.
    #[test]
    fn ctrl_f_is_the_filter_mode() {
        let ctrl = Modifiers::COMMAND;
        let keys = read(vec![key(Key::F, Key::F, ctrl)], ctrl);
        assert!(keys.filter_mode && !keys.toggle_fullscreen && !keys.toggle_toolbar);
        assert!(keys.commands(&[]).contains(&Command::FilterMode));
        let plain = Modifiers::NONE;
        assert!(read(vec![key(Key::F11, Key::F11, plain)], plain).toggle_fullscreen);
    }

    /// The filter mode's keys of one headless frame.
    fn read_mode(events: Vec<Event>, modifiers: Modifiers) -> Vec<Action> {
        let ctx = crate::theme::test_context();
        let mut actions = None;
        let mut all = vec![Event::ModifiersChanged(modifiers)];
        all.extend(events);
        let mut output = ctx.run_ui(
            RawInput {
                events: all,
                ..Default::default()
            },
            |ui| actions = Some(ui.ctx().input(read_filter_keys)),
        );
        output.textures_delta.clear();
        actions.expect("one frame")
    }

    /// In the filter mode the marking keys tick their box – digits by their place, as when
    /// marking –, the arrows move the frame, `Space` and `Enter` act, Backspace shows all
    /// (`Del` means deleting everywhere else, so here it is nothing), `Esc` and `Ctrl+F` end
    /// it.
    #[test]
    fn the_filter_mode_reads_its_own_keys() {
        let plain = Modifiers::NONE;
        let one = |physical, logical| read_mode(vec![key(physical, logical, plain)], plain);
        assert_eq!(
            one(Key::Num4, Key::Quote),
            vec![Action::Tick(FilterKind::Stars(4))]
        );
        assert_eq!(
            one(Key::Num0, Key::Num0),
            vec![Action::Tick(FilterKind::Unrated)]
        );
        assert_eq!(
            one(Key::Num6, Key::Minus),
            vec![Action::Tick(FilterKind::Colour(Label::Red))]
        );
        assert_eq!(
            one(Key::X, Key::X),
            vec![Action::Tick(FilterKind::Rejected)]
        );
        assert_eq!(one(Key::V, Key::V), vec![Action::Tick(FilterKind::Pinned)]);
        assert_eq!(one(Key::S, Key::S), vec![Action::TickSelection]);
        assert_eq!(one(Key::Backspace, Key::Backspace), vec![Action::ShowAll]);
        assert!(one(Key::Delete, Key::Delete).is_empty());
        assert_eq!(one(Key::Space, Key::Space), vec![Action::Activate]);
        assert_eq!(one(Key::Enter, Key::Enter), vec![Action::Activate]);
        assert_eq!(one(Key::Escape, Key::Escape), vec![Action::Escape]);
        assert_eq!(
            one(Key::ArrowRight, Key::ArrowRight),
            vec![Action::Move(Step::Next)]
        );
        assert_eq!(
            one(Key::ArrowLeft, Key::ArrowLeft),
            vec![Action::Move(Step::Prev)]
        );
        assert_eq!(one(Key::Home, Key::Home), vec![Action::Move(Step::First)]);
        assert_eq!(one(Key::End, Key::End), vec![Action::Move(Step::Last)]);
        let ctrl = Modifiers::COMMAND;
        assert_eq!(
            read_mode(vec![key(Key::F, Key::F, ctrl)], ctrl),
            vec![Action::End]
        );
        // Shift+digits, Ctrl+arrows and keys the mode has no use for do nothing.
        let shift = Modifiers::SHIFT;
        assert!(read_mode(vec![key(Key::Num4, Key::Num4, shift)], shift).is_empty());
        assert!(read_mode(vec![key(Key::ArrowRight, Key::ArrowRight, ctrl)], ctrl).is_empty());
        assert!(one(Key::F, Key::F).is_empty());
    }
}
