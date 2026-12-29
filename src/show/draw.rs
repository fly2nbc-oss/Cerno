//! Where each picture is at a moment: the five styles as pure geometry. No flashes, no spins:
//! cuts and movements fall on the music's bars and beats.

use eframe::egui::{Rect, Vec2, pos2, vec2};

use super::Style;
use super::plan::{Plan, Slot};

/// What the geometry needs to know of a picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Picture {
    /// The photo's own pixels.
    pub size: Vec2,
    /// What must stay in sight when it is cut, 0..=1.
    pub focus: [f32; 2],
    /// A video: it grows to the stage however small it is.
    pub video: bool,
}

impl Picture {
    fn grow(&self) -> f32 {
        if self.video { f32::INFINITY } else { GROW }
    }
}

/// One picture to draw, in this order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    pub shot: usize,
    /// On the stage.
    pub rect: Rect,
    /// The part of the picture, 0..=1.
    pub uv: Rect,
    pub alpha: f32,
}

/// Small pictures grow this much at most, else they keep a margin.
const GROW: f32 = 1.5;
/// A picture that would lose more than this share of itself is shown whole.
const LOSS: f32 = 0.4;
/// In the small fields of a group it may lose more: whole it would be a stripe.
const FIELD_LOSS: f32 = 0.6;
/// A long cross-fade, in seconds at most.
const LONG_FADE: f64 = 1.6;
/// The show ends in black over this long.
const LAST_FADE: f64 = 1.2;
const GAP: f32 = 0.012;

fn smooth(v: f64) -> f32 {
    let v = v.clamp(0.0, 1.0);
    (v * v * (3.0 - 2.0 * v)) as f32
}

/// Fast first, then settling.
fn settle(v: f64) -> f32 {
    (1.0 - (1.0 - v.clamp(0.0, 1.0)).powi(3)) as f32
}

fn is_portrait(picture: &Picture) -> bool {
    picture.size.y > picture.size.x
}

/// `picture` filling `rect`, `zoom` closer – or whole inside it when it is too small or would
/// lose more than `most` of itself (0: always whole).
fn fill(shot: usize, picture: &Picture, rect: Rect, zoom: f32, most: f32) -> Sprite {
    let (size, room) = (picture.size.max(Vec2::splat(1.0)), rect.size());
    let (cover, fit) = (
        (room.x / size.x).max(room.y / size.y),
        (room.x / size.x).min(room.y / size.y),
    );
    let loss = 1.0 - fit / cover;
    if loss > most || cover * zoom > picture.grow() {
        let scale = (fit * zoom).min(picture.grow());
        let drawn = size * scale;
        // Zoomed beyond the room it is cut there.
        let shown = drawn.min(room);
        return Sprite {
            shot,
            rect: Rect::from_center_size(rect.center(), shown),
            uv: part(picture.focus, shown / drawn),
            alpha: 1.0,
        };
    }
    Sprite {
        shot,
        rect,
        uv: part(picture.focus, room / (size * cover * zoom)),
        alpha: 1.0,
    }
}

/// The part of `share` of the picture around the focus, inside it.
fn part(focus: [f32; 2], share: Vec2) -> Rect {
    let share = share.min(Vec2::splat(1.0));
    let place = |focus: f32, share: f32| (focus - share / 2.0).clamp(0.0, 1.0 - share);
    Rect::from_min_size(
        pos2(place(focus[0], share.x), place(focus[1], share.y)),
        share,
    )
}

