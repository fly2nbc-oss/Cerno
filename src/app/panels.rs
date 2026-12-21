//! Menu bar, filter bar, details panel and filmstrip on and off; the language switch.

use std::time::{Duration, Instant};

use eframe::egui::{self, Id, LayerId, Order, Rect};

use crate::db::Db;
use crate::i18n::{self, Lang};
use crate::ui::details::{DetailsMode, DetailsTab};
use crate::ui::folders::Tab;
use crate::ui::icons::Panel;
use crate::ui::overlays;

use super::CernoApp;

/// How long the flag stays after switching the language, and how long it fades out.
const LANGUAGE_FLASH: Duration = Duration::from_millis(1400);

const LANGUAGE_FADE: Duration = Duration::from_millis(450);

/// Which bars show (the info bar always does), and the details panel's stage and tab. Saved
/// but for the CLIP attributes and `toolbar_held`.
pub(super) struct Bars {
    /// The menu bar on the left is switched on (the menu button, saved as `side_bar`).
    pub(super) side_bar: bool,
    /// Which tab the left bar shows: the menu or the folders (CER-88, saved).
    pub(super) left_tab: Tab,
    /// Filter bar (`F`), filmstrip (`F4`) and details panel (`Tab`).
    pub(super) toolbar: bool,
    pub(super) filmstrip: bool,
    pub(super) details: DetailsMode,
    /// The stage `Tab` brings back.
    pub(super) details_last: DetailsMode,
    /// Which tab the details panel shows (`Ctrl+Tab` steps through them).
    pub(super) details_tab: DetailsTab,
    /// The CLIP attributes are folded out in the details panel (session-wide).
    pub(super) attributes_open: bool,
    /// The filter bar showed on its own (a filter hid everything) and the pointer is on it: it
    /// stays until the pointer leaves.
    pub(super) toolbar_held: bool,
    /// Of the menu bar and the details panel, the one switched on last: in a window too narrow
    /// for both it shows, the other gives way (`frame::MIN_PHOTO`, CER-92). Not saved; the
    /// menu bar at the start, it is the one the start screen shows.
    pub(super) front: Panel,
    /// This frame's layout (`CernoApp::take_layout`): the bar that gave way, and the details
    /// panel's rect while it lies over the photo.
    pub(super) gave_way: Option<Panel>,
    pub(super) cover: Option<Rect>,
}

impl Bars {
    /// The saved bars: only the photo, the filmstrip and the info bar by default.
    pub(super) fn restore(db: &Db) -> Self {
        let details = db
            .setting("details_mode")
            .and_then(|m| DetailsMode::from_id(&m))
            .unwrap_or(DetailsMode::Off);
        Self {
            // Off until the menu button switches it on (the user's decision F3 of 2026-10-10).
            side_bar: db.setting("side_bar").as_deref() == Some("1"),
            left_tab: db
                .setting(super::folders::SETTING)
                .and_then(|id| Tab::from_id(&id))
                .unwrap_or(Tab::Menu),
            toolbar: db.setting("top_bar").as_deref() == Some("1"),
            filmstrip: db.setting("filmstrip").as_deref() != Some("0"),
            details,
            details_last: if details == DetailsMode::Off {
                DetailsMode::On
            } else {
                details
            },
            details_tab: db
                .setting("details_tab")
                .and_then(|id| DetailsTab::from_id(&id))
                .unwrap_or(DetailsTab::Values),
            attributes_open: false,
            toolbar_held: false,
            front: Panel::Left,
            gave_way: None,
            cover: None,
        }
    }
}

/// Which optional parts of the window are shown (the info bar always is).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Panels {
    side_bar: bool,
    toolbar: bool,
    details: bool,
    filmstrip: bool,
}

impl CernoApp {
    fn panels(&self) -> Panels {
        Panels {
            side_bar: self.bars.side_bar,
            toolbar: self.bars.toolbar,
            details: self.bars.details != DetailsMode::Off,
            filmstrip: self.bars.filmstrip,
        }
    }

    pub(super) fn save_panels(&self) {
        self.db.put_flag("side_bar", self.bars.side_bar);
        self.db.put_flag("top_bar", self.bars.toolbar);
        self.db.put_flag("filmstrip", self.bars.filmstrip);
        self.db.put_setting("details_mode", self.bars.details.id());
    }

    /// The menu bar is switched on (its button, `F10`) – in a window too narrow for it and the
    /// details panel it may still have given way (`bar_shown`).
    pub(super) fn side_bar_shown(&self) -> bool {
        self.bars.side_bar
    }

