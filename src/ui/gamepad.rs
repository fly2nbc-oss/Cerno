//! The help's gamepad page (CER-93): the gamepad drawn in lines after the Xbox 360's – its layout,
//! names and button colours, without the maker's logo – with what each button does in its
//! colour, and a few notes below. On wide windows the labels stand beside the drawing, each with a line to its
//! button; on narrow ones they are a list under it. In use, the gamepad has the page drawn
//! larger: it is read from the sofa.

use eframe::egui::epaint::CubicBezierShape;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Align, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2,
    vec2,
};

use crate::i18n::{self, Texts};
use crate::theme::{self, radius, text, tokens};
use crate::ui::help;

/// The drawing's size; every place below is within it.
const SIZE: Vec2 = vec2(440.0, 290.0);
/// From this width of the page on the labels stand beside the drawing.
const LABELS_BESIDE: f32 = 960.0;
/// Room between the drawing and the labels, for the lines.
const GAP: f32 = 44.0;
const ROW_GAP: f32 = 8.0;
/// The narrow window's list: room for a row's button name.
const NAME_WIDTH: f32 = 120.0;

const LEFT_STICK: Pos2 = pos2(108.0, 114.0);
const RIGHT_STICK: Pos2 = pos2(272.0, 170.0);
const DPAD: Pos2 = pos2(168.0, 170.0);
const FACE: Pos2 = pos2(332.0, 114.0);
/// From the middle of the four buttons to each of them, and their radius.
const FACE_STEP: f32 = 27.0;
const FACE_RADIUS: f32 = 15.0;
const BACK: Pos2 = pos2(184.0, 110.0);
const START: Pos2 = pos2(256.0, 110.0);
const GUIDE: Pos2 = pos2(220.0, 106.0);

/// The four face buttons, by their names on the Xbox gamepad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    A,
    B,
    X,
    Y,
}

impl Face {
    fn name(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::X => "X",
            Self::Y => "Y",
        }
    }

    /// The button's own colour: it names the button, like a label's dot names the label.
    fn colour(self) -> Color32 {
        match self {
            Self::A => tokens::LABEL_GREEN,
            Self::B => tokens::LABEL_RED,
            Self::X => tokens::BUTTON_BLUE,
            Self::Y => tokens::LABEL_YELLOW,
        }
    }
}

/// A face button as it looks: its letter in a ring, both in its colour.
pub fn face(painter: &Painter, centre: Pos2, r: f32, button: Face) {
    painter.circle(
        centre,
        r,
        tokens::SURFACE_MUTED,
        Stroke::new((r / 9.0).max(1.0), button.colour()),
    );
    painter.text(
        centre,
        Align2::CENTER_CENTER,
        button.name(),
        theme::strong(r * 1.1),
        tokens::TEXT,
    );
}