/// The pictures at `at` seconds. `picture` knows only those already loaded; the others are
/// left out. Empty before the first and after the last.
pub fn sprites(
    plan: &Plan,
    style: Style,
    at: f64,
    stage: Rect,
    picture: impl Fn(usize) -> Option<Picture>,
) -> Vec<Sprite> {
    let Some(now) = plan.at(at).filter(|_| at < plan.seconds) else {
        return Vec::new();
    };
    let slot = &plan.slots[now];
    let before = now.checked_sub(1).map(|i| &plan.slots[i]);
    let gone = at - slot.start;
    let length = (slot.end - slot.start).max(0.1);
    // Two beats, however fast the piece is.
    let half = (slot.beat - slot.start).clamp(0.25, LONG_FADE);
    let mut out = Vec::new();
    match style {
        Style::Glide => glide(plan, now, gone, half, stage, &picture, &mut out),
        Style::Layers if slot.shots.len() > 1 => {
            if let Some(before) = before.filter(|_| gone < half * 0.6) {
                let fade = 1.0 - smooth(gone / (half * 0.6));
                still(style, before, 1.0, stage, &picture, fade, &mut out);
            }
            layers(slot, gone, half, stage, &picture, &mut out);
        }
        _ => {
            let (fade, zoom) = match style {
                Style::Still => (half.max(0.8), 1.0 + 0.07 * (gone / length) as f32),
                // Settles within a beat, then rests.
                Style::Clear | Style::Layers => (
                    if slot.section { half } else { 0.0 },
                    1.035 - 0.035 * settle(gone / (half * 0.8)),
                ),
                // A soft edge on the bar, a push that runs out.
                _ => (
                    if slot.end - slot.start > half * 1.5 {
                        half * 0.35
                    } else {
                        0.0
                    },
                    1.07 - 0.07 * settle(gone / (half * 0.9)),
                ),
            };
            let fade = fade.min(length * 0.6);
            if let Some(before) = before.filter(|_| gone < fade) {
                let end = if style == Style::Still { 1.07 } else { 1.0 };
                still(style, before, end, stage, &picture, 1.0, &mut out);
            }
            let alpha = if before.is_some() && fade > 0.0 {
                smooth(gone / fade)
            } else {
                1.0
            };
            still(style, slot, zoom, stage, &picture, alpha, &mut out);
        }
    }
    // Out of the dark, and back into it.
    let light = smooth(at / 0.8).min(smooth((plan.seconds - at) / LAST_FADE));
    for sprite in &mut out {
        sprite.alpha *= light;
    }
    out
}

/// A slot's pictures at rest.
fn still(
    style: Style,
    slot: &Slot,
    zoom: f32,
    stage: Rect,
    picture: &impl Fn(usize) -> Option<Picture>,
    alpha: f32,
    out: &mut Vec<Sprite>,
) {
    let from = out.len();
    match slot.shots.as_slice() {
        [only] => {
            if let Some(known) = picture(*only) {
                // Portraits whole on the dark, but cut to the face where it goes fast.
                let most = if is_portrait(&known) { 0.0 } else { LOSS };
                let sprite = if style == Style::Pulse && is_portrait(&known) {
                    cut_portrait(*only, &known, stage, zoom)
                } else {
                    fill(*only, &known, stage, zoom, most)
                };
                out.push(sprite);
            }
        }
        shots if style == Style::Layers => {
            for (shot, rect) in shots.iter().zip(fields(shots, stage, picture)) {
                out.extend(picture(*shot).map(|known| fill(*shot, &known, rect, zoom, FIELD_LOSS)));
            }
        }
        shots => {
            // Side by side.
            let gap = stage.width() * GAP / 2.0;
            let width = (stage.width() - gap * (shots.len() - 1) as f32) / shots.len() as f32;
            for (i, shot) in shots.iter().enumerate() {
                let left = stage.left() + i as f32 * (width + gap);
                let rect =
                    Rect::from_min_size(pos2(left, stage.top()), vec2(width, stage.height()));
                out.extend(picture(*shot).map(|known| fill(*shot, &known, rect, zoom, FIELD_LOSS)));
            }
        }
    }
    for sprite in &mut out[from..] {
        sprite.alpha *= alpha;
    }
}

/// A portrait filling a wide stage around its focus – as far as its pixels go.
fn cut_portrait(shot: usize, picture: &Picture, stage: Rect, zoom: f32) -> Sprite {
    let scale = stage.width() / picture.size.x * zoom;
    if scale > picture.grow() {
        return fill(shot, picture, stage, zoom, 0.0);
    }
    Sprite {
        shot,
        rect: stage,
        uv: part(picture.focus, stage.size() / (picture.size * scale)),
        alpha: 1.0,
    }
}

