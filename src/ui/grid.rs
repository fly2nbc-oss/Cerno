//! The grid (`F6`): every photo of the view as a thumbnail cell. The cursor is the current
//! photo, so marks, deleting and moving on work as in the single view. Only the rows on screen
//! are drawn. While it scrolls in capture-time order, the top row's date floats over it.

use std::ops::Range;
use std::path::PathBuf;

use eframe::egui::{
    Id, Rect, ScrollArea, Stroke, Ui, UiBuilder, Vec2, pos2, scroll_area::ScrollSource, vec2,
};

use crate::i18n::{self, Texts};
use crate::library;
use crate::theme::{self, radius, text, tokens};
use crate::thumbs::Thumbs;
use crate::ui::cells::{self, CellInfo, Empty};
use crate::ui::marquee;

/// Cell sizes in physical pixels, smallest first. The largest is the thumbnails' own size:
/// bigger cells would only show them softer.
pub const STEPS: [f32; 3] = [128.0, 192.0, 256.0];
/// The size the grid opens with.
pub const DEFAULT_STEP: usize = 1;
const GAP: f32 = 12.0;
const MARGIN: f32 = 16.0;
/// Ctrl + mouse wheel changes the size once this much zoom has come together.
const ZOOM_PER_STEP: f32 = 0.18;
/// How long the floating date stays after the grid last scrolled, and how long it fades – as
/// the browse arrows over the photo.
const DATE_SHOWN: f32 = 1.2;
const DATE_FADE: f32 = 0.4;

/// Where the cells go, in content coordinates (0, 0 is the top left of the scrolled content).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub columns: usize,
    /// Side of a cell's picture box, in points.
    pub side: f32,
    /// From one cell to the next, across and down (the stars row included).
    pub pitch: Vec2,
    /// Left edge of the first column: the columns are centred.
    pub left: f32,
}

impl Layout {
    pub fn new(width: f32, step: usize, pixels_per_point: f32) -> Self {
        let side = STEPS[step.min(STEPS.len() - 1)] / pixels_per_point;
        let pitch = vec2(side + GAP, side + cells::STARS_ROW + GAP / 2.0);
        let usable = (width - 2.0 * MARGIN + GAP).max(pitch.x);
        let columns = ((usable / pitch.x).floor() as usize).max(1);
        let used = columns as f32 * pitch.x - GAP;
        Self {
            columns,
            side,
            pitch,
            left: ((width - used) / 2.0).max(0.0),
        }
    }

    pub fn rows(&self, count: usize) -> usize {
        count.div_ceil(self.columns)
    }

    pub fn height(&self, count: usize) -> f32 {
        2.0 * MARGIN + self.rows(count) as f32 * self.pitch.y
    }

    /// The picture box of cell `index`.
    pub fn cell(&self, index: usize) -> Rect {
        let (row, column) = (index / self.columns, index % self.columns);
        Rect::from_min_size(
            pos2(
                self.left + column as f32 * self.pitch.x,
                MARGIN + row as f32 * self.pitch.y,
            ),
            Vec2::splat(self.side),
        )
    }

    /// The cells whose row reaches into `top..bottom`.
    pub fn visible(&self, count: usize, top: f32, bottom: f32) -> Range<usize> {
        let first_row = ((top - MARGIN) / self.pitch.y).floor().max(0.0) as usize;
        let end_row = ((bottom - MARGIN) / self.pitch.y).ceil().max(0.0) as usize;
        (first_row * self.columns).min(count)..(end_row * self.columns).min(count)
    }

    /// The first cell of the top row on screen – the first row whose picture is at least half
    /// below `top` (content coordinates). `None` without photos.
    pub fn top_cell(&self, count: usize, top: f32) -> Option<usize> {
        let last_row = self.rows(count).checked_sub(1)?;
        let row = ((top - MARGIN - self.side / 2.0) / self.pitch.y)
            .ceil()
            .max(0.0) as usize;
        Some(row.min(last_row) * self.columns)
    }

    /// The scroll offsets that show row 0, 1, … at the top, as far as the first row stands at
    /// the start: the mouse wheel's stops.
    pub fn stops(&self, count: usize) -> Vec<f32> {
        (0..self.rows(count))
            .map(|row| row as f32 * self.pitch.y)
            .collect()
    }

    /// Whole rows that fit into `height`: one Page Up / Page Down.
    pub fn page_rows(&self, height: f32) -> usize {
        ((height / self.pitch.y).floor() as usize).max(1)
    }
}

