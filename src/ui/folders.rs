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
            for (k, line) in shown.lines.iter().enumerate() {
                let row = shown.recent.len() + k;
                let (slot, _) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
                let area = slot.shrink2(vec2(4.0, 0.0));
                let here = current.is_some_and(|c| crate::folders::same(c, &line.path));
                let clicked = tree_row(ui, area, id.with(("line", k)), line, here);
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
fn tree_row(ui: &mut Ui, area: Rect, id: Id, line: &Line, here: bool) -> Option<Hit> {
    let t = i18n::t();
    let indent = area.left() + 4.0 + line.depth as f32 * INDENT;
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