/// One button's label: its name, what it does, a detail, its colour, and the points its line runs
/// through, from the button outwards.
struct Label {
    text: [&'static str; 3],
    colour: Color32,
    line: Vec<Pos2>,
}

/// Left and right of the drawing: how many of `Texts::pad_labels` stand on the left.
const ON_THE_LEFT: usize = 5;

/// The labels on the left and on the right, top to bottom, as `Texts::pad_labels` lists them.
fn labels(t: &Texts) -> [Vec<Label>; 2] {
    let other = tokens::ACCENT_STRONG;
    let below = SIZE.y - 8.0;
    let (r, step) = (FACE_RADIUS, FACE_STEP);
    let places: [(Color32, Vec<Pos2>); 13] = [
        (other, vec![pos2(70.0, 16.0)]),
        (other, vec![pos2(55.0, 38.0)]),
        (other, vec![LEFT_STICK - vec2(20.0, 0.0)]),
        (other, vec![DPAD - vec2(30.0, 0.0)]),
        // Back and Start: down beside the D-pad and out below the grips, across no other line.
        (
            other,
            vec![
                pos2(BACK.x, BACK.y + 7.0),
                pos2(BACK.x, 131.0),
                pos2(DPAD.x + 42.0, 143.0),
                pos2(DPAD.x + 42.0, below),
            ],
        ),
        (other, vec![pos2(370.0, 16.0)]),
        (other, vec![pos2(385.0, 38.0)]),
        (Face::Y.colour(), vec![FACE + vec2(r, -step)]),
        (Face::B.colour(), vec![FACE + vec2(step + r, 0.0)]),
        (
            Face::A.colour(),
            vec![FACE + vec2(0.0, step + r), FACE + vec2(0.0, step + r + 4.0)],
        ),
        (
            Face::X.colour(),
            vec![FACE + vec2(-step, r), FACE + vec2(-step, step + r + 14.0)],
        ),
        (
            other,
            vec![RIGHT_STICK + vec2(0.0, 20.0), RIGHT_STICK + vec2(0.0, 28.0)],
        ),
        (
            other,
            vec![
                pos2(START.x, START.y + 7.0),
                pos2(START.x, 138.0),
                pos2(236.0, 150.0),
                pos2(236.0, below),
            ],
        ),
    ];
    let mut all: Vec<Label> = t
        .pad_labels
        .into_iter()
        .zip(places)
        .map(|(text, (colour, line))| Label { text, colour, line })
        .collect();
    let right = all.split_off(ON_THE_LEFT);
    [all, right]
}

/// What a label says: the name in its button's colour, what the button does, the detail below.
fn label_job(label: &Label, k: f32, width: f32) -> LayoutJob {
    let [name, does, detail] = label.text;
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let strong = |color| TextFormat {
        font_id: theme::strong(text::BODY * k),
        color,
        ..TextFormat::default()
    };
    job.append(name, 0.0, strong(label.colour));
    job.append(&i18n::keep_together(does), 8.0 * k, strong(tokens::TEXT));
    let small = TextFormat {
        font_id: FontId::proportional(text::SMALL * k),
        color: tokens::MUTED,
        ..TextFormat::default()
    };
    job.append(&format!("\n{}", i18n::keep_together(detail)), 0.0, small);
    job
}

/// Draws the page's content from `y` on, `scale` times as large – as far as the labels still fit
/// beside the drawing; returns the bottom.
pub fn page(painter: &Painter, left: f32, y: f32, width: f32, t: &Texts, scale: f32) -> f32 {
    let k = scale.min(width / LABELS_BESIDE).max(1.0);
    let intro = painter.layout(
        i18n::keep_together(t.pad_intro),
        FontId::proportional(text::BODY * k),
        tokens::TEXT,
        width.min(900.0 * k),
    );
    let y = {
        let height = intro.size().y;
        painter.galley(pos2(left, y), intro, tokens::TEXT);
        y + height + 18.0
    };
    let labels = labels(t);
    let origin = pos2(left + ((width - SIZE.x * k) / 2.0).max(0.0), y);
    let mut bottom = origin.y + SIZE.y * k;
    if width >= LABELS_BESIDE {
        body(painter, origin, k);
        // The lines before the buttons, which cover their ends.
        for (side, column) in labels.iter().enumerate() {
            bottom = bottom.max(beside(painter, origin, width, side == 0, column, k));
        }
        draw(painter, origin, k);
    } else {
        body(painter, origin, k);
        draw(painter, origin, k);
        bottom += 8.0;
        for label in labels.iter().flatten() {
            let [name, does, detail] = label.text;
            painter.text(
                pos2(left, bottom),
                Align2::LEFT_TOP,
                name,
                theme::strong(text::BODY),
                label.colour,
            );
            let at = pos2(left + NAME_WIDTH + 12.0, bottom);
            let room = (width - NAME_WIDTH - 12.0).max(80.0);
            let mut job = LayoutJob::default();
            job.wrap.max_width = room;
            for (part, font_id, color) in [
                (does, theme::strong(text::BODY), tokens::TEXT),
                (detail, FontId::proportional(text::SMALL), tokens::MUTED),
            ] {
                let space = if part == detail { 10.0 } else { 0.0 };
                let format = TextFormat {
                    font_id,
                    color,
                    ..TextFormat::default()
                };
                job.append(&i18n::keep_together(part), space, format);
            }
            let does = painter.layout_job(job);
            bottom += does.size().y + 7.0;
            painter.galley(at, does, tokens::TEXT);
        }
    }
    bottom += 18.0;
    for note in &t.pad_notes {
        let at = pos2(left, bottom);
        bottom = help::scaled_bullet(painter, at, width.min(900.0 * k), note, k);
    }
    bottom + 6.0
}

/// One side's labels, each about as high as its button, with their lines in their colours.
/// Returns the bottom.
fn beside(
    painter: &Painter,
    origin: Pos2,
    width: f32,
    on_the_left: bool,
    column: &[Label],
    k: f32,
) -> f32 {
    // Outwards from the drawing: to the left on the left side.
    let out = if on_the_left { -1.0 } else { 1.0 };
    let edge = if on_the_left {
        origin.x
    } else {
        origin.x + SIZE.x * k
    };
    let text_at = edge + out * GAP * k;
    let room = (width - SIZE.x * k) / 2.0 - GAP * k;
    let mut y = origin.y;
    for label in column {
        let mut job = label_job(label, k, room);
        if on_the_left {
            job.halign = Align::RIGHT;
        }
        let galley = painter.layout_job(job);
        let end = label.line.last().copied().unwrap_or_default();
        // The first line's middle is level with the button.
        let middle = text::BODY * k * 0.65;
        y = y.max(origin.y + end.y * k - middle);
        let height = galley.size().y;
        painter.galley(pos2(text_at, y), galley, tokens::TEXT);

        let mut line: Vec<Pos2> = label
            .line
            .iter()
            .map(|p| origin + p.to_vec2() * k)
            .collect();
        line.push(pos2(edge, origin.y + end.y * k));
        line.push(pos2(text_at - out * 6.0 * k, y + middle));
        painter.add(Shape::line(line, Stroke::new(1.25 * k, label.colour)));
        y += height + ROW_GAP * k;
    }
    y
}

fn body(painter: &Painter, origin: Pos2, k: f32) {
    painter.add(Shape::closed_line(
        outline()
            .into_iter()
            .map(|p| origin + p.to_vec2() * k)
            .collect(),
        Stroke::new(1.5 * k, tokens::LINE_STRONG),
    ));
}

/// The buttons: what Cerno uses is bright, the one in the middle is not.
fn draw(painter: &Painter, origin: Pos2, k: f32) {
    let at = |p: Pos2| origin + p.to_vec2() * k;
    let used = Stroke::new(1.5 * k, tokens::MUTED);
    let unused = Stroke::new(k, tokens::LINE);
    let pill = |centre: Pos2, size: Vec2, name: &str| {
        let rect = Rect::from_center_size(at(centre), size * k);
        painter.rect_filled(rect, radius::MD, tokens::SURFACE_MUTED);
        painter.rect_stroke(rect, radius::MD, used, StrokeKind::Inside);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            name,
            theme::strong(9.0 * k),
            tokens::TEXT,
        );
    };
    let round = |centre: Pos2, r: f32, stroke: Stroke| {
        painter.circle(at(centre), r * k, tokens::SURFACE_MUTED, stroke);
    };

