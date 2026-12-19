//! The left bar's tabs and its folder tab (CER-88): *Recently opened* – the start screen's
//! list – and below it the tree of the computer's folders (`folders::Tree`). A click on a
//! folder opens it, its chevron only unfolds it (the owner's decision E3 of 2026-12-19). Like
//! the menu, the rows never take egui's focus (`Sense::CLICK`); the keyboard reaches them
//! through the folder mode (`Ctrl+F9`), whose frame Cerno paints itself.

use std::path::{Path, PathBuf};

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    Align2, CursorIcon, FontId, Id, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    pos2, vec2,
};

use crate::folders::{Fold, Kind, Line};
use crate::i18n;
use crate::theme::{self, icon, radius, text, tokens};
use crate::ui::icons;

/// A folder's line of the tree.
pub const ROW: f32 = 26.0;
/// A recently opened folder: its name over where it lies.
pub const RECENT_ROW: f32 = 40.0;
/// A section's title (*Recently opened*, *All folders*).
const TITLE: f32 = 30.0;
/// How far one level of the tree is indented.
const INDENT: f32 = 14.0;
/// The room a name keeps however deep its folder lies: a deep tree indents less.
const NAME_MIN: f32 = 110.0;

/// How far one level indents in a bar `width` wide whose deepest line is `depth` down.
fn indent_step(width: f32, depth: usize) -> f32 {
    // The row's margins and padding (8 left, 11 right), chevron and icon (38), the name.
    let room = (width - 8.0 - 38.0 - 11.0 - NAME_MIN).max(0.0);
    if depth == 0 {
        INDENT
    } else {
        INDENT.min(room / depth as f32)
    }
}
/// Height of the tab strip, as the details panel's.
pub const TABS_HEIGHT: f32 = crate::ui::details::TABS_HEIGHT;

/// The left bar's two tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Menu,
    Folders,
}

impl Tab {
    pub const ALL: [Self; 2] = [Self::Menu, Self::Folders];

    /// For the settings.
    pub fn id(self) -> &'static str {
        match self {
            Self::Menu => "menu",
            Self::Folders => "folders",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tab| tab.id() == id)
    }
}

/// The tab strip at the top of the left bar. Returns another tab when it was clicked.
pub fn tabs(ui: &mut Ui, rect: Rect, current: Tab) -> Option<Tab> {
    let t = i18n::t();
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, tokens::SURFACE);
    let line = Stroke::new(1.0, tokens::LINE);
    painter.vline(rect.right() - 0.5, rect.y_range(), line);
    painter.hline(rect.x_range(), rect.bottom() - 0.5, line);
    let index = Tab::ALL.iter().position(|tab| *tab == current).unwrap_or(0);
    crate::ui::tabs::strip(
        ui,
        rect,
        &[t.tab_menu, t.tab_folders],
        index,
        Id::unique("left-bar-tab"),
        crate::ui::tabs::Widths::Equal,
    )
    .and_then(|i| Tab::ALL.get(i).copied())
}

/// What the folder tab shows this frame.
pub struct Shown<'a> {
    /// The folders opened last, and whether each is there.
    pub recent: &'a [(PathBuf, bool)],
    pub lines: &'a [Line],
    /// The open folder: marked in the list and in the tree.
    pub current: Option<&'a Path>,
    /// The folder mode's frame: a row – the recent ones first, then the tree's lines.
    pub frame: Option<usize>,
    /// The frame moved by a key: the rows scroll so it shows.
    pub scroll: bool,
    /// The rows scroll so the open folder's line stands in the middle.
    pub reveal: bool,
}

/// What a click asked for.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Output {
    /// A folder of the tree to open.
    pub open: Option<PathBuf>,
    /// A recently opened folder to open (its place in the list).
    pub open_recent: Option<usize>,
    /// A folder to unfold or fold (its chevron).
    pub toggle: Option<PathBuf>,
    /// The row a click hit: the folder mode's frame goes there.
    pub row: Option<usize>,
}