/// `↓` (`down`) or `↑` in a grid of `columns`: one row further, staying in the column. From
/// the last full row `↓` goes to the last photo; on the last row, and on the first for `↑`,
/// nothing moves.
pub fn row_step(columns: usize, current: usize, count: usize, down: bool) -> usize {
    let columns = columns.max(1);
    if down {
        let below = current + columns;
        if below < count {
            below
        } else if current / columns < count.div_ceil(columns).saturating_sub(1) {
            count - 1
        } else {
            current
        }
    } else {
        current.checked_sub(columns).unwrap_or(current)
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct GridOutput {
    /// A cell was clicked: it becomes the current photo.
    pub clicked: Option<usize>,
    /// A cell was double-clicked: the photo opens in the single view.
    pub opened: Option<usize>,
    /// Cells on screen (the thumbnail cache keeps that many).
    pub visible: usize,
    /// A selection rectangle being drawn (`ui::marquee`).
    pub marquee: Option<marquee::Drag>,
    /// A click between the cells: the selection goes.
    pub clear_selection: bool,
    /// Ctrl + mouse wheel: the size one step up (+1) or down (-1).
    pub resize: i32,
    /// Columns and cells per page this frame, for `↑`/`↓` and Page Up / Page Down.
    pub columns: usize,
    pub page: usize,
    /// The floating date this frame and its opacity – only while the grid scrolls in
    /// capture-time order.
    pub date: Option<(String, f32)>,
    /// Where the floating date was painted (tests).
    #[cfg(test)]
    pub date_rect: Option<Rect>,
    /// The scroll offset this frame (tests).
    #[cfg(test)]
    pub offset: f32,
}

/// The floating date's text: the day (`12.09.2026`), or *no date* for photos without a capture
/// time – they stand last in capture-time order.
pub fn date_label(t: &Texts, taken_ms: Option<i64>) -> String {
    match taken_ms {
        Some(ms) => i18n::format_day(t, ms),
        None => t.grid_no_date.to_owned(),
    }
}

/// The floating date's opacity `rest` seconds after the grid last scrolled: whole for
/// [`DATE_SHOWN`], then fading over [`DATE_FADE`].
pub fn date_alpha(rest: f32) -> f32 {
    1.0 - ((rest - DATE_SHOWN) / DATE_FADE).clamp(0.0, 1.0)
}

/// Where the grid's view was and when it last moved, kept from pass to pass.
#[derive(Debug, Clone, Copy)]
struct ScrollWatch {
    top: f32,
    moved_at: Option<f64>,
    pass: u64,
}

/// When the grid's view last moved (wheel, scroll bar, or a key scrolling the cursor into
/// view), from its top in this pass. The first pass after the grid was not drawn is a fresh
/// start: nothing has scrolled yet.
fn last_scrolled(ui: &Ui, top: f32) -> Option<f64> {
    let (now, pass) = (ui.input(|i| i.time), ui.ctx().cumulative_pass_nr());
    let id = Id::unique("grid-scrolled");
    ui.data_mut(|d| {
        let before = d.get_temp::<ScrollWatch>(id);
        let moved_at = match before {
            Some(w) if w.pass + 1 >= pass => {
                if (w.top - top).abs() > 0.5 {
                    Some(now)
                } else {
                    w.moved_at
                }
            }
            _ => None,
        };
        d.insert_temp(
            id,
            ScrollWatch {
                top,
                moved_at,
                pass,
            },
        );
        moved_at
    })
}

/// What the grid shows this frame.
pub struct Shown<'a> {
    pub paths: &'a [PathBuf],
    pub current: usize,
    /// Capture-time order: a line separates neighbouring series, the current one is
    /// underlined.
    pub grouped: bool,
    /// Index into [`STEPS`].
    pub step: usize,
    /// Scroll the current photo into view – when it moved by the keyboard, not while the user
    /// scrolls with the wheel.
    pub follow: bool,
    /// The bottom of what stands at the top of the grid while something does – the filter
    /// mode's pill (`overlays::filter_mode_rect`), a notice below it (`overlays::notice_rect`):
    /// the floating date goes below instead of under it (`overlays::stack_top`).
    pub stacked_bottom: Option<f32>,
}

/// Draws the grid into `rect`, with `info` for each cell on screen.
pub fn draw(
    ui: &mut Ui,
    rect: Rect,
    shown: &Shown<'_>,
    thumbs: &Thumbs,
    info: impl Fn(usize) -> CellInfo,
    taken_ms: impl Fn(usize) -> Option<i64>,
) -> GridOutput {
    let Shown {
        paths,
        current,
        grouped,
        step,
        follow,
        stacked_bottom,
    } = *shown;
    ui.painter().rect_filled(rect, 0.0, tokens::CANVAS);
    let layout = Layout::new(rect.width(), step, ui.ctx().pixels_per_point());
    let mut out = GridOutput {
        columns: layout.columns,
        page: layout.page_rows(rect.height()) * layout.columns,
        ..GridOutput::default()
    };
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("grid"));
    let mut top = None;
    let wheel = wheel(ui, rect, "grid");
    let mut area = ScrollArea::vertical()
        .id_salt("grid-scroll")
        .auto_shrink(false)
        .scroll_source(ScrollSource {
            mouse_wheel: !wheel.notched,
            ..ScrollSource::default()
        });
    let max = layout.height(paths.len()) - rect.height();
    if let Some(to) = wheel_target(&layout.stops(paths.len()), wheel.top, wheel.rows, max) {
        area = area.vertical_scroll_offset(to);
    }
    area.show_viewport(&mut child, |ui, viewport| {
        wheel_top(ui, "grid", viewport.top());
        ui.set_height(layout.height(paths.len()));
        let origin = ui.max_rect().min.to_vec2();
        // Before the cells: they keep their clicks, a drag falls through to the frame.
        let tracked = marquee::track(ui, "grid", origin, layout.height(paths.len()), |r| {
            layout
                .visible(paths.len(), r.top(), r.bottom())
                .filter(|&i| marquee::touches(layout.cell(i), r))
                .collect()
        });
        out.marquee = tracked.drag;
        out.clear_selection = tracked.clicked;
        let range = layout.visible(paths.len(), viewport.top(), viewport.bottom());
        top = Some((viewport.top(), layout.top_cell(paths.len(), viewport.top())));
        out.visible = range.len();
        let painter = ui.painter().clone();
        let infos: Vec<CellInfo> = range.clone().map(&info).collect();
        // Nearest the current photo first: videos get their frames in the order the cells
        // ask for them.
        let mut order: Vec<usize> = (0..range.len()).collect();
        order.sort_by_key(|&n| (range.start + n).abs_diff(current));
        for n in order {
            let index = range.start + n;
            let (Some(path), Some(cell_info)) = (paths.get(index), infos.get(n)) else {
                continue;
            };
            let cell = layout.cell(index).translate(origin);
            let name = library::file_name_lossy(path);
            let empty = Empty { name: Some(&name) };
            let response = cells::paint(
                ui,
                &painter,
                cell,
                Id::unique(("grid", index)),
                thumbs.get_or_request(path).as_ref(),
                empty,
                cell_info,
            );
            if response.double_clicked() {
                out.opened = Some(index);
            } else if response.clicked() {
                out.clicked = Some(index);
            }
            if cell_info.in_current_series {
                cells::series_line(&painter, cell, cell.bottom() + cells::STARS_ROW - 2.0);
            }
            // Nothing is folded away: a line between two series in the same row.
            if grouped
                && n > 0
                && !index.is_multiple_of(layout.columns)
                && cells::series_boundary(infos[n - 1].series_id, cell_info.series_id)
            {
                painter.vline(
                    cell.left() - GAP / 2.0,
                    cell.y_range().shrink(6.0),
                    Stroke::new(1.0, tokens::MUTED),
                );
            }
        }
        if let Some(frame) = tracked.frame {
            marquee::paint(&painter, frame);
        }
        if follow && current < paths.len() {
            let target = layout.cell(current).translate(origin);
            ui.scroll_to_rect(
                target.expand2(vec2(0.0, cells::STARS_ROW / 2.0 + GAP)),
                None,
            );
        }
    });
    out.resize = zoom_steps(ui, rect);
    #[cfg(test)]
    {
        out.offset = top.map_or(0.0, |(offset, _)| offset);
    }
    if let Some((offset, cell)) = top {
        let moved_at = last_scrolled(ui, offset);
        // Only capture-time order has a date to go by: in any other order the pill stays away.
        if grouped && let (Some(moved_at), Some(cell)) = (moved_at, cell) {
            let rest = (ui.input(|i| i.time) - moved_at) as f32;
            let alpha = date_alpha(rest);
            if alpha > 0.01 {
                let label = date_label(i18n::t(), taken_ms(cell));
                let top = crate::ui::overlays::stack_top(rect, stacked_bottom);
                let _pill = date_pill(ui, rect, top, &label, alpha);
                #[cfg(test)]
                {
                    out.date_rect = Some(_pill);
                }
                out.date = Some((label, alpha));
            }
            // Fade out without waiting for the next input: woken when the fade begins, then
            // animated.
            let wake = if rest < DATE_SHOWN {
                Some(DATE_SHOWN - rest)
            } else if rest < DATE_SHOWN + DATE_FADE {
                Some(1.0 / 60.0)
            } else {
                None
            };
            if let Some(after) = wake {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f32(after.max(0.0)));
            }
        }
    }
    out
}

