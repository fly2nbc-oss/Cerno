//! What a key, a row of the menu bar or a click asks for, and carrying it out. One frame's
//! keys become commands in a fixed order (`KeyInput::commands`); the menu bar's rows and the
//! list beside them carry one; the bars, the filmstrip, the grid and what lies over the photo
//! give one for a click. [`CernoApp::run`] carries one out guarded: a panic becomes the
//! *internal error* notice instead of the end of Cerno.

use std::time::Instant;

use eframe::egui::{self, ViewportCommand};

use crate::i18n::{self, Lang};
use crate::metadata::{Label, Rating};
use crate::overlay;
use crate::transfer::Mode as TransferMode;
use crate::ui::details::DetailsTab;
use crate::ui::icons::Panel;
use crate::ui::info_bar::View;
use crate::ui::settings::Section;
use crate::ui::viewer;

use super::CernoApp;
use super::keys::{Escapable, Escape, escape_target};
use super::layer::Layer;
use super::menu::ConfirmAction;
use super::notice::Notice;
use super::video::VideoKeys;

/// Zoom step for `+`/`-`.
const ZOOM_STEP: f32 = 1.25;

/// Whether a mark moves on to the next photo afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Advance {
    /// As the auto-advance switch says (the plain keys).
    Setting,
    /// Always (the keys with Shift).
    Yes,
    /// Never (the menu bar, the info bar's stars).
    No,
}

/// Where a command comes from. Keys, the gamepad and the menu bar let the grid step aside for what needs the
/// photo; the zoom keys act on the photo under the pointer, the menu's zoom on the current one, the
/// gamepad's on its face or sharpest spot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Keys,
    Menu,
    Mouse,
    Gamepad,
}

/// The zoom keys of one frame (in the grid `+`/`−` size the cells instead).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct ZoomKeys {
    /// `Z`: 100 % at the pointer, or the whole photo again.
    pub(super) toggle: bool,
    /// `+`/`−`, with or without Ctrl.
    pub(super) zoom_in: bool,
    pub(super) zoom_out: bool,
    /// `Ctrl+0`: the whole photo.
    pub(super) fit: bool,
    /// `Ctrl+1`: 100 %.
    pub(super) actual: bool,
}