/// Draws the folder tab into `rect`.
pub fn draw(ui: &mut Ui, rect: Rect, shown: &Shown<'_>) -> Output {
    let t = i18n::t();
    let mut out = Output::default();
    ui.painter().rect_filled(rect, 0.0, tokens::SURFACE);
    ui.painter().vline(
        rect.right() - 0.5,
        rect.y_range(),
        Stroke::new(1.0, tokens::LINE),
    );
    let mut panel = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("folder-tab"));
    let id = Id::unique("folder-tab");
    let current = shown.current;
    ScrollArea::vertical()
        .auto_shrink(false)
        .id_salt("folder-tab-scroll")
        .show(&mut panel, |ui| {
            ui.set_width(rect.width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let width = rect.width() - 1.0;
            if !shown.recent.is_empty() {
                title(ui, width, t.welcome_recent);
            }
            for (i, (path, there)) in shown.recent.iter().enumerate() {
                let (slot, _) = ui.allocate_exact_size(vec2(width, RECENT_ROW), Sense::hover());
                let area = slot.shrink2(vec2(4.0, 1.0));
                let here = current.is_some_and(|c| crate::folders::same(c, path));
                let response = recent_row(ui, area, id.with(("recent", i)), path, *there, here);
                frame(ui, area, shown, i);
                if response.clicked() {
                    out.row = Some(i);
                    if *there {
                        out.open_recent = Some(i);
                    }
                }
            }
            title(ui, width, t.folders_all);
            let deepest = shown.lines.iter().map(|line| line.depth).max().unwrap_or(0);
            let step = indent_step(width, deepest);
            for (k, line) in shown.lines.iter().enumerate() {
                let row = shown.recent.len() + k;
                let (slot, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
                // A folder of thousands: only the lines on screen are drawn (and the frame's,
                // which scrolls into view).
                let here = current.is_some_and(|c| crate::folders::same(c, &line.path));
                if here && shown.reveal {
                    ui.scroll_to_rect(slot, Some(eframe::egui::Align::Center));
                }
                if !ui.is_rect_visible(slot) && !(shown.scroll && shown.frame == Some(row)) {
                    continue;
                }
                let area = slot.shrink2(vec2(4.0, 0.0));
                let clicked = tree_row(ui, area, id.with(("line", k)), line, here, step);
                frame(ui, area, shown, row);
                match clicked {
                    Some(Hit::Chevron) => {
                        out.row = Some(row);
                        out.toggle = Some(line.path.clone());
                    }
                    Some(Hit::Row) => {
                        out.row = Some(row);
                        if line.fold != Fold::Unreadable {
                            out.open = Some(line.path.clone());
                        }
                    }
                    None => {}
                }
            }
            ui.add_space(8.0);
        });
    out
}

/// A section's title in the overline style.
fn title(ui: &mut Ui, width: f32, label: &str) {
    let (slot, _) = ui.allocate_exact_size(vec2(width, TITLE), Sense::hover());
    let painter = ui.painter();
    let mut job = theme::overline_job(label, tokens::MUTED);
    job.wrap = TextWrapping::truncate_at_width(slot.width() - 24.0);
    let galley = painter.layout_job(job);
    let y = slot.center().y + 3.0 - galley.size().y / 2.0;
    painter.galley(pos2(slot.left() + 14.0, y), galley, tokens::MUTED);
}

/// The folder mode's frame on row `row`, scrolled into view when it moved.
fn frame(ui: &Ui, area: Rect, shown: &Shown<'_>, row: usize) {
    if shown.frame != Some(row) {
        return;
    }
    ui.painter().rect_stroke(
        area,
        radius::MD,
        Stroke::new(2.0, tokens::ACCENT),
        StrokeKind::Inside,
    );
    if shown.scroll {
        ui.scroll_to_rect(area.expand(4.0), None);
    }
}

/// The background of a row: the open folder in the accent's quiet fill, hover neutral.
fn background(ui: &Ui, area: Rect, hovered: bool, here: bool) {
    if here {
        ui.painter()
            .rect_filled(area, radius::MD, tokens::ACCENT_SUBTLE);
    } else if hovered {
        ui.painter().rect_filled(area, radius::MD, tokens::HOVER);
    }
}

/// A recently opened folder: its name over where it lies; one that is gone greyed out with the
/// reason.
fn recent_row(
    ui: &mut Ui,
    area: Rect,
    id: Id,
    path: &Path,
    there: bool,
    here: bool,
) -> eframe::egui::Response {
    let t = i18n::t();
    let mut response = ui.interact(area, id, Sense::CLICK);
    if there {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    background(ui, area, response.hovered() && there, here);
    let (ink, faint) = if there {
        (tokens::TEXT, tokens::MUTED)
    } else {
        (tokens::DISABLED, tokens::DISABLED)
    };
    let painter = ui.painter();
    icons::glyph(
        painter,
        pos2(area.left() + 16.0, area.center().y),
        icon::HISTORY,
        icons::INLINE,
        faint,
    );
    let left = area.left() + 30.0;
    let room = area.right() - 6.0 - left;
    let name = line_job(&crate::recent::name_of(path), text::BODY, ink, room);
    let place = path
        .parent()
        .map_or_else(String::new, |p| p.display().to_string());
    let place = line_job(&place, text::SMALL, faint, room);
    let (name, place) = (painter.layout_job(name), painter.layout_job(place));
    let elided = name.elided || place.elided;
    painter.galley(pos2(left, area.top() + 4.0), name, ink);
    painter.galley(
        pos2(left, area.bottom() - 4.0 - place.size().y),
        place,
        faint,
    );
    if !there {
        response.on_hover_text(format!("{}\n{}", path.display(), t.welcome_recent_missing))
    } else if elided {
        response.on_hover_text(path.display().to_string())
    } else {
        response
    }
}

/// What a click on a line of the tree hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hit {
    Chevron,
    Row,
}

/// A line of the tree: its chevron, its icon and name, indented by its depth.
fn tree_row(ui: &mut Ui, area: Rect, id: Id, line: &Line, here: bool, step: f32) -> Option<Hit> {
    let t = i18n::t();
    let indent = area.left() + 4.0 + line.depth as f32 * step;
    let chevron = Rect::from_min_max(pos2(indent, area.top()), pos2(indent + 16.0, area.bottom()));
    let readable = line.fold != Fold::Unreadable;
    let row = ui.interact(area, id, Sense::CLICK);
    let row = if readable {
        row.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        row.on_hover_text(t.folders_unreadable)
    };
    let foldable = matches!(line.fold, Fold::Closed | Fold::Open | Fold::Reading);
    let fold = foldable.then(|| {
        ui.interact(chevron, id.with("chevron"), Sense::CLICK)
            .on_hover_cursor(CursorIcon::PointingHand)
    });
    background(ui, area, row.hovered() && readable, here);
    let painter = ui.painter();
    let c = chevron.center();
    match line.fold {
        Fold::Closed => icons::chevron(painter, c, false, tokens::MUTED),
        Fold::Open => icons::chevron(painter, c, true, tokens::MUTED),
        Fold::Reading => {
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "…",
                FontId::proportional(text::SMALL),
                tokens::MUTED,
            );
        }
        Fold::Leaf | Fold::Unreadable => {}
    }
    let (glyph, tint) = match line.kind {
        Kind::Drive => (icon::HARD_DRIVE, tokens::MUTED),
        Kind::Home => (icon::HOUSE, tokens::MUTED),
        Kind::Folder if here => (icon::FOLDER_OPEN, tokens::ACCENT_STRONG),
        Kind::Folder => (icon::FOLDER, tokens::MUTED),
    };
    let ink = if readable {
        tokens::TEXT
    } else {
        tokens::DISABLED
    };
    icons::glyph(
        painter,
        pos2(chevron.right() + 9.0, c.y),
        glyph,
        icons::INLINE,
        if readable { tint } else { tokens::DISABLED },
    );
    let left = chevron.right() + 22.0;
    let job = line_job(
        &line.name,
        text::BODY,
        ink,
        (area.right() - 6.0 - left).max(10.0),
    );
    let galley = painter.layout_job(job);
    let elided = galley.elided;
    painter.galley(pos2(left, c.y - galley.size().y / 2.0), galley, ink);
    if elided && readable {
        let _ = row.clone().on_hover_text(line.path.display().to_string());
    }
    if fold.is_some_and(|f| f.clicked()) {
        Some(Hit::Chevron)
    } else if row.clicked() {
        Some(Hit::Row)
    } else {
        None
    }
}

