//! Where each picture is at a moment: the styles as pure geometry. No flashes, no spins:
//! cuts and movements fall on the music's bars and beats.

use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};

use super::Style;
use super::plan::{Plan, Slot};

/// What the geometry needs to know of a picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Picture {
    /// The photo's own pixels.
    pub size: Vec2,
    /// What must stay in sight when it is cut, 0..=1.
    pub focus: [f32; 2],
    /// The box around its large faces, 0..=1; *Still* moves towards it.
    pub faces: Option<Rect>,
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
    /// Turned clockwise about its middle, in radians.
    pub angle: f32,
    /// *Album*: the white edge around it, as wide as this.
    pub edge: f32,
}

/// Small pictures grow this much at most, else they keep a margin.
const GROW: f32 = 1.5;
/// A picture that would lose more than this share of itself is shown whole.
const LOSS: f32 = 0.4;
/// In the small fields of a group it may lose more: whole it would be a stripe.
const FIELD_LOSS: f32 = 0.6;
/// A long cross-fade, in seconds at most.
const LONG_FADE: f64 = 1.6;
/// How much closer *Still* gets while a picture shows, and towards faces.
const CLOSER: f32 = 1.07;
const CLOSER_FACES: f32 = 1.2;
/// The faces take at most this share of what is in sight, or *Still* stays further away.
const FACES_SHARE: f32 = 0.6;
/// The show ends in black over this long.
const LAST_FADE: f64 = 1.2;
const GAP: f32 = 0.012;
/// *Fade*: a picture takes at most this long to come or go; between two it stays dark for twice
/// this share of it.
const DARK_FADE: f64 = 0.9;
const DARK: f64 = 0.12;
/// *Album*: the room for a print and its white edge, as shares of the stage; the prints below
/// the new one, and how each of them lies: beside the middle, in shares of the stage, and
/// turned, in radians. Five places and four turns: the pattern comes again only after twenty.
const PRINT: Vec2 = vec2(0.66, 0.74);
const EDGE: f32 = 0.018;
const PILE: usize = 3;
const PLACES: [Vec2; 5] = [
    vec2(-0.06, 0.02),
    vec2(0.07, -0.03),
    vec2(-0.02, -0.02),
    vec2(0.04, 0.03),
    vec2(-0.08, -0.01),
];
const TURNS: [f32; 4] = [-0.05, 0.035, -0.02, 0.06];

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
    // Decided without the zoom, or a picture would jump while it moves.
    if loss > most || cover > picture.grow() {
        let scale = (fit * zoom).min(picture.grow());
        let drawn = size * scale;
        // Zoomed beyond the room it is cut there.
        let shown = drawn.min(room);
        return Sprite {
            shot,
            rect: Rect::from_center_size(rect.center(), shown),
            uv: part(picture.focus, shown / drawn),
            alpha: 1.0,
            angle: 0.0,
            edge: 0.0,
        };
    }
    let zoom = zoom.min(picture.grow() / cover);
    Sprite {
        shot,
        rect,
        uv: part(picture.focus, room / (size * cover * zoom)),
        alpha: 1.0,
        angle: 0.0,
        edge: 0.0,
    }
}

/// `picture` in `rect` on its slow way closer, `way` of it done (0..=1) – to the faces when it
/// has some, on a straight line from where [`fill`] starts, else to its focus.
fn closer(shot: usize, picture: &Picture, rect: Rect, way: f32, most: f32) -> Sprite {
    let Some(faces) = picture.faces else {
        return fill(shot, picture, rect, 1.0 + (CLOSER - 1.0) * way, most);
    };
    let start = fill(shot, picture, rect, 1.0, most);
    let room = start.uv.size() * FACES_SHARE / faces.size().max(Vec2::splat(1e-3));
    let zoom = room.x.min(room.y).clamp(CLOSER, CLOSER_FACES);
    let at = |focus: Pos2, zoom: f32| {
        let aimed = Picture {
            focus: focus.into(),
            ..*picture
        };
        fill(shot, &aimed, rect, zoom, most)
    };
    let end = at(faces.center(), zoom);
    let focus = start.uv.center().lerp(end.uv.center(), way);
    at(focus, 1.0 + (zoom - 1.0) * way)
}

/// How a picture at rest is moved.
#[derive(Debug, Clone, Copy)]
enum Move {
    Zoom(f32),
    /// *Still*: this much of the way closer is done.
    Closer(f32),
}

impl Move {
    fn apply(self, shot: usize, picture: &Picture, rect: Rect, most: f32) -> Sprite {
        match self {
            Self::Zoom(zoom) => fill(shot, picture, rect, zoom, most),
            Self::Closer(way) => closer(shot, picture, rect, way, most),
        }
    }
}