impl ZoomKeys {
    fn any(self) -> bool {
        self.toggle || self.zoom_in || self.zoom_out || self.fit || self.actual
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Command {
    // Going through the photos.
    Next,
    Prev,
    /// Page Down / Page Up: one photo on, in the grid one screen, in the scene view a scene.
    PageDown,
    PageUp,
    /// `↓` (`down`) or `↑`: a row in the grid, the scene view and the four-up view.
    Row {
        down: bool,
    },
    First,
    Last,
    /// A click on a cell of the filmstrip, its wheel, a browse arrow.
    GoTo {
        index: usize,
        direction: isize,
    },
    /// A click on a cell of the grid: the cursor goes there without scrolling.
    PickInGrid(usize),
    /// A double click on a cell of the grid: that photo, alone.
    OpenFromGrid(usize),
    /// `Space` and the video keys: on a video shown alone they act on it, elsewhere `Space`
    /// moves on.
    Video {
        keys: VideoKeys,
        space: bool,
    },
    /// `Enter`: in the grid the photo; on the description tab the keyword field.
    Enter,

    // Marks.
    SetRating(Rating, Advance),
    ToggleReject(Advance),
    ToggleLabel(Label, Advance),
    SetLabel(Option<Label>, Advance),
    /// `V` / `Shift+V`: mark in Cerno alone (CER-74).
    Pin(Advance),
    /// *Pinned ▸ Unpin all* or `Ctrl+Shift+V`: asks first.
    ClearPins,
    /// *Pinned ▸ Show collection* or `Alt+V`.
    OpenPins,
    /// The photo show's card (`T`).
    Show,
    /// `S` / `Shift+S`: the current photo into the selection or out (CER-89).
    Select(Advance),
    /// `Ctrl` + click on a cell (`range` false) or `Shift` + click (the cells from the last one).
    SelectAt {
        index: usize,
        range: bool,
    },
    /// `Ctrl+A`, *Photos shown ▸ Select all shown*.
    SelectAll,
    /// `Esc` at the end of its chain, the info bar's count, *Clear the selection*.
    ClearSelection,
    /// *Pin the selection*: the selected photos shown are pinned.
    PinSelection,
    /// The start screen: a folder opened lately, by its place (a click or `1`–`8`, CER-76).
    OpenRecent(usize),
    AutoAdvance,
    /// *Settings*: a mark given with the gamepad moves on (CER-93).
    GamepadAdvance,
    /// *Settings ▸ AI models*: the aesthetics models on the CPU.
    AnalysisOnCpu,

    /// `Del`: the photo shown, or the selected photos shown while there are any.
    DeleteCurrent,

    // This photo (the details panel's *Edit* tab).
    /// *Delete*: the photo shown alone, even while others are selected.
    DeletePhoto,
    Crop,
    /// A quarter turn; `true` clockwise.
    Rotate(bool),
    Undo,
    /// The deleted photo shown goes back into its folder.
    Restore,
    /// Compare mode: the right photo's camera takes the left one's time.
    AlignCamera,
    /// `E`: the remembered program, else the list of programs.
    EditElsewhere,
    /// *Edit elsewhere*: the list of programs beside the row.
    EditList,
    /// One of the programs the system offers, by its place in the list.
    EditWith(usize),
    EditRemembered,
    EditWithOther,
    EditWithChooser,
    /// *Show in Explorer*: the file selected in the file manager.
    Reveal,

    // The view.
    /// `F6`.
    ToggleGrid,
    /// `F7`: the scene view.
    ToggleScenes,
    /// The view switcher: the photo, the grid, the scenes or the faces.
    ShowView(View),
    /// Ctrl + wheel over the grid.
    ResizeGrid(i32),
    /// A size button of the folder bar (CER-89): `ui::grid::STEPS`, for the grid or the scenes,
    /// whichever shows.
    SetGridStep(usize),
    Compare,
    /// `Shift+C`: four photos at once.
    Quad,
    /// `Alt+C`: the photo whole and at 100 % side by side.
    Split,
    /// `A` / `D` in compare mode: the right / the left photo is rejected. `next` (with Shift):
    /// the winner stays pinned on the left and the next photo comes in on the right.
    KeepLeft {
        next: bool,
    },
    KeepRight {
        next: bool,
    },
    Zoom(ZoomKeys),
    /// `O`: the next check overlay.
    NextOverlay,
    SetOverlay(overlay::Mode),
    Fullscreen,
    /// `Esc`: one thing at a time (`escape_target`).
    Escape,
    /// `F8`: every face over the photo.
    FaceGrid,
    /// A face of the faces grid, large.
    ZoomToFace(usize),
    /// `M`: only photos like this one, or all again.
    Similar,
    /// Details › File's camera button: only this camera's photos (`None`: every camera again).
    FilterCamera(Option<crate::view::CameraPick>),
    /// `Shift+F`, the info bar's mark: the whole filter aside – every photo – or back.
    FilterAside,
    /// The filter bar's *Refresh order*.
    RefreshOrder,
    /// `Ctrl+F`: the filter mode on or off.
    FilterMode,
    /// The filter mode's list of the first box: photos, videos or both, or the best N.
    SetScope(crate::view::Scope),
    /// The filter mode's list of the sort box.
    SetSort(crate::view::SortKey),

    // The menu bar's photo groups.
    Copy,
    Move,
    DeleteSelection,
    DeleteRejected,
    /// Every deleted photo the filter shows goes back.
    RestoreShown,
    /// *By file list …*: the card for a pasted list.
    NameList,
    /// *By keyword …*: the card with the folder's keywords.
    Keywords,
    /// *Camera time …*: the card with every camera's offset.
    CameraTime,
    /// `F2` / `Shift+F2`: the rename card for this photo or every photo shown.
    Rename {
        all: bool,
    },

    // Bars, cards, settings.
    TogglePanel(Panel),
    /// `F10` / `F9` / *Show folders*: the left bar on its menu or folder tab, or away (CER-88).
    LeftTab(crate::ui::folders::Tab),
    /// `Ctrl+F9`: the folder mode on or off.
    FolderMode,
    /// A folder of the folder tab: the one it asked for (`FolderTab::pending`).
    OpenFolder,
    /// `Shift+Tab`: every bar.
    AllPanels,
    DetailsTab(DetailsTab),
    Help,
    /// `Ctrl+,`: the settings.
    Settings,
    /// The filter bar's model status: the download card.
    DownloadModels,
    Open,
    Subfolders,
    /// RAW + JPG as one photo.
    Pairs,
    /// *Live Photos as one photo* on or off.
    LivePairs,
    /// *Continue at the last photo* on or off (CER-84).
    Resume,
    Language(Lang),
    /// `Ctrl+L`, the start screen's and the help page's language.
    NextLanguage,
    /// *Settings ▸ Check for updates*.
    UpdateCheck,
    /// The settings' *Check now*.
    CheckUpdatesNow,
    /// A newer release's page in the browser.
    OpenRelease,
    /// About Cerno's *Open data folder*.
    OpenDataFolder,
}

impl Command {
    /// Needs the single photo: the grid steps aside for it (keys and menu bar).
    fn needs_photo(&self) -> bool {
        match self {
            Self::Crop | Self::Compare | Self::Split | Self::NextOverlay | Self::SetOverlay(_) => {
                true
            }
            Self::Zoom(keys) => keys.toggle || keys.actual,
            _ => false,
        }
    }
}

/// What earlier commands of the same frame found out.
#[derive(Default)]
struct Run {
    /// The current photo was a video shown alone when the video keys were read.
    on_video: bool,
}

impl CernoApp {
    /// One command from the menu bar or a click, guarded like the keys.
    pub(super) fn run(
        &mut self,
        ctx: &egui::Context,
        command: Command,
        source: Source,
        frames: &[viewer::Frame],
    ) {
        let what = match source {
            Source::Keys => "key",
            Source::Menu => "menu command",
            Source::Mouse => "click",
            Source::Gamepad => "gamepad button",
        };
        self.guarded(ctx, what, |app| {
            app.execute_all(ctx, &[command], source, frames);
        });
    }

    /// A click's command: no zoom frames (a click zooms through its own handling).
    pub(super) fn click(&mut self, ctx: &egui::Context, command: Command) {
        self.run(ctx, command, Source::Mouse, &[]);
    }

    /// Carries out `commands` in their order. Editing, comparing, zooming and the overlay need
    /// the single photo: from a key or the menu bar the grid steps aside first.
    pub(super) fn execute_all(
        &mut self,
        ctx: &egui::Context,
        commands: &[Command],
        source: Source,
        frames: &[viewer::Frame],
    ) {
        if source != Source::Mouse && self.viewer.grid && commands.iter().any(Command::needs_photo)
        {
            self.set_grid(false);
        }
        let mut run = Run::default();
        for &command in commands {
            self.execute(ctx, command, source, frames, &mut run);
        }
    }

    fn advance(&self, advance: Advance) -> bool {
        match advance {
            Advance::Setting => self.marks.auto_advance,
            Advance::Yes => true,
            Advance::No => false,
        }
    }

    fn execute(
        &mut self,
        ctx: &egui::Context,
        command: Command,
        source: Source,
        frames: &[viewer::Frame],
        run: &mut Run,
    ) {
        match command {
            Command::Next => self.go_to(ctx, self.current.saturating_add(1), 1),
            Command::Prev => self.go_to(ctx, self.current.saturating_sub(1), -1),
            Command::PageDown if self.viewer.scenes => self.scene_jump(ctx, true),
            Command::PageUp if self.viewer.scenes => self.scene_jump(ctx, false),
            Command::PageDown => self.go_to(ctx, self.current.saturating_add(self.page()), 1),
            Command::PageUp => self.go_to(ctx, self.current.saturating_sub(self.page()), -1),
            Command::Row { down } => self.step_row(ctx, down),
            Command::First => self.go_to(ctx, 0, 1),
            Command::Last => self.go_to(ctx, usize::MAX, -1),
            Command::GoTo { index, direction } => self.go_to(ctx, index, direction),
            Command::PickInGrid(index) => {
                self.go_to(ctx, index, 1);
                // A click is no reason to scroll.
                self.viewer.grid_shown = Some(self.current);
            }
            Command::OpenFromGrid(index) => {
                self.go_to(ctx, index, 1);
                self.set_grid(false);
            }
            Command::Video { keys, space } => {
                // On a video shown alone the video keys act on it; Space plays and pauses there,
                // plays a Live Photo's motion (the user's choice of 2026-11-22: as on a video,
                // the arrows still browse) and moves on everywhere else.
                run.on_video = self.current_video().is_some();
                if run.on_video {
                    self.video_keys(ctx, keys);
                } else if space && let Some(clip) = self.current_live() {
                    // A held Space doesn't start it again and again.
                    if keys.toggle {
                        self.play_live(ctx, clip);
                    }
                } else if space {
                    self.go_to(ctx, self.current.saturating_add(1), 1);
                }
            }
            Command::Enter => {
                // In the grid Enter opens the photo (a video plays with Space only).
                let from_grid = self.viewer.grid;
                if from_grid {
                    self.set_grid(false);
                }
                // On the description tab `Enter` puts the cursor into the keyword field.
                if !self.viewer.grid
                    && self.bar_shown(Panel::Right)
                    && self.bars.details_tab == DetailsTab::Description
                {
                    self.drafts.focus_keyword = true;
                }
            }
            Command::SetRating(rating, advance) => {
                self.set_rating(ctx, rating, self.advance(advance));
            }
            Command::ToggleReject(advance) => self.toggle_reject(ctx, self.advance(advance)),
            Command::Pin(advance) => {
                self.toggle_pin(ctx, self.advance(advance), advance == Advance::Yes);
            }
            Command::ClearPins => self.ask_clear_pins(),
            Command::Select(advance) => {
                self.toggle_selected(ctx, advance == Advance::Yes);
            }
            Command::SelectAt { index, range } => self.select_click(ctx, index, range),
            Command::SelectAll => self.select_all(ctx),
            Command::ClearSelection => self.clear_selection(ctx),
            Command::PinSelection => self.pin_selection(ctx),
            Command::OpenPins => self.open_pins(ctx),
            Command::Show => self.open_show(ctx),
            Command::OpenRecent(at) => self.open_recent(ctx, at),
            Command::ToggleLabel(label, advance) => {
                self.toggle_label(ctx, label, self.advance(advance));
            }
            Command::SetLabel(label, advance) => {
                self.set_label(ctx, label, self.advance(advance));
            }
            Command::AutoAdvance => {
                self.marks.auto_advance = !self.marks.auto_advance;
                self.db.put_flag("auto_advance", self.marks.auto_advance);
            }
            Command::GamepadAdvance => self.toggle_gamepad_advance(),
            Command::AnalysisOnCpu => self.toggle_analysis_cpu(),
            Command::DeleteCurrent => self.delete_current(ctx),
            Command::DeletePhoto => self.delete_photo(ctx),
            // Crop and straighten needs the photo alone: the four-up view and the split view end
            // first (from the menu bar too – up to 1.11 its rows opened the session unseen
            // behind the four).
            Command::Crop => {
                self.alone_for_editing();
                self.begin_edit();
            }
            Command::Rotate(clockwise) => self.rotate_quarter(clockwise),
            Command::Undo => self.undo(ctx),
            Command::Restore => self.restore_current(),
            Command::AlignCamera => self.align_right_camera(ctx),
            Command::EditElsewhere => self.edit_elsewhere(),
            // The lists beside the bar's rows open where the bar draws them.
            Command::EditList => self.open_editors_list(),
            Command::Reveal => self.reveal_current(),
            // Opening another program closes the list.
            Command::EditWith(index) => {
                self.layer.close_if(Layer::is_list);
                self.open_in_listed(index);
            }
            Command::EditRemembered => {
                self.layer.close_if(Layer::is_list);
                self.edit_elsewhere();
            }
            Command::EditWithOther => self.pick_editor(),
            Command::EditWithChooser => self.edit_with_chooser(),
            // From the scene view `F6` goes to the grid, from the grid `F7` to the scenes.
            Command::ToggleGrid => self.set_grid(!self.viewer.grid || self.viewer.scenes),
            Command::ToggleScenes => self.set_scenes(!self.viewer.scenes),
            Command::ShowView(view) => self.show_view(view),
            Command::ResizeGrid(steps) => self.resize_grid(steps),
            Command::SetGridStep(step) => self.set_grid_step(step),
            Command::Compare => self.toggle_compare(ctx),
            Command::Quad => self.toggle_quad(),
            Command::Split => self.toggle_split(),
            Command::KeepLeft { next } => self.keep_left(ctx, next),
            Command::KeepRight { next } => self.keep_right(ctx, next),
            Command::Zoom(_) if source == Source::Gamepad => self.gamepad_zoom(ctx),
            Command::Zoom(keys) => self.zoom_keys(ctx, keys, source, frames, run),
            Command::NextOverlay => self.set_overlay(self.viewer.overlay.next()),
            Command::SetOverlay(mode) => self.set_overlay(mode),
            Command::Fullscreen => {
                let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!fullscreen));
            }
            Command::Escape => self.escape(ctx),
            Command::FaceGrid => self.toggle_face_grid(),
            Command::ZoomToFace(index) => self.zoom_to_face(index),
            Command::Similar => self.toggle_similar(ctx),
            Command::FilterCamera(pick) => self.filter_camera(ctx, pick),
            Command::FilterAside => self.toggle_filter_aside(ctx),
            Command::RefreshOrder => self.refresh_order(ctx),
            Command::FilterMode => self.toggle_filter_mode(),
            Command::SetScope(scope) => {
                if crate::view::Scope::of(&self.options) != scope {
                    self.change_options(ctx, |options| scope.apply(options));
                }
            }
            Command::SetSort(sort) => {
                if self.options.sort != sort {
                    self.change_options(ctx, |options| options.sort = sort);
                }
            }
            Command::Copy => self.begin_transfer(ctx, TransferMode::Copy),
            Command::Move => self.begin_transfer(ctx, TransferMode::Move),
            Command::DeleteSelection => self.delete_selection(ctx),
            Command::DeleteRejected => self.delete_rejected(ctx),
            Command::RestoreShown => self.restore_shown(),
            Command::NameList => self.open_name_list(),
            Command::Keywords => self.open_keywords(),
            Command::CameraTime => self.open_camera_time(),
            Command::Rename { all } => self.open_rename(all),
            Command::TogglePanel(panel) => self.toggle_panel(panel),
            Command::LeftTab(tab) => self.show_left_tab(tab),
            Command::FolderMode => self.toggle_folder_mode(),
            Command::OpenFolder => self.open_pending_folder(ctx),
            Command::AllPanels => self.toggle_all_panels(),
            Command::DetailsTab(tab) => self.set_details_tab(tab),
            Command::Help => self.open_help(),
            Command::Settings => self.open_settings(Section::General),
            Command::DownloadModels => self.ask(ConfirmAction::DownloadModel, None),
            Command::Open => self.pick_folder(ctx),
            Command::Subfolders => self.toggle_subfolders(ctx),
            Command::Pairs => self.toggle_pairs(ctx),
            Command::LivePairs => self.toggle_live_pairs(ctx),
            Command::Resume => self.toggle_resume(),
            Command::Language(lang) => self.set_language(ctx, lang),
            Command::NextLanguage => self.switch_language(ctx),
            Command::UpdateCheck => self.toggle_update_check(),
            Command::CheckUpdatesNow => self.start_update_check(ctx),
            Command::OpenRelease => self.open_release_page(ctx),
            Command::OpenDataFolder => {
                let opened =
                    crate::paths::data_dir().and_then(|dir| crate::external::open_folder(&dir));
                if let Err(err) = opened {
                    self.notice = Some(Notice::error(format!("{err:#}")));
                }
            }
        }
    }