/// Height of the folder bar over the grid (CER-88).
pub const BAR: f32 = 40.0;
/// A button of that bar.
const CHIP: f32 = 28.0;
/// The longest a folder's name gets in the bar before it is cut with "…".
const CHIP_NAME: f32 = 160.0;

/// What a click in the grid's folder bar asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarClick {
    Open(PathBuf),
    /// `+n more`: the folder tab.
    More,
}

/// The folder bar over the grid: one level up, then the open folder's subfolders in one row –
/// those that don't fit behind `+n more`, which shows the folder tab. Its height never
/// changes, so the photos don't move when the subfolders come in.
pub fn grid_bar(
    ui: &mut Ui,
    rect: Rect,
    parent: Option<&Path>,
    children: &[PathBuf],
) -> Option<BarClick> {
    let t = i18n::t();
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, tokens::SURFACE);
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, tokens::LINE),
    );
    let font = FontId::proportional(text::BODY);
    let name = |path: &Path| {
        let job = line_job(
            &crate::recent::name_of(path),
            text::BODY,
            tokens::TEXT,
            CHIP_NAME,
        );
        painter.layout_job(job)
    };
    // Room for a button: padding, icon, gap, name, padding.
    let width = |galley: &eframe::egui::Galley| 10.0 + icons::INLINE + 6.0 + galley.size().x + 10.0;
    let top = rect.center().y - CHIP / 2.0;
    let mut x = rect.left() + 8.0;
    let mut clicked = None;
    let chip = |ui: &mut Ui,
                x: f32,
                w: f32,
                glyph: Option<char>,
                galley: std::sync::Arc<eframe::egui::Galley>,
                id: Id,
                tip: String| {
        let area = Rect::from_min_size(pos2(x, top), vec2(w, CHIP));
        let response = ui
            .interact(area, id, Sense::CLICK)
            .on_hover_cursor(CursorIcon::PointingHand);
        let painter = ui.painter().with_clip_rect(rect);
        if response.hovered() {
            painter.rect_filled(area, radius::MD, tokens::HOVER);
        }
        painter.rect_stroke(
            area,
            radius::MD,
            Stroke::new(1.0, tokens::LINE),
            StrokeKind::Inside,
        );
        let mut left = area.left() + 10.0;
        if let Some(glyph) = glyph {
            icons::glyph(
                &painter,
                pos2(left + icons::INLINE / 2.0, area.center().y),
                glyph,
                icons::INLINE,
                tokens::MUTED,
            );
            left += icons::INLINE + 6.0;
        }
        let y = area.center().y - galley.size().y / 2.0;
        painter.galley(pos2(left, y), galley, tokens::TEXT);
        response.on_hover_text(tip).clicked()
    };
    if let Some(parent) = parent {
        let galley = name(parent);
        let w = width(&galley);
        let tip = format!("{}\n{}", t.folders_up, parent.display());
        if chip(
            ui,
            x,
            w,
            Some(icon::FOLDER_UP),
            galley,
            Id::unique("grid-folders-up"),
            tip,
        ) {
            clicked = Some(BarClick::Open(parent.to_path_buf()));
        }
        x += w + 8.0;
        if !children.is_empty() {
            painter.vline(
                x,
                (rect.center().y - 9.0)..=(rect.center().y + 9.0),
                Stroke::new(1.0, tokens::LINE),
            );
            x += 9.0;
        }
    }
    let galleys: Vec<_> = children.iter().map(|path| name(path)).collect();
    let widths: Vec<f32> = galleys.iter().map(|g| width(g)).collect();
    let right = rect.right() - 8.0;
    // How many fit – with room for `+n more` when not all do.
    let all: f32 = widths.iter().map(|w| w + 6.0).sum();
    let fit = if x + all <= right + 6.0 {
        children.len()
    } else {
        let more = painter
            .layout_no_wrap((t.folders_more)(children.len()), font.clone(), tokens::TEXT)
            .size()
            .x
            + 20.0;
        let mut used = x;
        widths
            .iter()
            .take_while(|w| {
                used += *w + 6.0;
                used - 6.0 <= right - more - 6.0
            })
            .count()
    };
    for (i, (galley, w)) in galleys.into_iter().zip(&widths).take(fit).enumerate() {
        let path = &children[i];
        let tip = path.display().to_string();
        if chip(
            ui,
            x,
            *w,
            Some(icon::FOLDER),
            galley,
            Id::unique(("grid-folder", i)),
            tip,
        ) {
            clicked = Some(BarClick::Open(path.clone()));
        }
        x += w + 6.0;
    }
    if fit < children.len() {
        let label = (t.folders_more)(children.len() - fit);
        let galley = painter.layout_no_wrap(label, font, tokens::TEXT);
        let w = galley.size().x + 20.0;
        if chip(
            ui,
            x,
            w,
            None,
            galley,
            Id::unique("grid-folders-more"),
            t.tab_folders.to_owned(),
        ) {
            clicked = Some(BarClick::More);
        }
    }
    clicked
}

