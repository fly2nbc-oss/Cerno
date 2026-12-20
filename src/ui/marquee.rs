//! The selection rectangle of the grid and the scene view (CER-89): a press anywhere in the
//! cells – between them or on one – and a drag opens a frame, and the cells it touches are
//! selected besides what was. A press without a drag stays a click on the cell under it; a
//! click between the cells lets every photo go.
//!
//! The frame is kept in content coordinates, so it stays where it was begun while the view
//! scrolls; near the top or bottom edge the view scrolls on by itself.

use eframe::egui::{Id, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, vec2};

use crate::theme::tokens;

/// How near the edge the pointer scrolls the view, and how fast at most (points per frame).
const EDGE: f32 = 40.0;
const SPEED: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The first frame of a drag: what was selected before is looked at now.
    Start,
    Move,
    /// The button let go: the frame is gone.
    End,
}

/// A drag this frame: the cells the frame touches (view indices).
#[derive(Debug, Clone, PartialEq)]
pub struct Drag {
    pub phase: Phase,
    pub cells: Vec<usize>,
}

/// The frame being drawn: where it is on screen, for [`paint`].
pub struct Tracked {
    pub drag: Option<Drag>,
    pub frame: Option<Rect>,
    /// A click between the cells (not on one).
    pub clicked: bool,
}

/// Senses a drag over the whole scrolled content (`origin` is its top left on screen,
/// `height` its height). Call it **before** the cells: they sit on top and keep their clicks,
/// the drag falls through to here. `hits` gives the cells a rectangle in content coordinates
/// touches.
pub fn track(
    ui: &Ui,
    salt: &str,
    origin: Vec2,
    height: f32,
    hits: impl Fn(Rect) -> Vec<usize>,
) -> Tracked {
    let id = Id::unique(("marquee", salt));
    let content = Rect::from_min_size(origin.to_pos2(), vec2(ui.max_rect().width(), height));
    let response = ui.interact(content, id, Sense::click_and_drag());
    let none = Tracked {
        drag: None,
        frame: None,
        clicked: response.clicked(),
    };
    // The frame waits until the pointer went far enough, so a click stays a click.
    if response.drag_started() {
        let press = ui
            .input(|i| i.pointer.press_origin())
            .or(response.interact_pointer_pos());
        if let Some(press) = press {
            let state = State {
                start: (press - origin).to_vec2(),
                active: false,
            };
            ui.data_mut(|d| d.insert_temp(id, state));
        }
    }
    let stopped = response.drag_stopped();
    if !response.dragged() && !stopped {
        return none;
    }
    let Some(mut state) = ui.data(|d| d.get_temp::<State>(id)) else {
        return none;
    };
    if stopped {
        ui.data_mut(|d| d.remove::<State>(id));
    }
    let phase = if stopped {
        Phase::End
    } else if state.active {
        Phase::Move
    } else if ui.input(|i| i.pointer.is_decidedly_dragging()) {
        state.active = true;
        ui.data_mut(|d| d.insert_temp(id, state));
        Phase::Start
    } else {
        return none;
    };
    if !state.active {
        return none;
    }
    let Some(pointer) = pointer(ui, &response) else {
        return none;
    };
    let rect = Rect::from_two_pos(state.start.to_pos2(), pointer - origin);
    if phase != Phase::End {
        edge_scroll(ui, pointer.y);
    }
    Tracked {
        drag: Some(Drag {
            phase,
            cells: hits(rect),
        }),
        frame: (phase != Phase::End).then(|| rect.translate(origin)),
        clicked: false,
    }
}

/// Where the drag began (content coordinates) and whether it went far enough to be a frame.
#[derive(Debug, Clone, Copy)]
struct State {
    start: Vec2,
    active: bool,
}

fn pointer(ui: &Ui, response: &Response) -> Option<eframe::egui::Pos2> {
    response
        .interact_pointer_pos()
        .or_else(|| ui.input(|i| i.pointer.latest_pos()))
}

/// Near the top or bottom of what shows, the view scrolls on – the faster, the nearer.
fn edge_scroll(ui: &Ui, y: f32) {
    let clip = ui.clip_rect();
    let speed = edge_speed(clip.top(), clip.bottom(), y);
    if speed != 0.0 {
        ui.scroll_with_delta(vec2(0.0, speed));
        ui.ctx().request_repaint();
    }
}

/// Points to scroll this frame for the pointer at `y` between `top` and `bottom`: positive
/// moves the content down (shows what is above).
fn edge_speed(top: f32, bottom: f32, y: f32) -> f32 {
    if y < top + EDGE {
        SPEED * ((top + EDGE - y) / EDGE).min(1.0)
    } else if y > bottom - EDGE {
        -SPEED * ((y - (bottom - EDGE)) / EDGE).min(1.0)
    } else {
        0.0
    }
}

/// The frame over the cells: a thin accent line round a faint accent fill (accent =
/// selection).
pub fn paint(painter: &Painter, frame: Rect) {
    painter.rect_filled(frame, 0.0, tokens::ACCENT.gamma_multiply(0.12));
    painter.rect_stroke(
        frame,
        0.0,
        Stroke::new(1.0, tokens::ACCENT),
        StrokeKind::Inside,
    );
}

/// Whether a cell's box – its picture and the stars row below – meets `rect`.
pub fn touches(cell: Rect, rect: Rect) -> bool {
    let cell = Rect::from_min_max(cell.min, cell.max + vec2(0.0, crate::ui::cells::STARS_ROW));
    cell.intersects(rect)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_scrolls_only_near_its_edges() {
        assert_eq!(edge_speed(0.0, 600.0, 300.0), 0.0);
        assert!(edge_speed(0.0, 600.0, 10.0) > 0.0, "near the top: up");
        assert!(edge_speed(0.0, 600.0, 590.0) < 0.0, "near the bottom: down");
        assert_eq!(
            edge_speed(0.0, 600.0, -500.0),
            SPEED,
            "beyond: at most SPEED"
        );
    }
}