    /// Straighten and crop work on the photo alone: the four-up view and the split view end.
    fn alone_for_editing(&mut self) {
        if self.viewer.quad.is_some() {
            self.toggle_quad();
        }
        self.end_split();
    }

    /// A screen of cells in the grid, one photo otherwise.
    fn page(&self) -> usize {
        if self.viewer.grid {
            self.viewer.grid_page.max(1)
        } else {
            1
        }
    }

    /// `↓`/`↑`: a row in the grid and the scene view; the four-up view's rows hold two photos.
    fn step_row(&mut self, ctx: &egui::Context, down: bool) {
        if self.viewer.scenes {
            self.scene_row(ctx, down);
        } else if self.viewer.grid {
            let target = crate::ui::grid::row_step(
                self.viewer.grid_columns,
                self.current,
                self.view.len(),
                down,
            );
            self.go_to(ctx, target, if down { 1 } else { -1 });
        }
        if self.viewer.quad.is_some() && !self.viewer.grid {
            if down {
                let below = self.current + 2;
                if below < self.view.len() {
                    self.go_to(ctx, below, 1);
                }
            } else if let Some(above) = self.current.checked_sub(2) {
                self.go_to(ctx, above, -1);
            }
        }
    }

    /// The zoom keys: in the grid `+` and `−` size the cells. A key acts on the photo under
    /// the mouse, otherwise on the current (right) one; the menu bar's on the current one.
    fn zoom_keys(
        &mut self,
        ctx: &egui::Context,
        keys: ZoomKeys,
        source: Source,
        frames: &[viewer::Frame],
        run: &Run,
    ) {
        if self.viewer.grid && (keys.zoom_in || keys.zoom_out) {
            self.resize_grid(if keys.zoom_in { 1 } else { -1 });
        }
        let pointer = ctx.pointer_hover_pos().filter(|_| source == Source::Keys);
        // Not under the details panel lying over the photo in a narrow window.
        let on = |f: &viewer::Frame, p: egui::Pos2| self.uncovered(f.area).contains(p);
        let hovered = frames
            .iter()
            .find(|f| pointer.is_some_and(|p| on(f, p)))
            .or(frames.last());
        if let Some(frame) = hovered {
            let pointer = pointer.filter(|p| on(frame, *p));
            let anchor = pointer.unwrap_or(frame.area.center());
            if keys.toggle {
                self.viewer.zoom.toggle(frame, pointer);
            }
            if keys.zoom_in {
                self.viewer.zoom.zoom_by(frame, ZOOM_STEP, anchor);
            }
            if keys.zoom_out {
                self.viewer.zoom.zoom_by(frame, 1.0 / ZOOM_STEP, anchor);
            }
            if keys.fit {
                self.viewer.zoom.fit();
            }
            if keys.actual {
                self.viewer.zoom.actual_size(frame, anchor);
            }
        }
        // A video has no zoom frame (see `ui`): the keys say why nothing happens.
        if run.on_video && keys.any() {
            self.notice = Some(Notice::hint(i18n::t().video_no_zoom));
        }
    }

