//! Drawn over the photo area: compare labels, the deletion countdown, the copy progress,
//! notices, the drop hint, placeholder text and the language flag.

use std::sync::Arc;

use eframe::egui::{
    Align2, Color32, CursorIcon, FontId, Galley, Id, Painter, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, pos2, vec2,
};

use crate::analysis::aesthetic;
use crate::i18n::{self, Lang};
use crate::metadata::Rating;
use crate::theme::{self, icon, radius, text, tokens};
use crate::ui::{icons, stars};

/// How long the browse arrows stay after the pointer last moved, and how long they fade.
const ARROWS_SHOWN: f32 = 1.2;
const ARROWS_FADE: f32 = 0.4;
const ARROW_RADIUS: f32 = 22.0;
/// The arrows' centres this far inside the photo area's sides.
pub(crate) const ARROW_INSET: f32 = 44.0;

/// The browse arrows over the single photo: a round, see-through button at each side,
/// vertically centred, while the pointer moves over the photo; ~1.5 s after it rests they
/// fade, unless it rests on one. `prev` / `next`: whether there is a photo that way (none at
/// the ends). Returns −1 or +1 when one was clicked. A faded arrow takes no click, so the photo
/// keeps its own (zoom, drag).
pub fn browse_arrows(ui: &Ui, area: Rect, prev: bool, next: bool) -> Option<isize> {
    let (pointer, rest) =
        ui.input(|i| (i.pointer.hover_pos(), i.pointer.time_since_last_movement()));
    let pointer = pointer.filter(|pos| area.contains(*pos))?;
    let fading = ((rest - ARROWS_SHOWN) / ARROWS_FADE).clamp(0.0, 1.0);
    let painter = ui.painter().with_clip_rect(area);
    let mut clicked = None;
    for (step, x, there) in [
        (-1, area.left() + ARROW_INSET, prev),
        (1, area.right() - ARROW_INSET, next),
    ] {
        let centre = pos2(x, area.center().y);
        let button = Rect::from_center_size(centre, vec2(2.0, 2.0) * ARROW_RADIUS);
        let on_it = button.contains(pointer);
        let alpha = if on_it { 1.0 } else { 1.0 - fading };
        if !there || alpha <= 0.0 {
            continue;
        }
        let response = ui
            .interact(button, Id::unique(("browse-arrow", step)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let (shade, arrow) = if response.hovered() {
            (tokens::PHOTO_VEIL, tokens::ACCENT_STRONG)
        } else {
            (tokens::PHOTO_VEIL_LIGHT, tokens::TEXT)
        };
        painter.circle_filled(centre, ARROW_RADIUS, shade.gamma_multiply(alpha));
        icons::side_chevron(
            &painter,
            centre,
            step > 0,
            18.0,
            arrow.gamma_multiply(alpha),
        );
        if response.clicked() {
            // A click must not leave keyboard focus here, or `Space` would click it again.
            response.surrender_focus();
            clicked = Some(step);
        }
    }
    // Fade out without waiting for the next input: woken when the fade begins, then animated.
    let wake = if rest < ARROWS_SHOWN {
        Some(ARROWS_SHOWN - rest)
    } else if rest < ARROWS_SHOWN + ARROWS_FADE {
        Some(1.0 / 60.0)
    } else {
        None
    };
    if let Some(after) = wake {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f32(after));
    }
    clicked
}

/// Over a video's frame, near the bottom: a round button with a large painted play sign (its
/// tooltip says `Space`).
pub fn video_badge(ui: &Ui, area: Rect, slot: usize) -> Response {
    let painter = ui.painter().with_clip_rect(area);
    let radius = 28.0;
    let centre = bottom_slot(area, 0);
    let button = Rect::from_center_size(centre, vec2(2.0 * radius, 2.0 * radius));
    // Clickable: the play button plays the video.
    let response = ui
        .interact(button, Id::unique(("video-play", slot)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(i18n::t().video_play_hint);
    let sign = if response.hovered() {
        tokens::ACCENT_STRONG
    } else {
        tokens::TEXT
    };
    painter.circle_filled(centre, radius, tokens::PHOTO_VEIL);
    // The triangle's centre of mass sits on the circle's centre: it looks centred.
    let c = centre + vec2(3.0, 0.0);
    painter.add(eframe::egui::Shape::convex_polygon(
        vec![
            c + vec2(-9.0, -13.0),
            c + vec2(13.0, 0.0),
            c + vec2(-9.0, 13.0),
        ],
        sign,
        Stroke::NONE,
    ));
    response
}

/// Compare mode: `LEFT  name  ★★★  A keeps this` in the top left corner of a photo.
pub fn compare_label(ui: &Ui, area: Rect, side: &str, name: &str, rating: Rating, hint: &str) {
    let painter = ui.painter().with_clip_rect(area);
    let side = painter.layout_job(theme::overline_job(side, tokens::MUTED));
    let name = painter.layout_no_wrap(
        name.to_owned(),
        FontId::proportional(text::BODY),
        tokens::TEXT,
    );
    let hint = painter.layout_no_wrap(
        hint.to_owned(),
        FontId::proportional(text::SMALL),
        tokens::MUTED,
    );
    // Stars, or the red cross for a rejected photo.
    let stars_width = match rating {
        Rating::Stars(r) => f32::from(r) * 10.0 + 8.0,
        Rating::Rejected => 20.0,
        Rating::Unrated => 0.0,
    };
    let height = 28.0;
    let width =
        12.0 + side.size().x + 10.0 + name.size().x + stars_width + 12.0 + hint.size().x + 12.0;
    let pill = Rect::from_min_size(area.min + vec2(12.0, 12.0), vec2(width, height));
    theme::paint_card(&painter, pill, radius::MD);

    let y = pill.center().y;
    let mut x = pill.left() + 12.0;
    for galley in [side, name] {
        let w = galley.size().x;
        painter.galley(pos2(x, y - galley.size().y / 2.0), galley, tokens::TEXT);
        x += w + 10.0;
    }
    match rating {
        Rating::Stars(stars) => stars::paint_mini_rating(
            &painter,
            pos2(x + f32::from(stars) * 5.0 - 2.0, y),
            stars,
            4.0,
            tokens::ACCENT,
        ),
        Rating::Rejected => {
            icons::reject_mark(&painter, pos2(x + 5.0, y), 9.0, tokens::STATUS_ERROR);
        }
        Rating::Unrated => {}
    }
    x += stars_width;
    painter.galley(pos2(x + 2.0, y - hint.size().y / 2.0), hint, tokens::MUTED);
}

/// Compare mode: aesthetics and sharpness under the photo, just below the side label –
/// `Aesthetics 62 %   Eyes 80 %`, like the info bar.
pub fn compare_scores(
    ui: &Ui,
    area: Rect,
    aesthetics: Option<f32>,
    sharpness: Option<(f32, bool)>,
) {
    let t = i18n::t();
    let mut parts = Vec::new();
    if let Some(score) = aesthetics {
        parts.push(format!(
            "{} {:.0} %",
            t.section_aesthetics,
            aesthetic::as_percent(score) * 100.0
        ));
    }
    if let Some((p, eyes)) = sharpness {
        let name = if eyes {
            t.meter_eyes
        } else {
            t.meter_sharpness
        };
        parts.push(format!("{name} {:.0} %", p * 100.0));
    }
    if parts.is_empty() {
        return;
    }
    let painter = ui.painter().with_clip_rect(area);
    let galley = painter.layout_no_wrap(
        parts.join("   "),
        FontId::proportional(text::BODY),
        tokens::TEXT,
    );
    let pill = Rect::from_min_size(
        area.min + vec2(12.0, 48.0),
        vec2(galley.size().x + 24.0, 28.0),
    );
    theme::paint_card(&painter, pill, radius::MD);
    let y = pill.center().y;
    painter.galley(
        pos2(pill.left() + 12.0, y - galley.size().y / 2.0),
        galley,
        tokens::TEXT,
    );
}

/// Where the `slot`-th pill from the bottom of the photo area is centred. A video's play
/// button takes the lowest place; the deletion countdown and the copy progress stack above
/// whatever is shown below them.
pub fn bottom_slot(area: Rect, slot: usize) -> Pos2 {
    pos2(area.center().x, area.bottom() - 44.0 - 70.0 * slot as f32)
}

/// Countdown for pending deletions. The bar runs out, Esc brings everything back.
/// `scale`: larger while the gamepad is in use, for reading from the sofa.
pub fn delete_countdown(ui: &Ui, centre: Pos2, count: usize, left: f32, scale: f32) {
    let text = (i18n::t().deleting)(count);
    bar_pill(ui, centre, text, left, tokens::STATUS_WARN, scale);
}

/// How far a copy or move is: what it does as text, the share done as a bar in the accent
/// (the accent marks progress).
pub fn transfer_progress(ui: &Ui, centre: Pos2, text: String, done: f32) {
    bar_pill(ui, centre, text, done, tokens::ACCENT, 1.0);
}

/// How far a photo show's export is, with a button beside it that breaks it off; `true` when it
/// was clicked.
pub fn export_progress(ui: &Ui, centre: Pos2, text: String, done: f32, cancel: &str) -> bool {
    // As wide as the longest text, so the button stays where it is.
    const WIDTH: f32 = 380.0;
    let painter = ui.painter();
    let font = FontId::proportional(text::BODY);
    let galley = painter.layout_no_wrap(text, font, tokens::TEXT);
    let width = WIDTH.max(galley.size().x + 72.0);
    let pill = Rect::from_center_size(centre, vec2(width, 48.0));
    theme::paint_raised(
        painter,
        pill,
        radius::LG,
        tokens::SURFACE_RAISED,
        tokens::ACCENT,
    );
    painter.galley(pill.min + vec2(16.0, 9.0), galley, tokens::TEXT);
    let track = Rect::from_min_size(
        pos2(pill.left() + 16.0, pill.bottom() - 14.0),
        vec2(width - 72.0, 4.0),
    );
    painter.rect_filled(track, radius::PILL, tokens::LINE);
    let filled = vec2(track.width() * done.clamp(0.0, 1.0), track.height());
    let filled = Rect::from_min_size(track.min, filled);
    painter.rect_filled(filled, radius::PILL, tokens::ACCENT);
    let button =
        Rect::from_center_size(pos2(pill.right() - 26.0, pill.center().y), vec2(32.0, 32.0));
    // The pill takes clicks: a miss must not reach the photo below.
    ui.interact(pill, ui.scope_id().with("export"), Sense::click());
    let response = ui
        .interact(button, ui.scope_id().with("export-cancel"), Sense::click())
        .on_hover_text(cancel);
    if response.hovered() {
        painter.rect_filled(button, radius::MD, tokens::HOVER);
    }
    icons::glyph(painter, button.center(), icon::X, 16.0, tokens::TEXT);
    response.clicked()
}

/// Where the first thing stacked at the top of the photo area stands below its top edge.
pub const TOP_INSET: f32 = 12.0;
/// The room between two things stacked at the top of the photo area.
pub const TOP_GAP: f32 = 8.0;

/// One rule for what stands at the top centre of the photo area (or the grid), top to bottom:
/// the filter mode's pill, a notice, the grid's floating date. The first stands
/// [`TOP_INSET`] below `area`'s top; the next starts [`TOP_GAP`] below `above`, the bottom of
/// what already stands there.
pub fn stack_top(area: Rect, above: Option<f32>) -> f32 {
    let top = area.top() + TOP_INSET;
    above.map_or(top, |bottom| top.max(bottom + TOP_GAP))
}

/// The filter mode's pill laid out: the caption, the keys, and where it stands – centred at
/// the top of `area`, directly under the filter bar the mode shows.
fn filter_mode_layout(
    painter: &Painter,
    area: Rect,
    caption: &str,
    keys: &str,
) -> (Arc<Galley>, Arc<Galley>, Rect) {
    let caption = painter.layout_no_wrap(
        caption.to_owned(),
        FontId::proportional(text::BODY),
        tokens::TEXT,
    );
    let keys = painter.layout_no_wrap(
        keys.to_owned(),
        FontId::proportional(text::SMALL),
        tokens::MUTED,
    );
    let width = caption.size().x.max(keys.size().x) + 32.0;
    let pill = Rect::from_min_size(
        pos2(area.center().x - width / 2.0, stack_top(area, None)),
        vec2(width, 48.0),
    );
    (caption, keys, pill)
}

/// Where [`filter_mode`] puts its pill over `area` – a notice and the grid's date go below.
pub fn filter_mode_rect(painter: &Painter, area: Rect, caption: &str, keys: &str) -> Rect {
    filter_mode_layout(painter, area, caption, keys).2
}

/// The filter mode (`Ctrl+F`): the box the frame stands on, and the mode's keys below it in
/// muted text, at the top of `area`. Only painted – the mode reads its own keys, the pill
/// takes no click.
pub fn filter_mode(ui: &Ui, area: Rect, caption: &str, keys: &str) {
    let painter = ui.painter();
    let (caption, keys, pill) = filter_mode_layout(painter, area, caption, keys);
    theme::paint_raised(
        painter,
        pill,
        radius::LG,
        tokens::SURFACE_RAISED,
        tokens::LINE,
    );
    painter.galley(
        pos2(pill.center().x - caption.size().x / 2.0, pill.top() + 7.0),
        caption,
        tokens::TEXT,
    );
    painter.galley(
        pos2(pill.center().x - keys.size().x / 2.0, pill.top() + 27.0),
        keys,
        tokens::MUTED,
    );
}

fn bar_pill(ui: &Ui, centre: Pos2, text: String, share: f32, colour: Color32, k: f32) {
    let painter = ui.painter();
    let font = FontId::proportional(text::BODY * k);
    let galley = painter.layout_no_wrap(text, font, tokens::TEXT);
    let width = (galley.size().x + 32.0 * k).max(300.0 * k);
    // A larger one grows upwards.
    let centre = centre - vec2(0.0, 24.0 * (k - 1.0));
    let pill = Rect::from_center_size(centre, vec2(width, 48.0 * k));
    theme::paint_raised(painter, pill, radius::LG, tokens::SURFACE_RAISED, colour);
    painter.galley(
        pos2(
            pill.center().x - galley.size().x / 2.0,
            pill.top() + 9.0 * k,
        ),
        galley,
        tokens::TEXT,
    );
    let track = Rect::from_min_size(
        pos2(pill.left() + 16.0 * k, pill.bottom() - 14.0 * k),
        vec2(pill.width() - 32.0 * k, 4.0 * k),
    );
    painter.rect_filled(track, radius::PILL, tokens::LINE);
    painter.rect_filled(
        Rect::from_min_size(
            track.min,
            vec2(track.width() * share.clamp(0.0, 1.0), track.height()),
        ),
        radius::PILL,
        colour,
    );
}

/// A notice's text laid out for the photo area `rect`, and where its card stands: centred,
/// its top at `top` ([`stack_top`]); `scale` as in [`delete_countdown`].
fn notice_layout(
    painter: &Painter,
    rect: Rect,
    top: f32,
    text: &str,
    scale: f32,
) -> (Arc<Galley>, Rect) {
    let galley = painter.layout(
        text.to_owned(),
        FontId::proportional(text::BODY * scale),
        tokens::TEXT,
        (rect.width() - 64.0).max(120.0),
    );
    let size = galley.size() + vec2(24.0, 14.0) * scale;
    let pill = Rect::from_min_size(pos2(rect.center().x - size.x / 2.0, top), size);
    (galley, pill)
}

/// Where [`notices`] puts a notice of `text` over `rect`, its top at `top` – the grid's
/// floating date goes below it.
pub fn notice_rect(painter: &Painter, rect: Rect, top: f32, text: &str, scale: f32) -> Rect {
    notice_layout(painter, rect, top, text, scale).1
}

/// A message at the top of the photo area, its top at `top` (below the filter mode's pill
/// while it shows): `(text, is_error, opacity)`. Returns whether it was clicked (which
/// dismisses it).
pub fn notices(
    ui: &Ui,
    rect: Rect,
    top: f32,
    message: Option<(&str, bool, f32)>,
    scale: f32,
) -> bool {
    let Some((text, is_error, opacity)) = message else {
        return false;
    };
    let mut painter = ui.painter().clone();
    painter.set_opacity(opacity);
    let (galley, pill) = notice_layout(&painter, rect, top, text, scale);
    let (fill, border) = if is_error {
        (tokens::STATUS_ERROR_BG, tokens::STATUS_ERROR)
    } else {
        (tokens::SURFACE_RAISED, tokens::LINE)
    };
    theme::paint_raised(&painter, pill, radius::MD, fill, border);
    painter.galley(pill.min + vec2(12.0, 7.0) * scale, galley, tokens::TEXT);
    ui.interact(pill, ui.scope_id().with("notice"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}

pub fn drop_hint(ui: &Ui, rect: Rect) {
    if ui.ctx().input(|i| i.raw.hovered_files.is_empty()) {
        return;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, tokens::SCRIM);
    painter.rect_stroke(
        rect.shrink(12.0),
        radius::LG,
        Stroke::new(2.0, tokens::ACCENT),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        i18n::t().drop_to_open,
        FontId::proportional(text::VALUE),
        tokens::TEXT,
    );
}

/// Placeholder text in the image area (loading, errors, empty filter).
pub fn centred_message(ui: &Ui, area: Rect, text: &str, color: Color32) {
    ui.painter().text(
        area.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(text::LARGE),
        color,
    );
}

/// A message in the middle with a button below it; whether the button was clicked.
pub fn message_with_button(ui: &mut Ui, area: Rect, text: &str, button: &str) -> bool {
    let galley = ui.painter().layout(
        text.to_owned(),
        FontId::proportional(text::LARGE),
        tokens::MUTED,
        (area.width() - 48.0).max(120.0),
    );
    let gap = 16.0;
    let height = galley.size().y + gap + theme::CONTROL;
    let top = area.center().y - height / 2.0;
    let text_at = pos2(area.center().x - galley.size().x / 2.0, top);
    ui.painter().galley(text_at, galley, tokens::MUTED);
    let below = Rect::from_center_size(
        pos2(area.center().x, top + height - theme::CONTROL / 2.0),
        vec2(area.width(), theme::CONTROL),
    );
    let mut clicked = false;
    ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| {
        ui.vertical_centered(|ui| {
            clicked = ui.add(theme::secondary_button(button)).clicked();
        });
    });
    clicked
}

/// Big flag and language name, shown for a moment after switching (`opacity` fades it out).
pub fn language_flash(painter: &Painter, area: Rect, lang: Lang, opacity: f32) {
    let mut painter = painter.clone();
    painter.set_opacity(opacity);
    let name = painter.layout_no_wrap(
        lang.name().to_owned(),
        theme::strong(text::TITLE),
        tokens::TEXT,
    );
    let flag = vec2(96.0, 64.0);
    let size = vec2(
        flag.x.max(name.size().x) + 48.0,
        flag.y + name.size().y + 44.0,
    );
    let card = Rect::from_center_size(area.center(), size);
    theme::paint_card(&painter, card, radius::XL);
    let flag_rect = Rect::from_min_size(
        pos2(card.center().x - flag.x / 2.0, card.top() + 18.0),
        flag,
    );
    icons::flag(&painter, flag_rect, lang);
    painter.galley(
        pos2(
            card.center().x - name.size().x / 2.0,
            flag_rect.bottom() + 12.0,
        ),
        name,
        tokens::TEXT,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, RawInput, Shape};

    /// The arrows come with the pointer, a click on one steps, at the first photo there is no
    /// left one, and once the pointer rests they fade – unless it rests on one.
    #[test]
    fn browse_arrows_come_with_the_pointer_and_fade() {
        let ctx = crate::theme::test_context();
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
        let (middle, right) = (pos2(400.0, 300.0), pos2(800.0 - ARROW_INSET, 300.0));
        let frame = |time: f64, prev: bool, events: Vec<Event>| {
            let mut clicked = None;
            let mut output = ctx.run_ui(
                RawInput {
                    time: Some(time),
                    screen_rect: Some(area),
                    events,
                    ..Default::default()
                },
                |ui| clicked = browse_arrows(ui, area, prev, true),
            );
            output.textures_delta.clear();
            let circles = output
                .shapes
                .iter()
                .filter(|clipped| matches!(clipped.shape, Shape::Circle(_)))
                .count();
            (clicked, circles)
        };
        assert_eq!(frame(0.0, true, vec![Event::PointerMoved(middle)]).1, 2);
        assert_eq!(frame(0.05, false, vec![]).1, 1, "no photo to the left");

        frame(0.1, true, vec![Event::PointerMoved(right)]);
        let press = |pressed| Event::PointerButton {
            pos: right,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(0.2, true, vec![press(true)]);
        assert_eq!(frame(0.25, true, vec![press(false)]).0, Some(1));
        // Resting on the right arrow keeps it; the left one fades.
        assert_eq!(frame(3.0, true, vec![]).1, 1);

        frame(3.1, true, vec![Event::PointerMoved(middle)]);
        assert_eq!(frame(3.1 + 0.5, true, vec![]).1, 2, "still there");
        assert_eq!(frame(3.1 + 2.0, true, vec![]).1, 0, "faded");
    }

    /// The copy progress stacks above the slot below it, says what it does and fills its bar
    /// in the accent as far as it is.
    #[test]
    fn the_copy_progress_sits_above_and_fills_its_share() {
        let ctx = crate::theme::test_context();
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(area),
                ..Default::default()
            },
            |ui| {
                transfer_progress(ui, bottom_slot(area, 1), "Copying 3 / 4".to_owned(), 0.5);
            },
        );
        output.textures_delta.clear();
        let shapes: Vec<Shape> = output.shapes.into_iter().map(|c| c.shape).collect();
        let text = shapes
            .iter()
            .find_map(|shape| match shape {
                Shape::Text(text) if text.galley.text() == "Copying 3 / 4" => {
                    Some(text.visual_bounding_rect())
                }
                _ => None,
            })
            .expect("the text");
        assert!(
            text.bottom() < bottom_slot(area, 0).y - 17.0,
            "above the play button"
        );
        let bars: Vec<Rect> = shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Rect(rect) if rect.fill == tokens::ACCENT => Some(rect.rect),
                _ => None,
            })
            .collect();
        let track = shapes
            .iter()
            .find_map(|shape| match shape {
                Shape::Rect(rect) if rect.fill == tokens::LINE => Some(rect.rect),
                _ => None,
            })
            .expect("the track");
        assert_eq!(bars.len(), 1);
        assert!((bars[0].width() - track.width() / 2.0).abs() < 0.5);
    }
}
