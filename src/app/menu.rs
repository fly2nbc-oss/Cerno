//! The menu bar's content and what its rows do (`ui/side_bar.rs` draws it), the list beside a
//! row, and everything drawn over the photos: the help page, the settings and the
//! confirmation cards.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Rect};

use crate::analysis::Status;
use crate::analysis::manifest::Pack;
use crate::i18n::{self, Lang};
use crate::loader::Lookup;
use crate::metadata::{Label, Rating};
use crate::ui::side_bar::{self, Item, Look, Section, Segment, Segments, Side};
use crate::ui::{confirm, help, palette, settings, viewer};

use super::command::{Advance, Command, Source, ZoomKeys};
use super::gate::Change;
use super::layer::Layer;
use super::{CLIP_OFFER_SHOWN, CernoApp};

/// The setting with the menu bar's open groups.
pub(super) const SIDE_BAR_OPEN: &str = "side_bar_open";

/// The groups of the menu bar, by the id their open state is saved under.
pub(super) const VISIBLE: &str = side_bar::FIRST_OPEN;
const FOLDER: &str = "folder";
const PINS: &str = "pins";
const FILTERS: &str = "filter";
const VIEW: &str = "view";
const SETTINGS: &str = "settings";

/// `Shift` in the menu bar's rows: its name takes the room the label needs ("Umschalt"). Everywhere
/// else the key has its name in the language.
const SHIFT: &str = "⇧";

/// What the list beside a row of the bar lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ListKind {
    /// *Edit elsewhere*: the system's programs, one picked by hand, the system's chooser.
    Editors,
    /// The filter mode (`Ctrl+F`): a box of the filter bar's choices – photos / videos / Top N,
    /// the camera, the sort –, below the box.
    Filter(super::filter_mode::Choices),
}

/// The list open beside a row of the bar, over the photo, or below a box of the filter bar.
pub(super) struct RowList {
    kind: ListKind,
    /// The row or box it opened from; `None`: `E` opened it, over the photo.
    at: Option<Rect>,
    /// The bar the row is in: a list opens on the side towards the photo.
    side: Side,
    state: palette::State,
}

impl RowList {
    /// A list of the filter mode, below a box of the filter bar.
    pub(super) fn is_filter(&self) -> bool {
        matches!(self.kind, ListKind::Filter(_))
    }
}

/// The menu bar's state; whether it shows is `Bars::side_bar`.
pub(super) struct MenuBar {
    /// Its open groups (saved as `side_bar_open`).
    pub(super) state: side_bar::State,
    /// The details panel's *Edit* tab: one list of rows, no groups to fold.
    pub(super) edit_state: side_bar::State,
    /// The counts of the groups (rejected in the folder, deleted on screen), refreshed
    /// with the view and at most every 300 ms – the bar shows them every frame.
    counts: BarCounts,
    /// The window is in full screen: *View ▸ Full screen* is ticked.
    pub(super) fullscreen: bool,
}

impl MenuBar {
    /// The saved open groups.
    pub(super) fn restore(db: &crate::db::Db) -> Self {
        Self {
            state: side_bar::State::restore(db.setting(SIDE_BAR_OPEN).as_deref()),
            edit_state: side_bar::State::default(),
            counts: BarCounts::default(),
            fullscreen: false,
        }
    }
}

/// The groups' counts – rejected photos of the folder, deleted ones shown – kept, so
/// the bar doesn't count every photo every frame (CER-34).
#[derive(Debug, Default)]
struct BarCounts {
    rejected: usize,
    deleted_shown: usize,
    /// The view it was counted for (when it was built), and when.
    counted: Option<(Instant, Instant)>,
}

impl BarCounts {
    /// Counted for the view built at `built`, less than `COUNTS_FRESH` before `now`.
    fn fresh(&self, built: Instant, now: Instant) -> bool {
        self.counted
            .is_some_and(|(counted_for, at)| counted_for == built && now - at < COUNTS_FRESH)
    }
}

/// The menu bar's *Zoom*: 100 % or the whole photo, like `Z`.
const ZOOM_TOGGLE: ZoomKeys = ZoomKeys {
    toggle: true,
    zoom_in: false,
    zoom_out: false,
    fit: false,
    actual: false,
};

/// How long a count may be old while the view stays the same (a mark changes the rejected
/// count without a new view).
const COUNTS_FRESH: Duration = Duration::from_millis(300);

/// What a confirmation card asks about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ConfirmAction {
    DownloadModel,
    /// ExifTool into the data folder (Windows).
    DownloadExifTool,
    ResetTaste,
    DeleteModels,
    /// The first start's question: may Cerno check for updates once a day?
    UpdateCheck,
    /// Every mark made in Cerno alone goes (`V`, CER-74).
    ClearPins,
    /// The check found the index damaged: rebuild it from what can be read.
    RepairIndex,
    /// Cerno is being closed while a photo show is written into a file.
    QuitExport,
    /// The run before ended badly (`app::crash`).
    Crashed,
}

impl CernoApp {
    /// Opens a confirmation card. `back_to`: the settings come back afterwards, on
    /// that section.
    pub(super) fn ask(&mut self, action: ConfirmAction, back_to: Option<settings::Section>) {
        self.layer = Layer::Confirm { action, back_to };
    }