    pill(pos2(100.0, 16.0), vec2(60.0, 18.0), "LT");
    pill(pos2(340.0, 16.0), vec2(60.0, 18.0), "RT");
    pill(pos2(100.0, 38.0), vec2(90.0, 14.0), "LB");
    pill(pos2(340.0, 38.0), vec2(90.0, 14.0), "RB");
    for stick in [LEFT_STICK, RIGHT_STICK] {
        round(stick, 20.0, used);
        round(stick, 13.0, unused);
    }
    round(GUIDE, 14.0, unused);
    // Back and Start: small buttons with an arrow away from the middle.
    for (centre, out) in [(BACK, -1.0), (START, 1.0)] {
        let rect = Rect::from_center_size(at(centre), vec2(22.0, 14.0) * k);
        painter.rect_filled(rect, radius::MD, tokens::SURFACE_MUTED);
        painter.rect_stroke(rect, radius::MD, used, StrokeKind::Inside);
        let c = rect.center();
        painter.add(Shape::convex_polygon(
            vec![
                c + vec2(out * 4.0, 0.0) * k,
                c + vec2(-out * 2.5, 3.5) * k,
                c + vec2(-out * 2.5, -3.5) * k,
            ],
            tokens::TEXT,
            Stroke::NONE,
        ));
    }

    // The D-pad: two bars, their crossing without lines, and at each end the stars it gives.
    let (long, thick) = (60.0, 22.0);
    let bars = [vec2(long, thick) * k, vec2(thick, long) * k];
    for size in bars {
        painter.rect_stroke(
            Rect::from_center_size(at(DPAD), size),
            radius::SM,
            Stroke::new(1.5 * k, tokens::ACCENT),
            StrokeKind::Inside,
        );
    }
    for size in bars {
        let inner = Rect::from_center_size(at(DPAD), size).shrink(1.5 * k);
        painter.rect_filled(inner, radius::SM, tokens::SURFACE_MUTED);
    }
    for (direction, stars) in [
        (vec2(1.0, 0.0), "2"),
        (vec2(0.0, 1.0), "3"),
        (vec2(-1.0, 0.0), "4"),
        (vec2(0.0, -1.0), "5"),
    ] {
        painter.text(
            at(DPAD) + direction * 20.0 * k,
            Align2::CENTER_CENTER,
            stars,
            theme::strong(12.0 * k),
            tokens::ACCENT_STRONG,
        );
    }

    for (offset, button) in [
        (vec2(0.0, -FACE_STEP), Face::Y),
        (vec2(-FACE_STEP, 0.0), Face::X),
        (vec2(0.0, FACE_STEP), Face::A),
        (vec2(FACE_STEP, 0.0), Face::B),
    ] {
        face(painter, at(FACE + offset), FACE_RADIUS * k, button);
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
            (372.0, 262.0),
            (356.0, 216.0),
            (312.0, 214.0),
        ],
        [
            (312.0, 214.0),
            (280.0, 213.0),
            (250.0, 213.0),
            (220.0, 213.0),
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
            let names: Vec<&str> = left.iter().chain(&right).map(|l| l.text[0]).collect();
            for (at, name) in [
                (0, "LT"),
                (1, "LB"),
                (4, "Back"),
                (5, "RT"),
                (6, "RB"),
                (7, "Y"),
                (8, "B"),
                (9, "A"),
                (10, "X"),
                (12, "Start"),
            ] {
                assert_eq!(names[at], name, "{lang:?}");
            }
            for label in left.iter().chain(&right) {
                assert!(label.text.iter().all(|text| !text.is_empty()));
                assert!(
                    label
                        .line
                        .iter()
                        .all(|p| Rect::from_min_size(Pos2::ZERO, SIZE).contains(*p)),
                    "{}",
                    label.text[0]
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
