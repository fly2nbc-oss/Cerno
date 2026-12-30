//! A moment of the show painted: the same for the window, the card's preview and the file.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontId, Rect, epaint::RectShape};

use super::draw::Picture;
use super::plan::Plan;
use super::stage::{self, Stage};
use super::{Style, draw};
use crate::theme;

/// *Album*: the table the prints lie on, and their edge.
const TABLE: Color32 = Color32::from_rgb(46, 40, 35);
const PAPER: Color32 = Color32::from_rgb(246, 244, 240);

/// The pictures of a moment; `video` gives a playing video's frame.
pub fn paint_sprites(
    painter: &egui::Painter,
    plan: &Plan,
    style: Style,
    at: f64,
    room: Rect,
    stage: &Stage,
    video: impl Fn(usize) -> Option<egui::TextureHandle>,
) {
    let mut loaded: HashMap<usize, Option<Arc<stage::Loaded>>> = HashMap::new();
    let near = plan.at(at).unwrap_or(0);
    let around = near.saturating_sub(3)..(near + 4).min(plan.slots.len());
    for slot in plan.slots.get(around).unwrap_or_default() {
        for shot in &slot.shots {
            loaded.insert(*shot, stage.get(*shot));
        }
    }
    let known = |shot: usize| loaded.get(&shot).and_then(Option::as_ref);
    // A video that plays needs no still picture: it shows even when that is late or failed.
    let picture = |shot: usize| {
        known(shot).map(|l| l.picture).or_else(|| {
            video(shot).map(|frame| Picture {
                size: frame.size_vec2(),
                focus: [0.5, 0.5],
                faces: None,
                video: true,
            })
        })
    };
    if style == Style::Album && at < plan.seconds {
        let table = TABLE.gamma_multiply(draw::light(plan, at));
        painter.rect_filled(room, 0.0, table);
    }
    for sprite in draw::sprites(plan, style, at, room, picture) {
        let still = || known(sprite.shot).map(|loaded| loaded.texture.clone());
        let Some(texture) = video(sprite.shot).or_else(still) else {
            continue;
        };
        let tint = Color32::WHITE.gamma_multiply(sprite.alpha);
        if sprite.edge > 0.0 {
            print(painter, &sprite, texture.id(), tint);
        } else {
            painter.image(texture.id(), sprite.rect, sprite.uv, tint);
        }
    }
}

/// A print: its shadow, the paper, the picture on it – all turned alike.
fn print(painter: &egui::Painter, sprite: &draw::Sprite, texture: egui::TextureId, tint: Color32) {
    let square = CornerRadius::ZERO;
    let paper = sprite.rect.expand(sprite.edge);
    let shade = Color32::BLACK.gamma_multiply(0.45 * sprite.alpha);
    let below = paper.translate(egui::vec2(0.2, 0.4) * sprite.edge);
    painter.add(
        RectShape::filled(below, square, shade)
            .with_blur_width(sprite.edge * 1.2)
            .with_angle(sprite.angle),
    );
    let colour = PAPER.gamma_multiply(sprite.alpha);
    painter.add(RectShape::filled(paper, square, colour).with_angle(sprite.angle));
    painter.add(
        RectShape::filled(sprite.rect, square, tint)
            .with_texture(texture, sprite.uv)
            .with_angle(sprite.angle),
    );
}

/// The title over the first pictures.
pub fn paint_title(
    painter: &egui::Painter,
    window: Rect,
    style: Style,
    title: &str,
    at: f64,
    plan: &Plan,
) {
    const SHOWS: f64 = 4.5;
    let title = title.trim();
    if title.is_empty() || at > SHOWS || plan.seconds < SHOWS * 2.0 {
        return;
    }
    let alpha = ((at - 0.5) / 0.6).min((SHOWS - at) / 0.8).clamp(0.0, 1.0) as f32;
    let large = style == Style::Pulse;
    let (share, anchor, place) = if large {
        (0.11, egui::Align2::CENTER_CENTER, window.center())
    } else {
        let edge = window.height() * 0.07;
        let corner = window.left_bottom() + egui::vec2(edge, -edge);
        (0.045, egui::Align2::LEFT_BOTTOM, corner)
    };
    // As wide as the window allows.
    let mut size = window.height() * share;
    let font = |size| FontId::new(size, theme::semibold());
    let width = painter
        .layout_no_wrap(title.to_owned(), font(size), Color32::WHITE)
        .size()
        .x;
    size *= (window.width() * 0.86 / width.max(1.0)).min(1.0);
    // A soft shade round the letters, readable on a bright sky: rings, each fainter outside.
    let shade = Color32::from_black_alpha((16.0 * alpha) as u8);
    for ring in [0.02, 0.05, 0.08] {
        for step in 0..8 {
            let shift = egui::Vec2::angled(step as f32 * std::f32::consts::FRAC_PI_4);
            painter.text(
                place + shift * size * ring,
                anchor,
                title,
                font(size),
                shade,
            );
        }
    }
    let light = Color32::WHITE.gamma_multiply(alpha);
    painter.text(place, anchor, title, font(size), light);
}
