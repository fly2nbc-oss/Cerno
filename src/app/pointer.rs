//! The mouse pointer in full screen (`F11`, CER-90): gone from the photo on entering and
//! after resting for two seconds, back at the first move, click or turn of the wheel. Only
//! over the photo shown – over a bar, a card, the grid or the scenes it stays.

use eframe::egui::{self, CursorIcon, Rect};

use super::CernoApp;

/// The pointer goes after resting this long.
const RESTS: f64 = 2.0;
/// Moves this soon after entering full screen are the window's, not the hand's: it grows
/// under the pointer, and the system reports the new place as a move.
const SETTLES: f64 = 0.5;

/// What the pointer did in this frame.
#[derive(Debug, Default, Clone, Copy)]
struct Seen {
    moved: bool,
    /// A button down, or the wheel turned.
    used: bool,
}

/// When the pointer was last used, while the window is in full screen.
#[derive(Debug, Default)]
pub(super) struct Pointer {
    /// When full screen began; `None` in a window.
    entered: Option<f64>,
    /// The last use since then.
    used: Option<f64>,
}

impl Pointer {
    /// Whether the pointer rests in full screen at `now`, and else in how many seconds it will.
    fn rests(&mut self, fullscreen: bool, seen: Seen, now: f64) -> (bool, Option<f64>) {
        if !fullscreen {
            *self = Self::default();
            return (false, None);
        }
        let entered = *self.entered.get_or_insert(now);
        if seen.used || (seen.moved && now - entered >= SETTLES) {
            self.used = Some(now);
        }
        let left = self.used.map_or(0.0, |used| used + RESTS - now);
        (left <= 0.0, (left > 0.0).then_some(left))
    }
}

impl CernoApp {
    /// Last in the frame, so that it wins over the hand of a zoomed photo. `area` is the photo
    /// area no bar covers.
    pub(super) fn hide_resting_pointer(&mut self, ctx: &egui::Context, area: Rect) {
        let (fullscreen, seen, at, now) = ctx.input(|i| {
            let seen = Seen {
                moved: i.pointer.delta() != egui::Vec2::ZERO,
                used: i.pointer.any_down()
                    || i.pointer.any_released()
                    || i.smooth_scroll_delta != egui::Vec2::ZERO,
            };
            (
                i.viewport().fullscreen.unwrap_or(false),
                seen,
                i.pointer.latest_pos(),
                i.time,
            )
        });
        let (rests, left) = self.pointer.rests(fullscreen, seen, now);
        let over_photo = at.is_some_and(|at| area.contains(at))
            && !self.view.is_empty()
            && !self.viewer.grid
            && (!self.layer.is_open() || self.layer.is_pad_menu())
            && !self.modal_open()
            && self.edits.session.is_none()
            && !self.video_bar_hovered()
            && !ctx.egui_wants_keyboard_input();
        if !over_photo {
            return;
        }
        if rests {
            ctx.set_cursor_icon(CursorIcon::None);
        } else if let Some(left) = left {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, Key, Modifiers, pos2};

    use super::super::harness::Harness;
    use super::*;

    const STILL: Seen = Seen {
        moved: false,
        used: false,
    };
    const MOVED: Seen = Seen {
        moved: true,
        used: false,
    };
    const USED: Seen = Seen {
        moved: false,
        used: true,
    };

    #[test]
    fn it_hides_on_entering_and_after_resting() {
        let mut p = Pointer::default();
        assert!(!p.rests(false, STILL, 0.0).0, "never in a window");
        assert!(p.rests(true, STILL, 10.0).0, "at once in full screen");
        assert!(p.rests(true, MOVED, 10.1).0, "the window grew under it");
        assert!(!p.rests(true, MOVED, 11.0).0);
        assert!(!p.rests(true, STILL, 12.9).0);
        assert!(p.rests(true, STILL, 13.0).0);
        assert!(!p.rests(true, USED, 20.0).0, "a click or the wheel");
        assert!(!p.rests(false, STILL, 30.0).0, "back in the window");
        assert!(
            p.rests(true, USED, 40.0).1.is_some(),
            "a click counts at once"
        );
    }

    #[test]
    fn only_over_the_photo() {
        let mut h = Harness::new(2);
        h.settle();
        let photo = pos2(640.0, 400.0);
        h.frame(vec![Event::PointerMoved(photo)]);
        h.frame(Vec::new());
        assert_ne!(h.cursor, CursorIcon::None, "in a window it stays");
        h.fullscreen = true;
        h.frame(Vec::new());
        assert_eq!(h.cursor, CursorIcon::None);
        h.frame(vec![Event::PointerMoved(pos2(640.0, 855.0))]);
        assert_ne!(h.cursor, CursorIcon::None, "over the info bar");
        h.frame(vec![Event::PointerMoved(photo)]);
        h.press(Key::F1, Modifiers::NONE);
        h.frame(Vec::new());
        assert_ne!(h.cursor, CursorIcon::None, "over the help page");
        h.press(Key::Escape, Modifiers::NONE);
        h.press(Key::F6, Modifiers::NONE);
        h.frame(Vec::new());
        assert_ne!(h.cursor, CursorIcon::None, "in the grid");
    }
}
