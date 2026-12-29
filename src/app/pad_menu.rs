//! The gamepad's quick menu (*Start*; the owner's decisions of 2026-12-29): what has no button –
//! deleting the photo, full screen, the help's page of the buttons. The left stick chooses a row,
//! `A` runs it, `B` or *Start* close the menu. A switch leaves it open, anything else closes it.
//! The menu bar stays for the mouse; what ends in a text field or a system dialog has no row here.

use eframe::egui::{self, Key, Rect};

use crate::gamepad::Act;
use crate::i18n;
use crate::ui::help::Page;
use crate::ui::pad_menu::{self, Look, Row};
use crate::ui::viewer;

use super::CernoApp;
use super::command::{Command, Source};
use super::gate::Change;
use super::layer::Layer;

/// Its rows, top to bottom.
const ROWS: [Entry; 3] = [Entry::Delete, Entry::Fullscreen, Entry::Buttons];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entry {
    /// The photo shown; the 5 s countdown follows as always.
    Delete,
    Fullscreen,
    /// The help's gamepad page.
    Buttons,
}

impl CernoApp {
    fn pad_menu_row(&self, entry: Entry) -> Row {
        let t = i18n::t();
        let current = self.view.get(self.current).map(|path| path.as_path());
        let no_photo = current.is_none().then_some(t.no_match);
        let (label, look, disabled) = match entry {
            Entry::Delete => (
                t.selection_delete.to_owned(),
                Look::Plain,
                no_photo.or_else(|| self.menu_block(Change::Delete, current)),
            ),
            Entry::Fullscreen => (
                t.cmd_fullscreen.to_owned(),
                Look::Toggle(self.menu_bar.fullscreen),
                None,
            ),
            Entry::Buttons => (t.pad_buttons.to_owned(), Look::Plain, None),
        };
        Row {
            label,
            look,
            disabled,
        }
    }

    /// One button while the menu is open.
    pub(super) fn pad_menu_act(
        &mut self,
        ctx: &egui::Context,
        act: Act,
        source: Source,
        frames: &[viewer::Frame],
    ) {
        let Layer::PadMenu(cursor) = self.layer else {
            return;
        };
        let entry = ROWS[cursor.min(ROWS.len() - 1)];
        let last = ROWS.len() - 1;
        match act {
            Act::Up => {
                self.layer = Layer::PadMenu(if cursor == 0 { last } else { cursor - 1 });
            }
            Act::Down => {
                self.layer = Layer::PadMenu(if cursor >= last { 0 } else { cursor + 1 });
            }
            Act::Enter => self.run_pad_menu_row(ctx, entry, source, frames),
            Act::Back | Act::Menu => self.layer = Layer::None,
            _ => {}
        }
    }

    fn run_pad_menu_row(
        &mut self,
        ctx: &egui::Context,
        entry: Entry,
        source: Source,
        frames: &[viewer::Frame],
    ) {
        if self.pad_menu_row(entry).disabled.is_some() {
            return;
        }
        let command = match entry {
            Entry::Buttons => {
                self.layer = Layer::Help(Page::Gamepad);
                return;
            }
            Entry::Delete => {
                self.layer = Layer::None;
                Command::DeletePhoto
            }
            Entry::Fullscreen => Command::Fullscreen,
        };
        self.run(ctx, command, source, frames);
    }

    /// The keyboard while the menu is open: arrows, `Enter` and `Esc` do what the buttons do, and
    /// the photo's keys rest.
    pub(super) fn pad_menu_keys(&mut self, ctx: &egui::Context, frames: &[viewer::Frame]) {
        let acts: Vec<Act> = ctx.input(|i| {
            [
                (Key::ArrowUp, Act::Up),
                (Key::ArrowDown, Act::Down),
                (Key::Enter, Act::Enter),
                (Key::Escape, Act::Back),
            ]
            .into_iter()
            .filter(|(key, _)| i.key_pressed(*key))
            .map(|(_, act)| act)
            .collect()
        });
        for act in acts {
            self.pad_menu_act(ctx, act, Source::Keys, frames);
        }
    }

    pub(super) fn draw_pad_menu(
        &mut self,
        ctx: &egui::Context,
        window: Rect,
        frames: &[viewer::Frame],
    ) {
        let Layer::PadMenu(cursor) = self.layer else {
            return;
        };
        let rows = ROWS.map(|entry| self.pad_menu_row(entry));
        let area = self.uncovered(self.layout(window).area);
        let out = pad_menu::show(ctx, window, area, cursor, &rows);
        if let Some(index) = out.clicked {
            self.layer = Layer::PadMenu(index);
            self.run_pad_menu_row(ctx, ROWS[index], Source::Menu, frames);
        } else if out.close {
            self.layer = Layer::None;
        }
    }
}