    /// The menu bar on, in front of the details panel where the window is too narrow for both.
    pub(super) fn open_side_bar(&mut self) {
        self.bars.side_bar = true;
        self.bars.front = Panel::Left;
    }

    /// Whether the menu bar (`Panel::Left`) or the details panel (`Panel::Right`) is on and on
    /// screen this frame – not given way to the other.
    pub(super) fn bar_shown(&self, panel: Panel) -> bool {
        let on = match panel {
            Panel::Left => self.bars.side_bar,
            Panel::Right => self.bars.details != DetailsMode::Off,
            Panel::Top => self.bars.toolbar,
            Panel::Bottom => self.bars.filmstrip,
        };
        on && self.bars.gave_way != Some(panel)
    }

    /// The part of `rect` (the photo area or a part of it) no bar lies over: in a narrow window
    /// the details panel lies over the photo (CER-92), and what is meant to be reached – browse
    /// arrows, navigator, video bar, the grid, notices – stays left of it.
    pub(super) fn uncovered(&self, rect: Rect) -> Rect {
        match self.bars.cover {
            Some(cover) if cover.intersects(rect) => Rect::from_min_max(
                rect.min,
                egui::pos2(rect.max.x.min(cover.min.x).max(rect.min.x), rect.max.y),
            ),
            _ => rect,
        }
    }

    pub(super) fn set_details(&mut self, mode: DetailsMode) {
        if mode != DetailsMode::Off && self.bars.details == DetailsMode::Off {
            self.bars.front = Panel::Right;
        }
        self.bars.details = mode;
        if mode != DetailsMode::Off {
            self.bars.details_last = mode;
        }
    }

    /// Buttons and `F` / `Tab` / `F4`. The details panel comes back at the stage it
    /// had.
    /// A bar that gave way to the other in a narrow window comes to the front instead of
    /// going off (CER-92).
    pub(super) fn toggle_panel(&mut self, panel: Panel) {
        if self.bars.gave_way == Some(panel) {
            self.bars.front = panel;
            self.bars.gave_way = None;
            return;
        }
        match panel {
            Panel::Left if self.bars.side_bar => self.bars.side_bar = false,
            Panel::Left => self.open_side_bar(),
            Panel::Top => self.bars.toolbar = !self.bars.toolbar,
            Panel::Bottom => self.bars.filmstrip = !self.bars.filmstrip,
            Panel::Right if self.bars.details == DetailsMode::Off => {
                self.set_details(self.bars.details_last);
            }
            Panel::Right => self.bars.details = DetailsMode::Off,
        }
        self.save_panels();
    }

    /// `Shift+Tab`: hides menu bar, filter bar, details and filmstrip together – or shows all
    /// four if none is ("all" means all). The info bar stays either way.
    pub(super) fn toggle_all_panels(&mut self) {
        let Panels {
            side_bar,
            toolbar,
            details,
            filmstrip,
        } = self.panels();
        let show = !(side_bar || toolbar || details || filmstrip);
        self.bars.side_bar = show;
        self.bars.toolbar = show;
        self.bars.filmstrip = show;
        self.bars.details = if show {
            self.bars.details_last
        } else {
            DetailsMode::Off
        };
        self.save_panels();
    }

    pub(super) fn switch_language(&mut self, ctx: &egui::Context) {
        self.set_language(ctx, i18n::current().next());
    }

    pub(super) fn set_language(&mut self, ctx: &egui::Context, lang: Lang) {
        i18n::set(lang);
        self.db.put_setting("language", lang.code());
        self.language_flash = Some(Instant::now());
        ctx.request_repaint();
    }

    /// The flag in the middle of the photo area for a moment after switching.
    pub(super) fn draw_language_flash(&mut self, ctx: &egui::Context, area: Rect) {
        let Some(since) = self.language_flash else {
            return;
        };
        let elapsed = since.elapsed();
        if elapsed >= LANGUAGE_FLASH {
            self.language_flash = None;
            return;
        }
        let fade_start = LANGUAGE_FLASH - LANGUAGE_FADE;
        let opacity = if elapsed <= fade_start {
            1.0
        } else {
            1.0 - (elapsed - fade_start).as_secs_f32() / LANGUAGE_FADE.as_secs_f32()
        };
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("language-flash")));
        overlays::language_flash(&painter, area, i18n::current(), opacity);
        ctx.request_repaint();
    }
}
