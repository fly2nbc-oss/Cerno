//! The info bar at the bottom: name and facts, stars and scores, exposure and camera, then
//! one block of buttons – what the photo area shows, which bars show, help.

use std::ops::Range;
use std::sync::Arc;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Align2, Color32, CursorIcon, FontId, Galley, Painter, Pos2, Rect, Sense, Stroke, StrokeKind,
    Ui, Vec2, pos2, vec2,
};

use crate::analysis::{aesthetic, sharpness};
use crate::i18n;
use crate::loader::LoadedImage;
use crate::metadata::{Label, Rating};
use crate::theme::{self, radius, text, tokens};
use crate::ui::icons::{self, Panel};
use crate::ui::stars;

pub const INFO_HEIGHT: f32 = 60.0;
const STAR_SIZE: f32 = 16.0;
const STAR_GAP: f32 = 6.0;
/// Click area of the info bar buttons (design system: at least 32 px).
const BUTTON: f32 = 32.0;
/// The panel buttons beside help are smaller: they are switched less often.
const PANEL_BUTTON: f32 = 26.0;
/// One part of the view switcher (photo, grid, scenes, faces): as wide as a button, it is used at
/// every pass.
const SEGMENT: f32 = 32.0;
const SEGMENT_HEIGHT: f32 = 30.0;
/// Room around and between the switcher's parts.
const SEGMENT_PAD: f32 = 2.0;
/// Between the groups – views, bars, help – with a thin line in the middle.
const GROUP_GAP: f32 = 19.0;
/// The incomplete-file note ends this far left of the stars – past the colour dot – and its
/// torn-page icon takes this much room before the text.
const NOTE_OFFSET: f32 = 28.0;
const NOTE_ICON: f32 = 16.0;
/// The colour dot left of the stars takes this much room.
const DOT_REACH: f32 = 20.0;
/// A squeezed bar keeps at least this much of the name beside the incomplete-file note.
const NAME_MIN: f32 = 64.0;
/// The reject mark right of the stars: its gap, then its text this far right of its start.
const REJECT_OFFSET: f32 = 14.0;
const REJECT_TEXT: f32 = 16.0;

pub struct InfoBar<'a> {
    pub name: &'a str,
    /// 1-based position and count.
    pub position: (usize, usize),
    pub image: Option<&'a LoadedImage>,
    pub rating: Rating,
    pub label: Option<Label>,
    /// 1-based position in the series and its length.
    pub series: Option<(u32, u32)>,
    /// Display name of the earlier photo with the same pixels.
    pub duplicate_of: Option<String>,
    pub auto_advance: bool,
    /// Some analysis result is known for this photo.
    pub analysed: bool,
    /// The aesthetics score (`aesthetic::combined`), 1..10.
    pub aesthetics: Option<f32>,
    /// Personal taste model, 0..=5: light stars while the photo has no rating of its own.
    pub personal: Option<f32>,
    /// (the whole frame on the fixed scale, the focus missed the eyes – `view::Sharpness`).
    pub sharpness: Option<(f32, bool)>,
    /// Probably out of focus (`view::Sharpness::is_blurry`).
    pub blurry: bool,
    /// A JPEG that ends inside its image data: a warning beside the stars.
    pub incomplete: bool,
    pub saving: bool,
    /// Viewer zoom in percent while zoomed in.
    pub zoom: Option<f32>,
    /// Which check overlay is on, while one is.
    pub overlay: Option<&'a str>,
    /// How alike the photo is to the one "similar photos" is about (0..=1), while that filter
    /// is on.
    pub similarity: Option<f32>,
    /// A deleted photo (in `.originals`), shown through the 🗑 box.
    pub deleted: bool,
    /// A RAW file: what shows is the JPEG preview inside it, and 100 % is that preview's size.
    pub raw_preview: bool,
    /// A RAW file whose preview is too small to judge sharpness (`raw::small_preview`): its
    /// long side in pixels. The zoom then shows in the warning colour and says so on hover
    /// (ticket CER-62).
    pub small_preview: Option<u32>,
    /// The camera's clock was set right by this much (*Camera time …*): the date shows moved.
    pub time_offset: Option<i64>,
    /// A RAW + JPG pair: `RAW+JPG`, and the RAW's marks where they differ.
    pub pair: Option<String>,
    /// Marked in Cerno alone (`V`): the facts line says so, with the pin.
    pub marked: bool,
    /// A filter hides photos while the filter bar is hidden: how many photos there are. The
    /// position then says so (ticket CER-55, U8).
    pub filtered: Option<usize>,
    /// `Shift+F` has set the filter aside: a muted mark says so – whether the filter bar shows
    /// or not, it shows nothing ticked meanwhile – and a click brings the filter back (ticket
    /// CER-60).
    pub filter_aside: bool,
    /// Files whose marks could not be written (ticket CER-57): the facts line says so, in the
    /// warning colour, and a click opens their card.
    pub unsaved: usize,
    /// Photos selected (CER-89): selected and shown, and selected but hidden by a filter. The
    /// facts line says so in the accent; a click lets every photo go.
    pub selected: (usize, usize),
    /// Which bars show: their buttons at the right end are lit.
    pub panels: Panels,
    /// What the photo area shows: the view switcher.
    pub views: Views,
}

/// What the photo area shows – the photo, the grid, the scenes or the faces of the photo – for
/// the view switcher (the user's choice of option A on 2026-10-10; the scenes since CER-6).
#[derive(Debug, Clone, Copy, Default)]
pub struct Views {
    pub grid: bool,
    /// The grid shows the scene view (`F7`).
    pub scenes: bool,
    pub faces_open: bool,
    pub faces: FaceButton,
}

/// What the faces part of the switcher can say about the current photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FaceButton {
    /// Not analysed yet.
    #[default]
    Unknown,
    Video,
    /// No face found.
    None,
    /// Faces, but all too small to judge: the faces grid would show none.
    OnlySmall,
    /// Faces the grid shows – how many, once counted.
    Found(Option<usize>),
}

/// One part of the view switcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Photo,
    Grid,
    Scenes,
    Faces,
}

/// The bars that can be switched on and off.
#[derive(Debug, Clone, Copy, Default)]
pub struct Panels {
    pub side_bar: bool,
    pub toolbar: bool,
    pub details: bool,
    pub filmstrip: bool,
}

#[derive(Default)]
pub struct InfoBarOutput {
    /// The star the user clicked (`Some(None)` clears the rating).
    pub rating: Option<Rating>,
    pub help: bool,
    /// A panel button: the menu bar, the filter bar, the details panel or the filmstrip on or
    /// off.
    pub panel: Option<Panel>,
    /// A part of the view switcher that isn't the current view.
    pub view: Option<View>,
    /// The filtered position was clicked: show the filter bar.
    pub show_filters: bool,
    /// The mark of the filter set aside was clicked: bring it back.
    pub restore_filter: bool,
    /// The marks not saved were clicked: show which and why.
    pub show_unsaved: bool,
    /// The selection's count was clicked: let every photo go.
    pub clear_selection: bool,
}

