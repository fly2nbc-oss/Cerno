//! A card over a dimmed window, shared by the confirmations and the models page. It is an
//! `egui::Area` in `Order::Foreground`, so nothing below reacts while it is open; its height is
//! the content height remembered from the previous frame.

use eframe::egui::{
    Align, Area, Context, CursorIcon, Id, Layout, Order, Painter, Pos2, Rect, ScrollArea, Sense,
    Ui, UiBuilder, pos2, vec2,
};

use crate::theme::{self, radius, tokens};
use crate::ui::icons;

const PAD: f32 = 24.0;

/// What happened on the card this frame, besides whatever `add` reports.
pub struct Modal<R> {
    pub inner: R,
    /// A click beside the card.
    pub outside: bool,
}

/// Draws the card centred in `window`, `width` wide, with `add` laying out its content.
pub fn show<R>(
    ctx: &Context,
    window: Rect,
    id: Id,
    width: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> Modal<R> {
    Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(window.min)
        .show(ctx, |ui| {
            let backdrop = ui.allocate_rect(window, Sense::click());
            ui.painter().rect_filled(window, 0.0, tokens::SCRIM);
            let height_id = id.with("height");
            // More scrolls inside the card (a small window, a high display scale).
            let room = room(window);
            let height = ui
                .data(|d| d.get_temp::<f32>(height_id))
                .unwrap_or(160.0)
                .min(room);
            let card = Rect::from_center_size(
                window.center(),
                vec2(
                    width.min(window.width() - 32.0).max(200.0),
                    height + 2.0 * PAD,
                ),
            );
            // Swallows clicks on the card, so only the backdrop counts as "outside".
            ui.interact(card, id.with("card"), Sense::click());
            theme::paint_card(ui.painter(), card, radius::XL);
            // Laid out with the whole room, not last frame's height, so the card can grow.
            let content = Rect::from_min_size(
                card.min + vec2(PAD, PAD),
                vec2(card.width() - 2.0 * PAD, room),
            );
            let mut inner = ui.new_child(
                UiBuilder::new()
                    .max_rect(content)
                    .layout(Layout::top_down(Align::Min))
                    .id_salt(id.with("content")),
            );
            let scrolled = ScrollArea::vertical()
                .id_salt(id.with("scroll"))
                .max_height(room)
                .auto_shrink([false, true])
                .show(&mut inner, |ui| {
                    // Nothing is drawn beyond the card; the × a card puts into its corner, 8
                    // points out of the content, is not cut off.
                    ui.set_clip_rect(ui.clip_rect().expand(8.0));
                    let result = add(ui);
                    (result, ui.min_rect().height())
                });
            let (result, taken) = scrolled.inner;
            // What the content takes, at most the room: a content too high for the window
            // doesn't ask for a new frame forever. Measured on the content itself – the scroll
            // area reports the whole room, and every card was as high as the window.
            let used = taken.min(room);
            if (used - height).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(height_id, used));
                ui.ctx().request_repaint();
            }
            let pointer = ui.input(|i| i.pointer.interact_pos());
            Modal {
                inner: result,
                outside: backdrop.clicked() && !pointer.is_some_and(|p| card.contains(p)),
            }
        })
        .inner
}

/// A card's buttons, from its right edge. One row high: a bare `with_layout` would take all the
/// room there is, and the card would be as high as the window.
pub fn buttons<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), add)
            .inner
    })
    .inner
}

/// How high a list on a card may be: `wanted`, in a small window what is left above the `below`
/// points that follow it, so the card's buttons stay in sight.
pub fn list_height(ui: &Ui, window: Rect, wanted: f32, below: f32) -> f32 {
    let left = room(window) - ui.min_rect().height() - below;
    wanted.min(left).max(48.0)
}

/// The most a card's content may take.
fn room(window: Rect) -> f32 {
    (window.height() - 48.0).max(120.0) - 2.0 * PAD
}

/// The × in a card's top right corner; `true` when clicked.
pub fn close_button(ui: &Ui, top_right: Pos2, tooltip: &str) -> bool {
    let area = Rect::from_min_size(pos2(top_right.x - 28.0, top_right.y), vec2(28.0, 28.0));
    let response = ui
        .interact(area, ui.scope_id().with("modal-close"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let painter: &Painter = ui.painter();
    icons::button_background(painter, area, response.hovered(), false);
    let color = if response.hovered() {
        tokens::ACCENT_STRONG
    } else {
        tokens::MUTED
    };
    icons::close(painter, area.center(), icons::BAR, color);
    response.on_hover_text(tooltip).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, PointerButton, RawInput, Shape, ViewportId};
    use std::time::Duration;

    /// A card higher than a small window scrolls inside itself: it fits the window, draws
    /// nothing beyond its edge, settles instead of asking for a frame forever, and a click on
    /// its content doesn't close it.
    #[test]
    fn a_card_higher_than_the_window_scrolls() {
        let ctx = crate::theme::test_context();
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(480.0, 320.0));
        let id = Id::unique("tall-card");
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>| {
            // A second a frame: egui's own fades are through by the next one.
            time += 1.0;
            let mut outside = false;
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(window),
                    events,
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    outside = show(ui.ctx(), window, id, 400.0, |ui| {
                        for row in 0..40 {
                            ui.label(format!("row {row}"));
                        }
                    })
                    .outside;
                },
            );
            output.textures_delta.clear();
            let delay = output
                .viewport_output
                .remove(&ViewportId::ROOT)
                .map(|viewport| viewport.repaint_delay)
                .unwrap_or(Duration::MAX);
            (output.shapes, delay, outside)
        };
        for _ in 0..3 {
            frame(Vec::new());
        }
        let (shapes, delay, _) = frame(Vec::new());
        assert!(delay > Duration::ZERO, "settled, no endless repaint");
        let card = window.shrink2(vec2(0.0, 24.0));
        for clipped in &shapes {
            if let Shape::Text(text) = &clipped.shape {
                let drawn = clipped.clip_rect.intersect(text.visual_bounding_rect());
                assert!(
                    drawn.is_negative() || card.contains_rect(drawn),
                    "text drawn beyond the card: {drawn:?}"
                );
            }
        }
        // A click low on the card, on its content: the card stays.
        let at = pos2(240.0, 270.0);
        frame(vec![Event::PointerMoved(at)]);
        let press = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: eframe::egui::Modifiers::NONE,
        };
        frame(vec![press(true)]);
        let (_, _, outside) = frame(vec![press(false)]);
        assert!(!outside, "a click on the card is no click beside it");
    }
}