    /// The question open now is about something that can't be brought back.
    pub(super) fn asks_for_danger(&self) -> bool {
        matches!(
            self.layer,
            Layer::Confirm {
                action: ConfirmAction::ResetTaste
                    | ConfirmAction::DeleteModels
                    | ConfirmAction::ClearPins
                    | ConfirmAction::QuitExport,
                ..
            }
        )
    }

    fn confirm_card(
        action: ConfirmAction,
        status: &Status,
        pins: usize,
        damage: usize,
        crashed: Option<&super::crash::Crashed>,
    ) -> confirm::Confirm<'static> {
        let t = i18n::t();
        match action {
            ConfirmAction::DownloadModel => {
                let missing = status.missing();
                let size = i18n::size(missing.iter().map(|pack| pack.bytes()).sum());
                confirm::Confirm {
                    title: t.download_title,
                    text: (t.download_text)(
                        missing.contains(&Pack::Clip),
                        missing.contains(&Pack::V25),
                        &size,
                    ),
                    confirm: t.btn_download,
                    cancel: t.btn_cancel,
                    danger: false,
                }
            }
            ConfirmAction::DownloadExifTool => confirm::Confirm {
                title: t.exiftool_title,
                text: (t.exiftool_text)(&i18n::size(crate::tools::EXIFTOOL.bytes)),
                confirm: t.btn_download,
                cancel: t.btn_cancel,
                danger: false,
            },
            ConfirmAction::ResetTaste => confirm::Confirm {
                title: t.confirm_reset_taste_title,
                text: t.confirm_reset_taste_text.to_owned(),
                confirm: t.btn_reset_taste,
                cancel: t.btn_cancel,
                danger: true,
            },
            ConfirmAction::DeleteModels => confirm::Confirm {
                title: t.confirm_delete_models_title,
                text: (t.confirm_delete_models_text)(&i18n::size(status.installed_bytes())),
                confirm: t.btn_delete_models,
                cancel: t.btn_cancel,
                danger: true,
            },
            ConfirmAction::UpdateCheck => confirm::Confirm {
                title: t.update_ask_title,
                text: t.update_ask_text.to_owned(),
                confirm: t.btn_update_yes,
                cancel: t.btn_update_no,
                danger: false,
            },
            ConfirmAction::ClearPins => confirm::Confirm {
                title: t.confirm_clear_pins_title,
                text: (t.confirm_clear_pins_text)(pins),
                confirm: t.btn_clear_pins,
                cancel: t.btn_cancel,
                danger: false,
            },
            ConfirmAction::RepairIndex => confirm::Confirm {
                title: t.confirm_repair_index_title,
                text: (t.confirm_repair_index_text)(damage),
                confirm: t.btn_repair_index,
                cancel: t.btn_cancel,
                danger: false,
            },
            ConfirmAction::QuitExport => confirm::Confirm {
                title: t.export_quit_title,
                text: t.export_quit_text.to_owned(),
                confirm: t.btn_quit_anyway,
                cancel: t.export_quit_no,
                danger: true,
            },
            ConfirmAction::Crashed => confirm::Confirm {
                title: t.crash_title,
                text: crashed.map(super::crash::Crash::text).unwrap_or_default(),
                confirm: if crashed.is_some_and(|c| c.kind == super::crash::Kind::GpuThisRun) {
                    t.btn_keep_cpu
                } else {
                    t.about_open_data
                },
                cancel: t.btn_crash_close,
                danger: false,
            },
        }
    }

    fn carry_out(&mut self, ctx: &egui::Context, action: ConfirmAction) {
        match action {
            ConfirmAction::DownloadExifTool => self.download_exiftool(ctx),
            ConfirmAction::DownloadModel => {
                // Asked for: no hint about the models any more.
                self.db.put_setting(CLIP_OFFER_SHOWN, "1");
                self.analyzer.download_missing();
            }
            ConfirmAction::ResetTaste => self.analyzer.reset_taste_learning(),
            ConfirmAction::DeleteModels => self.analyzer.delete_installed_models(),
            ConfirmAction::UpdateCheck => self.answer_update_question(true),
            ConfirmAction::ClearPins => self.clear_pins(ctx),
            ConfirmAction::RepairIndex => self.repair_index(),
            ConfirmAction::QuitExport => self.quit_export(ctx),
            ConfirmAction::Crashed => self.answer_crash(ctx),
        }
    }

    /// The help page, always on its shortcuts (`H`, `F1`, the button, the menu).
    pub(super) fn open_help(&mut self) {
        self.layer = Layer::Help(help::Page::Keys);
    }

    /// A card (the settings, a confirmation) or the faces grid is open: keys and the photo's mouse
    /// handling pause.
    pub(super) fn modal_open(&self) -> bool {
        self.layer.is_card() || self.viewer.faces.grid_open
    }

    /// Help page, menus, cards, the settings and a confirmation – in this order, the last on top.
    pub(super) fn draw_overlays(
        &mut self,
        ctx: &egui::Context,
        window: Rect,
        frames: &[viewer::Frame],
    ) {
        if self.viewer.faces.grid_open {
            let area = self.uncovered(self.layout(window).area);
            let state = self.faces_of_current(ctx);
            let out = crate::ui::faces::grid(ctx, area, &state.shown());
            if let Some(face) = out.clicked {
                self.click(ctx, Command::ZoomToFace(face));
            } else if out.close {
                self.viewer.faces.grid_open = false;
            }
        }
        if let Layer::Help(page) = self.layer {
            let out = help::overlay(ctx, window, page, i18n::t(), self.gamepad.scale);
            if out.language {
                self.click(ctx, Command::NextLanguage);
            }
            if let Some(page) = out.page
                && let Layer::Help(shown) = &mut self.layer
            {
                *shown = page;
            }
            if out.close {
                self.layer.close_if(Layer::is_help);
            }
        }
        // The list beside a row of the menu bar or over the photo: a pick runs; Esc or a click
        // beside it closes it.
        if self.layer.is_list()
            && let Layer::List(mut list) = std::mem::take(&mut self.layer)
        {
            let placement = match (list.at, list.kind) {
                (Some(field), ListKind::Filter(_)) => palette::Placement::Below(field),
                (Some(row), _) if list.side == Side::Right => palette::Placement::Before(row),
                (Some(row), _) => palette::Placement::Beside(row),
                (None, _) => palette::Placement::Over(self.uncovered(self.layout(window).area)),
            };
            let entries = match list.kind {
                ListKind::Editors => self.editor_rows(),
                ListKind::Filter(choices) => self.filter_choice_rows(choices),
            };
            let out = palette::show(ctx, window, &mut list.state, &entries, placement);
            // A filter box's list closes with the pick, like the box's own list.
            let picked = matches!(list.kind, ListKind::Filter(_)) && out.run.is_some();
            if !out.close && !picked {
                self.layer = Layer::List(list);
            }
            if let Some(action) = out.run {
                self.run(ctx, action, Source::Menu, frames);
            }
        }
        self.draw_pad_menu(ctx, window, frames);
        self.draw_name_list_card(ctx, window);
        self.draw_keywords_card(ctx, window);
        self.draw_camera_time_card(ctx, window);
        self.draw_rename_card(ctx, window);
        self.draw_show_card(ctx, window);
        self.draw_unsaved_card(ctx, window);
        self.draw_settings(ctx, window, frames);
        if let Layer::Confirm { action, back_to } = self.layer
            && let Some(yes) = confirm::show(
                ctx,
                window,
                &Self::confirm_card(
                    action,
                    &self.analyzer.status(),
                    self.pins.len(),
                    self.index_care.damage,
                    self.crash.shown.as_ref(),
                ),
            )
        {
            self.layer = back_to.map_or(Layer::None, Layer::Settings);
            if yes {
                self.carry_out(ctx, action);
            } else if action == ConfirmAction::UpdateCheck {
                // *No* is an answer too: the question doesn't come again.
                self.answer_update_question(false);
            }
        }
    }

    /// The menu bar: the groups by what they reach (the owner's decision E6 of 2026-12-29) – the
    /// photos shown or the selection, the whole folder, the pins of every folder –, then the
    /// filters with a card, the view and the settings. Their titles say how many photos, never the
    /// rows (E7, the owner's word of 2026-12-29). *Open folder* is the folder tab's first line and *This
    /// photo* the details panel's *Edit* tab (CER-89). Switches show a box, choices a tick; rows
    /// that can't run now are greyed out with the reason as their tooltip. Without a folder only
    /// the settings.
    pub(super) fn side_bar_content(&self) -> side_bar::Bar<Command> {
        let t = i18n::t();
        let mut sections = Vec::new();
        let section =
            |id, title: &str, count: Option<String>, rows: Vec<palette::Row<Command>>| Section {
                id,
                title: title.to_owned(),
                count,
                items: rows.into_iter().map(Item::Row).collect(),
            };
        if self.folder_open() {
            let (title, count) = if self.has_selection() {
                let shown = self.selected_shown().len();
                let count = match self.selected_hidden() {
                    0 => shown.to_string(),
                    hidden => format!("{shown} · {}", (t.menu_hidden)(hidden)),
                };
                (t.menu_selection, count)
            } else {
                (t.menu_visible, self.shown_count().to_string())
            };
            let mut rows = self.bulk_rows();
            rows.extend(self.selection_rows());
            sections.push(section(VISIBLE, title, Some(count), rows));
            sections.push(section(
                FOLDER,
                t.menu_folder,
                None,
                self.whole_folder_rows(),
            ));
            let pins = Some(self.pins.len().to_string());
            sections.push(section(PINS, t.menu_pins, pins, self.pin_rows()));
            sections.push(section(FILTERS, t.menu_filter, None, filter_rows()));
            sections.push(Section {
                id: VIEW,
                title: t.menu_view.to_owned(),
                count: None,
                items: self.view_items(),
            });
        }
        sections.push(Section {
            id: SETTINGS,
            title: t.menu_settings.to_owned(),
            count: None,
            items: self.settings_items(),
        });
        side_bar::Bar {
            top: Vec::new(),
            sections,
        }
    }

    /// The details panel's *Edit* tab (CER-89): the current photo's rows, one under the other.
    pub(super) fn edit_tab_content(&self) -> side_bar::Bar<Command> {
        side_bar::Bar {
            top: self.photo_items(),
            sections: Vec::new(),
        }
    }

    /// "This photo": stars, colour, rejection, the edits, undo, edit elsewhere, deleting.
    /// The stars are in the info bar, the comment and keywords in Details › Description.
    fn photo_items(&self) -> Vec<Item<Command>> {
        use palette::Row;
        let t = i18n::t();
        let key = |k: &str| Some(k.to_owned());
        let current = self.view.get(self.current).map(PathBuf::as_path);
        let edit = self.menu_block(Change::Edit, current);
        let rewrite = self.menu_block(Change::Rewrite, current);
        let mark = self.menu_block(Change::Mark, current);
        let image = match self.loader.get(self.current) {
            Lookup::Ready(image) => Some(image),
            _ => None,
        };
        let rating = current.map_or(Rating::Unrated, |path| {
            self.rating_of(path, image.as_deref())
        });
        let colour = current.and_then(|path| self.label_of(path, image.as_deref()));
        // A pair's edits change the JPEG alone; the rows say so.
        let paired = current.is_some_and(|path| self.folder.pairs.raw(path).is_some());
        let jpeg_only = |row: Row<Command>| {
            if paired {
                row.hint(t.pair_edit_jpeg_only)
            } else {
                row
            }
        };

        // The stars, like the filter bar's boxes: none, then 1–5 (the user's wish of
        // 2026-10-10 – also here for completeness, beside the info bar's stars). A rejected
        // photo has none of them on.
        let mut stars = vec![Segment {
            action: Command::SetRating(Rating::Unrated, Advance::No),
            look: Look::NoStars,
            tooltip: format!("{} (0)", t.filter_unrated),
            on: rating == Rating::Unrated,
        }];
        stars.extend((1..=5).map(|n| Segment {
            action: Command::SetRating(Rating::Stars(n), Advance::No),
            look: Look::Text(format!("{n}★")),
            tooltip: format!("{} ({n})", (t.filter_stars)(n)),
            on: rating == Rating::Stars(n),
        }));

        // "No colour" first, like the filter bar's colours; each with its key (purple has none).
        let mut colours = vec![Segment {
            action: Command::SetLabel(None, Advance::No),
            look: Look::NoColour,
            tooltip: t.label_none.to_owned(),
            on: colour.is_none(),
        }];
        colours.extend(
            [
                (Label::Red, Some("6")),
                (Label::Yellow, Some("7")),
                (Label::Green, Some("8")),
                (Label::Blue, Some("9")),
                (Label::Purple, None),
            ]
            .into_iter()
            .map(|(label, digit)| {
                let name = i18n::label_name(label);
                Segment {
                    action: Command::ToggleLabel(label, Advance::No),
                    look: Look::Swatch(crate::theme::label_color(label)),
                    tooltip: match digit {
                        Some(digit) => format!("{name} ({digit})"),
                        None => name.to_owned(),
                    },
                    on: colour == Some(label),
                }
            }),
        );
        let turns = Segments {
            label: t.bar_rotate.to_owned(),
            shortcut: None,
            segments: vec![
                Segment {
                    action: Command::Rotate(false),
                    look: Look::Turn(false),
                    tooltip: format!("{} ({}+←)", t.cmd_rotate_ccw, t.key_ctrl),
                    on: false,
                },
                Segment {
                    action: Command::Rotate(true),
                    look: Look::Turn(true),
                    tooltip: format!("{} ({}+→)", t.cmd_rotate_cw, t.key_ctrl),
                    on: false,
                },
            ],
            disabled: rewrite,
        };
        vec![
            Item::Segments(Segments {
                label: t.bar_stars.to_owned(),
                shortcut: None,
                segments: stars,
                disabled: mark,
            }),
            Item::Segments(Segments {
                label: t.bar_colour.to_owned(),
                shortcut: None,
                segments: colours,
                disabled: mark,
            }),
            Item::Row(
                Row::new(Command::ToggleReject(Advance::No), t.cmd_reject, key("X"))
                    .toggle(rating == Rating::Rejected)
                    .disabled(mark),
            ),
            // Pinning is a mark too: right behind the others (CER-81).
            Item::Row(
                Row::new(Command::Pin(Advance::No), t.cmd_pin, key("V"))
                    .hint(t.pin_filter_hint)
                    .toggle(current.is_some_and(|path| self.is_pinned(path)))
                    .disabled(self.menu_block(Change::Pin, current)),
            ),
            Item::Row(jpeg_only(
                Row::new(Command::Crop, t.cmd_crop, key("R")).disabled(edit),
            )),
            Item::Segments(turns),
            Item::Row(self.undo_menu_row()),
            Item::List(
                Row::new(Command::EditList, t.menu_external, key("E"))
                    .disabled(self.menu_block(Change::External, current)),
            ),
            Item::Row(
                Row::new(Command::Rename { all: false }, t.cmd_rename, key("F2"))
                    .disabled(self.rename_block(current)),
            ),
            Item::Row(
                Row::new(Command::Reveal, t.reveal(), None).disabled(self.reveal_block(current)),
            ),
            Item::Row(
                Row::new(Command::AlignCamera, t.bar_align_camera, None)
                    .hint(t.align_camera_hint)
                    .disabled(self.align_block()),
            ),
            Item::Row(
                Row::new(
                    Command::DeletePhoto,
                    t.selection_delete,
                    Some(t.key_delete.to_owned()),
                )
                .disabled(self.menu_block(Change::Delete, current)),
            ),
        ]
    }

    /// *Undo* as a row, naming what it takes back.
    pub(super) fn undo_menu_row(&self) -> palette::Row<Command> {
        use palette::Row;
        let t = i18n::t();
        let current = self.view.get(self.current).map(PathBuf::as_path);
        let rewrite = self.menu_block(Change::Rewrite, current);
        // What `Ctrl+Z` does, in its order (`editing::undo_target`): bring back a deletion
        // that counts down, put back the deleted photo shown, take back the session's newest
        // mark or edit – the row names it – or put back an original kept before.
        if self.deletions.countdown(Instant::now()).is_some() {
            Row::new(Command::Undo, t.cmd_undo, Some(i18n::with_ctrl("Z")))
        } else if current.is_some_and(|path| self.is_deleted(path)) {
            Row::new(Command::Restore, t.cmd_restore, Some(i18n::with_ctrl("Z")))
        } else if let Some((label, block)) = self.undo_row() {
            Row::new(Command::Undo, label, Some(i18n::with_ctrl("Z"))).disabled(block)
        } else {
            Row::new(Command::Undo, t.cmd_undo, Some(i18n::with_ctrl("Z"))).disabled(rewrite)
        }
    }

    /// The whole folder, whatever the filter shows: the rejected photos and the camera clocks.
    fn whole_folder_rows(&self) -> Vec<palette::Row<Command>> {
        use palette::Row;
        let t = i18n::t();
        let rejected = self.menu_bar.counts.rejected;
        vec![
            Row::new(Command::CameraTime, t.menu_camera_time, None)
                .hint(t.camera_time_intro)
                .disabled(self.folder.collection.then_some(t.pins_folder_only)),
            Row::new(Command::DeleteRejected, t.cmd_delete_rejected, None)
                .hint(t.delete_rejected_hint)
                .disabled(
                    self.menu_block(Change::Delete, None)
                        .or((rejected == 0).then_some(t.bar_none_rejected)),
                ),
        ]
    }

    /// The pins of every folder: the collection, and letting all of them go.
    fn pin_rows(&self) -> Vec<palette::Row<Command>> {
        use palette::Row;
        let t = i18n::t();
        let none = self.pins.is_empty().then_some(t.pins_none);
        vec![
            Row::new(Command::OpenPins, t.cmd_open_pins, Some("Alt+V".to_owned()))
                .hint(t.pins_hint)
                .toggle(self.folder.collection)
                .disabled(none),
            Row::new(
                Command::ClearPins,
                t.cmd_clear_pins,
                Some(i18n::with_ctrl(&format!("{SHIFT}+V"))),
            )
            .hint(t.pin_filter_hint)
            .disabled(none),
        ]
    }

    /// The selection's own rows (CER-89): select every photo shown, let it go.
    pub(super) fn selection_rows(&self) -> Vec<palette::Row<Command>> {
        use palette::Row;
        let t = i18n::t();
        let none = (!self.has_selection()).then_some(t.selection_none);
        vec![
            Row::new(
                Command::SelectAll,
                t.cmd_select_all,
                Some(i18n::with_ctrl("A")),
            )
            .hint(t.selection_hint)
            .disabled(self.view.is_empty().then_some(t.no_match)),
            Row::new(
                Command::ClearSelection,
                t.cmd_clear_selection,
                Some("Esc".to_owned()),
            )
            .disabled(none),
        ]
    }

    /// "View": zoom, the split view, compare and the four-up view, the check overlay's three
    /// modes, full screen. The bars' switches are buttons in the info bar.
    fn view_items(&self) -> Vec<Item<Command>> {
        use crate::overlay::Mode;
        use palette::Row;
        let t = i18n::t();
        let key = |k: &str| Some(k.to_owned());
        let overlay = Segments {
            label: t.menu_overlay.to_owned(),
            shortcut: Some("O"),
            segments: [
                (Mode::Off, t.overlay_off, t.overlay_off),
                (
                    Mode::Sharpness,
                    t.bar_overlay_sharpness,
                    t.overlay_sharpness,
                ),
                (Mode::Exposure, t.bar_overlay_exposure, t.overlay_exposure),
            ]
            .into_iter()
            .map(|(mode, short, name)| Segment {
                action: Command::SetOverlay(mode),
                look: Look::Text(short.to_owned()),
                tooltip: format!("{name} (O)"),
                on: self.viewer.overlay == mode,
            })
            .collect(),
            disabled: None,
        };
        vec![
            Item::Row(
                Row::new(Command::Zoom(ZOOM_TOGGLE), t.cmd_zoom, key("Z"))
                    .toggle(self.viewer.zoom.is_zoomed()),
            ),
            Item::Row(
                Row::new(Command::Split, t.cmd_split, Some("Alt+C".to_owned()))
                    .toggle(self.viewer.split),
            ),
            Item::Row(
                Row::new(Command::Compare, t.cmd_compare, key("C"))
                    .toggle(self.viewer.pinned.is_some()),
            ),
            Item::Row(
                Row::new(Command::Quad, t.cmd_quad, Some(format!("{SHIFT}+C")))
                    .toggle(self.viewer.quad.is_some()),
            ),
            Item::Segments(overlay),
            Item::Row(
                Row::new(Command::Fullscreen, t.cmd_fullscreen, key("F11"))
                    .toggle(self.menu_bar.fullscreen),
            ),
        ]
    }

    /// "Settings": the two switches that change while sorting photos, and the window with all of
    /// them (`Ctrl+,`); a newer release's page last, while there is one.
    fn settings_items(&self) -> Vec<Item<Command>> {
        use palette::Row;
        let t = i18n::t();
        let mut items = vec![
            Item::Row(self.auto_advance_row()),
            Item::Row(
                Row::new(
                    Command::Subfolders,
                    t.cmd_subfolders,
                    Some(i18n::with_ctrl("U")),
                )
                .toggle(self.folder.subfolders)
                .disabled(self.folder.collection.then_some(t.pins_folder_only)),
            ),
            // It opens a card, as the dots say.
            Item::Row(Row::new(
                Command::Settings,
                format!("{} …", t.menu_settings),
                Some(i18n::with_ctrl(",")),
            )),
        ];
        // Nothing is downloaded by Cerno: the row opens the release's page in the browser.
        if let Some(version) = self.updates.newer() {
            let label = (t.cmd_update_download)(&version.to_string());
            items.push(Item::Row(Row::new(Command::OpenRelease, label, None)));
        }
        items
    }

    fn auto_advance_row(&self) -> palette::Row<Command> {
        let t = i18n::t();
        palette::Row::new(Command::AutoAdvance, t.cmd_auto_advance, None)
            .toggle(self.marks.auto_advance)
            .hint(t.auto_advance_hint)
    }

    /// The switches of a section of the settings; *AI models*, *Data* and *About Cerno* have
    /// none.
    pub(super) fn settings_switches(
        &self,
        section: settings::Section,
    ) -> Vec<palette::Row<Command>> {
        use palette::Row;
        let t = i18n::t();
        match section {
            settings::Section::General => vec![
                Row::new(Command::Resume, t.cmd_resume, None)
                    .toggle(self.folder.resume)
                    .hint(t.resume_setting_hint),
                Row::new(Command::UpdateCheck, t.cmd_update_check, None)
                    .toggle(self.updates.enabled)
                    .hint(t.update_check_hint),
            ],
            settings::Section::Photos => vec![
                Row::new(Command::Pairs, t.cmd_pairs, None)
                    .toggle(self.folder.pair_mode)
                    .hint(t.pairs_hint),
                Row::new(Command::LivePairs, t.cmd_live_pairs, None)
                    .toggle(self.folder.live_mode)
                    .hint(t.live_pairs_hint),
            ],
            // There is nothing to switch without a gamepad.
            settings::Section::Marking => vec![
                self.auto_advance_row(),
                Row::new(Command::GamepadAdvance, t.cmd_pad_advance, None)
                    .toggle(self.gamepad.advance)
                    .hint(t.pad_advance_hint)
                    .disabled((!self.gamepad.is_connected()).then_some(t.pad_none)),
            ],
            settings::Section::Models => {
                let row = Row::new(Command::AnalysisOnCpu, t.cmd_analysis_cpu, None)
                    .hint(t.analysis_cpu_hint);
                // Only Windows (DirectML) and the experimental WebGPU build use the card.
                #[cfg(any(windows, feature = "webgpu"))]
                let row = row.toggle(self.crash.on_cpu);
                #[cfg(not(any(windows, feature = "webgpu")))]
                let row = row.toggle(true).disabled(Some(t.analysis_cpu_fixed));
                vec![row]
            }
            settings::Section::Data | settings::Section::About => Vec::new(),
        }
    }

    pub(super) fn open_settings(&mut self, section: settings::Section) {
        self.layer = Layer::Settings(section);
        self.exiftool_card_opens();
    }

    /// The settings (`Ctrl+,`), and what was clicked in them.
    fn draw_settings(&mut self, ctx: &egui::Context, window: Rect, frames: &[viewer::Frame]) {
        let Layer::Settings(section) = self.layer else {
            return;
        };
        let out = settings::show(
            ctx,
            window,
            &settings::View {
                section,
                languages: language_rows(),
                switches: self.settings_switches(section),
                update: &self.update_line(),
                status: &self.analyzer.status(),
                exiftool: &self.exiftool_row(),
                index: &self.index_row(),
            },
        );
        if let Some(section) = out.section {
            self.open_settings(section);
        }
        if out.close {
            self.layer = Layer::None;
        }
        if out.check_updates {
            self.click(ctx, Command::CheckUpdatesNow);
        }
        if out.models.check_index {
            self.check_index();
        }
        if out.models.open_data_folder {
            self.click(ctx, Command::OpenDataFolder);
        }
        for (asked, action) in [
            (
                out.models.download_exiftool,
                ConfirmAction::DownloadExifTool,
            ),
            (out.models.download, ConfirmAction::DownloadModel),
            (out.models.reset_taste, ConfirmAction::ResetTaste),
            (out.models.delete_models, ConfirmAction::DeleteModels),
        ] {
            if asked {
                self.ask(action, Some(section));
            }
        }
        if let Some(command) = out.run {
            self.run(ctx, command, Source::Menu, frames);
        }
    }

    /// "Edit elsewhere": the programs the system offers for the photo's type (the remembered
    /// one ticked, with `E`), one picked by hand, the system's chooser. Picking one opens the
    /// photo there.
    fn editor_rows(&self) -> Vec<palette::Row<Command>> {
        use palette::Row;
        let t = i18n::t();
        let current = self.view.get(self.current).map(PathBuf::as_path);
        let block = self.menu_block(Change::External, current);
        let remembered = self.external.remembered.as_ref();
        let listed = self.editors_for_current();
        let mut rows = Vec::new();
        if let Some(editor) = remembered
            && !listed.iter().any(|e| e.id == editor.id)
        {
            rows.push(
                Row::new(
                    Command::EditRemembered,
                    editor.name.clone(),
                    Some("E".into()),
                )
                .choice(true)
                .disabled(block),
            );
        }
        for (index, editor) in listed.iter().enumerate() {
            let chosen = remembered.is_some_and(|r| r.id == editor.id);
            rows.push(
                Row::new(
                    Command::EditWith(index),
                    editor.name.clone(),
                    chosen.then(|| "E".to_owned()),
                )
                .choice(chosen)
                .disabled(block),
            );
        }
        rows.push(Row::new(Command::EditWithOther, t.external_other, None).disabled(block));
        // Linux has no chooser to call: `xdg-open` starts the default program.
        let chooser = if cfg!(windows) {
            t.external_chooser
        } else {
            t.external_default
        };
        rows.push(Row::new(Command::EditWithChooser, chooser, None).disabled(block));
        rows
    }

    /// `E` before a program is remembered: the programs' list over the photo (the user's
    /// decision of 2026-10-10 – the menu bar is for the mouse).
    pub(super) fn open_editors_list(&mut self) {
        self.open_row_list(ListKind::Editors, None);
    }

    /// The list beside a row of the bar. "Edit elsewhere" asks the system for its programs
    /// now, once per file type.
    pub(super) fn open_row_list(&mut self, kind: ListKind, at: Option<Rect>) {
        if kind == ListKind::Editors {
            self.prepare_editors();
        }
        // Opened by `E`: that press typed an "e" too, which is not the list's letter. A filter
        // box's list opens with `Space` or `Enter`, which the list would take as a pick.
        let state = if at.is_none() || matches!(kind, ListKind::Filter(_)) {
            palette::State::opened_by_key()
        } else {
            palette::State::default()
        };
        self.layer = Layer::List(RowList {
            kind,
            at,
            side: Side::Left,
            state,
        });
    }

    /// The sort box's list (tests: it asks the system for nothing).
    #[cfg(test)]
    pub(super) fn open_a_list(&mut self) {
        let sort = ListKind::Filter(super::filter_mode::Choices::Sort);
        self.open_row_list(sort, Some(Rect::NOTHING));
    }

    /// The menu bar, and what its rows ran.
    pub(super) fn draw_side_bar(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        frames: &[viewer::Frame],
    ) {
        let ctx = ui.ctx().clone();
        self.refresh_bar_counts();
        let bar = self.side_bar_content();
        let out = side_bar::show(
            ui,
            rect,
            &mut self.menu_bar.state,
            &bar,
            Side::Left,
            "side-bar",
        );
        if out.folded {
            self.db
                .put_setting(SIDE_BAR_OPEN, &self.menu_bar.state.saved());
        }
        self.run_bar_row(&ctx, &out, Side::Left, frames);
    }

    /// The details panel's *Edit* tab, and what its rows ran.
    pub(super) fn draw_edit_tab(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        frames: &[viewer::Frame],
    ) {
        let ctx = ui.ctx().clone();
        let bar = self.edit_tab_content();
        let out = side_bar::show(
            ui,
            rect,
            &mut self.menu_bar.edit_state,
            &bar,
            Side::Right,
            "edit-tab",
        );
        self.run_bar_row(&ctx, &out, Side::Right, frames);
    }

    /// A row of the menu bar or the *Edit* tab clicked: a row with a list opens it beside the
    /// row – on the side towards the photo – anything else runs.
    fn run_bar_row(
        &mut self,
        ctx: &egui::Context,
        out: &side_bar::Output<Command>,
        side: Side,
        frames: &[viewer::Frame],
    ) {
        let Some(action) = out.run else {
            return;
        };
        let kind = match action {
            Command::EditList => ListKind::Editors,
            _ => return self.run(ctx, action, Source::Menu, frames),
        };
        let Some(row) = out.row else {
            return self.run(ctx, action, Source::Menu, frames);
        };
        self.open_row_list(kind, Some(row));
        if let Layer::List(list) = &mut self.layer {
            list.side = side;
        }
    }

    /// The groups' counts, again when the view changed and at most every 300 ms.
    fn refresh_bar_counts(&mut self) {
        let now = Instant::now();
        if self.menu_bar.counts.fresh(self.browse.view_built, now) {
            return;
        }
        self.menu_bar.counts.rejected = self.rejected().len();
        self.menu_bar.counts.deleted_shown = self.deleted_shown();
        self.menu_bar.counts.counted = Some((self.browse.view_built, now));
    }

    /// The photos shown that can be acted on: deleted ones (the 🗑 box) only go back.
    fn shown_count(&self) -> usize {
        self.view
            .len()
            .saturating_sub(self.menu_bar.counts.deleted_shown)
    }

    /// What acts on many photos at once: the photos the filter shows or – while some are
    /// selected – the selected ones it shows (CER-89); the group's title says which. Harmless
    /// first: copy, move, rename, pin, then delete and put back. Every row is always there –
    /// greyed out with the reason when it has nothing to do – so nothing moves under the pointer.
    pub(super) fn bulk_rows(&self) -> Vec<palette::Row<Command>> {
        use palette::Row;
        let t = i18n::t();
        let transfer = if self.transfers.is_busy() {
            Some(t.transfer_busy)
        } else {
            self.menu_block(Change::Transfer, None)
        };
        let delete = self.menu_block(Change::Delete, None);
        let deleted = self.menu_bar.counts.deleted_shown;
        let selected = self.has_selection().then(|| self.selected_shown().len());
        let shown = selected.unwrap_or_else(|| self.shown_count());
        let hint = |plain: &'static str| selected.map_or(plain, |_| t.sel_bulk_hint);
        let none = (shown == 0).then_some(if selected.is_some() {
            t.selection_all_hidden
        } else {
            t.no_match
        });
        // Top N shows the best photos: deleting what it shows would delete exactly those. A
        // selection among them is the user's own choice.
        let delete_shown = if selected.is_some() {
            delete
        } else {
            delete.or(self.options.top.map(|_| t.bulk_delete_top))
        };
        vec![
            Row::new(
                Command::Show,
                format!("{} …", t.cmd_show),
                Some("T".to_owned()),
            )
            .hint(t.show_hint)
            .disabled(none),
            Row::new(Command::Copy, t.bulk_copy, None)
                .hint(hint(t.transfer_copy_cmd))
                .disabled(transfer.or(none)),
            Row::new(Command::Move, t.bulk_move, None)
                .hint(hint(t.transfer_move_cmd))
                .disabled(transfer.or(none)),
            Row::new(
                Command::Rename { all: true },
                t.cmd_rename_all,
                Some(format!("{SHIFT}+F2")),
            )
            .disabled(self.rename_block(None).or(none)),
            // It pins the selected photos shown: without a selection there is `V`.
            Row::new(Command::PinSelection, t.cmd_pin_selection, None)
                .hint(t.pin_filter_hint)
                .disabled(if selected.is_none() {
                    Some(t.selection_none)
                } else {
                    none.or_else(|| self.menu_block(Change::Pin, None))
                }),
            Row::new(Command::DeleteSelection, t.bulk_delete, None)
                .hint(hint(t.bulk_delete_hint))
                .disabled(delete_shown.or(none)),
            Row::new(Command::RestoreShown, t.bulk_restore, None)
                .hint(t.bulk_restore_hint)
                .disabled((deleted == 0).then_some(t.bar_none_deleted)),
        ]
    }

    /// Why renaming `path` – or, without one, the photos shown – is greyed out.
    fn rename_block(&self, path: Option<&std::path::Path>) -> Option<&'static str> {
        if self.transfers.is_busy() {
            Some(i18n::t().transfer_busy)
        } else {
            self.menu_block(Change::Rename, path)
        }
    }
}