/// Two rows: name / position · date · size (left), stars / scores (centre), exposure / camera
/// and lens (right), then the buttons at the far right.
pub fn info_bar(ui: &Ui, rect: Rect, bar: &InfoBar<'_>) -> InfoBarOutput {
    let t = i18n::t();
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, tokens::SURFACE);
    painter.hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, tokens::LINE),
    );
    let mut out = InfoBarOutput::default();
    let (row1, row2) = (rect.top() + 19.0, rect.top() + 42.0);

    let buttons_left = buttons(ui, rect, bar.panels, bar.views, &mut out);
    // Nothing of the centre reaches under the buttons: no click on one of them is a star
    // (CER-92).
    let reach = buttons_left - 8.0;

    // Centre: scores as value (+ bar) below the stars; its width decides the side columns.
    let meters = if bar.analysed {
        meters(bar)
    } else {
        vec![analysing_meter()]
    };
    let laid = layout_meters(painter, &meters);
    // The centre is as wide as it can get in this language, so the side columns stay put
    // while browsing (the blurry note, "Eyes" instead of "Sharpness", "Analysing…").
    let widest = widest_centre(painter);
    let stars_width = 5.0 * STAR_SIZE + 4.0 * STAR_GAP;
    // Left of the stars (and the colour dot) the note of an incomplete file has its room
    // always, for the same reason.
    let note = painter.layout_no_wrap(
        t.incomplete_fact.to_owned(),
        FontId::proportional(text::SMALL),
        tokens::STATUS_WARN,
    );
    let note_reach = NOTE_OFFSET + NOTE_ICON + note.size().x;
    let centre_half = (laid.width.max(widest) / 2.0).max(stars_width / 2.0 + note_reach) + 8.0;

    // Left, second row first: the parts never left out – the filtered position, the marks not
    // saved, the selection – and the position.
    let x = rect.left() + 12.0;
    let font = FontId::proportional(text::SMALL);
    let leading = painter.with_clip_rect(Rect::from_min_max(rect.min, pos2(reach, rect.max.y)));
    // Size and load time live in the details panel. What doesn't fit is left out whole, the
    // capture date first.
    let separator = "   ·   ";
    let mut facts = Vec::new();
    // The parts at the start that are never left out: the filtered position and the marks not
    // saved – each opens something on a click.
    let separator_width = painter
        .layout_no_wrap(separator.to_owned(), font.clone(), tokens::MUTED)
        .size()
        .x;
    let mut cursor = x;
    let mut leads = 0;
    match bar.filtered {
        // A filter hides photos while the filter bar is hidden – the boxes are saved, so it may
        // be yesterday's: the position says so in the accent, and a click shows the bar.
        Some(total) => {
            let (position, shown) = bar.position;
            let tooltip = (t.filtered_hint)(&i18n::with_shift("F"));
            let lead = Lead {
                label: format!(
                    "{}  {}",
                    theme::icon::FILTER,
                    (t.filtered_position)(position, shown, total)
                ),
                colour: tokens::ACCENT,
                hover: Some(tokens::ACCENT_STRONG),
                id: "filtered",
                tooltip: &tooltip,
            };
            let (clicked, right) = lead.show(ui, &leading, pos2(cursor, row2), &font);
            out.show_filters = clicked;
            cursor = right;
            leads += 1;
        }
        None => {
            // The filter set aside waits: muted – it hides nothing now –, a click brings it
            // back (CER-60).
            if bar.filter_aside {
                let key = i18n::with_shift("F");
                let tooltip = (t.filter_aside_hint)(&key);
                let lead = Lead {
                    label: format!("{}  {}", theme::icon::FILTER, (t.filter_aside_mark)(&key)),
                    colour: tokens::MUTED,
                    hover: Some(tokens::TEXT),
                    id: "filter-aside",
                    tooltip: &tooltip,
                };
                let (clicked, right) = lead.show(ui, &leading, pos2(cursor, row2), &font);
                out.restore_filter = clicked;
                cursor = right;
                leads += 1;
            }
            let position = format!("{} / {}", bar.position.0, bar.position.1);
            if bar.unsaved > 0 {
                // The position stays before the marks not saved, never left out.
                if leads > 0 {
                    cursor += separator_width;
                    leading.text(
                        pos2(cursor - separator_width, row2),
                        Align2::LEFT_CENTER,
                        separator,
                        font.clone(),
                        tokens::MUTED,
                    );
                }
                let line = leading.text(
                    pos2(cursor, row2),
                    Align2::LEFT_CENTER,
                    position,
                    font.clone(),
                    tokens::MUTED,
                );
                cursor = line.right();
                leads += 1;
            } else {
                facts.push(position);
            }
        }
    }
    // Marks that could not be written: a status, so the warning colour – not the accent.
    if bar.unsaved > 0 {
        if leads > 0 {
            leading.text(
                pos2(cursor, row2),
                Align2::LEFT_CENTER,
                separator,
                font.clone(),
                tokens::MUTED,
            );
            cursor += separator_width;
        }
        let lead = Lead {
            label: format!(
                "{}  {}",
                theme::icon::TRIANGLE_ALERT,
                (t.unsaved_fact)(bar.unsaved)
            ),
            colour: tokens::STATUS_WARN,
            hover: None,
            id: "unsaved",
            tooltip: t.unsaved_tooltip,
        };
        let (clicked, right) = lead.show(ui, &leading, pos2(cursor, row2), &font);
        out.show_unsaved = clicked;
        cursor = right;
        leads += 1;
    }
    // The selection (CER-89): the accent, like what is chosen; a click lets it go.
    if bar.selected.0 + bar.selected.1 > 0 {
        if leads > 0 {
            leading.text(
                pos2(cursor, row2),
                Align2::LEFT_CENTER,
                separator,
                font.clone(),
                tokens::MUTED,
            );
            cursor += separator_width;
        }
        let lead = Lead {
            label: format!(
                "{}  {}",
                theme::icon::CHECK,
                (t.selected_count)(bar.selected.0, bar.selected.1)
            ),
            colour: tokens::ACCENT,
            hover: Some(tokens::ACCENT_STRONG),
            id: "selected",
            tooltip: t.selection_clear_tooltip,
        };
        let (clicked, right) = lead.show(ui, &leading, pos2(cursor, row2), &font);
        out.clear_selection = clicked;
        cursor = right;
        leads += 1;
    }
    let facts_left = cursor;
    // What the left column keeps in any window: the parts above, else the position – as wide
    // as the folder's count makes it, so it stays put while browsing.
    let keep = if leads > 0 {
        facts_left
    } else {
        let width = |text: String| {
            painter
                .layout_no_wrap(text, font.clone(), tokens::MUTED)
                .size()
                .x
        };
        let (position, count) = bar.position;
        facts_left + width(format!("{count} / {count}")).max(width(format!("{position} / {count}")))
    };
    // A window too narrow for the centre in the middle (CER-92): the stars stand left of the
    // buttons with room for the reject mark, the scores take what the kept parts leave – whole
    // ones, in their order – and each row of the left column ends where its own neighbour
    // begins: the name at the stars, the second row at the scores.
    let middle = rect.center().x;
    let squeezed = middle - centre_half - 12.0 < keep || middle + centre_half > reach;
    let reject = painter.layout_no_wrap(t.rejected.to_owned(), font.clone(), tokens::MUTED);
    let reject_reach = REJECT_OFFSET + REJECT_TEXT + reject.size().x;
    let centre = if squeezed {
        middle.min(reach - stars_width / 2.0 - reject_reach)
    } else {
        middle
    };
    let stars_left = centre - stars_width / 2.0;
    let (shown, scores) = if squeezed {
        let room = (keep + 12.0)..reach;
        let shown = fitting_meters(painter, &meters, room.end - room.start);
        let width = stable_width(painter, &meters[..shown]);
        let start = (centre - width / 2.0).min(room.end - width).max(room.start);
        (shown, (start, start + width))
    } else {
        (meters.len(), (centre - centre_half, centre + centre_half))
    };
    let room = Rect::from_min_max(pos2(scores.0, rect.min.y), pos2(reach, rect.max.y));
    let laid = layout_meters(painter, &meters[..shown]);
    let middle_of_scores = (scores.0 + scores.1) / 2.0;
    let painted = paint_meters(&painter.with_clip_rect(room), middle_of_scores, row2, laid);
    for (area, tooltip) in painted {
        let area = area.intersect(room);
        if let Some(tooltip) = tooltip
            && area.is_positive()
        {
            ui.interact(area, ui.scope_id().with(("meter", tooltip)), Sense::hover())
                .on_hover_text(tooltip);
        }
    }
    // Where the note of an incomplete file would leave the name less than `NAME_MIN`, only its
    // icon shows; its tooltip still says it.
    let note_text = !squeezed || stars_left - note_reach - 12.0 - x >= NAME_MIN;
    let (name_end, facts_end) = if squeezed {
        let beside = match (bar.incomplete, note_text) {
            (true, true) => note_reach,
            (true, false) => NOTE_OFFSET + NOTE_ICON,
            (false, _) => DOT_REACH,
        };
        let first = if shown > 0 { scores.0 } else { reach + 12.0 };
        (
            stars_left - beside - 12.0,
            (first.min(stars_left - note_reach) - 12.0).max(keep),
        )
    } else {
        (centre - centre_half - 12.0, centre - centre_half - 12.0)
    };
    painter
        .with_clip_rect(Rect::from_min_max(rect.min, pos2(name_end, rect.max.y)))
        .text(
            pos2(x, row1),
            Align2::LEFT_CENTER,
            bar.name,
            FontId::proportional(text::BODY),
            tokens::TEXT,
        );
    let left = painter.with_clip_rect(Rect::from_min_max(rect.min, pos2(facts_end, rect.max.y)));
    if bar.deleted {
        facts.push(t.deleted_mark.to_owned());
    }
    if bar.raw_preview {
        facts.push(t.raw_preview_fact.to_owned());
    }
    if let Some(pair) = &bar.pair {
        facts.push(pair.clone());
    }
    if bar.marked {
        facts.push(format!("{}  {}", theme::icon::PIN, t.pin_fact));
    }
    if bar.auto_advance {
        facts.push(t.auto_advance_on.to_owned());
    }
    // The zoom of a preview too small to judge sharpness: in the warning colour, with a tooltip.
    let mut warn = None;
    if let Some(zoom) = bar.zoom {
        if bar.raw_preview
            && let Some(px) = bar.small_preview
        {
            warn = Some((facts.len(), (t.small_preview_tooltip)(px)));
        }
        facts.push(if bar.raw_preview {
            (t.zoom_preview)(zoom)
        } else {
            (t.zoom)(zoom)
        });
    }
    if let Some(overlay) = bar.overlay {
        facts.push(overlay.to_owned());
    }
    if let Some(similarity) = bar.similarity {
        facts.push((t.similar_fact)(similarity * 100.0));
    }
    if let Some((index, len)) = bar.series {
        facts.push((t.series_position)(index, len));
    }
    if let Some(name) = &bar.duplicate_of {
        facts.push((t.duplicate_of)(name));
    }
    // A camera set right shows the moved time and the offset; the tooltip has the file's.
    let mut date_tooltip = None;
    if let Some(image) = bar.image
        && let Some(taken) = image.camera.taken.as_ref()
    {
        match (bar.time_offset, image.camera.taken_ms) {
            (Some(offset), Some(ms)) => {
                let shift = crate::camera_time::format_offset(offset);
                let moved = crate::metadata::format_millis(ms + offset);
                facts.push(format!("{} ({shift})", i18n::date(&moved)));
                date_tooltip = Some((t.camera_time_tooltip)(&i18n::date(taken), &shift));
            }
            _ => facts.push(i18n::date(taken)),
        }
    }
    let marked = leads > 0;
    let lead = if marked { separator_width } else { 0.0 };
    let room = (facts_end - facts_left - lead).max(0.0);
    let kept = &facts[fitting(painter, &facts, separator, &font, room, Drop::Back)];
    let warn = warn.filter(|(index, _)| *index < kept.len());
    let (job, warned) = facts_job(
        kept,
        separator,
        marked,
        warn.as_ref().map(|(index, _)| *index),
        &font,
    );
    let galley = painter.layout_job(job);
    let line = Rect::from_min_size(
        pos2(facts_left, row2 - galley.size().y / 2.0),
        galley.size(),
    );
    left.galley(line.min, galley, tokens::MUTED);
    // Where the warned part lies: the width of the text before it, then its own.
    let warned = warned.map(|(before, part)| {
        let width = |text: String| {
            painter
                .layout_no_wrap(text, font.clone(), tokens::MUTED)
                .size()
                .x
        };
        let x = line.left() + width(before);
        Rect::from_x_y_ranges(x..=x + width(part), line.y_range())
    });
    let mut on_warning = false;
    if let (Some((_, tooltip)), Some(area)) = (warn, warned) {
        on_warning = ui
            .interact(area, ui.scope_id().with("small-preview"), Sense::hover())
            .on_hover_text(i18n::keep_together(&tooltip))
            .hovered();
    }
    if let Some(tooltip) = date_tooltip
        && !on_warning
    {
        ui.interact(line, ui.scope_id().with("facts-line"), Sense::hover())
            .on_hover_text(tooltip);
    }

    // Right, up to the buttons. Parts that don't fit are left out whole – all of them where
    // the centre is squeezed.
    let right_left = if squeezed {
        reach + 12.0
    } else {
        centre + centre_half + 12.0
    };
    let x = buttons_left - 12.0;
    let room = (x - right_left).max(0.0);
    let right = painter.with_clip_rect(Rect::from_min_max(
        pos2(right_left, rect.min.y),
        pos2(buttons_left - 10.0, rect.max.y),
    ));
    if let Some(image) = bar.image {
        let mut exposure: Vec<String> = image
            .camera
            .exposure_line()
            .split("  ·  ")
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect();
        if let Some(ratio) = image.camera.digital_zoom {
            exposure.push((t.digital_zoom)(ratio));
        }
        // Aperture, shutter speed and ISO matter most; the focal length goes first.
        let font = FontId::proportional(text::BODY);
        let text = fit_parts(painter, exposure, "  ·  ", &font, room, Drop::Front);
        right.text(
            pos2(x, row1),
            Align2::RIGHT_CENTER,
            text,
            font,
            tokens::TEXT,
        );
    }
    let mut gear = Vec::new();
    if bar.saving {
        gear.push(t.saving.to_owned());
    }
    if let Some(image) = bar.image {
        let line = image.camera.gear_line();
        gear.extend(
            line.split("  ·  ")
                .filter(|p| !p.is_empty())
                .map(str::to_owned),
        );
    }
    // The camera matters more than the lens.
    let font = FontId::proportional(text::SMALL);
    let text = fit_parts(painter, gear, "   ·   ", &font, room, Drop::Back);
    right.text(
        pos2(x, row2),
        Align2::RIGHT_CENTER,
        text,
        font,
        tokens::MUTED,
    );
    if let Some(label) = bar.label {
        let dot = Rect::from_center_size(pos2(stars_left - 14.0, row1), Vec2::splat(12.0));
        painter.circle_filled(dot.center(), 5.0, crate::theme::label_color(label));
        ui.interact(dot, ui.scope_id().with("label-dot"), Sense::hover())
            .on_hover_text(i18n::label_name(label));
    }
    if bar.incomplete {
        let right = stars_left - NOTE_OFFSET;
        let text_left = if note_text {
            right - note.size().x
        } else {
            right
        };
        let icon = pos2(text_left - NOTE_ICON / 2.0 - 1.0, row1);
        icons::torn_file(painter, icon, tokens::STATUS_WARN);
        if note_text {
            painter.galley(
                pos2(text_left, row1 - note.size().y / 2.0),
                note,
                tokens::STATUS_WARN,
            );
        }
        let area = Rect::from_min_max(
            pos2(icon.x - NOTE_ICON / 2.0, row1 - 9.0),
            pos2(right, row1 + 9.0),
        );
        ui.interact(area, ui.scope_id().with("incomplete"), Sense::hover())
            .on_hover_text(t.incomplete_tooltip);
    }
    let hint = hint_stars(bar.rating, bar.personal);
    for n in 1..=5u8 {
        let x = stars_left + f32::from(n - 1) * (STAR_SIZE + STAR_GAP);
        let star = Rect::from_min_size(pos2(x, row1 - STAR_SIZE / 2.0), Vec2::splat(STAR_SIZE));
        let response = ui
            .interact(
                star.expand(STAR_GAP / 2.0),
                ui.scope_id().with(("star", n)),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        let filled = bar.rating.stars().is_some_and(|r| n <= r);
        let outline = if filled || response.hovered() {
            tokens::ACCENT
        } else {
            tokens::MUTED
        };
        if filled {
            stars::paint_star(painter, star.center(), STAR_SIZE / 2.0, true, outline);
        } else if n <= hint {
            // For you: a light fill, recognisably not the user's own stars.
            stars::paint_hint_star(painter, star.center(), STAR_SIZE / 2.0, HINT_FILL, outline);
        } else {
            stars::paint_star(painter, star.center(), STAR_SIZE / 2.0, false, outline);
        }
        if response.clicked() {
            // Clicking the current rating again clears it.
            out.rating = Some(if bar.rating == Rating::Stars(n) {
                Rating::Unrated
            } else {
                Rating::Stars(n)
            });
        }
        let tooltip = match bar.personal {
            Some(personal) if hint > 0 => {
                format!("{}\n{}", (t.star_tooltip)(n), (t.personal_hint)(personal))
            }
            _ => (t.star_tooltip)(n),
        };
        response.on_hover_text(tooltip);
    }
    if bar.rating == Rating::Rejected {
        let x = stars_left + stars_width + REJECT_OFFSET;
        icons::reject_mark(painter, pos2(x + 5.0, row1), 9.0, tokens::STATUS_ERROR);
        painter.text(
            pos2(x + REJECT_TEXT, row1),
            Align2::LEFT_CENTER,
            t.rejected,
            FontId::proportional(text::SMALL),
            tokens::STATUS_ERROR,
        );
    }
    out
}

