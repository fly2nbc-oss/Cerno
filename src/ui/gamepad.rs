//! The help's gamepad page (CER-93): a gamepad drawn in lines – no maker's shape or logo – with
//! what each button does, and a few notes below. On wide windows the labels stand beside the
//! drawing, each with a line to its button; on narrow ones they are a list under it.

use eframe::egui::epaint::CubicBezierShape;
use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align, Align2, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::i18n::{self, Texts};
use crate::theme::{self, icon, radius, text, tokens};
use crate::ui::{help, icons};

/// The drawing's size; every place below is within it.
const SIZE: Vec2 = vec2(440.0, 270.0);
/// From this width of the page on the labels stand beside the drawing.
const LABELS_BESIDE: f32 = 960.0;
/// Room between the drawing and the labels, for the lines.
const GAP: f32 = 44.0;
const ROW_GAP: f32 = 10.0;
/// The narrow window's list: room for a row's button names.
const CAPS_WIDTH: f32 = 170.0;

const DPAD: Pos2 = pos2(110.0, 115.0);
const FACE: Pos2 = pos2(330.0, 115.0);
/// From the middle of the four buttons to each of them, and their radius.
const FACE_STEP: f32 = 27.0;
const FACE_RADIUS: f32 = 15.0;
const SELECT: Pos2 = pos2(190.0, 100.0);
const START: Pos2 = pos2(250.0, 100.0);

/// One button's label: its names on Xbox and PlayStation gamepads, what it does, and the points
/// its line runs through, from the button outwards.
struct Label {
    names: &'static str,
    does: String,
    line: Vec<Pos2>,
}

fn label(names: &'static str, does: impl Into<String>, line: &[Pos2]) -> Label {
    Label {
        names,
        does: does.into(),
        line: line.to_vec(),
    }
}

/// The labels on the left and on the right, top to bottom.
fn labels(t: &Texts) -> [Vec<Label>; 2] {
    let below = 228.0;
    [
        vec![
            label("LT / L2, B / ○", t.pad_delete, &[pos2(80.0, 16.0)]),
            label("LB / L1", t.cmd_compare, &[pos2(65.0, 38.0)]),
            label("← →", t.pad_browse, &[pos2(DPAD.x - 33.0, DPAD.y)]),
            label(
                "↑ ↓",
                t.pad_rows,
                &[
                    pos2(DPAD.x, DPAD.y + 33.0),
                    pos2(DPAD.x, DPAD.y + 55.0),
                    pos2(0.0, DPAD.y + 55.0),
                ],
            ),
            label(
                "View / Share",
                t.pad_back,
                &[
                    pos2(SELECT.x, SELECT.y + 7.0),
                    pos2(SELECT.x, below),
                    pos2(0.0, below),
                ],
            ),
        ],
        vec![
            label("RB / R1", t.pad_zoom, &[pos2(SIZE.x - 65.0, 38.0)]),
            label(
                "Y / △",
                (t.filter_stars)(5),
                &[pos2(FACE.x + FACE_RADIUS, FACE.y - FACE_STEP)],
            ),
            label(
                "B / ○",
                t.cmd_reject,
                &[pos2(FACE.x + FACE_STEP + FACE_RADIUS, FACE.y)],
            ),
            label(
                "A / ✕",
                (t.filter_stars)(1),
                &[pos2(FACE.x + FACE_RADIUS, FACE.y + FACE_STEP)],
            ),
            label(
                "X / □",
                (t.filter_stars)(3),
                &[
                    pos2(FACE.x - FACE_STEP, FACE.y + FACE_RADIUS),
                    pos2(FACE.x - FACE_STEP, FACE.y + 61.0),
                    pos2(SIZE.x, FACE.y + 61.0),
                ],
            ),
            label(
                "Menu / Options",
                t.pad_undo,
                &[
                    pos2(START.x, START.y + 7.0),
                    pos2(START.x, below),
                    pos2(SIZE.x, below),
                ],
            ),
        ],
    ]
}