/// How long *Still* cross-fades into a slot.
fn still_fade(slot: &Slot) -> f64 {
    let half = (slot.beat - slot.start).clamp(0.25, LONG_FADE);
    half.max(0.8).min((slot.end - slot.start).max(0.1) * 0.6)
}

/// How much of its way closer a slot's picture has gone in *Still*: it goes on while the next
/// one fades in, so nothing stops before it is gone.
fn still_way(plan: &Plan, slot: usize, at: f64) -> f32 {
    let (slot, next) = (&plan.slots[slot], plan.slots.get(slot + 1));
    let seen = (slot.end - slot.start).max(0.1) + next.map_or(0.0, still_fade);
    ((at - slot.start) / seen).clamp(0.0, 1.0) as f32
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
        Style::Fade => {
            let fade = (length * 0.3).min(DARK_FADE);
            let pause = fade * DARK;
            let light = |from_the_cut: f64| smooth((from_the_cut - pause) / (fade - pause));
            // The show's own start and end take the first and the last one's place.
            let come = if now == 0 { 1.0 } else { light(gone) };
            let last = now + 1 == plan.slots.len();
            let go = if last { 1.0 } else { light(length - gone) };
            let way = Move::Closer((gone / length) as f32);
            still(style, slot, way, stage, &picture, come.min(go), &mut out);
        }
        Style::Push => {
            let toward = [
                vec2(-1.0, 0.0),
                vec2(0.0, -1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 1.0),
            ][now % 4]
                * stage.size();
            let way = if before.is_some() {
                smooth(gone / (half * 0.9).min(length * 0.6))
            } else {
                1.0
            };
            let rest = Move::Zoom(1.0);
            if let Some(before) = before.filter(|_| way < 1.0) {
                let going = stage.translate(toward * way);
                still(style, before, rest, going, &picture, 1.0, &mut out);
            }
            let coming = stage.translate(toward * (way - 1.0));
            still(style, slot, rest, coming, &picture, 1.0, &mut out);
        }
        Style::Album => {
            let come = settle(gone / (half * 0.8).min(length * 0.6));
            album(plan, now, come, stage, &picture, &mut out);
        }
        Style::Layers if slot.shots.len() > 1 => {
            if let Some(before) = before.filter(|_| gone < half * 0.6) {
                let fade = 1.0 - smooth(gone / (half * 0.6));
                let rest = Move::Zoom(1.0);
                still(style, before, rest, stage, &picture, fade, &mut out);
            }
            layers(slot, gone, half, stage, &picture, &mut out);
        }
        _ => {
            let (fade, moved) = match style {
                Style::Still => (still_fade(slot), Move::Closer(still_way(plan, now, at))),
                // Settles within a beat, then rests.
                Style::Clear | Style::Layers => (
                    if slot.section { half } else { 0.0 },
                    Move::Zoom(1.035 - 0.035 * settle(gone / (half * 0.8))),
                ),
                // A soft edge on the bar, a push that runs out.
                _ => (
                    if slot.end - slot.start > half * 1.5 {
                        half * 0.35
                    } else {
                        0.0
                    },
                    Move::Zoom(1.07 - 0.07 * settle(gone / (half * 0.9))),
                ),
            };
            let fade = fade.min(length * 0.6);
            if let Some(before) = before.filter(|_| gone < fade) {
                let end = if style == Style::Still {
                    Move::Closer(still_way(plan, now - 1, at))
                } else {
                    Move::Zoom(1.0)
                };
                still(style, before, end, stage, &picture, 1.0, &mut out);
            }
            let alpha = if before.is_some() && fade > 0.0 {
                smooth(gone / fade)
            } else {
                1.0
            };
            still(style, slot, moved, stage, &picture, alpha, &mut out);
        }
    }
    let light = light(plan, at);
    for sprite in &mut out {
        sprite.alpha *= light;
    }
    out
}

/// Out of the dark, and back into it: how light the show is at `at`.
pub fn light(plan: &Plan, at: f64) -> f32 {
    smooth(at / 0.8).min(smooth((plan.seconds - at) / LAST_FADE))
}