/// A part at the start of the facts line that is never left out and answers a click.
struct Lead<'a> {
    label: String,
    colour: Color32,
    /// Its colour under the pointer; `None`: a neutral background instead.
    hover: Option<Color32>,
    id: &'a str,
    tooltip: &'a str,
}

impl Lead<'_> {
    /// Draws it with its left edge at `at`; whether it was clicked, and where it ends.
    fn show(self, ui: &Ui, painter: &Painter, at: Pos2, font: &FontId) -> (bool, f32) {
        let galley = painter.layout_no_wrap(self.label, font.clone(), self.colour);
        let area = Rect::from_min_size(pos2(at.x, at.y - galley.size().y / 2.0), galley.size());
        // Only where it shows: in a narrow bar it never takes a click meant for a button.
        let response = ui
            .interact(
                area.expand(2.0).intersect(painter.clip_rect()),
                ui.scope_id().with(self.id),
                Sense::CLICK,
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(self.tooltip);
        let colour = match self.hover {
            Some(hover) if response.hovered() => hover,
            Some(_) => self.colour,
            None => {
                let back = area.expand2(vec2(4.0, 2.0));
                icons::button_background(painter, back, response.hovered(), false);
                self.colour
            }
        };
        painter.galley_with_override_text_color(area.min, galley, colour);
        (response.clicked(), area.right())
    }
}

/// Which end of a line loses parts first when it is too wide.
#[derive(Clone, Copy)]
enum Drop {
    Front,
    Back,
}

/// Joins `parts`, leaving out whole parts from one end until the line fits into `width` (the
/// last part always stays; the painter's clip handles the rest).
fn fit_parts(
    painter: &Painter,
    parts: Vec<String>,
    separator: &str,
    font: &FontId,
    width: f32,
    drop: Drop,
) -> String {
    parts[fitting(painter, &parts, separator, font, width, drop)].join(separator)
}

/// Which of `parts` `fit_parts` keeps.
fn fitting(
    painter: &Painter,
    parts: &[String],
    separator: &str,
    font: &FontId,
    width: f32,
    drop: Drop,
) -> Range<usize> {
    let mut kept = 0..parts.len();
    loop {
        let text = parts[kept.clone()].join(separator);
        let fits = painter
            .layout_no_wrap(text, font.clone(), tokens::TEXT)
            .size()
            .x
            <= width;
        if fits || kept.len() <= 1 {
            return kept;
        }
        match drop {
            Drop::Front => kept.start += 1,
            Drop::Back => kept.end -= 1,
        }
    }
}

/// The facts line as one text, muted, the part at `warn` in the warning colour; with
/// `lead`, a separator before it (after the filtered position). Also returns the text before
/// the warned part and that part, to place its tooltip.
fn facts_job(
    parts: &[String],
    separator: &str,
    lead: bool,
    warn: Option<usize>,
    font: &FontId,
) -> (LayoutJob, Option<(String, String)>) {
    let mut job = LayoutJob::default();
    let mut warned = None;
    let append = |job: &mut LayoutJob, part: &str, colour: Color32| {
        job.append(part, 0.0, TextFormat::simple(font.clone(), colour));
    };
    if lead && !parts.is_empty() {
        append(&mut job, separator, tokens::MUTED);
    }
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            append(&mut job, separator, tokens::MUTED);
        }
        if warn == Some(index) {
            warned = Some((job.text.clone(), part.clone()));
            append(&mut job, part, tokens::STATUS_WARN);
        } else {
            append(&mut job, part, tokens::MUTED);
        }
    }
    (job, warned)
}

/// How many light stars For you shows: its prediction rounded to whole stars, only while the
/// photo has no rating of its own (a rejection counts as one). Below half a star: none.
fn hint_stars(rating: Rating, personal: Option<f32>) -> u8 {
    match (rating, personal) {
        (Rating::Unrated, Some(stars)) => stars.round().clamp(0.0, 5.0) as u8,
        _ => 0,
    }
}

/// The light fill of a For-you star: the accent, faint.
const HINT_FILL: Color32 = Color32::from_rgba_premultiplied(0x2E, 0x47, 0x62, 0x80);

/// Aesthetics and sharpness, both in percent with a bar – nothing else under the photo.
fn meters(bar: &InfoBar<'_>) -> Vec<Meter> {
    let mut meters = Vec::new();
    if let Some(score) = bar.aesthetics {
        meters.push(aesthetics_meter(aesthetic::as_percent(score)));
    }
    if let Some((p, missed)) = bar.sharpness {
        meters.push(sharpness_meter(p, missed, bar.blurry));
    }
    meters
}

/// The one aesthetics score on its fixed scale (`aesthetic::as_percent`).
fn aesthetics_meter(share: f32) -> Meter {
    let t = i18n::t();
    Meter {
        kind: MeterKind::Aesthetics,
        label: t.section_aesthetics.to_owned(),
        value: format!("{:.0} %", share * 100.0),
        fraction: Some(share),
        color: tokens::ACCENT,
        tooltip: Some(t.meter_aesthetics_tooltip),
        small: false,
        mark: None,
    }
}