/// Draws the page's content from `y` on; returns the bottom.
pub fn page(painter: &Painter, left: f32, y: f32, width: f32, t: &Texts) -> f32 {
    let labels = labels(t);
    let origin = pos2(left + ((width - SIZE.x) / 2.0).max(0.0), y);
    let mut bottom = origin.y + SIZE.y;
    if width >= LABELS_BESIDE {
        // The lines first: the drawing covers their ends.
        for (side, column) in labels.iter().enumerate() {
            bottom = bottom.max(beside(painter, origin, (left, width), side == 0, column));
        }
        draw(painter, origin);
    } else {
        draw(painter, origin);
        bottom += 8.0;
        for label in labels.iter().flatten() {
            let caps = help::keycaps(painter, pos2(left, bottom), CAPS_WIDTH, label.names, true);
            let does = painter.layout(
                i18n::keep_together(&label.does),
                FontId::proportional(text::BODY),
                tokens::TEXT,
                (width - CAPS_WIDTH - 12.0).max(80.0),
            );
            let height = does.size().y + 3.0;
            let at = pos2(left + CAPS_WIDTH + 12.0, bottom + 3.0);
            painter.galley(at, does, tokens::TEXT);
            bottom += caps.max(height) + 6.0;
        }
    }
    bottom += 18.0;
    for note in &t.pad_notes {
        bottom = help::bullet(painter, left, bottom, width.min(900.0), note);
    }
    bottom + 6.0
}

/// One side's labels, each about as high as its button, with their lines. The button's names
/// stand next to the drawing, what it does beyond them. Returns the bottom.
fn beside(
    painter: &Painter,
    origin: Pos2,
    (left, width): (f32, f32),
    on_the_left: bool,
    column: &[Label],
) -> f32 {
    // Outwards from the drawing: to the left on the left side.
    let out = if on_the_left { -1.0 } else { 1.0 };
    let edge = if on_the_left {
        origin.x
    } else {
        origin.x + SIZE.x
    };
    let names_at = edge + out * GAP;
    let room = (width - SIZE.x) / 2.0 - GAP;
    let mut y = origin.y;
    for label in column {
        let names = names_width(painter, label.names);
        let mut job = LayoutJob::simple(
            i18n::keep_together(&label.does),
            FontId::proportional(text::BODY),
            tokens::TEXT,
            (room - names - 12.0).max(60.0),
        );
        if on_the_left {
            job.halign = Align::RIGHT;
        }
        let does = painter.layout_job(job);
        let end = label.line.last().copied().unwrap_or_default();
        y = y.max(origin.y + end.y - 12.0);
        let caps = pos2(
            if on_the_left {
                names_at - names
            } else {
                names_at
            },
            y,
        );
        let height = help::keycaps(painter, caps, names + 1.0, label.names, true);
        // One line stands level with the names, more start there.
        let does_height = does.size().y;
        let at = pos2(names_at + out * (names + 12.0), y + 3.0);
        painter.galley(at, does, tokens::TEXT);

        let mut line: Vec<Pos2> = label.line.iter().map(|p| origin + p.to_vec2()).collect();
        line.push(pos2(edge, origin.y + end.y));
        line.push(pos2(names_at - out * 6.0, y + height / 2.0));
        painter.add(Shape::line(line, Stroke::new(1.0, tokens::LINE_STRONG)));
        y += height.max(does_height + 3.0) + ROW_GAP;
    }
    debug_assert!(room > 0.0 && left <= origin.x);
    y
}

/// How wide `help::keycaps` draws these names in one line.
fn names_width(painter: &Painter, names: &str) -> f32 {
    names
        .split(", ")
        .map(|name| {
            painter
                .layout_no_wrap(
                    name.to_owned(),
                    FontId::proportional(text::SMALL),
                    tokens::TEXT,
                )
                .size()
                .x
                + 14.0
                + 5.0
        })
        .sum::<f32>()
        - 5.0
}