/// The fields of two or three photos: the first is the large one, a portrait's is narrow.
fn fields(shots: &[usize], stage: Rect, picture: &impl Fn(usize) -> Option<Picture>) -> Vec<Rect> {
    let gap = stage.height() * GAP * 2.0;
    let inner = stage.shrink(gap);
    let narrow = picture(shots[0]).is_some_and(|p| is_portrait(&p));
    let large = inner.width() * if narrow { 0.38 } else { 0.65 };
    let mut out = vec![Rect::from_min_size(inner.min, vec2(large, inner.height()))];
    let rest = shots.len() - 1;
    let height = (inner.height() - gap * (rest - 1) as f32) / rest as f32;
    for i in 0..rest {
        out.push(Rect::from_min_max(
            pos2(
                inner.left() + large + gap,
                inner.top() + i as f32 * (height + gap),
            ),
            pos2(
                inner.right(),
                inner.top() + i as f32 * (height + gap) + height,
            ),
        ));
    }
    out
}

/// A group builds up: each photo comes in on its beat and settles into its field.
fn layers(
    slot: &Slot,
    gone: f64,
    half: f64,
    stage: Rect,
    picture: &impl Fn(usize) -> Option<Picture>,
    out: &mut Vec<Sprite>,
) {
    let length = slot.end - slot.start;
    let step = half.min(length / (slot.shots.len() as f64 + 1.0));
    for (i, (shot, rect)) in slot
        .shots
        .iter()
        .zip(fields(&slot.shots, stage, picture))
        .enumerate()
    {
        let since = gone - i as f64 * step;
        if since < 0.0 {
            continue;
        }
        let come = settle(since / (half * 0.8));
        let moved = rect.translate(vec2(0.0, (1.0 - come) * stage.height() * 0.05));
        out.extend(picture(*shot).map(|known| Sprite {
            alpha: come,
            ..fill(*shot, &known, moved, 1.0, FIELD_LOSS)
        }));
    }
}