/// The whole frame's value; soft eyes are a mark of their own beside it (the owner's choice
/// B of 2027-01-02): the value and its bar stay the frame's, so a sharp table in front of a
/// moved face reads 100 % in blue with the mark, never 100 % in orange. Both notes rest where
/// `blurry` does (comparing).
fn sharpness_meter(value: f32, missed: bool, blurry: bool) -> Meter {
    let t = i18n::t();
    let name = t.meter_sharpness;
    let frame_soft = blurry && value < sharpness::frame_scale(crate::view::BLURRY_FRAME_MAX);
    Meter {
        kind: MeterKind::Sharpness,
        label: if frame_soft {
            format!("{name} · {}", t.probably_blurry)
        } else {
            name.to_owned()
        },
        value: format!("{:.0} %", value * 100.0),
        fraction: Some(value),
        color: if frame_soft {
            tokens::STATUS_WARN
        } else {
            tokens::ACCENT
        },
        tooltip: None,
        small: false,
        mark: Some((blurry && missed).then_some(t.eyes_soft_tooltip)),
    }
}

/// What stands in for the scores while the photo is not analysed yet.
fn analysing_meter() -> Meter {
    Meter {
        kind: MeterKind::Status,
        label: String::new(),
        value: i18n::t().analyzing.to_owned(),
        fraction: None,
        color: tokens::MUTED,
        tooltip: None,
        small: true,
        mark: None,
    }
}

/// How wide `meters` are at their widest in this language – the aesthetics at 100 %, the
/// sharpness also with the eyes soft or probably blurry – so what fits does not change while
/// browsing.
fn stable_width(painter: &Painter, meters: &[Meter]) -> f32 {
    let widest = |variants: &[Meter]| {
        variants
            .iter()
            .map(|m| layout_meters(painter, std::slice::from_ref(m)).width)
            .fold(0.0, f32::max)
    };
    let widths: Vec<f32> = meters
        .iter()
        .map(|meter| match meter.kind {
            MeterKind::Aesthetics => widest(&[aesthetics_meter(1.0)]),
            MeterKind::Sharpness => widest(&[
                sharpness_meter(1.0, true, true),
                sharpness_meter(1.0, false, true),
                sharpness_meter(1.0, true, false),
                sharpness_meter(1.0, false, false),
            ]),
            MeterKind::Status => widest(std::slice::from_ref(meter)),
        })
        .collect();
    widths.iter().sum::<f32>() + METER_SPACING * widths.len().saturating_sub(1) as f32
}

/// How many of `meters`, from the first, fit into `room` at their widest.
fn fitting_meters(painter: &Painter, meters: &[Meter], room: f32) -> usize {
    (0..=meters.len())
        .rev()
        .find(|&n| n == 0 || stable_width(painter, &meters[..n]) <= room)
        .unwrap_or(0)
}

/// Width of the centre at its widest in the current language.
fn widest_centre(painter: &Painter) -> f32 {
    [true, false]
        .into_iter()
        .map(|missed| {
            let meters = [aesthetics_meter(1.0), sharpness_meter(1.0, missed, true)];
            layout_meters(painter, &meters).width
        })
        .fold(0.0, f32::max)
}

/// Without a photo – the start screen, a filter that hides every photo – there is no info
/// bar, but the menu bar's button and help stay bottom right: the start screen names the
/// button.
pub fn corner_buttons(ui: &Ui, window: Rect, side_bar: bool) -> InfoBarOutput {
    let t = i18n::t();
    let rect = Rect::from_min_max(pos2(window.min.x, window.max.y - INFO_HEIGHT), window.max);
    let places = block(rect);
    let mut out = InfoBarOutput::default();
    help_button(ui, places.help, &mut out);
    separator(ui.painter(), rect, places.separators[0]);
    // The menu bar's button takes the first bar's place: right of the line, next to help.
    let tooltip = format!("{} (F10, Alt+1)", t.button_side_bar);
    if icon_button(
        ui,
        places.panels[0],
        &tooltip,
        side_bar,
        false,
        |p, c, color| {
            icons::panel(p, c, Panel::Left, color);
        },
    ) {
        out.panel = Some(Panel::Left);
    }
    out
}

/// Where the parts of the block at the bar's right end are.
struct Block {
    help: Rect,
    /// The x of the thin lines between the groups: right of the bars, right of the switcher.
    separators: [f32; 2],
    /// The bars' buttons, right to left: filmstrip, details, filter bar, menu bar.
    panels: [Rect; 4],
    /// The view switcher's frame and its parts: photo, grid, scenes, faces.
    switcher: Rect,
    views: [Rect; 4],
}

/// The bars right to left as their buttons stand, so on screen they read left, top, right,
/// bottom – the window's edges.
const PANEL_ORDER: [Panel; 4] = [Panel::Bottom, Panel::Right, Panel::Top, Panel::Left];

/// Right to left from the bar's end: help, a line, the four bars, a line, the view switcher.
fn block(rect: Rect) -> Block {
    let y = rect.center().y;
    let square = |right: f32, size: f32| {
        Rect::from_min_size(pos2(right - size, y - size / 2.0), Vec2::splat(size))
    };
    let help = square(rect.right() - 8.0, BUTTON);
    let first_line = help.left() - GROUP_GAP / 2.0;
    let mut right = help.left() - GROUP_GAP;
    let panels = [0, 1, 2, 3].map(|_| {
        let area = square(right, PANEL_BUTTON);
        right = area.left() - 2.0;
        area
    });
    let second_line = panels[3].left() - GROUP_GAP / 2.0;
    let width = 4.0 * SEGMENT + 5.0 * SEGMENT_PAD;
    let height = SEGMENT_HEIGHT + 2.0 * SEGMENT_PAD;
    let switcher = Rect::from_min_size(
        pos2(panels[3].left() - GROUP_GAP - width, y - height / 2.0),
        vec2(width, height),
    );
    let views = [0, 1, 2, 3].map(|k| {
        Rect::from_min_size(
            switcher.min
                + vec2(
                    SEGMENT_PAD + k as f32 * (SEGMENT + SEGMENT_PAD),
                    SEGMENT_PAD,
                ),
            vec2(SEGMENT, SEGMENT_HEIGHT),
        )
    });
    Block {
        help,
        separators: [first_line, second_line],
        panels,
        switcher,
        views,
    }
}

fn help_button(ui: &Ui, area: Rect, out: &mut InfoBarOutput) {
    let t = i18n::t();
    let tooltip = format!("{} (F1, H)", t.button_help);
    out.help = icon_button(ui, area, &tooltip, false, false, |p, c, color| {
        icons::help(p, c, color);
    });
}

/// A thin line between two groups of buttons.
fn separator(painter: &Painter, rect: Rect, x: f32) {
    painter.vline(
        x.round() + 0.5,
        (rect.center().y - 12.0)..=(rect.center().y + 12.0),
        Stroke::new(1.0, tokens::LINE),
    );
}

/// One block at the right end, right to left: help; the bars in the order of the window's
/// edges – menu bar (left), filter bar (top), details (right), filmstrip (bottom) – smaller,
/// since they are switched less often; then the view switcher, as large as a button, since
/// photo and grid change at every pass. Returns the block's left edge.
fn buttons(ui: &Ui, rect: Rect, panels: Panels, views: Views, out: &mut InfoBarOutput) -> f32 {
    let t = i18n::t();
    let places = block(rect);
    help_button(ui, places.help, out);
    for x in places.separators {
        separator(ui.painter(), rect, x);
    }
    for (panel, area) in PANEL_ORDER.into_iter().zip(places.panels) {
        let (shown, tooltip, disabled) = match panel {
            Panel::Bottom if views.grid => (
                false,
                format!(
                    "{} – {}",
                    t.button_filmstrip,
                    if views.scenes {
                        t.filmstrip_in_scenes
                    } else {
                        t.filmstrip_in_grid
                    }
                ),
                true,
            ),
            Panel::Bottom => (
                panels.filmstrip,
                format!("{} (F4, Alt+4)", t.button_filmstrip),
                false,
            ),
            Panel::Right => (
                panels.details,
                format!("{} (Tab, Alt+2)", t.button_details),
                false,
            ),
            // The filter mode shows the bar too: the button names it.
            Panel::Top => (
                panels.toolbar,
                format!(
                    "{} (F, Alt+3)
{} ({})",
                    t.button_toolbar,
                    t.filter_mode_name,
                    i18n::with_ctrl("F")
                ),
                false,
            ),
            Panel::Left => (
                panels.side_bar,
                format!("{} (F10, Alt+1)", t.button_side_bar),
                false,
            ),
        };
        if icon_button(ui, area, &tooltip, shown, disabled, |p, c, color| {
            icons::panel(p, c, panel, color);
        }) {
            out.panel = Some(panel);
        }
    }
    view_switcher(ui, &places, views, out);
    places.switcher.left() - 2.0
}