/// One line of text cut with "…" where it doesn't fit.
fn line_job(text: &str, size: f32, colour: eframe::egui::Color32, width: f32) -> LayoutJob {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), FontId::proportional(size), colour);
    job.wrap = TextWrapping::truncate_at_width(width);
    job
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput};

    fn lines() -> Vec<Line> {
        let line = |path: &str, depth, kind, fold| Line {
            path: PathBuf::from(path),
            name: crate::library::file_name_lossy(Path::new(path)),
            depth,
            kind,
            fold,
        };
        vec![
            line("/d", 0, Kind::Drive, Fold::Open),
            line("/d/Fotos", 1, Kind::Folder, Fold::Closed),
            line("/d/Musik", 1, Kind::Folder, Fold::Leaf),
            line("/locked", 0, Kind::Drive, Fold::Unreadable),
        ]
    }

    const RECT: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(256.0, 700.0),
    };

    /// A click at `at`: what the tab reported, and the context.
    fn click(recent: &[(PathBuf, bool)], at: Pos2) -> (Output, Context) {
        let ctx = crate::theme::test_context();
        let lines = lines();
        let mut got = Output::default();
        for events in [
            vec![Event::PointerMoved(at)],
            vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
            vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        ] {
            let shown = Shown {
                recent,
                lines: &lines,
                current: Some(Path::new("/d/Fotos")),
                frame: None,
                scroll: false,
                reveal: false,
            };
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(RECT),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let out = draw(ui, RECT, &shown);
                    if out != Output::default() {
                        got = out;
                    }
                },
            );
            output.textures_delta.clear();
        }
        (got, ctx)
    }

    /// A click at `at` in the grid's folder bar (600 × 40).
    fn bar_click(parent: Option<&Path>, children: &[PathBuf], at: Pos2) -> Option<BarClick> {
        let ctx = crate::theme::test_context();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, BAR));
        let mut got = None;
        for events in [
            vec![Event::PointerMoved(at)],
            vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
            vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        ] {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(rect),
                    events,
                    ..Default::default()
                },
                |ui| {
                    if let Some(click) = grid_bar(ui, rect, parent, children) {
                        got = Some(click);
                    }
                },
            );
            output.textures_delta.clear();
        }
        got
    }

    /// One level up comes first; subfolders that don't fit go behind `+n more` at the end.
    #[test]
    fn the_grid_bar_goes_up_and_into_subfolders() {
        let parent = Path::new("/d/Fotos");
        let few = vec![PathBuf::from("/d/Fotos/2026/Herbst")];
        assert_eq!(
            bar_click(Some(parent), &few, pos2(20.0, BAR / 2.0)),
            Some(BarClick::Open(parent.to_path_buf()))
        );
        // Without a parent (a drive) the first subfolder stands first.
        assert_eq!(
            bar_click(None, &few, pos2(20.0, BAR / 2.0)),
            Some(BarClick::Open(few[0].clone()))
        );
        let many: Vec<PathBuf> = (1..=30)
            .map(|n| PathBuf::from(format!("/d/Fotos/2026/Folder {n:02}")))
            .collect();
        let last = (300..590)
            .rev()
            .step_by(8)
            .find_map(|x| bar_click(Some(parent), &many, pos2(x as f32, BAR / 2.0)));
        assert_eq!(last, Some(BarClick::More), "the rightmost button");
        assert_eq!(
            bar_click(Some(parent), &few, pos2(590.0, BAR / 2.0)),
            None,
            "beside them"
        );
    }

    /// The tree's first line, below the title (no recent folders).
    fn line_y(k: usize) -> f32 {
        TITLE + k as f32 * ROW + ROW / 2.0
    }

    #[test]
    fn a_click_on_a_folder_opens_it_its_chevron_unfolds_it() {
        let (out, ctx) = click(&[], pos2(150.0, line_y(1)));
        assert_eq!(out.open, Some(PathBuf::from("/d/Fotos")));
        assert_eq!(out.row, Some(1));
        assert!(ctx.memory(|m| m.focused().is_none()), "no egui focus");
        // The chevron of `Fotos` (depth 1).
        let chevron = 4.0 + 4.0 + INDENT + 8.0;
        let (out, _) = click(&[], pos2(chevron, line_y(1)));
        assert_eq!(out.toggle, Some(PathBuf::from("/d/Fotos")));
        assert_eq!(out.open, None);
    }

    #[test]
    fn a_folder_that_cant_be_read_opens_nothing() {
        let (out, _) = click(&[], pos2(150.0, line_y(3)));
        assert_eq!(out.open, None);
        assert_eq!(out.row, Some(3), "the frame still goes there");
    }

    #[test]
    fn a_recent_folder_opens_unless_it_is_gone() {
        let recent = vec![
            (PathBuf::from("/d/Fotos"), true),
            (PathBuf::from("/gone"), false),
        ];
        let first = TITLE + RECENT_ROW / 2.0;
        let (out, _) = click(&recent, pos2(150.0, first));
        assert_eq!(out.open_recent, Some(0));
        let (out, _) = click(&recent, pos2(150.0, first + RECENT_ROW));
        assert_eq!(out.open_recent, None);
        assert_eq!(out.row, Some(1));
        // The tree starts below the list and its title; its rows count on from the list's.
        let tree = TITLE + 2.0 * RECENT_ROW + TITLE + ROW / 2.0;
        let (out, _) = click(&recent, pos2(150.0, tree));
        assert_eq!(out.open, Some(PathBuf::from("/d")));
        assert_eq!(out.row, Some(2));
    }

    /// A deep tree indents less, so the deepest name keeps its room.
    #[test]
    fn a_deep_tree_indents_less() {
        assert_eq!(indent_step(256.0, 3), INDENT);
        let step = indent_step(256.0, 15);
        assert!(step < INDENT);
        let name_left = 4.0 + 4.0 + 15.0 * step + 16.0 + 22.0;
        assert!(256.0 - 11.0 - name_left >= NAME_MIN - 0.01, "{name_left}");
    }

    #[test]
    fn the_tabs_keep_their_ids() {
        for tab in Tab::ALL {
            assert_eq!(Tab::from_id(tab.id()), Some(tab));
        }
        assert_eq!(Tab::from_id("help"), None);
    }

    /// Both tab labels fit half the bar in every language.
    #[test]
    fn the_tab_labels_fit() {
        let ctx = crate::theme::test_context();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            let painter = ui.painter();
            for lang in crate::i18n::Lang::ALL {
                let t = lang.texts();
                for label in [t.tab_menu, t.tab_folders] {
                    let width = painter
                        .layout_no_wrap(label.to_owned(), theme::strong(text::BODY), tokens::TEXT)
                        .size()
                        .x;
                    assert!(
                        width * 1.05 < crate::ui::side_bar::WIDTH / 2.0 - 20.0,
                        "{label}"
                    );
                }
            }
        });
        output.textures_delta.clear();
    }
}
