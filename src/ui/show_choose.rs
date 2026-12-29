//! The pictures of the photo show, all in one grid: bright ones are in it, dark ones are not.
//! A click changes that.

use eframe::egui::{
    Align, Align2, Color32, Context, FontId, Id, Key, Label, Layout, Modifiers, Rect, RichText,
    ScrollArea, Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2, pos2, vec2,
};

use super::show::{Choice, cover, segments, small, tinted};
use crate::i18n;
use crate::theme::{self, text, tokens};
use crate::ui::{icons, modal};

/// As wide as the window allows, up to this.
const WIDTH: f32 = 1280.0;
/// A cell is about this wide.
const CELL: f32 = 164.0;
const GAP: f32 = 8.0;

#[derive(Default)]
pub struct Cell {
    pub name: String,
    pub inside: bool,
    /// Why it stays out.
    pub why: Option<&'static str>,
    /// A video's length: `0:12`.
    pub video: Option<String>,
    pub thumb: Option<TextureHandle>,
}

pub struct View<'a> {
    pub tabs: Vec<Choice>,
    /// `2:44 · 58 of 1516 photos · 14 of 168 videos`.
    pub line: String,
    /// The user chose the pictures (else Cerno).
    pub by_hand: bool,
    /// Nothing can be changed yet: the music is still listened to.
    pub waiting: bool,
    pub count: usize,
    /// The cell the keys act on.
    pub cursor: usize,
    /// It was moved from outside: the grid scrolls to it.
    pub follow: bool,
    pub cell: &'a dyn Fn(usize) -> Cell,
}

/// What was chosen this frame.
#[derive(Debug, Default)]
pub struct Output {
    pub tab: Option<usize>,
    /// A cell to change, and whether all from the last one changed go with it.
    pub change: Option<(usize, bool)>,
    pub cursor: Option<usize>,
    pub auto: bool,
    pub done: bool,
}

pub fn show(ctx: &Context, window: Rect, view: &View<'_>) -> Output {
    let t = i18n::t();
    let width = WIDTH.min(window.width() - 32.0);
    let mut out = Output::default();
    let (step, rows, space, extend, done) = ctx.input_mut(|i| {
        // First: without `Shift` the key would match this press as well.
        let extend = i.consume_key(Modifiers::SHIFT, Key::Space);
        let mut key = |key| i32::from(i.consume_key(Modifiers::NONE, key));
        let step = key(Key::ArrowRight) - key(Key::ArrowLeft);
        let rows = key(Key::ArrowDown) - key(Key::ArrowUp);
        let ends = key(Key::End) - key(Key::Home);
        let space = key(Key::Space) > 0;
        let done = [Key::Enter, Key::Escape, Key::T, Key::L].map(&mut key);
        (
            step + ends * 1_000_000,
            rows,
            space,
            extend,
            done.contains(&1),
        )
    });
    let modal = modal::show(ctx, window, Id::unique("show-choose"), width, |ui| {
        let top_right = ui.max_rect().right_top() + vec2(8.0, -8.0);
        ui.label(
            RichText::new(t.show_choose_title)
                .font(theme::strong(text::VALUE))
                .color(tokens::TEXT),
        );
        out.done = modal::close_button(ui, top_right, t.btn_close);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            out.tab = segments(ui, "tabs", &view.tabs);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let button = theme::secondary_button(t.show_auto).compact();
                let button = ui
                    .add_enabled(view.by_hand, button)
                    .on_hover_text(t.show_auto_hint)
                    .on_disabled_hover_text(t.show_choose_auto);
                out.auto = button.clicked();
            });
        });
        let who = if view.by_hand {
            t.show_choose_hand
        } else {
            t.show_choose_auto
        };
        ui.add(Label::new(RichText::new(&view.line).color(tokens::TEXT)).truncate());
        ui.add(Label::new(small(who)).truncate()).on_hover_text(who);
        ui.add_space(4.0);
        let below = 12.0 + theme::CONTROL + 3.0 * ui.spacing().item_spacing.y;
        let height = modal::list_height(ui, window, f32::INFINITY, below);
        grid(ui, view, height, (step, rows), &mut out);
        ui.add_space(12.0);
        modal::buttons(ui, |ui| {
            let done = ui.add(theme::primary_button(t.show_done));
            out.done |= done.on_hover_text("Enter").clicked();
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(Label::new(small(t.show_choose_keys)).truncate());
            });
        });
    });
    if (space || extend) && view.count > 0 {
        out.change = Some((view.cursor, extend));
    }
    if view.waiting {
        out.change = None;
    }
    out.done |= done || modal.outside;
    out
}