/// Photo · grid · scenes · faces: one group with a faint frame, the current part on the accent's subtle
/// fill with an accent border. The faces part carries how many faces the grid would show, and
/// is greyed out – with the reason – when it would show none.
fn view_switcher(ui: &Ui, places: &Block, views: Views, out: &mut InfoBarOutput) {
    let t = i18n::t();
    let painter = ui.painter();
    painter.rect_stroke(
        places.switcher,
        radius::LG,
        Stroke::new(1.0, tokens::LINE),
        StrokeKind::Inside,
    );
    let current = current_view(views);
    let faces_tip = |reason: &str| format!("{} – {reason}", t.view_faces);
    for (k, (view, cell)) in [View::Photo, View::Grid, View::Scenes, View::Faces]
        .into_iter()
        .zip(places.views)
        .enumerate()
    {
        let (tooltip, disabled) = match view {
            // The keys follow the parts: `F5` photo, `F6` grid, `F7` scenes, `F8` faces.
            View::Photo if current != View::Photo => (format!("{} (F5, Esc)", t.view_photo), false),
            View::Photo => (format!("{} (F5)", t.view_photo), false),
            View::Grid => (format!("{} (F6)", t.view_grid), false),
            View::Scenes => (format!("{} (F7)", t.view_scenes), false),
            View::Faces => match views.faces {
                FaceButton::Unknown => (faces_tip(t.faces_unknown), true),
                FaceButton::Video => (faces_tip(t.faces_video), true),
                FaceButton::None => (faces_tip(t.faces_none), true),
                FaceButton::OnlySmall => (faces_tip(t.faces_only_small), true),
                FaceButton::Found(Some(n)) => ((t.faces_button)(n), false),
                FaceButton::Found(None) => (format!("{} (F8)", t.cmd_face_grid), false),
            },
        };
        let active = view == current;
        let response = ui.interact(cell, ui.scope_id().with(("view", k)), Sense::CLICK);
        let hovered = response.hovered() && !disabled;
        let painter = ui.painter();
        if active {
            painter.rect(
                cell,
                radius::MD,
                tokens::ACCENT_SUBTLE,
                Stroke::new(1.0, tokens::ACCENT),
                StrokeKind::Inside,
            );
        } else if hovered {
            painter.rect_filled(cell, radius::MD, tokens::HOVER);
        }
        let color = if disabled && !active {
            tokens::DISABLED
        } else if active || hovered {
            tokens::ACCENT_STRONG
        } else {
            tokens::MUTED
        };
        match view {
            View::Photo => icons::photo(painter, cell.center(), color),
            View::Grid => icons::grid(painter, cell.center(), color),
            View::Scenes => icons::scenes(painter, cell.center(), color),
            View::Faces => icons::face_frame(painter, cell.center(), color),
        }
        if let (View::Faces, FaceButton::Found(Some(n))) = (view, views.faces) {
            count_badge(painter, cell, n);
        }
        let response = if disabled {
            response
        } else {
            response.on_hover_cursor(CursorIcon::PointingHand)
        };
        if response.on_hover_text(tooltip).clicked() && !disabled && !active {
            out.view = Some(view);
        }
    }
}

/// The faces grid lies over everything, the grid and the scene view replace the photo.
fn current_view(views: Views) -> View {
    if views.faces_open {
        View::Faces
    } else if views.grid && views.scenes {
        View::Scenes
    } else if views.grid {
        View::Grid
    } else {
        View::Photo
    }
}

/// How many faces, on the accent at the top right of the faces part.
fn count_badge(painter: &Painter, cell: Rect, n: usize) {
    let galley = painter.layout_no_wrap(n.to_string(), theme::strong(text::OVERLINE), tokens::BG);
    let size = vec2((galley.size().x + 6.0).max(14.0), 14.0);
    let badge = Rect::from_min_size(pos2(cell.right() - size.x + 3.0, cell.top() - 4.0), size);
    painter.rect_filled(badge, radius::PILL, tokens::ACCENT);
    painter.galley(badge.center() - galley.size() / 2.0, galley, tokens::BG);
}

/// A square icon button with tooltip; returns whether it was clicked. It takes no keyboard
/// focus (`Sense::CLICK`), so `Space` – the next photo – never clicks it again.
fn icon_button(
    ui: &Ui,
    area: Rect,
    tooltip: &str,
    active: bool,
    disabled: bool,
    paint: impl FnOnce(&Painter, Pos2, Color32),
) -> bool {
    let response = ui.interact(area, ui.scope_id().with(("icon", tooltip)), Sense::CLICK);
    let hovered = response.hovered() && !disabled;
    let painter = ui.painter();
    icons::button_background(painter, area, hovered, active && !disabled);
    let color = if disabled {
        tokens::DISABLED
    } else if active || hovered {
        tokens::ACCENT_STRONG
    } else {
        tokens::MUTED
    };
    paint(painter, area.center(), color);
    let response = if disabled {
        response
    } else {
        response.on_hover_cursor(CursorIcon::PointingHand)
    };
    response.on_hover_text(tooltip).clicked() && !disabled
}

/// Which score a meter shows: its widest variant decides what fits (`stable_width`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MeterKind {
    Aesthetics,
    Sharpness,
    /// "Analysing…" instead of the scores.
    Status,
}

#[derive(Clone)]
struct Meter {
    kind: MeterKind,
    label: String,
    value: String,
    /// Bar fill, 0.0..=1.0; `None` shows the value only.
    fraction: Option<f32>,
    color: Color32,
    tooltip: Option<&'static str>,
    /// Status text ("Analysing…") at label size instead of a value.
    small: bool,
    /// Room for a warning mark after the bar (`Some`), and the mark's tooltip when it shows –
    /// the room stays while browsing, so nothing moves.
    mark: Option<Option<&'static str>>,
}

struct LaidMeter {
    label: Arc<Galley>,
    value: Arc<Galley>,
    meter: Meter,
}

struct LaidMeters {
    items: Vec<LaidMeter>,
    width: f32,
}

const METER_BAR: Vec2 = Vec2::new(52.0, 6.0);
const METER_GAP: f32 = 7.0;
const METER_SPACING: f32 = 22.0;
/// The warning mark after a meter's bar.
const METER_MARK: f32 = 16.0;

fn layout_meters(painter: &Painter, meters: &[Meter]) -> LaidMeters {
    let items: Vec<LaidMeter> = meters
        .iter()
        .map(|m| {
            let label = painter.layout_job(theme::overline_job(
                &m.label,
                if m.color == tokens::ACCENT {
                    tokens::MUTED
                } else {
                    m.color
                },
            ));
            let value_color = if m.color == tokens::MUTED {
                tokens::MUTED
            } else {
                tokens::TEXT
            };
            let font = if m.small {
                FontId::proportional(text::SMALL)
            } else {
                theme::strong(text::VALUE)
            };
            let value = painter.layout_no_wrap(m.value.clone(), font, value_color);
            LaidMeter {
                label,
                value,
                meter: m.clone(),
            }
        })
        .collect();
    let width = items.iter().map(meter_width).sum::<f32>()
        + METER_SPACING * items.len().saturating_sub(1) as f32;
    LaidMeters { items, width }
}

fn meter_width(laid: &LaidMeter) -> f32 {
    let label = if laid.label.size().x > 0.0 {
        laid.label.size().x + METER_GAP
    } else {
        0.0
    };
    let bar = if laid.meter.fraction.is_some() {
        METER_GAP + METER_BAR.x
    } else {
        0.0
    };
    let mark = if laid.meter.mark.is_some() {
        METER_GAP + METER_MARK
    } else {
        0.0
    };
    label + laid.value.size().x + bar + mark
}