/// The floating date: a pill at the top centre of the grid, above the scrolled cells. Only
/// painted, never `interact`ed – the cell under it keeps its click. Where it was painted.
fn date_pill(ui: &Ui, rect: Rect, top: f32, label: &str, alpha: f32) -> Rect {
    let mut painter = ui.painter().with_clip_rect(rect);
    painter.set_opacity(alpha);
    let galley = painter.layout_no_wrap(label.to_owned(), theme::strong(text::BODY), tokens::TEXT);
    let size = galley.size() + vec2(28.0, 12.0);
    let pill = Rect::from_min_size(pos2(rect.center().x - size.x / 2.0, top), size);
    theme::paint_raised(
        &painter,
        pill,
        radius::PILL,
        tokens::SURFACE_RAISED,
        tokens::LINE,
    );
    painter.galley(pill.min + vec2(14.0, 6.0), galley, tokens::TEXT);
    pill
}

/// Size steps from Ctrl + mouse wheel over the grid (egui turns it into zoom). Fractions carry
/// over to the next frame.
pub(crate) fn zoom_steps(ui: &Ui, rect: Rect) -> i32 {
    if !ui.rect_contains_pointer(rect) {
        return 0;
    }
    let zoom = ui.input(|i| i.zoom_delta());
    if zoom == 1.0 {
        return 0;
    }
    let id = ui.scope_id().with("grid-zoom");
    ui.data_mut(|d| {
        let carry = d.get_temp_mut_or_default::<f32>(id);
        *carry += zoom.ln();
        let steps = (*carry / ZOOM_PER_STEP).trunc();
        *carry -= steps * ZOOM_PER_STEP;
        steps as i32
    })
}