/// The photos as a band: at each start it moves on by one and rests.
fn glide(
    plan: &Plan,
    now: usize,
    gone: f64,
    half: f64,
    stage: Rect,
    picture: &impl Fn(usize) -> Option<Picture>,
    out: &mut Vec<Sprite>,
) {
    let height = stage.height();
    let gap = height * GAP * 2.0;
    // A picture not loaded yet keeps the room of an ordinary one.
    let shot = |i: usize| {
        plan.slots
            .get(i)
            .and_then(|slot| slot.shots.first().copied())
    };
    let width = |i: usize| {
        let aspect = shot(i)
            .and_then(picture)
            .map_or(1.5, |p| p.size.x / p.size.y.max(1.0));
        (height * aspect).min(stage.width() * 0.86)
    };
    let moved = smooth(gone / (half * 1.1));
    let step = now
        .checked_sub(1)
        .map_or(0.0, |before| (width(before) + width(now)) / 2.0 + gap);
    let mut place = |i: usize, left: f32| {
        let rect = Rect::from_min_size(pos2(left, stage.top()), vec2(width(i), height));
        if let Some((shot, known)) = shot(i).and_then(|shot| Some((shot, picture(shot)?)))
            && rect.right() > stage.left()
            && rect.left() < stage.right()
        {
            out.push(fill(shot, &known, rect, 1.0, LOSS));
        }
    };
    let left = stage.center().x - width(now) / 2.0 + step * (1.0 - moved);
    place(now, left);
    let mut right = left + width(now) + gap;
    for i in now + 1..=now + 3 {
        if i < plan.slots.len() && right < stage.right() {
            place(i, right);
            right += width(i) + gap;
        }
    }
    let mut left = left;
    for i in (now.saturating_sub(3)..now).rev() {
        left -= gap + width(i);
        place(i, left);
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Pos2;

    use super::*;
    use crate::show::music::{Bar, Piece};
    use crate::show::plan::{Shot, Tempo, Wish, plan};

    const STAGE: Rect = Rect {
        min: Pos2::ZERO,
        max: pos2(1600.0, 900.0),
    };

    fn piece() -> Piece {
        Piece {
            seconds: 80.0,
            bpm: Some(120.0),
            bars: (0..40)
                .map(|i| Bar {
                    start: f64::from(i) * 2.0,
                    middle: f64::from(i) * 2.0 + 1.0,
                    loud: 0.5,
                    section: i % 8 == 0,
                })
                .collect(),
        }
    }

    fn picture(i: usize) -> Picture {
        Picture {
            size: match i % 5 {
                2 | 3 => vec2(3000.0, 4000.0),
                4 => vec2(9000.0, 2000.0),
                _ => vec2(6000.0, 4000.0),
            },
            focus: [0.1 * (i % 10) as f32, 0.9],
            video: false,
        }
    }

    /// Every style at every moment: pictures undistorted, their parts inside the picture, and
    /// nothing black between two photos.
    #[test]
    fn every_style_shows_undistorted_pictures_all_the_time() {
        let shots: Vec<Shot> = (0..24)
            .map(|i| Shot {
                portrait: matches!(i % 5, 2 | 3),
                ..Shot::default()
            })
            .collect();
        for style in Style::ALL {
            let wish = Wish {
                style,
                tempo: Tempo::Music,
                whole: true,
            };
            let plan = plan(&shots, &[&piece()], &wish);
            let mut at = 0.0;
            while at < plan.seconds {
                let shown = sprites(&plan, style, at, STAGE, |i| Some(picture(i)));
                assert!(!shown.is_empty(), "{style:?} {at}");
                for s in &shown {
                    let part = s.uv.size() * picture(s.shot).size;
                    let (a, b) = (part.x / part.y, s.rect.width() / s.rect.height());
                    assert!((a / b - 1.0).abs() < 0.01, "{style:?} {at} {s:?}");
                    let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)).expand(1e-4);
                    assert!(whole.contains_rect(s.uv), "{style:?} {at} {s:?}");
                    assert!((0.0..=1.0).contains(&s.alpha));
                }
                if at > 1.0 && at < plan.seconds - LAST_FADE {
                    let light = shown.iter().map(|s| s.alpha).fold(0.0, f32::max);
                    assert!(light > 0.35, "{style:?} {at}: {light}");
                }
                at += 0.05;
            }
            assert!(sprites(&plan, style, plan.seconds, STAGE, |i| Some(picture(i))).is_empty());
        }
    }

    #[test]
    fn a_small_picture_keeps_a_margin() {
        let small = Picture {
            size: vec2(600.0, 400.0),
            focus: [0.5, 0.5],
            video: false,
        };
        let sprite = fill(0, &small, STAGE, 1.0, LOSS);
        assert_eq!(sprite.rect.size(), vec2(900.0, 600.0));
        assert_eq!(sprite.uv.size(), Vec2::splat(1.0));
        // A panorama is shown whole.
        let wide = fill(4, &picture(4), STAGE, 1.0, LOSS);
        assert_eq!(wide.uv.size(), Vec2::splat(1.0));
        assert_eq!(wide.rect.width(), 1600.0);
    }

    #[test]
    fn the_focus_stays_in_sight() {
        let photo = Picture {
            size: vec2(6000.0, 4000.0),
            focus: [0.5, 0.95],
            video: false,
        };
        let sprite = fill(0, &photo, STAGE, 1.0, LOSS);
        assert!(sprite.uv.bottom() > 0.999, "{sprite:?}");
        let portrait = Picture {
            size: vec2(3000.0, 4000.0),
            focus: [0.5, 0.3],
            video: false,
        };
        let cut = cut_portrait(0, &portrait, STAGE, 1.0);
        assert!(cut.uv.contains(pos2(0.5, 0.3)) && cut.rect == STAGE);
    }

    #[test]
    fn a_picture_not_loaded_is_left_out() {
        let shots = vec![Shot::default(); 6];
        for style in Style::ALL {
            let wish = Wish {
                style,
                tempo: Tempo::Music,
                whole: true,
            };
            let plan = plan(&shots, &[&piece()], &wish);
            assert!(sprites(&plan, style, 3.0, STAGE, |_| None).is_empty());
        }
    }
}