/// `LABEL  62 %  ▬▬▬▬▭▭` for each meter, centred on `centre`. Returns each meter's area and
/// tooltip.
fn paint_meters(
    painter: &Painter,
    centre: f32,
    y: f32,
    laid: LaidMeters,
) -> Vec<(Rect, Option<&'static str>)> {
    let mut areas = Vec::new();
    let mut x = centre - laid.width / 2.0;
    for item in laid.items {
        let width = meter_width(&item);
        let LaidMeter {
            label,
            value,
            meter,
        } = item;
        let start = x;
        if label.size().x > 0.0 {
            let lw = label.size().x;
            painter.galley(pos2(x, y - label.size().y / 2.0), label, tokens::MUTED);
            x += lw + METER_GAP;
        }
        let origin = pos2(x, y - value.size().y / 2.0);
        let vw = value.size().x;
        painter.galley(origin, value, tokens::TEXT);
        x += vw;
        if let Some(fraction) = meter.fraction {
            x += METER_GAP;
            let track = Rect::from_min_size(pos2(x, y - METER_BAR.y / 2.0), METER_BAR);
            painter.rect_filled(track, radius::SM, tokens::LINE);
            let fill = Rect::from_min_size(
                track.min,
                vec2(METER_BAR.x * fraction.clamp(0.0, 1.0), METER_BAR.y),
            );
            painter.rect_filled(fill, radius::SM, meter.color);
            x += METER_BAR.x;
        }
        if let Some(Some(tooltip)) = meter.mark {
            let centre = pos2(x + METER_GAP + METER_MARK / 2.0, y);
            icons::glyph(
                painter,
                centre,
                theme::icon::SCAN_FACE,
                METER_MARK,
                tokens::STATUS_WARN,
            );
            areas.push((
                Rect::from_center_size(centre, Vec2::splat(22.0)),
                Some(tooltip),
            ));
        }
        areas.push((
            Rect::from_min_max(pos2(start, y - 11.0), pos2(start + width, y + 11.0)),
            meter.tooltip,
        ));
        x = start + width + METER_SPACING;
    }
    areas
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{RawInput, Shape};

    /// Soft eyes are a mark beside the value, never its colour: a sharp frame stays blue at
    /// 100 % (the owner's choice B of 2027-01-02); only a soft frame turns it orange.
    #[test]
    fn soft_eyes_are_a_mark_beside_the_value() {
        let missed = sharpness_meter(1.0, true, true);
        assert_eq!(missed.label, i18n::t().meter_sharpness);
        assert_eq!(missed.color, tokens::ACCENT);
        assert!(matches!(missed.mark, Some(Some(_))));
        let sharp = sharpness_meter(1.0, false, false);
        assert!(matches!(sharp.mark, Some(None)), "the room stays");
        let soft = sharpness_meter(0.3, false, true);
        assert_eq!(soft.color, tokens::STATUS_WARN);
        assert!(matches!(soft.mark, Some(None)));
        // Comparing: no notes at all.
        assert!(matches!(sharpness_meter(1.0, true, false).mark, Some(None)));
    }

    fn shapes_of(bar: &InfoBar<'_>, width: f32) -> Vec<Shape> {
        let ctx = crate::theme::test_context();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, INFO_HEIGHT));
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 400.0))),
                ..Default::default()
            },
            |ui| {
                info_bar(ui, rect, bar);
            },
        );
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .map(|clipped| clipped.shape)
            .collect()
    }

    fn texts_of(bar: &InfoBar<'_>, width: f32) -> Vec<(String, Rect)> {
        shapes_of(bar, width)
            .iter()
            .filter_map(|shape| match shape {
                Shape::Text(text) => {
                    Some((text.galley.text().to_owned(), text.visual_bounding_rect()))
                }
                _ => None,
            })
            .collect()
    }

    fn bar(blurry: bool) -> InfoBar<'static> {
        InfoBar {
            name: "IMG_0001.JPG",
            position: (3, 120),
            image: None,
            rating: Rating::Stars(3),
            label: None,
            series: Some((2, 5)),
            duplicate_of: Some("IMG_0000 - Kopie.JPG".to_owned()),
            auto_advance: true,
            analysed: true,
            aesthetics: Some(5.6),
            personal: Some(3.1),
            sharpness: Some((0.1, true)),
            blurry,
            incomplete: false,
            saving: false,
            zoom: Some(100.0),
            overlay: None,
            deleted: false,
            raw_preview: false,
            small_preview: None,
            similarity: None,
            time_offset: None,
            pair: None,
            marked: false,
            filtered: None,
            filter_aside: false,
            unsaved: 0,
            selected: (0, 0),
            panels: Panels::default(),
            views: Views::default(),
        }
    }

    /// What each frame reported – the bar a button switched, the view a switcher part asked
    /// for – while the pointer moves to `at`, presses and lets go, and then `Space` is pressed
    /// and let go; and whether egui gave anything the keyboard focus.
    /// One frame's report: the bar a button switched, the view the switcher asked for,
    /// whether the filtered position asked for the filter bar, whether the mark of a filter
    /// set aside asked for it back, and whether the marks not saved asked for their card.
    type Reported = (Option<Panel>, Option<View>, bool, bool, bool);

    fn click(bar: &InfoBar<'_>, at: Pos2) -> (Vec<Reported>, bool) {
        use eframe::egui::{Event, Key, Modifiers, PointerButton};
        let ctx = crate::theme::test_context();
        let press = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let space = |pressed| Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let mut seen = Vec::new();
        for events in [
            vec![Event::PointerMoved(at)],
            vec![press(true)],
            vec![press(false)],
            vec![space(true)],
            vec![space(false)],
        ] {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 400.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let out = info_bar(ui, bar_rect(), bar);
                    seen.push((
                        out.panel,
                        out.view,
                        out.show_filters,
                        out.restore_filter,
                        out.show_unsaved,
                    ));
                },
            );
            output.textures_delta.clear();
        }
        (seen, ctx.memory(|m| m.focused().is_some()))
    }

    fn bar_rect() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, INFO_HEIGHT))
    }

    /// Each text the bar `width` points wide paints, with the part of it its clip leaves on
    /// screen (empty when nothing).
    fn visible_texts(bar: &InfoBar<'_>, width: f32) -> Vec<(String, Rect, Rect)> {
        let ctx = crate::theme::test_context();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, INFO_HEIGHT));
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 400.0))),
                ..Default::default()
            },
            |ui| {
                info_bar(ui, rect, bar);
            },
        );
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|clipped| match clipped.shape {
                Shape::Text(text) => {
                    let whole = text.visual_bounding_rect();
                    let seen = whole.intersect(clipped.clip_rect);
                    let seen = if seen.is_positive() {
                        seen
                    } else {
                        Rect::NOTHING
                    };
                    Some((text.galley.text().to_owned(), whole, seen))
                }
                _ => None,
            })
            .collect()
    }

    /// A click on the menu bar's button switches it once: the button takes no keyboard focus,
    /// or the next `Space` (next photo) would click it again.
    #[test]
    fn a_clicked_button_keeps_no_focus() {
        let menu_bar = block(bar_rect()).panels[3].center();
        let (seen, focused) = click(&bar(false), menu_bar);
        let panels: Vec<_> = seen.iter().map(|(panel, ..)| *panel).collect();
        assert_eq!(panels, [None, None, Some(Panel::Left), None, None]);
        assert!(!focused);
    }

    /// While a filter hides photos and the filter bar is hidden, the position says so – with
    /// how many photos there are – and a click on it asks for the filter bar, once, without
    /// taking the keyboard focus (ticket CER-55, U8).
    #[test]
    fn a_hidden_filter_shows_in_the_position() {
        let plain = texts_of(&bar(false), 1400.0);
        assert!(plain.iter().any(|(text, _)| text.starts_with("3 / 120")));
        assert!(!plain.iter().any(|(text, _)| text.contains("of 340")));

        let filtered = InfoBar {
            filtered: Some(340),
            ..bar(false)
        };
        let texts = texts_of(&filtered, 1400.0);
        let (_, at) = texts
            .iter()
            .find(|(text, _)| text.contains("3 / 120 of 340"))
            .expect("the filtered position");
        // The other facts follow it on the same line.
        assert!(
            texts
                .iter()
                .any(|(text, rect)| text.contains("Auto advance")
                    && rect.left() > at.right()
                    && (rect.center().y - at.center().y).abs() < 2.0)
        );

        let (seen, focused) = click(&filtered, at.center());
        let asked: Vec<bool> = seen.iter().map(|(_, _, filters, ..)| *filters).collect();
        assert_eq!(asked, [false, false, true, false, false]);
        assert!(!focused);
    }

    /// While `Shift+F` has set the filter aside, a muted mark leads the facts line – the
    /// position follows as usual – and a click on it asks for the filter back, once, without
    /// taking the keyboard focus (ticket CER-60).
    #[test]
    fn a_filter_set_aside_shows_and_comes_back_with_a_click() {
        let plain = texts_of(&bar(false), 1400.0);
        assert!(!plain.iter().any(|(text, _)| text.contains("Filter off")));

        let aside = InfoBar {
            filter_aside: true,
            ..bar(false)
        };
        let texts = texts_of(&aside, 1400.0);
        let (mark, at) = texts
            .iter()
            .find(|(text, _)| text.contains("Filter off – Shift+F"))
            .expect("the mark");
        assert!(mark.starts_with(theme::icon::FILTER));
        assert!(
            texts.iter().any(|(text, rect)| text.contains("3 / 120")
                && rect.left() > at.right()
                && (rect.center().y - at.center().y).abs() < 2.0),
            "the position follows on the same line"
        );

        let (seen, focused) = click(&aside, at.center());
        let asked: Vec<bool> = seen.iter().map(|(_, _, _, back, _)| *back).collect();
        assert_eq!(asked, [false, false, true, false, false]);
        assert!(seen.iter().all(|(_, _, filters, ..)| !filters));
        assert!(!focused);
    }

    /// A filter set aside and marks not saved together: the muted mark, the position, then the
    /// marks not saved – in that order on one line, each clickable on its own (CER-60 + CER-57).
    #[test]
    fn a_filter_set_aside_and_marks_not_saved_share_the_line() {
        let both = InfoBar {
            filter_aside: true,
            unsaved: 2,
            ..bar(false)
        };
        let texts = texts_of(&both, 1400.0);
        let find = |needle: &str| {
            texts
                .iter()
                .find(|(text, _)| text.contains(needle))
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("{needle}"))
        };
        let (mark, position, marks) = (
            find("Filter off"),
            find("3 / 120"),
            find("2 marks not saved"),
        );
        assert!(mark.right() < position.left() && position.right() < marks.left());
        let (seen, _) = click(&both, mark.center());
        assert!(
            seen.iter()
                .any(|(_, _, _, back, unsaved)| *back && !unsaved)
        );
        let (seen, _) = click(&both, marks.center());
        assert!(
            seen.iter()
                .any(|(_, _, _, back, unsaved)| *unsaved && !back)
        );
    }

    /// Marks that could not be written show after the position – in the warning colour, never
    /// left out however narrow the bar – and a click asks for their card once, without taking
    /// the keyboard focus (ticket CER-57). With a hidden filter both show, the filter first.
    #[test]
    fn marks_not_saved_show_in_the_facts_line() {
        let unsaved = InfoBar {
            unsaved: 2,
            ..bar(false)
        };
        let shapes = shapes_of(&unsaved, 1400.0);
        let (colour, at) = shapes
            .iter()
            .find_map(|shape| match shape {
                Shape::Text(text) if text.galley.text().contains("2 marks not saved") => {
                    Some((text.override_text_color, text.visual_bounding_rect()))
                }
                _ => None,
            })
            .expect("the marks not saved");
        assert_eq!(colour, Some(tokens::STATUS_WARN));
        let texts = texts_of(&unsaved, 1400.0);
        let (_, position) = texts
            .iter()
            .find(|(text, _)| text == "3 / 120")
            .expect("the position, first");
        assert!(position.right() < at.left());
        assert!(
            texts
                .iter()
                .any(|(text, rect)| text.contains("Auto advance") && rect.left() > at.right())
        );
        // Narrow: the other facts go, the marks not saved stay.
        let narrow = texts_of(&unsaved, 900.0);
        assert!(
            narrow
                .iter()
                .any(|(text, _)| text.contains("2 marks not saved"))
        );

        let (seen, focused) = click(&unsaved, at.center());
        let asked: Vec<bool> = seen.iter().map(|(.., unsaved)| *unsaved).collect();
        assert_eq!(asked, [false, false, true, false, false]);
        assert!(!focused);

        let both = InfoBar {
            filtered: Some(340),
            ..unsaved
        };
        let texts = texts_of(&both, 1400.0);
        let (_, filter) = texts
            .iter()
            .find(|(text, _)| text.contains("3 / 120 of 340"))
            .expect("the filtered position");
        let (_, marks) = texts
            .iter()
            .find(|(text, _)| text.contains("2 marks not saved"))
            .expect("the marks not saved");
        assert!(filter.right() < marks.left());
    }

    /// The block reads, left to right: the view switcher, the four bars in the order of the
    /// window's edges, help – with a gap between the groups and none overlapping.
    #[test]
    fn the_block_reads_views_bars_help() {
        let places = block(bar_rect());
        let order: Vec<Panel> = PANEL_ORDER.into_iter().rev().collect();
        assert_eq!(
            order,
            [Panel::Left, Panel::Top, Panel::Right, Panel::Bottom]
        );
        for pair in places.panels.windows(2) {
            assert!(pair[1].right() < pair[0].left(), "right to left, apart");
        }
        assert!(places.switcher.right() + GROUP_GAP <= places.panels[3].left() + 0.01);
        assert!(places.panels[0].right() + GROUP_GAP <= places.help.left() + 0.01);
        assert!(places.views[3].right() <= places.switcher.right());
        for pair in places.views.windows(2) {
            assert!(pair[0].right() < pair[1].left(), "left to right, apart");
        }
        assert!(places.views[0].left() >= places.switcher.left());
        assert!(places.help.right() <= bar_rect().right());
        // The parts people use at every pass are larger than the bars' buttons.
        assert!(places.views[1].width() > places.panels[0].width());
    }

    /// A click on another part of the switcher asks for that view; the current one and a
    /// greyed-out one ask for nothing.
    #[test]
    fn the_view_switcher_names_another_view_only() {
        let places = block(bar_rect());
        let asked = |views: Views, part: usize| {
            let bar = InfoBar {
                views,
                ..bar(false)
            };
            click(&bar, places.views[part].center())
                .0
                .iter()
                .find_map(|(_, view, ..)| *view)
        };
        let photo = Views::default();
        assert_eq!(asked(photo, 1), Some(View::Grid));
        assert_eq!(asked(photo, 2), Some(View::Scenes));
        assert_eq!(asked(photo, 0), None, "already the photo");
        assert_eq!(asked(photo, 3), None, "not analysed: greyed out");
        let faces = Views {
            faces: FaceButton::Found(Some(3)),
            ..photo
        };
        assert_eq!(asked(faces, 3), Some(View::Faces));
        let grid = Views {
            grid: true,
            ..faces
        };
        assert_eq!(asked(grid, 0), Some(View::Photo));
        assert_eq!(asked(grid, 1), None, "already the grid");
        assert_eq!(asked(grid, 2), Some(View::Scenes));
        let scenes = Views {
            scenes: true,
            ..grid
        };
        assert_eq!(asked(scenes, 2), None, "already the scenes");
        assert_eq!(asked(scenes, 1), Some(View::Grid));
        assert_eq!(asked(scenes, 0), Some(View::Photo));
        let small = Views {
            faces: FaceButton::OnlySmall,
            ..photo
        };
        assert_eq!(asked(small, 3), None, "the grid would show no face");
    }

    /// In the grid the filmstrip has no place: its button is greyed out and does nothing.
    #[test]
    fn the_filmstrip_button_rests_in_the_grid() {
        let filmstrip = block(bar_rect()).panels[0].center();
        let in_grid = InfoBar {
            views: Views {
                grid: true,
                ..Views::default()
            },
            ..bar(false)
        };
        assert!(
            click(&in_grid, filmstrip)
                .0
                .iter()
                .all(|(panel, ..)| panel.is_none())
        );
        let (seen, _) = click(&bar(false), filmstrip);
        assert!(seen.iter().any(|(panel, ..)| *panel == Some(Panel::Bottom)));
    }

    /// A clicked star keeps no keyboard focus, so the next `Space` (next photo) clicks
    /// nothing (CER-92, E7: tested before changing the sense).
    #[test]
    fn a_clicked_star_keeps_no_focus() {
        let rect = bar_rect();
        let stars_left = rect.center().x - (5.0 * STAR_SIZE + 4.0 * STAR_GAP) / 2.0;
        let third = pos2(
            stars_left + 2.0 * (STAR_SIZE + STAR_GAP) + STAR_SIZE / 2.0,
            rect.top() + 19.0,
        );
        let (_, focused) = click(&bar(false), third);
        assert!(!focused);
        // And the click is the star's: it rates.
        use eframe::egui::{Event, Modifiers, PointerButton};
        let ctx = crate::theme::test_context();
        let press = |pressed| Event::PointerButton {
            pos: third,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let unrated = InfoBar {
            rating: Rating::Unrated,
            ..bar(false)
        };
        let mut rated = None;
        for events in [
            vec![Event::PointerMoved(third)],
            vec![press(true)],
            vec![press(false)],
        ] {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 400.0))),
                    events,
                    ..Default::default()
                },
                |ui| rated = rated.or(info_bar(ui, rect, &unrated).rating),
            );
            output.textures_delta.clear();
        }
        assert_eq!(rated, Some(Rating::Stars(3)));
    }

    /// In a narrow window no button of the right-end block lies over a star or a lead of the
    /// facts line: a click on any of them rates nothing and opens nothing (CER-92, the
    /// narrowest window is 640 points).
    #[test]
    fn a_narrow_bar_keeps_the_stars_off_the_buttons() {
        use eframe::egui::{Event, Modifiers, PointerButton};
        for width in [640.0, 760.0] {
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, INFO_HEIGHT));
            let places = block(rect);
            let targets = places
                .views
                .iter()
                .chain(&places.panels)
                .chain([&places.help]);
            for target in targets {
                // Its corners too: the whole button, not only its middle.
                for at in [
                    target.center(),
                    target.left_top(),
                    target.left_bottom(),
                    target.right_top(),
                ] {
                    let press = |pressed| Event::PointerButton {
                        pos: at,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    };
                    let unrated = InfoBar {
                        rating: Rating::Unrated,
                        ..bar(false)
                    };
                    // Every lead at once: they run as far as the buttons.
                    let leads = InfoBar {
                        filtered: Some(340),
                        unsaved: 2,
                        selected: (12, 3),
                        rating: Rating::Unrated,
                        ..bar(false)
                    };
                    for shown in [&unrated, &leads] {
                        let ctx = crate::theme::test_context();
                        for events in [
                            vec![Event::PointerMoved(at)],
                            vec![press(true)],
                            vec![press(false)],
                        ] {
                            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 400.0));
                            let mut output = ctx.run_ui(
                                RawInput {
                                    screen_rect: Some(screen),
                                    events,
                                    ..Default::default()
                                },
                                |ui| {
                                    let out = info_bar(ui, rect, shown);
                                    assert_eq!(out.rating, None, "{width}: {at:?}");
                                    let opened =
                                        out.show_filters || out.show_unsaved || out.clear_selection;
                                    assert!(!opened, "{width}: {at:?} reached a lead");
                                },
                            );
                            output.textures_delta.clear();
                        }
                    }
                }
            }
        }
    }

    /// A narrow bar keeps the name and the position in sight – also a lead in front of it,
    /// whole – and the scores it shows clear of them; the reject mark stays off the buttons
    /// (CER-92: the narrowest window is 640 points).
    #[test]
    fn a_narrow_bar_keeps_the_name_and_the_position() {
        let cases = [
            ("plain", bar(false)),
            (
                "rejected, incomplete, labelled",
                InfoBar {
                    rating: Rating::Rejected,
                    incomplete: true,
                    label: Some(Label::Red),
                    ..bar(true)
                },
            ),
            (
                "unsaved",
                InfoBar {
                    unsaved: 2,
                    ..bar(false)
                },
            ),
            (
                "filtered",
                InfoBar {
                    filtered: Some(340),
                    ..bar(false)
                },
            ),
        ];
        let score = |text: &str| {
            ["AESTHETICS", "60 %", "10 %"].contains(&text) || text.starts_with("SHARPNESS")
        };
        for width in [640.0, 760.0, 900.0] {
            let switcher = block(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(width, INFO_HEIGHT),
            ))
            .switcher
            .left();
            for (case, bar) in &cases {
                let texts = visible_texts(bar, width);
                let find = |wanted: &dyn Fn(&str) -> bool| {
                    texts
                        .iter()
                        .find(|(text, ..)| wanted(text))
                        .unwrap_or_else(|| panic!("{width}, {case}: {texts:?}"))
                        .clone()
                };
                let (_, _, name) = find(&|text| text == "IMG_0001.JPG");
                assert!(name.width() >= 40.0, "{width}, {case}: the name {name:?}");
                // The position, or the lead that carries it, whole.
                let (text, whole, seen) = find(&|text| text.contains("3 / 12"));
                assert_eq!(whole, seen, "{width}, {case}: {text} cut");
                if bar.unsaved > 0 {
                    let (_, whole, seen) = find(&|text| text.contains("2 marks not saved"));
                    assert_eq!(whole, seen, "{width}, {case}: the marks not saved cut");
                }
                // Nothing of the left column on the second row runs into the scores shown.
                let left_end = texts
                    .iter()
                    .filter(|(text, _, seen)| {
                        seen.is_positive()
                            && seen.center().y > INFO_HEIGHT / 2.0
                            && !score(text)
                            && seen.left() < width / 2.0
                    })
                    .map(|(_, _, seen)| seen.right())
                    .fold(0.0, f32::max);
                for (text, _, seen) in &texts {
                    if score(text) && seen.is_positive() {
                        assert!(
                            seen.left() > left_end,
                            "{width}, {case}: {text} at {seen:?}, the left column to {left_end}"
                        );
                    }
                }
                if bar.rating == Rating::Rejected {
                    let (_, whole, _) = find(&|text| text == "Rejected");
                    assert!(whole.right() < switcher, "{width}, {case}: the reject mark");
                }
            }
        }
    }

    /// At 640 points the stars stand left of the buttons with room for the reject mark and
    /// still leave the name `NAME_MIN` in every language (the tests run in English only).
    #[test]
    fn the_narrowest_bar_leaves_the_name_room_in_every_language() {
        let ctx = crate::theme::test_context();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(640.0, INFO_HEIGHT));
        let reach = block(rect).switcher.left() - 8.0;
        let stars_width = 5.0 * STAR_SIZE + 4.0 * STAR_GAP;
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            for lang in crate::i18n::Lang::ALL {
                let t = lang.texts();
                let rejected = ui
                    .painter()
                    .layout_no_wrap(
                        t.rejected.to_owned(),
                        FontId::proportional(text::SMALL),
                        tokens::MUTED,
                    )
                    .size()
                    .x;
                let stars_left =
                    reach - REJECT_OFFSET - REJECT_TEXT - rejected * 1.05 - stars_width;
                let name = stars_left - DOT_REACH - 12.0 - (rect.left() + 12.0);
                assert!(name >= NAME_MIN, "{}: {name}", t.rejected);
            }
        });
        output.textures_delta.clear();
    }

    /// At 640 points a lead in the facts line is in sight and answers its click.
    #[test]
    fn a_narrow_bar_keeps_its_leads_clickable() {
        use eframe::egui::{Event, Modifiers, PointerButton};
        let unsaved = InfoBar {
            unsaved: 2,
            ..bar(false)
        };
        let width = 640.0;
        let (_, whole, at) = visible_texts(&unsaved, width)
            .into_iter()
            .find(|(text, ..)| text.contains("2 marks not saved"))
            .expect("the marks not saved");
        assert_eq!(whole, at, "in sight");
        let ctx = crate::theme::test_context();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, INFO_HEIGHT));
        let press = |pressed| Event::PointerButton {
            pos: at.center(),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut asked = Vec::new();
        for events in [
            vec![Event::PointerMoved(at.center())],
            vec![press(true)],
            vec![press(false)],
        ] {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 400.0))),
                    events,
                    ..Default::default()
                },
                |ui| asked.push(info_bar(ui, rect, &unsaved).show_unsaved),
            );
            output.textures_delta.clear();
        }
        assert_eq!(asked, [false, false, true]);
    }

    /// The facts line leaves out whole parts instead of running under the scores.
    #[test]
    fn left_line_stops_before_the_centre() {
        let width = 700.0;
        let texts = texts_of(&bar(true), width);
        let facts = texts
            .iter()
            .find(|(text, _)| text.starts_with("3 / 120"))
            .expect("facts line");
        let scores_left = texts
            .iter()
            .find(|(text, _)| text == "AESTHETICS")
            .map(|(_, rect)| rect.left())
            .expect("aesthetics meter");
        assert!(
            facts.1.right() < scores_left,
            "{:?} runs into the scores at {scores_left}",
            facts
        );
    }

    /// The side columns stay where they are when the blurry note comes and goes: at a width
    /// where the facts line has to leave parts out, it keeps the same parts either way.
    #[test]
    fn centre_width_does_not_follow_the_blurry_note() {
        let facts = |blurry| {
            texts_of(&bar(blurry), 760.0)
                .into_iter()
                .find(|(text, _)| text.starts_with("3 / 120"))
                .map(|(text, _)| text)
                .expect("facts line")
        };
        let full = "Duplicate of";
        assert!(!facts(true).contains(full), "760 px cannot show every part");
        assert_eq!(facts(true), facts(false));
    }

    /// An incomplete file says so left of the stars, and the side columns don't move for it.
    #[test]
    fn an_incomplete_file_is_named_beside_the_stars() {
        let incomplete = InfoBar {
            incomplete: true,
            label: Some(Label::Red),
            ..bar(false)
        };
        let texts = texts_of(&incomplete, 760.0);
        let note = texts
            .iter()
            .find(|(text, _)| text == "File incomplete")
            .expect("the note");
        let facts = |texts: &[(String, Rect)]| {
            texts
                .iter()
                .find(|(text, _)| text.starts_with("3 / 120"))
                .map(|(text, rect)| (text.clone(), *rect))
                .expect("facts line")
        };
        let stars_left = 380.0 - (5.0 * STAR_SIZE + 4.0 * STAR_GAP) / 2.0;
        assert!(
            note.1.right() < stars_left - 20.0,
            "clear of the colour dot"
        );
        assert!(
            facts(&texts).1.right() < note.1.left(),
            "clear of the facts line"
        );
        assert_eq!(facts(&texts).0, facts(&texts_of(&bar(false), 760.0)).0);
        assert!(
            !texts_of(&bar(false), 760.0)
                .iter()
                .any(|(text, _)| text == "File incomplete")
        );
    }

    /// Under the photo only aesthetics and sharpness, both in percent.
    #[test]
    fn centre_shows_aesthetics_and_sharpness_only() {
        let texts: Vec<String> = texts_of(&bar(false), 1400.0)
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        assert!(texts.iter().any(|t| t == "AESTHETICS"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "60 %"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "SHARPNESS"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "10 %"), "{texts:?}");
        assert!(
            !texts.iter().any(|t| t.contains("3.1")),
            "For you is no number here"
        );
    }

    #[test]
    fn hint_stars_round_and_only_show_without_a_rating() {
        assert_eq!(hint_stars(Rating::Unrated, Some(3.1)), 3);
        assert_eq!(hint_stars(Rating::Unrated, Some(4.6)), 5);
        assert_eq!(hint_stars(Rating::Unrated, Some(0.4)), 0);
        assert_eq!(hint_stars(Rating::Unrated, None), 0);
        assert_eq!(hint_stars(Rating::Stars(3), Some(3.1)), 0);
        assert_eq!(hint_stars(Rating::Rejected, Some(4.0)), 0);
    }

    /// For you fills three stars lightly while there is no rating, none once there is one.
    #[test]
    fn for_you_paints_light_stars() {
        let light = |rating| {
            let mut bar = bar(false);
            bar.rating = rating;
            shapes_of(&bar, 1400.0)
                .iter()
                .filter(|shape| matches!(shape, Shape::Path(path) if path.fill == HINT_FILL))
                .count()
        };
        // A pentagon and five tips per star.
        assert_eq!(light(Rating::Unrated), 3 * 6);
        assert_eq!(light(Rating::Stars(3)), 0);
        assert_eq!(light(Rating::Rejected), 0);
    }

    /// The facts line's galley and where it is drawn.
    fn facts_galley(bar: &InfoBar<'_>) -> (Arc<Galley>, Pos2) {
        facts_galley_at(bar, 1400.0)
    }

    fn facts_galley_at(bar: &InfoBar<'_>, width: f32) -> (Arc<Galley>, Pos2) {
        shapes_of(bar, width)
            .into_iter()
            .find_map(|shape| match shape {
                Shape::Text(text) if text.galley.text().starts_with("3 / 120") => {
                    Some((text.galley, text.pos))
                }
                _ => None,
            })
            .expect("facts line")
    }

    /// The colours of the facts line's parts that contain `needle`.
    fn colours_of(galley: &Galley, needle: &str) -> Vec<Color32> {
        galley
            .job
            .sections
            .iter()
            .filter(|section| {
                let range = &section.byte_range;
                galley.job.text[range.start.0..range.end.0].contains(needle)
            })
            .map(|section| section.format.color)
            .collect()
    }

    fn small_raw() -> InfoBar<'static> {
        InfoBar {
            raw_preview: true,
            small_preview: Some(1616),
            ..bar(false)
        }
    }

    /// A RAW whose preview is too small to judge sharpness shows its zoom in the warning colour
    /// – the rest of the line stays muted and keeps its text; a full-size preview and a JPEG
    /// don't (ticket CER-62).
    #[test]
    fn a_small_preview_shows_its_zoom_as_a_warning() {
        let (galley, _) = facts_galley(&small_raw());
        assert_eq!(
            colours_of(&galley, "Zoom 100 % of the preview"),
            [tokens::STATUS_WARN]
        );
        // The parts before it share one muted section.
        assert_eq!(
            colours_of(&galley, "3 / 120   ·   RAW preview   ·   Auto advance"),
            [tokens::MUTED]
        );
        let large = InfoBar {
            raw_preview: true,
            ..bar(false)
        };
        let (plain, _) = facts_galley(&large);
        assert_eq!(
            plain.text(),
            galley.text(),
            "the same words, so the same width"
        );
        assert_eq!(
            colours_of(&plain, "Zoom 100 % of the preview"),
            [tokens::MUTED]
        );
        let jpeg = InfoBar {
            small_preview: Some(1616),
            ..bar(false)
        };
        let (galley, _) = facts_galley(&jpeg);
        assert!(galley.text().contains("Zoom 100 %"));
        assert!(
            galley
                .job
                .sections
                .iter()
                .all(|section| section.format.color == tokens::MUTED)
        );
        let fitted = InfoBar {
            zoom: None,
            ..small_raw()
        };
        let (galley, _) = facts_galley(&fitted);
        assert!(!galley.text().contains("Zoom"), "only while zoomed");
        // A zoom left out for want of room takes its colour along.
        let (narrow, _) = facts_galley_at(&small_raw(), 760.0);
        assert!(!narrow.text().contains("Zoom"), "{}", narrow.text());
        assert!(
            narrow
                .job
                .sections
                .iter()
                .all(|section| section.format.color == tokens::MUTED)
        );
    }

    /// The warned zoom names the preview's size when the pointer rests on it.
    #[test]
    fn a_small_preview_explains_itself_on_hover() {
        use eframe::egui::Event;
        let bar = small_raw();
        let (galley, pos) = facts_galley(&bar);
        let start = galley.text().find("Zoom").expect("the zoom part");
        let index = galley.text()[..start].chars().count();
        let glyph = &galley.rows[0].glyphs[index + 2];
        let at = pos2(
            pos.x + galley.rows[0].pos.x + glyph.pos.x,
            pos.y + galley.size().y / 2.0,
        );
        let tooltip = i18n::keep_together(&(i18n::t().small_preview_tooltip)(1616));
        let ctx = crate::theme::test_context();
        ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
        let frame = |events: Vec<Event>, time: f64| {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 400.0))),
                    events,
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    info_bar(ui, bar_rect(), &bar);
                },
            );
            output.textures_delta.clear();
            output
                .shapes
                .into_iter()
                .filter_map(|clipped| match clipped.shape {
                    Shape::Text(text) => Some(text.galley.text().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert!(!frame(Vec::new(), 0.0).contains(&tooltip));
        frame(vec![Event::PointerMoved(at)], 0.1);
        let mut shown = Vec::new();
        for n in 1..6 {
            shown = frame(Vec::new(), 0.1 + f64::from(n) * 0.3);
        }
        assert!(shown.contains(&tooltip), "the tooltip shows: {shown:?}");
    }
}
