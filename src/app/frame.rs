//! One frame's layout – filter bar | photo(s) + details | filmstrip | info bar – and drawing the
//! bars around the photo.

use std::sync::Arc;

use eframe::egui::{self, Rect, pos2, vec2};

use crate::analysis::aesthetic;
use crate::i18n;
use crate::library;
use crate::loader::Lookup;
use crate::theme::tokens;
use crate::ui::details::{self, DetailsMode, DetailsTab};
use crate::ui::icons::Panel;
use crate::ui::{cells, filmstrip, filter_bar, grid, help, info_bar, overlays, side_bar};
use crate::view;

use super::CernoApp;
use super::command::{Advance, Command};

/// Where everything goes this frame. `None` for a part that is hidden.
pub(super) struct Layout {
    /// What is left for the photo(s).
    pub(super) area: Rect,
    /// The details panel while it lies over `area` in a narrow window (CER-92).
    pub(super) cover: Option<Rect>,
    /// The menu bar (`Panel::Left`) or the details panel (`Panel::Right`), switched on but
    /// given way to the other: the window is too narrow for both (`MIN_PHOTO`).
    pub(super) gave_way: Option<Panel>,
    pub(super) toolbar: Option<Rect>,
    pub(super) info: Option<Rect>,
    pub(super) filmstrip: Option<Rect>,
    pub(super) details: Option<Rect>,
    /// The menu bar on the left, between the filter bar and the filmstrip.
    pub(super) side_bar: Option<Rect>,
}

/// Below this width (points) the details panel lies over the photo.
pub(super) const NARROW: f32 = 900.0;
/// The photo's width no bar lies over, at least: where the menu bar and the details panel
/// would leave less, the one switched on first gives way (CER-92).
pub(super) const MIN_PHOTO: f32 = 300.0;
/// The smallest window (`main.rs`): the menu bar and the details panel still leave the photo
/// room (CER-92, E2).
pub(crate) const MIN_WINDOW: [f32; 2] = [640.0, 420.0];

impl CernoApp {
    /// The info bar always shows (once there is a photo); the filter bar also when a filter
    /// hides everything, so it can be changed back – and then as long as the pointer is on it,
    /// so it doesn't vanish under the click that resets the filter –, and while the filter
    /// mode (`Ctrl+F`) is on.
    pub(super) fn layout(&self, window: Rect) -> Layout {
        let mut area = window;
        let toolbar = (self.folder_open()
            && (self.bars.toolbar
                || self.view.is_empty()
                || self.bars.toolbar_held
                || self.filter_mode.is_on()))
        .then(|| {
            let r =
                Rect::from_min_size(window.min, vec2(window.width(), filter_bar::TOOLBAR_HEIGHT));
            area.min.y = r.max.y;
            r
        });
        let info = (!self.view.is_empty()).then(|| {
            let r = Rect::from_min_max(
                pos2(window.min.x, window.max.y - info_bar::INFO_HEIGHT),
                window.max,
            );
            area.max.y = r.min.y;
            r
        });
        // The grid shows every photo already: its space goes to the grid.
        let filmstrip = (info.is_some() && self.bars.filmstrip && !self.viewer.grid).then(|| {
            let r = Rect::from_min_max(
                pos2(window.min.x, area.max.y - filmstrip::HEIGHT),
                pos2(window.max.x, area.max.y),
            );
            area.max.y = r.min.y;
            r
        });
        // The menu bar and the details panel together leave too little of a narrow window: the
        // one switched on last shows, the other stays on and comes back in a wider window.
        let wants_details = info.is_some() && self.bars.details != DetailsMode::Off;
        let gave_way = (self.side_bar_shown()
            && wants_details
            && window.width() - side_bar::WIDTH - details::WIDTH < MIN_PHOTO)
            .then_some(match self.bars.front {
                Panel::Right => Panel::Left,
                _ => Panel::Right,
            });
        // Also on the start screen, so its settings, languages and models can be reached.
        let side_bar = (self.side_bar_shown() && gave_way != Some(Panel::Left)).then(|| {
            let r = Rect::from_min_max(area.min, pos2(area.min.x + side_bar::WIDTH, area.max.y));
            area.min.x = r.max.x;
            r
        });
        // In a narrow window the details panel lies over the photo instead of taking its room
        // (the owner's decision E2 of 2026-12-21, CER-92): the photo keeps its width.
        let details = (wants_details && gave_way != Some(Panel::Right))
            .then(|| Rect::from_min_max(pos2(area.max.x - details::WIDTH, area.min.y), area.max));
        let cover = details.filter(|_| window.width() < NARROW);
        if let Some(r) = details
            && cover.is_none()
        {
            area.max.x = r.min.x;
        }
        Layout {
            area,
            cover,
            gave_way,
            toolbar,
            info,
            filmstrip,
            details,
            side_bar,
        }
    }