/// The filters with a card of their own; sort, Top N and the boxes are in the filter bar.
fn filter_rows() -> Vec<palette::Row<Command>> {
    let t = i18n::t();
    vec![
        palette::Row::new(Command::NameList, t.menu_name_list, None).hint(t.name_list_intro),
        palette::Row::new(Command::Keywords, t.menu_keywords, None).hint(t.keywords_intro),
    ]
}

/// The languages, the current one ticked (*Settings ▸ General*).
fn language_rows() -> Vec<palette::Row<Command>> {
    Lang::ALL
        .into_iter()
        .map(|lang| {
            palette::Row::new(Command::Language(lang), lang.name(), None)
                .choice(i18n::current() == lang)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every language is in the list once, and only the current one is ticked.
    #[test]
    fn the_language_list_ticks_the_current_one() {
        let rows = language_rows();
        assert_eq!(rows.len(), Lang::ALL.len());
        let ticked = rows
            .iter()
            .filter(|row| row.mark == palette::Mark::Choice(true))
            .count();
        assert_eq!(ticked, 1);
    }

    /// The counts hold for one view and a short while.
    #[test]
    fn bar_counts_go_stale_with_a_new_view_or_time() {
        let built = Instant::now();
        let mut counts = BarCounts::default();
        assert!(!counts.fresh(built, built), "never counted");
        counts.counted = Some((built, built));
        assert!(counts.fresh(built, built + COUNTS_FRESH / 2));
        assert!(!counts.fresh(built, built + COUNTS_FRESH));
        assert!(!counts.fresh(built + COUNTS_FRESH, built), "another view");
    }
}