/// The mouse wheel over the grid or the scene view, kept from pass to pass.
#[derive(Debug, Clone, Copy, Default)]
struct WheelWatch {
    /// Notches not yet a whole row (high-resolution wheels send fractions).
    carry: f32,
    /// The last wheel event over the view came in lines: a notched mouse wheel, not a
    /// touchpad.
    notched: bool,
    /// The view's scroll offset last pass.
    top: f32,
}

/// The mouse wheel this pass (CER-87): one notch moves the view one whole row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Wheel {
    /// Rows to move, down positive.
    pub rows: i32,
    /// The wheel scrolls in notches: the scroll area leaves its own smooth wheel scrolling
    /// alone, so a notch moves exactly one row. A touchpad (points) scrolls smoothly as
    /// before.
    pub notched: bool,
    /// The scroll offset last pass, where the rows are counted from.
    pub top: f32,
}

/// Reads the mouse wheel over `rect`: whole notches become rows, `Ctrl` + wheel stays the
/// size (`zoom_steps`). `salt` keeps the grid's and the scene view's apart.
pub(crate) fn wheel(ui: &Ui, rect: Rect, salt: &str) -> Wheel {
    use eframe::egui::{Event, MouseWheelUnit};
    let over = ui.rect_contains_pointer(rect);
    let lines: Vec<Option<f32>> = if over {
        ui.input(|i| {
            i.raw
                .events
                .iter()
                .filter_map(|e| match e {
                    Event::MouseWheel {
                        unit,
                        delta,
                        modifiers,
                        ..
                    } if !modifiers.command && !modifiers.ctrl => {
                        Some((*unit == MouseWheelUnit::Line).then_some(delta.y))
                    }
                    _ => None,
                })
                .collect()
        })
    } else {
        Vec::new()
    };
    let id = Id::unique(("grid-wheel", salt));
    ui.data_mut(|d| {
        let watch = d.get_temp_mut_or_default::<WheelWatch>(id);
        for line in lines {
            match line {
                Some(y) => {
                    watch.notched = true;
                    watch.carry += y;
                }
                None => {
                    watch.notched = false;
                    watch.carry = 0.0;
                }
            }
        }
        // A notch up (positive) moves the content down: the view goes up a row.
        let rows = watch.carry.trunc();
        watch.carry -= rows;
        Wheel {
            rows: -rows as i32,
            notched: watch.notched,
            top: watch.top,
        }
    })
}

/// Keeps this pass's scroll offset for the next wheel step.
pub(crate) fn wheel_top(ui: &Ui, salt: &str, top: f32) {
    let id = Id::unique(("grid-wheel", salt));
    ui.data_mut(|d| d.get_temp_mut_or_default::<WheelWatch>(id).top = top);
}