    /// `Esc` ends one thing at a time (`escape_target`).
    fn escape(&mut self, ctx: &egui::Context) {
        let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        let target = escape_target(Escapable {
            countdown: self.deletions.countdown(Instant::now()).is_some(),
            split: self.viewer.split,
            zoomed: self.viewer.zoom.is_zoomed(),
            grid: self.viewer.grid,
            quad: self.viewer.quad.is_some(),
            compare: self.viewer.pinned.is_some(),
            fullscreen,
            selection: self.has_selection(),
        });
        match target {
            Escape::Deletions => self.undo_deletions(ctx),
            Escape::Split => self.end_split(),
            Escape::Zoom => self.viewer.zoom.scale = None,
            Escape::Quad => self.toggle_quad(),
            Escape::Compare => self.toggle_compare(ctx),
            Escape::Grid => self.set_grid(false),
            Escape::Fullscreen => ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false)),
            Escape::Selection => self.clear_selection(ctx),
            Escape::Notice => self.notice = None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_steps_aside_for_what_needs_the_photo() {
        for command in [
            Command::Crop,
            Command::Compare,
            Command::Split,
            Command::NextOverlay,
            Command::SetOverlay(overlay::Mode::Off),
        ] {
            assert!(command.needs_photo(), "{command:?}");
        }
        let toggle = ZoomKeys {
            toggle: true,
            ..ZoomKeys::default()
        };
        let actual = ZoomKeys {
            actual: true,
            ..ZoomKeys::default()
        };
        assert!(Command::Zoom(toggle).needs_photo());
        assert!(Command::Zoom(actual).needs_photo());
        // `+`/`−` size the cells, `Ctrl+0` fits a photo that isn't there.
        for keys in [
            ZoomKeys {
                zoom_in: true,
                ..ZoomKeys::default()
            },
            ZoomKeys {
                fit: true,
                ..ZoomKeys::default()
            },
        ] {
            assert!(!Command::Zoom(keys).needs_photo());
        }
        assert!(!Command::Next.needs_photo());
        assert!(!Command::Quad.needs_photo());
    }
}