    /// This frame's layout, kept for what needs to know which bar gave way and where the
    /// details panel lies over the photo (`uncovered`).
    pub(super) fn take_layout(&mut self, window: Rect) -> Layout {
        let layout = self.layout(window);
        self.bars.gave_way = layout.gave_way;
        self.bars.cover = layout.cover;
        layout
    }

    /// The start screen, "nothing matches the filter", or the photo(s). The photos take the
    /// whole `area`; the grid, the scenes and their folder bar only what the details panel
    /// leaves in a narrow window – their cells, scroll bar and buttons stay reachable.
    pub(super) fn draw_centre(&mut self, ui: &mut egui::Ui, area: Rect) {
        let ctx = ui.ctx().clone();
        let photos = area;
        let mut area = self.uncovered(area);
        self.folder_tab.bar_bottom = None;
        // A step not drawn yet when another view opened is not timed (`go_to`).
        if !self.single_photo_shows() {
            self.startup.step = None;
        }
        // The grid's folder bar: also over a folder without photos (in any view – there is
        // nothing else to do there) and over a grid the filter emptied, so the way to another
        // folder stays.
        if self.folder.all.is_empty()
            || (self.view.is_empty() && (self.viewer.grid || self.viewer.scenes))
        {
            area = self.draw_grid_folders(ui, area);
        }
        if !self.folder_open() {
            // Start screen: one sentence, "Open folder" and the first keys (H shows all) – and
            // what is still to set up.
            let setup = self.setup_steps();
            let recent = self.folder.recent_folders();
            let out = help::welcome(ui, area, i18n::t(), &setup, &recent);
            if out.setup_exiftool {
                self.ask(super::menu::ConfirmAction::DownloadExifTool, None);
            }
            if out.setup_aesthetics {
                self.click(&ctx, Command::DownloadModels);
            }
            if out.command_copied {
                self.notice = Some(super::notice::Notice::hint(
                    i18n::t().command_copied.to_owned(),
                ));
            }
            if out.language {
                self.click(&ctx, Command::NextLanguage);
            }
            if out.open_folder {
                self.click(&ctx, Command::Open);
            }
            if let Some(at) = out.open_recent {
                self.click(&ctx, Command::OpenRecent(at));
            }
        } else if self.folder.all.is_empty()
            && !self.options.filter.contains(view::FilterKind::Deleted)
        {
            // Only deleted photos: the way to put them back (CER-92). It shows them for sure:
            // every other filter goes off – a colour, Top N, a camera … would hide them all –,
            // the sort stays.
            let t = i18n::t();
            let count = self.deleted_count();
            if overlays::message_with_button(
                ui,
                area,
                &(t.deleted_only)(count),
                &(t.deleted_show)(count),
            ) {
                self.change_options(&ctx, |o| {
                    o.clear_filters();
                    o.filter.set(view::FilterKind::Deleted, true);
                });
            }
        } else if self.view.is_empty() {
            overlays::centred_message(ui, area, i18n::t().no_match, tokens::MUTED);
        } else if self.viewer.scenes {
            self.draw_scenes(ui, area);
        } else if self.viewer.grid {
            self.draw_grid(ui, area);
        } else {
            // Navigation may have changed the photos; lay them out again.
            let slots = self.slots(photos);
            self.draw_photos(ui, &slots);
        }
    }

