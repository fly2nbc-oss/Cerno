//! The gamepad's quick menu (*Start*, the owner's decisions E1–E5 of 2026-12-29): a few large rows
//! on the left over the photo, which stays in sight. Only drawn here – what the rows are and
//! what the buttons do is `app/pad_menu.rs`. It is read from the sofa, so its text grows with the
//! window instead of taking the design system's sizes, and why a row can't run stands under the
//! rows: a gamepad shows no tooltip.

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    Align2, Area, Context, CursorIcon, FontId, Id, Order, Rect, Sense, Stroke, StrokeKind, pos2,
    vec2,
};

use crate::i18n;
use crate::theme::{self, radius, text, tokens};
use crate::ui::{gamepad, icons};

/// The rows' text as a share of the window's height: capitals of ~20 arc minutes on 55 inches
/// from 2.5 m.
const TEXT_SHARE: f32 = 0.03;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Plain,
    Toggle(bool),
}

pub struct Row {
    pub label: String,
    pub look: Look,
    /// Why it can't run now, shown under the rows while the cursor is on it.
    pub disabled: Option<&'static str>,
}

/// What the mouse did: the menu is the gamepad's, but a click must not do nothing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Output {
    pub clicked: Option<usize>,
    /// A click beside the menu.
    pub close: bool,
}

/// Draws the menu over `area`, the cursor on row `cursor`.
pub fn show(ctx: &Context, window: Rect, area: Rect, cursor: usize, rows: &[Row]) -> Output {
    let t = i18n::t();
    let mut out = Output::default();
    let size = (window.height() * TEXT_SHARE).max(text::BODY);
    let small = (size * 0.72).max(text::SMALL);
    let (row_height, pad, mark) = (size * 1.9, size * 0.6, size * 1.8);
    Area::new(Id::unique("pad-menu"))
        .order(Order::Foreground)
        .fixed_pos(window.min)
        .show(ctx, |ui| {
            let backdrop = ui.allocate_rect(window, Sense::click());
            let painter = ui.painter().clone();
            let font = FontId::proportional(size);
            let measure = |text: String, size: f32| {
                painter
                    .layout_no_wrap(text, FontId::proportional(size), tokens::TEXT)
                    .size()
                    .x
            };
            let widest = rows
                .iter()
                .map(|row| measure(row.label.clone(), size))
                .fold(size * 9.0, f32::max);
            let width = (widest + mark + 3.0 * pad).min(area.width() - 2.0 * pad);
            // Two lines for a reason, always kept free, so nothing moves with the cursor.
            let foot = small * 5.2;
            let height = rows.len() as f32 * row_height + foot + 2.0 * pad;
            let card = Rect::from_min_size(
                pos2(
                    area.left() + pad,
                    (area.center().y - height / 2.0).max(window.top() + 4.0),
                ),
                vec2(width, height),
            );
            ui.interact(card, Id::unique("pad-menu-card"), Sense::click());
            theme::paint_card(&painter, card, radius::XL);
            for (index, row) in rows.iter().enumerate() {
                let rect = Rect::from_min_size(
                    pos2(
                        card.left() + pad,
                        card.top() + pad + index as f32 * row_height,
                    ),
                    vec2(width - 2.0 * pad, row_height),
                );
                let response = ui
                    .interact(rect, Id::unique(("pad-menu-row", index)), Sense::CLICK)
                    .on_hover_cursor(CursorIcon::PointingHand);
                if response.clicked() {
                    out.clicked = Some(index);
                }
                if index == cursor {
                    // The fill alone is hard to see across a room: with a frame.
                    painter.rect(
                        rect,
                        radius::LG,
                        tokens::ACCENT_SUBTLE,
                        Stroke::new((size / 12.0).max(1.5), tokens::ACCENT_STRONG),
                        StrokeKind::Inside,
                    );
                }
                let ink = if row.disabled.is_some() {
                    tokens::DISABLED
                } else {
                    tokens::TEXT
                };
                let y = rect.center().y;
                if let Look::Toggle(on) = row.look {
                    let centre = pos2(rect.left() + mark / 2.0, y);
                    painter.rect_stroke(
                        Rect::from_center_size(centre, vec2(size, size)),
                        radius::SM,
                        Stroke::new(
                            (size / 14.0).max(1.0),
                            if on {
                                tokens::ACCENT
                            } else {
                                tokens::LINE_STRONG
                            },
                        ),
                        StrokeKind::Inside,
                    );
                    if on {
                        icons::check(&painter, centre, size * 0.85, tokens::ACCENT_STRONG);
                    }
                }
                let right = rect.right() - pad;
                let left = rect.left() + mark;
                let mut job = LayoutJob::simple_singleline(row.label.clone(), font.clone(), ink);
                job.wrap = TextWrapping::truncate_at_width((right - left).max(size));
                let galley = painter.layout_job(job);
                painter.galley(pos2(left, y - galley.size().y / 2.0), galley, ink);
            }

            let foot_top = card.bottom() - pad - foot + small * 0.5;
            if let Some(reason) = rows.get(cursor).and_then(|row| row.disabled) {
                let galley = painter.layout(
                    i18n::keep_together(reason),
                    FontId::proportional(small),
                    tokens::MUTED,
                    width - 2.0 * pad - mark,
                );
                painter.galley(
                    pos2(card.left() + pad + mark, foot_top),
                    galley,
                    tokens::MUTED,
                );
            }
            let y = card.bottom() - pad - small * 0.7;
            let mut x = card.left() + 2.0 * pad;
            for (button, does) in [
                (gamepad::Face::A, t.pad_choose),
                (gamepad::Face::B, t.pad_close),
            ] {
                let r = small * 0.75;
                gamepad::face(&painter, pos2(x + r, y), r, button);
                let shown = painter.text(
                    pos2(x + 2.0 * r + small * 0.4, y),
                    Align2::LEFT_CENTER,
                    does,
                    FontId::proportional(small),
                    tokens::MUTED,
                );
                x = shown.right() + size;
            }
            out.close = backdrop.clicked()
                && !ui
                    .input(|i| i.pointer.interact_pos())
                    .is_some_and(|at| card.contains(at));
        });
    out
}