fn grid(ui: &mut Ui, view: &View<'_>, height: f32, keys: (i32, i32), out: &mut Output) {
    // Always seen: with many photos it is the quickest way through them.
    ui.spacing_mut().scroll = eframe::egui::style::ScrollStyle::solid();
    let bar = ui.spacing().scroll.allocated_width();
    let room = ui.available_width() - bar;
    let columns = (((room + GAP) / (CELL + GAP)).floor() as usize).max(2);
    let width = (room - GAP * (columns - 1) as f32) / columns as f32;
    let size = vec2(width, (width * 0.68).round());
    let lines = view.count.div_ceil(columns);
    let mut cursor = view.cursor.min(view.count.saturating_sub(1));
    let mut follow = view.follow;
    if keys != (0, 0) && view.count > 0 {
        let to = cursor as i64 + i64::from(keys.0) + i64::from(keys.1) * columns as i64;
        cursor = to.clamp(0, view.count as i64 - 1) as usize;
        out.cursor = Some(cursor);
        follow = true;
    }
    let step = size.y + GAP;
    let memory = ui.scope_id().with("offset");
    let mut area = ScrollArea::vertical()
        .id_salt("show-choose-grid")
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, false]);
    if follow {
        let now = ui.data(|d| d.get_temp::<f32>(memory)).unwrap_or(0.0);
        let top = (cursor / columns) as f32 * step;
        area = area.vertical_scroll_offset(now.min(top).max(top + step - height).max(0.0));
    }
    let salt = ui.scope_id().with("cell");
    ui.spacing_mut().item_spacing.y = GAP;
    let shown = area.show_rows(ui, size.y, lines, |ui, range| {
        for line in range {
            let (row, _) = ui.allocate_exact_size(vec2(room, size.y), Sense::hover());
            for column in 0..columns {
                let index = line * columns + column;
                if index >= view.count {
                    break;
                }
                let at = pos2(row.left() + (width + GAP) * column as f32, row.top());
                let rect = Rect::from_min_size(at, size);
                let cell = (view.cell)(index);
                if paint(ui, rect, salt.with(index), &cell, view.waiting) {
                    out.change = Some((index, ui.input(|i| i.modifiers.shift)));
                    out.cursor = Some(index);
                }
                if index == cursor {
                    let edge = Stroke::new(2.0, tokens::TEXT);
                    let frame = rect;
                    let radius = theme::radius::SM;
                    ui.painter()
                        .rect_stroke(frame, radius, edge, StrokeKind::Inside);
                }
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(memory, shown.state.clamped_offset().y));
}

/// One picture; `true` when it was clicked.
fn paint(ui: &Ui, rect: Rect, id: Id, cell: &Cell, waiting: bool) -> bool {
    let mut hint = cell.name.clone();
    if let Some(why) = cell.why {
        hint = format!("{hint}\n{why}");
    }
    let response = ui.interact(rect, id, Sense::CLICK).on_hover_text(hint);
    let painter = ui.painter().with_clip_rect(ui.clip_rect());
    painter.rect_filled(rect, theme::radius::SM, tokens::SURFACE_MUTED);
    if let Some(thumb) = &cell.thumb {
        if cell.inside {
            cover(&painter, rect, thumb);
        } else {
            tinted(&painter, rect, thumb, Color32::WHITE.gamma_multiply(0.28));
        }
    }
    let font = FontId::proportional(text::SMALL);
    if let Some(length) = &cell.video {
        icons::play(&painter, rect.center(), 14.0);
        let galley = painter.layout_no_wrap(length.clone(), font.clone(), tokens::TEXT);
        let size = galley.size() + vec2(8.0, 2.0);
        let label = Rect::from_min_size(rect.right_top() + vec2(-size.x - 4.0, 4.0), size);
        painter.rect_filled(label, theme::radius::SM, tokens::PHOTO_VEIL);
        painter.galley(label.min + vec2(4.0, 1.0), galley, tokens::TEXT);
    }
    let mark = rect.min + Vec2::splat(13.0);
    if cell.inside {
        let edge = Stroke::new(2.0, tokens::ACCENT);
        painter.rect_stroke(rect, theme::radius::SM, edge, StrokeKind::Inside);
        icons::selected_mark(&painter, mark, tokens::ACCENT_FILL, tokens::TEXT);
    } else {
        painter.circle_filled(mark, 8.0, tokens::PHOTO_VEIL);
        painter.circle_stroke(mark, 7.5, Stroke::new(1.0, tokens::MUTED));
        if let Some(why) = cell.why {
            let inner = rect.shrink(6.0);
            let place = inner.left_bottom();
            painter
                .with_clip_rect(inner.intersect(ui.clip_rect()))
                .text(place, Align2::LEFT_BOTTOM, why, font, tokens::TEXT);
        }
    }
    if response.hovered() && !waiting {
        let edge = Stroke::new(1.0, tokens::TEXT);
        painter.rect_stroke(rect, theme::radius::SM, edge, StrokeKind::Inside);
    }
    response.clicked()
}