    /// What the cell of view index `i` shows, for the filmstrip and the grid. `around` is the
    /// pinned photo and the current series, looked up once per frame.
    pub(super) fn cell_info(
        &self,
        i: usize,
        percentiles: &view::Percentiles,
        around: (Option<usize>, Option<u32>),
    ) -> cells::CellInfo {
        let (pinned, current_series) = around;
        // A key may have emptied the view after the bars were laid out (1.0–1.3.1 ended there).
        let Some(path) = self.view.paths.get(i) else {
            return cells::CellInfo::default();
        };
        let known = self.board.get(path);
        let blurry = known
            .filter(|k| percentiles.is_blurry(&k.scores))
            .and_then(|k| percentiles.subject(&k.scores))
            .map(|(p, eyes)| (i18n::t().blurry_tooltip)(eyes, p * 100.0));
        let rating = match self.marks.ratings.get(path) {
            Some(rating) => *rating,
            None => known.map(|k| k.rating).unwrap_or_default(),
        };
        let place = self.view.series.get(i).and_then(|place| *place);
        cells::CellInfo {
            current: i == self.current,
            rating,
            blurry,
            incomplete: known.is_some_and(|k| k.scores.truncated == Some(true)),
            pinned: pinned == Some(i),
            label: self.label_of(path, None),
            series_id: place.map(|p| p.id),
            in_current_series: place.is_some_and(|p| Some(p.id) == current_series),
            duplicate_of: self
                .view
                .duplicate_of
                .get(i)
                .and_then(|p| p.as_ref())
                .map(|original| self.photo_name(original)),
            video: library::format_of(path) == Some(library::Format::Video),
            deleted: self.is_deleted(path),
            pair: self.pair_note(path),
            marked: self.is_pinned(path),
            selected: self.is_selected(path),
            cloud: self.cloud.contains(path),
        }
    }

    /// The pinned photo and the current photo's series, for [`Self::cell_info`].
    pub(super) fn around_current(&self) -> (Option<usize>, Option<u32>) {
        let series = self
            .view
            .series
            .get(self.current)
            .and_then(|place| *place)
            .map(|p| p.id);
        (self.pinned_index(), series)
    }

    pub(super) fn draw_filmstrip(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        let paths = Arc::clone(&self.view.paths);
        let grouped = self.view.grouped;
        // Brought up to date first (`&mut self`), then only read while the cells are drawn.
        let percentiles = self.percentiles();
        let percentiles = percentiles.as_ref();
        let around = self.around_current();
        let strip = filmstrip::draw(ui, rect, &paths, self.current, &self.thumbs, grouped, |i| {
            self.cell_info(i, percentiles, around)
        });
        if let Some(index) = strip.clicked
            && self.edits.session.is_none()
        {
            self.cell_click(
                &ctx,
                index,
                Command::GoTo {
                    index,
                    direction: 1,
                },
            );
        }
        if strip.step != 0 && !self.layer.is_help() && self.edits.session.is_none() {
            let index = self.current.saturating_add_signed(strip.step);
            let direction = strip.step.signum();
            self.click(&ctx, Command::GoTo { index, direction });
        }
    }