/// Where `rows` rows down (negative: up) from the offset `top` lands: `stops` are the
/// offsets that show a row at the top (ascending). From between two rows the first step
/// lands on the next one in its direction. Never past `max`. `None` when nothing moves.
pub(crate) fn wheel_target(stops: &[f32], top: f32, rows: i32, max: f32) -> Option<f32> {
    if rows == 0 || stops.is_empty() {
        return None;
    }
    let at = if rows > 0 {
        stops.partition_point(|&s| s <= top + 0.5) + rows.unsigned_abs() as usize - 1
    } else {
        stops
            .partition_point(|&s| s < top - 0.5)
            .saturating_sub(rows.unsigned_abs() as usize)
    };
    let target = stops[at.min(stops.len() - 1)].min(max.max(0.0));
    ((target - top).abs() > 0.5).then_some(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::Rating;
    use eframe::egui::{Event, Modifiers, PointerButton, RawInput};
    use std::sync::Arc;

    fn plain_cell() -> CellInfo {
        CellInfo {
            current: false,
            rating: Rating::Unrated,
            blurry: None,
            incomplete: false,
            pinned: false,
            label: None,
            series_id: None,
            in_current_series: false,
            duplicate_of: None,
            video: false,
            deleted: false,
            pair: None,
            marked: false,
            selected: false,
            cloud: false,
        }
    }

    /// A click on a cell picks it, a double click opens it; only the rows on screen are drawn.
    #[test]
    fn a_click_picks_a_cell_a_double_click_opens_it() {
        let ctx = crate::theme::test_context();
        let db = Arc::new(crate::db::Db::open_in_memory().unwrap());
        let thumbs = Thumbs::new(ctx.clone(), db);
        let paths: Vec<PathBuf> = (0..60).map(|i| PathBuf::from(format!("{i}.jpg"))).collect();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 600.0));
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>| {
            time += 0.05;
            let mut out = GridOutput::default();
            let shown = Shown {
                paths: &paths,
                current: 0,
                grouped: false,
                step: 1,
                follow: false,
                stacked_bottom: None,
            };
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(rect),
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ui| out = draw(ui, rect, &shown, &thumbs, |_| plain_cell(), |_| None),
            );
            output.textures_delta.clear();
            out
        };
        let layout = Layout::new(rect.width(), 1, 1.0);
        let first = frame(Vec::new());
        assert_eq!(first.columns, layout.columns);
        assert!(
            first.visible > 0 && first.visible < paths.len(),
            "{}",
            first.visible
        );
        let at = layout.cell(5).center();
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(at)]);
        frame(vec![button(true)]);
        assert_eq!(frame(vec![button(false)]).clicked, Some(5));
        frame(vec![button(true)]);
        assert_eq!(frame(vec![button(false)]).opened, Some(5));
    }

    /// A press between the cells and a drag opens a frame: the cells it touches come out,
    /// and no click. A press on a cell and a drag does the same.
    #[test]
    fn a_drag_draws_a_frame_over_the_cells() {
        let ctx = crate::theme::test_context();
        let db = Arc::new(crate::db::Db::open_in_memory().unwrap());
        let thumbs = Thumbs::new(ctx.clone(), db);
        let paths: Vec<PathBuf> = (0..60).map(|i| PathBuf::from(format!("{i}.jpg"))).collect();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 600.0));
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>| {
            time += 0.05;
            let mut out = GridOutput::default();
            let shown = Shown {
                paths: &paths,
                current: 0,
                grouped: false,
                step: 1,
                follow: false,
                stacked_bottom: None,
            };
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(rect),
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ui| out = draw(ui, rect, &shown, &thumbs, |_| plain_cell(), |_| None),
            );
            output.textures_delta.clear();
            out
        };
        let layout = Layout::new(rect.width(), 1, 1.0);
        let columns = layout.columns;
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for from in [
            // Between cells 0 and 1.
            pos2(
                layout.cell(0).right() + GAP / 2.0,
                layout.cell(0).center().y,
            ),
            layout.cell(0).center(),
        ] {
            let to = layout.cell(columns + 2).center();
            frame(vec![Event::PointerMoved(from)]);
            frame(vec![button(from, true)]);
            let mut started = false;
            for step in 1..=4 {
                let at = from + (to - from) * (step as f32 / 4.0);
                let out = frame(vec![Event::PointerMoved(at)]);
                assert_eq!(out.clicked, None);
                started |= out
                    .marquee
                    .as_ref()
                    .is_some_and(|m| m.phase == marquee::Phase::Start);
            }
            assert!(started);
            let out = frame(vec![button(to, false)]);
            let drag = out.marquee.expect("the frame ends");
            assert_eq!(drag.phase, marquee::Phase::End);
            let mut cells = drag.cells;
            cells.sort_unstable();
            let first = usize::from(from.x > layout.cell(0).right());
            let mut expected: Vec<usize> =
                (first..=2).chain(columns + first..=columns + 2).collect();
            expected.sort_unstable();
            assert_eq!(cells, expected, "from {from:?}");
            assert_eq!(out.clicked, None);
            assert!(!out.clear_selection);
            frame(Vec::new());
        }
        // A click between the cells: the selection goes, no cell is picked.
        let gap = pos2(
            layout.cell(0).right() + GAP / 2.0,
            layout.cell(0).center().y,
        );
        frame(vec![Event::PointerMoved(gap)]);
        frame(vec![button(gap, true)]);
        let out = frame(vec![button(gap, false)]);
        assert!(out.clear_selection);
        assert_eq!((out.clicked, out.marquee), (None, None));
    }

    /// Scrolled in capture-time order, the top row's date floats over the grid and fades
    /// ~1.6 s later; opened, or in any other order, nothing floats.
    #[test]
    fn the_top_rows_date_floats_while_the_grid_scrolls() {
        let ctx = crate::theme::test_context();
        let db = Arc::new(crate::db::Db::open_in_memory().unwrap());
        let thumbs = Thumbs::new(ctx.clone(), db);
        let paths: Vec<PathBuf> = (0..80).map(|i| PathBuf::from(format!("{i}.jpg"))).collect();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 600.0));
        // 2026-09-12 00:00 UTC, one day per row of four; the last 20 photos have no time.
        let day = 86_400_000_i64;
        let taken = |i: usize| (i < 60).then(|| 1_789_171_200_000 + (i / 4) as i64 * day);
        let en = crate::i18n::Lang::En.texts();
        let mut time = 0.0;
        let mut frame = |current: usize, grouped: bool, dt: f64| {
            time += dt;
            let mut out = GridOutput::default();
            let shown = Shown {
                paths: &paths,
                current,
                grouped,
                step: 1,
                follow: true,
                stacked_bottom: None,
            };
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(rect),
                    time: Some(time),
                    ..Default::default()
                },
                |ui| out = draw(ui, rect, &shown, &thumbs, |_| plain_cell(), taken),
            );
            output.textures_delta.clear();
            out
        };
        assert_eq!(frame(0, true, 0.05).date, None, "nothing has scrolled yet");
        // The cursor far down: the grid scrolls it into view.
        let mut shown = None;
        for _ in 0..40 {
            if let Some(date) = frame(30, true, 0.05).date {
                shown.get_or_insert(date);
            }
        }
        let (label, alpha) = shown.expect("a date while it scrolls");
        assert_eq!(alpha, 1.0);
        assert!(label.starts_with("2026-09-"), "{label}");
        assert_eq!(frame(30, true, 2.0).date, None, "faded");
        // Down among the photos without a time.
        let mut last = None;
        for _ in 0..40 {
            if let Some((label, _)) = frame(79, true, 0.05).date {
                last = Some(label);
            }
        }
        assert_eq!(last.as_deref(), Some(en.grid_no_date));
        // Name order: the same scrolling floats nothing.
        frame(79, false, 2.0);
        for _ in 0..40 {
            assert_eq!(frame(0, false, 0.05).date, None);
        }
    }

    /// A notice stands where the floating date would (`overlays::notices`, 12 px below the
    /// top, centred): while one shows, the date goes below it instead of under it.
    #[test]
    fn the_floating_date_goes_below_a_notice() {
        let ctx = crate::theme::test_context();
        let db = Arc::new(crate::db::Db::open_in_memory().unwrap());
        let thumbs = Thumbs::new(ctx.clone(), db);
        let paths: Vec<PathBuf> = (0..80).map(|i| PathBuf::from(format!("{i}.jpg"))).collect();
        let rect = Rect::from_min_size(pos2(0.0, 40.0), vec2(1000.0, 600.0));
        let mut time = 0.0;
        let mut pill = |stacked_bottom: Option<f32>| {
            let mut found = None;
            // The cursor far down: the grid scrolls it into view, and the date floats.
            for current in [0, 30] {
                for _ in 0..20 {
                    time += 0.05;
                    let mut out = GridOutput::default();
                    let shown = Shown {
                        paths: &paths,
                        current,
                        grouped: true,
                        step: 1,
                        follow: true,
                        stacked_bottom,
                    };
                    let mut output = ctx.run_ui(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                pos2(0.0, 0.0),
                                vec2(1000.0, 700.0),
                            )),
                            time: Some(time),
                            ..Default::default()
                        },
                        |ui| {
                            out = draw(
                                ui,
                                rect,
                                &shown,
                                &thumbs,
                                |_| plain_cell(),
                                |_| Some(1_789_171_200_000),
                            )
                        },
                    );
                    output.textures_delta.clear();
                    found = found.or(out.date_rect);
                }
            }
            found.expect("the date floats")
        };
        let alone = pill(None);
        use crate::ui::overlays::{self, TOP_GAP, TOP_INSET};
        assert_eq!(alone.top(), rect.top() + TOP_INSET);
        let painter = ctx.layer_painter(eframe::egui::LayerId::background());
        let notice = overlays::notice_rect(
            &painter,
            rect,
            overlays::stack_top(rect, None),
            "A notice of a line",
            1.0,
        );
        assert_eq!(notice.top(), alone.top(), "the same place");
        let below = pill(Some(notice.bottom()));
        assert!(below.top() >= notice.bottom() + TOP_GAP - 0.01);
        assert!(!below.intersects(notice), "{below:?} {notice:?}");
        assert_eq!(below.center().x, alone.center().x, "still centred");
        // The filter mode's pill on top, the notice below it, the date below both.
        let filter = overlays::filter_mode_rect(&painter, rect, "★★★", "←/→ choose");
        assert_eq!(filter.top(), rect.top() + TOP_INSET);
        let notice = overlays::notice_rect(
            &painter,
            rect,
            overlays::stack_top(rect, Some(filter.bottom())),
            "A notice of a line",
            1.0,
        );
        assert!(notice.top() >= filter.bottom() + TOP_GAP - 0.01);
        let lowest = pill(Some(notice.bottom()));
        assert!(!lowest.intersects(notice) && !lowest.intersects(filter));
        assert_eq!(
            overlays::stack_top(rect, Some(rect.top())),
            rect.top() + TOP_INSET
        );
    }

    #[test]
    fn the_top_cell_is_the_first_row_half_on_screen() {
        let layout = Layout::new(1000.0, 1, 1.0);
        assert_eq!(layout.columns, 4);
        let row = layout.pitch.y;
        assert_eq!(layout.top_cell(100, 0.0), Some(0));
        // Less than half of the first row's picture scrolled away: still the first row.
        assert_eq!(layout.top_cell(100, MARGIN + layout.side / 2.0), Some(0));
        assert_eq!(
            layout.top_cell(100, MARGIN + layout.side / 2.0 + 1.0),
            Some(4)
        );
        assert_eq!(layout.top_cell(100, MARGIN + 10.0 * row), Some(40));
        assert_eq!(
            layout.top_cell(10, 10_000.0),
            Some(8),
            "never past the last row"
        );
        assert_eq!(layout.top_cell(0, 0.0), None);
    }

    #[test]
    fn the_date_is_the_day_or_no_date_and_fades_like_the_arrows() {
        let (de, en) = (crate::i18n::Lang::De.texts(), crate::i18n::Lang::En.texts());
        // 2026-09-12 23:59 UTC: the day alone.
        assert_eq!(date_label(de, Some(1_789_257_540_000)), "12.09.2026");
        assert_eq!(date_label(en, Some(1_789_257_540_000)), "2026-09-12");
        assert_eq!(date_label(de, None), "ohne Datum");
        assert_eq!(date_alpha(0.0), 1.0);
        assert_eq!(date_alpha(DATE_SHOWN), 1.0);
        assert!((date_alpha(DATE_SHOWN + DATE_FADE / 2.0) - 0.5).abs() < 1e-5);
        assert!(date_alpha(DATE_SHOWN + DATE_FADE) < 1e-5);
        assert_eq!(date_alpha(10.0), 0.0);
    }

    #[test]
    fn columns_fill_the_width_and_are_centred() {
        let layout = Layout::new(1000.0, 1, 1.0);
        // 192 px cells plus 12 px gaps in 1000 − 32 px: four columns.
        assert_eq!(layout.columns, 4);
        let used = 4.0 * layout.pitch.x - GAP;
        assert!((layout.left - (1000.0 - used) / 2.0).abs() < 1e-3);
        assert_eq!(layout.cell(5).min.y, MARGIN + layout.pitch.y, "second row");
        assert_eq!(layout.cell(5).min.x, layout.cell(1).min.x, "same column");
        // A narrow window still has one column.
        assert_eq!(Layout::new(100.0, 2, 1.0).columns, 1);
    }

    #[test]
    fn cells_are_physical_pixels() {
        assert_eq!(Layout::new(2000.0, 2, 1.0).side, 256.0);
        assert_eq!(
            Layout::new(2000.0, 2, 2.0).side,
            128.0,
            "no bigger than the thumbnails"
        );
        assert_eq!(Layout::new(2000.0, 9, 1.0).side, 256.0, "steps are clamped");
    }

    #[test]
    fn only_rows_on_screen_are_drawn() {
        let layout = Layout::new(1000.0, 1, 1.0);
        let row = layout.pitch.y;
        assert_eq!(layout.visible(100, 0.0, row), 0..4);
        let middle = layout.visible(100, MARGIN + 10.0 * row + 1.0, MARGIN + 12.0 * row);
        assert_eq!(middle, 40..48);
        assert_eq!(
            layout.visible(10, 0.0, 10_000.0),
            0..10,
            "never past the end"
        );
        assert_eq!(layout.page_rows(3.5 * row), 3);
    }

    #[test]
    fn a_wheel_step_lands_on_a_row() {
        let stops = [0.0, 100.0, 200.0, 300.0];
        assert_eq!(wheel_target(&stops, 0.0, 1, 1e9), Some(100.0));
        assert_eq!(wheel_target(&stops, 0.0, 3, 1e9), Some(300.0));
        assert_eq!(wheel_target(&stops, 200.0, -1, 1e9), Some(100.0));
        assert_eq!(
            wheel_target(&stops, 200.0, -5, 1e9),
            Some(0.0),
            "not above the top"
        );
        assert_eq!(
            wheel_target(&stops, 300.0, 2, 1e9),
            None,
            "the last row stays"
        );
        // Between two rows (the scroll bar left it there): the next row in its direction.
        assert_eq!(wheel_target(&stops, 150.0, 1, 1e9), Some(200.0));
        assert_eq!(wheel_target(&stops, 150.0, -1, 1e9), Some(100.0));
        // Never past the end of the content.
        assert_eq!(wheel_target(&stops, 200.0, 1, 250.0), Some(250.0));
        assert_eq!(wheel_target(&stops, 250.0, 1, 250.0), None);
        assert_eq!(wheel_target(&stops, 250.0, -1, 250.0), Some(200.0));
        assert_eq!(wheel_target(&stops, 0.0, 0, 1e9), None);
        assert_eq!(wheel_target(&[], 0.0, 1, 1e9), None);
    }

    /// One notch of the mouse wheel moves the grid exactly one row; a touchpad (points)
    /// still scrolls smoothly; `Ctrl` + wheel moves nothing (it sizes the cells).
    #[test]
    fn a_wheel_notch_moves_one_row() {
        use eframe::egui::{MouseWheelSource, MouseWheelUnit, TouchPhase};
        let ctx = crate::theme::test_context();
        let db = Arc::new(crate::db::Db::open_in_memory().unwrap());
        let thumbs = Thumbs::new(ctx.clone(), db);
        let paths: Vec<PathBuf> = (0..200)
            .map(|i| PathBuf::from(format!("{i}.jpg")))
            .collect();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 600.0));
        let pitch = Layout::new(rect.width(), 1, 1.0).pitch.y;
        let at = rect.center();
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>| {
            time += 0.05;
            let mut out = GridOutput::default();
            let shown = Shown {
                paths: &paths,
                current: 0,
                grouped: false,
                step: 1,
                follow: false,
                stacked_bottom: None,
            };
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(rect),
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ui| out = draw(ui, rect, &shown, &thumbs, |_| plain_cell(), |_| None),
            );
            output.textures_delta.clear();
            out.offset
        };
        let notch = |unit, y: f32, modifiers| Event::MouseWheel {
            unit,
            delta: vec2(0.0, y),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers,
        };
        frame(vec![Event::PointerMoved(at)]);
        frame(Vec::new());
        let settled =
            |frame: &mut dyn FnMut(Vec<Event>) -> f32| (0..20).fold(0.0, |_, _| frame(Vec::new()));
        // Down one notch: one row, also after the smoothing frames.
        frame(vec![notch(MouseWheelUnit::Line, -1.0, Modifiers::NONE)]);
        assert_eq!(settled(&mut frame), pitch);
        // Three notches at once: three rows.
        frame(vec![notch(MouseWheelUnit::Line, -3.0, Modifiers::NONE)]);
        assert_eq!(settled(&mut frame), 4.0 * pitch);
        // Half notches come together.
        frame(vec![notch(MouseWheelUnit::Line, 0.5, Modifiers::NONE)]);
        assert_eq!(settled(&mut frame), 4.0 * pitch);
        frame(vec![notch(MouseWheelUnit::Line, 0.5, Modifiers::NONE)]);
        assert_eq!(settled(&mut frame), 3.0 * pitch);
        // Ctrl + wheel sizes the cells and scrolls nothing.
        frame(vec![notch(MouseWheelUnit::Line, -1.0, Modifiers::CTRL)]);
        assert_eq!(settled(&mut frame), 3.0 * pitch);
        // A touchpad scrolls by its points, not by rows.
        frame(vec![notch(MouseWheelUnit::Point, -30.0, Modifiers::NONE)]);
        let smooth = settled(&mut frame);
        assert!(
            (smooth - (3.0 * pitch + 30.0)).abs() < 1.0,
            "{smooth} vs {}",
            3.0 * pitch + 30.0
        );
        // The next notch lands on a row again.
        frame(vec![notch(MouseWheelUnit::Line, -1.0, Modifiers::NONE)]);
        assert_eq!(settled(&mut frame), 4.0 * pitch);
    }

    #[test]
    fn up_and_down_keep_the_column() {
        let columns = Layout::new(1000.0, 1, 1.0).columns;
        assert_eq!(columns, 4);
        assert_eq!(row_step(columns, 1, 10, true), 5);
        assert_eq!(row_step(columns, 5, 10, false), 1);
        assert_eq!(row_step(columns, 1, 10, false), 1, "the first row stays");
        // 10 photos in rows of 4: from 7 (second row, last column) the last photo is 9.
        assert_eq!(row_step(columns, 7, 10, true), 9);
        assert_eq!(row_step(columns, 9, 10, true), 9, "the last row stays");
    }
}