/// A slot's pictures at rest.
fn still(
    style: Style,
    slot: &Slot,
    moved: Move,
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
                let sprite = match moved {
                    Move::Zoom(zoom) if style == Style::Pulse && is_portrait(&known) => {
                        cut_portrait(*only, &known, stage, zoom)
                    }
                    _ => moved.apply(*only, &known, stage, most),
                };
                out.push(sprite);
            }
        }
        shots if style == Style::Layers => {
            for (shot, rect) in shots.iter().zip(fields(shots, stage, picture)) {
                out.extend(
                    picture(*shot).map(|known| moved.apply(*shot, &known, rect, FIELD_LOSS)),
                );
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
                out.extend(
                    picture(*shot).map(|known| moved.apply(*shot, &known, rect, FIELD_LOSS)),
                );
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
        angle: 0.0,
        edge: 0.0,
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

/// The prints on the table: the new one is laid on the last ones, `come` of its way done; the
/// lowest goes meanwhile.
fn album(
    plan: &Plan,
    now: usize,
    come: f32,
    stage: Rect,
    picture: &impl Fn(usize) -> Option<Picture>,
    out: &mut Vec<Sprite>,
) {
    for i in now.saturating_sub(PILE)..=now {
        let shot = plan.slots[i].shots.first().copied();
        let Some((shot, known)) = shot.and_then(|shot| Some((shot, picture(shot)?))) else {
            continue;
        };
        let size = known.size.max(Vec2::splat(1.0));
        let room = stage.size() * PRINT / size;
        let scale = room.x.min(room.y).min(known.grow());
        // Still in the hand: nearer, lower, turned a little more.
        let lift = if i == now { 1.0 - come } else { 0.0 };
        let alpha = if i == now {
            (come * 2.0).min(1.0)
        } else if i + PILE == now {
            1.0 - come
        } else {
            1.0
        };
        let place = PLACES[i % PLACES.len()] + vec2(0.0, 0.08 * lift);
        out.push(Sprite {
            shot,
            rect: Rect::from_center_size(
                stage.center() + place * stage.size(),
                size * scale * (1.0 + 0.12 * lift),
            ),
            uv: Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            alpha,
            angle: TURNS[i % TURNS.len()] * (1.0 + lift),
            edge: stage.height() * EDGE,
        });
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
            faces: (i.is_multiple_of(2))
                .then(|| Rect::from_center_size(pos2(0.1 * (i % 10) as f32, 0.9), vec2(0.1, 0.1))),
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
                // *Fade* is dark between two photos: a test of its own.
                if style != Style::Fade && at > 1.0 && at < plan.seconds - LAST_FADE {
                    let light = shown.iter().map(|s| s.alpha).fold(0.0, f32::max);
                    assert!(light > 0.35, "{style:?} {at}: {light}");
                }
                at += 0.05;
            }
            assert!(sprites(&plan, style, plan.seconds, STAGE, |i| Some(picture(i))).is_empty());
        }
    }

    fn plan_of(style: Style, shots: usize) -> Plan {
        let wish = Wish {
            style,
            tempo: Tempo::Music,
            whole: true,
        };
        plan(&vec![Shot::default(); shots], &[&piece()], &wish)
    }

    /// *Fade*: dark on every cut, fully light in between.
    #[test]
    fn fade_is_dark_only_on_the_cut() {
        for shots in [6, 60] {
            let plan = plan_of(Style::Fade, shots);
            let light = |at: f64| sprites(&plan, Style::Fade, at, STAGE, |i| Some(picture(i)))[0];
            for slot in &plan.slots[1..plan.slots.len() - 1] {
                assert_eq!(light(slot.start).alpha, 0.0);
                assert_eq!(light(slot.end - 1e-6).alpha, 0.0);
                assert_eq!(light((slot.start + slot.end) / 2.0).alpha, 1.0);
            }
        }
    }

    /// *Push*: the two photos always cover the stage together, side by side, and the new one
    /// rests on it afterwards.
    #[test]
    fn push_leaves_no_gap() {
        let plan = plan_of(Style::Push, 20);
        let wide = Picture {
            size: vec2(1600.0, 900.0),
            focus: [0.5, 0.5],
            faces: None,
            video: false,
        };
        let mut pushed = 0;
        for slot in &plan.slots[1..] {
            for step in 0..20 {
                let at = slot.start + (slot.end - slot.start) * f64::from(step) / 20.0;
                let shown = sprites(&plan, Style::Push, at, STAGE, |_| Some(wide));
                let covered: f32 = shown.iter().map(|s| s.rect.intersect(STAGE).area()).sum();
                assert!(
                    (covered / STAGE.area() - 1.0).abs() < 1e-3,
                    "{at} {shown:?}"
                );
                pushed += usize::from(shown.len() == 2);
            }
            let rest = sprites(&plan, Style::Push, slot.end - 1e-3, STAGE, |_| Some(wide));
            assert_eq!(rest.len(), 1);
            assert_eq!(rest[0].rect, STAGE);
        }
        assert!(pushed > plan.slots.len());
    }

    /// *Album*: every print at rest lies on the stage with its edge, whole and turned; no more
    /// of them than the pictures kept, and none comes or goes with a jump.
    #[test]
    fn album_lays_whole_prints_on_the_table() {
        use eframe::egui::emath::Rot2;
        let plan = plan_of(Style::Album, 24);
        for slot in &plan.slots {
            let at = |at: f64| sprites(&plan, Style::Album, at, STAGE, |i| Some(picture(i)));
            let shown = at(slot.end - 1e-3);
            assert!(shown.len() <= PILE + 1);
            for print in &shown {
                let half = print.rect.size() / 2.0 + Vec2::splat(print.edge);
                for corner in [half, vec2(half.x, -half.y), -half, vec2(-half.x, half.y)] {
                    let corner = print.rect.center() + Rot2::from_angle(print.angle) * corner;
                    assert!(STAGE.contains(corner), "{print:?}");
                }
                assert!(print.angle != 0.0 && print.edge > 0.0);
            }
            if slot.start > 1.0 {
                let new = at(slot.start);
                assert_eq!(new.last().map(|print| print.alpha), Some(0.0));
            }
        }
    }

    #[test]
    fn a_small_picture_keeps_a_margin() {
        let small = Picture {
            size: vec2(600.0, 400.0),
            focus: [0.5, 0.5],
            faces: None,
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
            faces: None,
            video: false,
        };
        let sprite = fill(0, &photo, STAGE, 1.0, LOSS);
        assert!(sprite.uv.bottom() > 0.999, "{sprite:?}");
        let portrait = Picture {
            size: vec2(3000.0, 4000.0),
            focus: [0.5, 0.3],
            faces: None,
            video: false,
        };
        let cut = cut_portrait(0, &portrait, STAGE, 1.0);
        assert!(cut.uv.contains(pos2(0.5, 0.3)) && cut.rect == STAGE);
    }

    /// *Still* moves towards a face without a jump, keeps it whole in sight – a large group,
    /// too – and gets closer than to a picture without faces.
    #[test]
    fn still_moves_towards_faces() {
        let photo = |size: Vec2, faces: Option<Rect>| Picture {
            size,
            focus: faces.map_or([0.5, 0.5], |f| f.center().into()),
            faces,
            video: false,
        };
        let one = Rect::from_center_size(pos2(0.25, 0.3), vec2(0.08, 0.12));
        let group = Rect::from_min_max(pos2(0.05, 0.3), pos2(0.95, 0.6));
        for (size, most) in [
            (vec2(6000.0, 4000.0), LOSS),
            (vec2(3000.0, 4000.0), 0.0),
            // Little left to grow.
            (vec2(1150.0, 760.0), LOSS),
        ] {
            for faces in [one, group] {
                let known = photo(size, Some(faces));
                let steps: Vec<Sprite> = (0..=100)
                    .map(|i| closer(0, &known, STAGE, i as f32 / 100.0, most))
                    .collect();
                for pair in steps.windows(2) {
                    assert!(
                        (pair[0].uv.min - pair[1].uv.min).length() < 0.01
                            && (pair[0].uv.max - pair[1].uv.max).length() < 0.01
                            && (pair[0].rect.size() - pair[1].rect.size()).length() < 10.0,
                        "a jump: {pair:?}"
                    );
                }
                for step in &steps {
                    assert!(step.uv.expand(1e-3).contains_rect(faces), "{step:?}");
                }
                let away = |s: &Sprite| (s.uv.center() - faces.center()).length();
                assert!(away(&steps[100]) <= away(&steps[0]) + 1e-4);
            }
        }
        let big = vec2(6000.0, 4000.0);
        let to_face = closer(0, &photo(big, Some(one)), STAGE, 1.0, LOSS);
        let plain = closer(0, &photo(big, None), STAGE, 1.0, LOSS);
        assert!(to_face.uv.width() < plain.uv.width() - 0.05);
        assert!(to_face.uv.center().x < plain.uv.center().x - 0.05);
    }

    /// In *Still* a picture goes on moving while the next one fades in.
    #[test]
    fn still_does_not_stop_before_the_picture_is_gone() {
        let wish = Wish {
            style: Style::Still,
            tempo: Tempo::Music,
            whole: true,
        };
        let plan = plan(&vec![Shot::default(); 6], &[&piece()], &wish);
        let (end, fade) = (plan.slots[0].end, still_fade(&plan.slots[1]));
        let way = |at: f64| still_way(&plan, 0, at);
        assert!(way(end) < way(end + fade / 2.0) && way(end + fade / 2.0) < 1.0);
        assert!((way(end + fade) - 1.0).abs() < 1e-4);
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