    /// The grid (`F6`) instead of the photo: a click moves the cursor (the current photo), a
    /// double click opens it, Ctrl + wheel changes the size.
    fn draw_grid(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        let rect = self.draw_grid_folders(ui, rect);
        let paths = Arc::clone(&self.view.paths);
        let grouped = self.view.grouped;
        let follow = self.viewer.grid_shown != Some(self.current);
        self.viewer.grid_shown = Some(self.current);
        let percentiles = self.percentiles();
        let percentiles = percentiles.as_ref();
        let around = self.around_current();
        let shown = grid::Shown {
            paths: &paths,
            current: self.current,
            grouped,
            step: self.viewer.grid_step,
            follow,
            // The filter mode's pill and a notice stand where the floating date would: the date
            // goes below them.
            stacked_bottom: self.top_stack(ui.painter(), rect).bottom(),
        };
        // The floating date follows a camera set right, like the info bar.
        let taken_ms = |i: usize| {
            let known = self.board.get(paths.get(i)?)?;
            self.camera_time.corrected(known.taken_ms, known.camera)
        };
        let out = grid::draw(
            ui,
            rect,
            &shown,
            &self.thumbs,
            |i| self.cell_info(i, percentiles, around),
            taken_ms,
        );
        self.thumbs.set_visible(out.visible);
        self.viewer.grid_columns = out.columns;
        self.viewer.grid_page = out.page;
        if out.resize != 0 {
            self.click(&ctx, Command::ResizeGrid(out.resize));
        }
        let covered = self.layer.is_help() || self.layer.is_list();
        if covered {
            return;
        }
        if let Some(index) = out.opened {
            self.cell_click(&ctx, index, Command::OpenFromGrid(index));
        } else if let Some(index) = out.clicked {
            self.cell_click(&ctx, index, Command::PickInGrid(index));
        }
        if let Some(drag) = out.marquee {
            self.marquee(&ctx, drag);
        } else if out.clear_selection {
            self.click(&ctx, Command::ClearSelection);
        }
    }

    /// The info bar and, when it is open, the details panel – both about the current photo.
    /// No photo, no info bar: the menu bar's button and help still sit bottom right.
    pub(super) fn draw_corner_buttons(&mut self, ui: &mut egui::Ui, window: Rect) {
        let ctx = ui.ctx().clone();
        let out = info_bar::corner_buttons(ui, window, self.side_bar_shown());
        if out.help {
            self.click(&ctx, Command::Help);
        }
        if let Some(panel) = out.panel {
            self.click(&ctx, Command::TogglePanel(panel));
        }
    }