/// The gamepad: what Cerno uses is bright, the sticks and the right trigger are not.
fn draw(painter: &Painter, origin: Pos2) {
    let at = |p: Pos2| origin + p.to_vec2();
    let used = Stroke::new(1.5, tokens::MUTED);
    let unused = Stroke::new(1.0, tokens::LINE);
    let pill = |centre: Pos2, size: Vec2, stroke: Stroke| {
        let rect = Rect::from_center_size(at(centre), size);
        painter.rect_filled(rect, radius::MD, tokens::SURFACE_MUTED);
        painter.rect_stroke(rect, radius::MD, stroke, StrokeKind::Inside);
    };
    let round = |centre: Pos2, r: f32, stroke: Stroke| {
        painter.circle(at(centre), r, tokens::SURFACE_MUTED, stroke);
    };

    painter.add(Shape::closed_line(
        outline().into_iter().map(at).collect(),
        Stroke::new(1.5, tokens::LINE_STRONG),
    ));
    for (x, trigger) in [(DPAD.x, used), (FACE.x, unused)] {
        pill(pos2(x, 16.0), vec2(60.0, 18.0), trigger);
        pill(pos2(x, 38.0), vec2(90.0, 14.0), used);
    }
    for x in [160.0, 280.0] {
        round(pos2(x, 165.0), 18.0, unused);
        round(pos2(x, 165.0), 11.0, unused);
    }
    pill(SELECT, vec2(24.0, 13.0), used);
    pill(START, vec2(24.0, 13.0), used);

    // The D-pad: two bars, their crossing without lines, and an arrow at each end.
    let (long, thick) = (66.0, 24.0);
    for size in [vec2(long, thick), vec2(thick, long)] {
        painter.rect_stroke(
            Rect::from_center_size(at(DPAD), size),
            radius::SM,
            used,
            StrokeKind::Inside,
        );
    }
    for size in [vec2(long, thick), vec2(thick, long)] {
        let inner = Rect::from_center_size(at(DPAD), size).shrink(1.5);
        painter.rect_filled(inner, radius::SM, tokens::SURFACE_MUTED);
    }
    for direction in [
        vec2(-1.0, 0.0),
        vec2(1.0, 0.0),
        vec2(0.0, -1.0),
        vec2(0.0, 1.0),
    ] {
        let across = direction.rot90() * 5.0;
        let base = at(DPAD) + direction * 18.0;
        painter.add(Shape::convex_polygon(
            vec![base + across, base + direction * 7.0, base - across],
            tokens::TEXT,
            Stroke::NONE,
        ));
    }

    for (offset, stars) in [
        (vec2(0.0, -FACE_STEP), Some(5)),
        (vec2(-FACE_STEP, 0.0), Some(3)),
        (vec2(0.0, FACE_STEP), Some(1)),
        (vec2(FACE_STEP, 0.0), None),
    ] {
        let centre = FACE + offset;
        round(centre, FACE_RADIUS, used);
        match stars {
            Some(n) => {
                painter.text(
                    at(centre),
                    Align2::CENTER_CENTER,
                    format!("{n}★"),
                    theme::strong(text::OVERLINE),
                    tokens::TEXT,
                );
            }
            None => icons::glyph(painter, at(centre), icon::X, icons::INLINE, tokens::TEXT),
        }
    }
}

/// The body's outline: the right half as curves from the top's middle to the bottom's, and its
/// mirror image.
fn outline() -> Vec<Pos2> {
    let half = [
        [(220.0, 62.0), (270.0, 62.0), (290.0, 50.0), (335.0, 50.0)],
        [(335.0, 50.0), (385.0, 50.0), (400.0, 80.0), (412.0, 130.0)],
        [
            (412.0, 130.0),
            (424.0, 180.0),
            (440.0, 262.0),
            (402.0, 262.0),
        ],
        [
            (402.0, 262.0),
            (370.0, 262.0),
            (350.0, 190.0),
            (310.0, 190.0),
        ],
        [
            (310.0, 190.0),
            (280.0, 190.0),
            (250.0, 190.0),
            (220.0, 190.0),
        ],
    ];
    let mut right: Vec<Pos2> = Vec::new();
    for curve in half {
        let points = curve.map(|(x, y)| pos2(x, y));
        let curve =
            CubicBezierShape::from_points_stroke(points, false, tokens::CANVAS, Stroke::NONE);
        // Each curve starts where the one before ended.
        right.extend((1..=12).map(|step| curve.sample(step as f32 / 12.0)));
    }
    let mirrored = right.iter().rev().map(|p| pos2(SIZE.x - p.x, p.y));
    let all: Vec<Pos2> = right.iter().copied().chain(mirrored).collect();
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every button of the drawing has one label, and its line starts on the drawing.
    #[test]
    fn every_button_has_its_label() {
        for lang in i18n::Lang::ALL {
            let [left, right] = labels(lang.texts());
            let names: Vec<&str> = left.iter().chain(&right).map(|l| l.names).collect();
            for name in [
                "LT", "LB", "RB", "View", "Menu", "Y", "B /", "A", "X", "←", "↑",
            ] {
                assert!(names.iter().any(|n| n.contains(name)), "{name}");
            }
            for label in left.iter().chain(&right) {
                assert!(!label.does.is_empty());
                assert!(
                    label
                        .line
                        .iter()
                        .all(|p| Rect::from_min_size(Pos2::ZERO, SIZE).contains(*p)),
                    "{}",
                    label.names
                );
            }
        }
    }

    #[test]
    fn the_outline_stays_in_the_drawing_and_is_even() {
        let outline = outline();
        let area = Rect::from_min_size(Pos2::ZERO, SIZE);
        assert!(outline.iter().all(|p| area.contains(*p)));
        let last = outline.len() - 1;
        for (i, point) in outline.iter().enumerate() {
            assert!((point.x + outline[last - i].x - SIZE.x).abs() < 0.01);
        }
    }
}