    /// `toolbar`: whether the filter bar is on screen – also while it is only held there by
    /// the pointer, or shown because a filter hides everything.
    pub(super) fn draw_info_bar(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        details_rect: Option<Rect>,
        toolbar: bool,
        frames: &[crate::ui::viewer::Frame],
    ) {
        let ctx = ui.ctx().clone();
        let Some(path) = self.view.get(self.current).cloned() else {
            return;
        };
        let image = match self.loader.get(self.current) {
            Lookup::Ready(image) => Some(image),
            _ => None,
        };
        let scores = self.board.get(&path).map(|k| k.scores);
        let percentiles = self.percentiles();
        let personal = self.analyzer.personal(&path);
        let name = self.photo_name(&path);
        let series = self
            .view
            .series
            .get(self.current)
            .and_then(|place| *place)
            .map(|place| (place.index, place.len));
        let duplicate_of = self
            .view
            .duplicate_of
            .get(self.current)
            .and_then(|p| p.as_ref())
            .map(|original| self.photo_name(original));
        let comparing = self.viewer.pinned.is_some();
        let faces = self.face_button(&ctx);
        let bar = info_bar::InfoBar {
            name: &name,
            position: (self.current + 1, self.view.len()),
            image: image.as_deref(),
            rating: self.rating_of(&path, image.as_deref()),
            label: self.label_of(&path, image.as_deref()),
            series,
            duplicate_of,
            auto_advance: self.marks.auto_advance,
            analysed: scores.is_some(),
            aesthetics: if comparing {
                None
            } else {
                scores.and_then(|s| aesthetic::combined(s.aesthetic, s.aesthetic25))
            },
            personal: if comparing { None } else { personal },
            sharpness: if comparing {
                None
            } else {
                scores.and_then(|s| percentiles.subject(&s))
            },
            blurry: !comparing && scores.is_some_and(|s| percentiles.is_blurry(&s)),
            // The loader knows at once, the index for a photo it hasn't decoded.
            incomplete: image.as_ref().and_then(|image| image.jpeg).map_or_else(
                || scores.is_some_and(|s| s.truncated == Some(true)),
                |jpeg| !jpeg.complete,
            ),
            saving: self.writer.status().pending > 0,
            zoom: self.viewer.zoom.scale.map(|s| s * 100.0),
            overlay: match self.viewer.overlay {
                crate::overlay::Mode::Off => None,
                crate::overlay::Mode::Sharpness => Some(i18n::t().overlay_fact_sharpness),
                crate::overlay::Mode::Exposure => Some(i18n::t().overlay_fact_exposure),
            },
            similarity: self.similarity_to_reference(&path),
            deleted: self.is_deleted(&path),
            raw_preview: library::format_of(&path).is_some_and(library::Format::is_raw),
            small_preview: image.as_deref().and_then(|image| {
                crate::raw::small_preview(library::format_of(&path), image.original_size)
            }),
            time_offset: self.time_offset_of(&path),
            pair: self.pair_note(&path).map(|(_, note, _)| note),
            marked: self.is_pinned(&path),
            filtered: (!toolbar && self.options.is_filtered()).then(|| self.library_total()),
            // Not beside the 🗑 box ticked on its own (`show_aside`): not every photo shows.
            filter_aside: self.browse.filter_aside.is_some() && !self.options.is_filtered(),
            unsaved: self.unsaved_count(),
            selected: (self.selected_shown().len(), self.selected_hidden()),
            // A bar that gave way in a narrow window is not lit: its button brings it back.
            panels: info_bar::Panels {
                side_bar: self.bar_shown(Panel::Left),
                toolbar: self.bars.toolbar,
                details: self.bar_shown(Panel::Right),
                filmstrip: self.bars.filmstrip,
            },
            views: info_bar::Views {
                grid: self.viewer.grid,
                scenes: self.viewer.scenes,
                faces_open: self.viewer.faces.grid_open,
                faces,
            },
        };
        let out = info_bar::info_bar(ui, rect, &bar);
        if let Some(stars) = out.rating {
            self.click(&ctx, Command::SetRating(stars, Advance::No));
        }
        if out.help {
            self.click(&ctx, Command::Help);
        }
        // The bars' buttons, the menu bar's among them (the user's decisions F3 and option A
        // of 2026-10-10).
        if let Some(panel) = out.panel {
            self.click(&ctx, Command::TogglePanel(panel));
        }
        if let Some(view) = out.view {
            self.click(&ctx, Command::ShowView(view));
        }
        if out.show_filters {
            self.click(&ctx, Command::TogglePanel(Panel::Top));
        }
        if out.restore_filter {
            self.click(&ctx, Command::FilterAside);
        }
        if out.show_unsaved {
            self.show_unsaved();
        }
        if out.clear_selection {
            self.click(&ctx, Command::ClearSelection);
        }
        let Some(rect) = details_rect else {
            // The panel is closed: a comment still being typed is written now.
            self.commit_comment();
            return;
        };
        // Over the photo in a narrow window: what lies under the panel takes no click, drag or
        // wheel through its gaps. Before the panel's own widgets, so they stay on top.
        ui.interact(
            rect,
            ui.scope_id().with("details-panel"),
            egui::Sense::CLICK | egui::Sense::DRAG,
        );
        let (tabs, body) = rect.split_top_bottom_at_y(rect.top() + details::TABS_HEIGHT);
        if let Some(tab) = details::tabs(ui, tabs, self.bars.details_tab) {
            self.click(&ctx, Command::DetailsTab(tab));
        }
        match self.bars.details_tab {
            DetailsTab::Description => {
                self.draw_description(ui, body, &path, image.as_deref());
                return;
            }
            DetailsTab::Edit => {
                self.draw_edit_tab(ui, body, frames);
                return;
            }
            DetailsTab::Values => {}
        }
        let status = self.analyzer.status();
        let video = library::format_of(&path) == Some(library::Format::Video);
        let media = video.then(|| self.media_info(&ctx, &path)).flatten();
        let camera = self.camera_row(&path);
        let out = details::draw(
            ui,
            body,
            &details::Details {
                path: &path,
                scores,
                personal,
                frame_percentile: scores.and_then(|s| percentiles.frame(&s)),
                eyes_percentile: scores.and_then(|s| percentiles.eyes(&s)),
                attributes: self.analyzer.attributes(&path),
                histogram: image.as_deref().map(|i| &i.histogram),
                status: &status,
                file: image.as_deref().map(|i| (i.original_size, i.load_ms)),
                file_bytes: image.as_deref().map(|i| i.file_bytes),
                jpeg: image.as_deref().and_then(|i| i.jpeg),
                raw_preview: library::format_of(&path).is_some_and(library::Format::is_raw),
                position: image.as_deref().and_then(|i| i.camera.gps),
                media: media.as_ref(),
                video,
                overlay: self.viewer.overlay,
                camera: camera.clone(),
            },
            &mut self.bars.attributes_open,
        );
        if let Some(mode) = out.overlay {
            self.click(&ctx, Command::SetOverlay(mode));
        }
        if out.reveal {
            self.click(&ctx, Command::Reveal);
        }
        if out.camera
            && let Some(row) = camera
        {
            self.camera_button(&ctx, &row);
        }
    }

    /// How many photos the filters choose from. Photos waiting to be deleted have left the
    /// view already; they don't count. The deleted ones do while the 🗑 box shows them.
    pub(super) fn library_total(&self) -> usize {
        self.folder
            .library
            .iter()
            .filter(|p| !self.deletions.is_hidden(p))
            .count()
    }

    /// The filter bar: sort, filters, analysis status and the "Action" button.
    pub(super) fn draw_toolbar(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        let status = self.analyzer.status();
        let similar_to = self
            .browse
            .similar_to
            .as_ref()
            .map(|(path, _)| self.photo_name(path));
        let has_videos = self.has_videos();
        let cameras = self.cameras();
        let camera = self
            .options
            .camera
            .map(|pick| self.camera_label(pick, &cameras));
        let keyword_chip = self.keywords.chip();
        let info = filter_bar::ToolbarInfo {
            stale: self.order_stale(),
            status: &status,
            similar_to: similar_to.as_deref(),
            shown: self.view.len(),
            total: self.library_total(),
            has_videos,
            has_deleted: self.has_deleted(),
            name_list: self.name_list.counts(),
            sort_locked: self.viewer.scenes.then_some(i18n::t().sort_in_scenes),
            keywords: keyword_chip
                .as_ref()
                .map(|(label, tooltip)| (label.as_str(), tooltip.as_str())),
            cameras: &cameras,
            camera: camera.as_deref(),
            has_selection: self.has_selection(),
        };
        let mut options = self.options;
        let cursor = self.filter_cursor();
        let out = filter_bar::toolbar(ui, rect, &mut options, &info, cursor);
        self.filter_bar_drawn(out.clicked, out.cursor_rect);
        self.bars.toolbar_held = !self.bars.toolbar && ui.rect_contains_pointer(rect);
        if out.options_changed {
            self.options = options;
            self.options_changed(&ctx);
        }
        if out.toggle_similar {
            self.click(&ctx, Command::Similar);
        }
        if out.toggle_selected {
            self.toggle_selected_filter(&ctx);
        }
        if out.refresh {
            self.click(&ctx, Command::RefreshOrder);
        }
        if out.download_model {
            self.click(&ctx, Command::DownloadModels);
        }
    }
}
