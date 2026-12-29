//! Help page: four tabs – every shortcut with a short explanation, beside it the gamepad's
//! buttons as a drawing (`ui::gamepad`), tips on working with Cerno, and About Cerno (version,
//! licence, where to report a problem or suggest an idea).
//! `H`/`F1` shows it over the photos (and over the start screen), always on the shortcuts; a
//! click on a tab or `←`/`→` switches. The start screen is a small card: one sentence, "Open
//! folder", the folders opened last (CER-76) and the keys to begin with in one line.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    Align, Align2, Area, Color32, Context, CursorIcon, FontId, Galley, Grid, Hyperlink, Id, Label,
    Layout, Order, Painter, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, pos2, vec2,
};

use crate::i18n::{self, HelpRow, KeySection, Texts, TipSection};
use crate::theme::{self, radius, text, tokens};
use crate::ui::icons;
use crate::ui::tabs::{self, Widths};

const MAX_WIDTH: f32 = 1340.0;
/// The start screen is a small card: one sentence, the button, the folders opened last and
/// the first keys.
const WELCOME_WIDTH: f32 = 620.0;
/// One folder of the start screen's list: its name over its path.
const RECENT_ROW: f32 = 40.0;
/// Lucide `folder-open` and `triangle-alert`.
const FOLDER_OPEN: char = '\u{E247}';
const ALERT: char = '\u{E193}';
const PAD: f32 = 28.0;
/// Two columns of shortcuts from this content width on, three from the next.
const TWO_COLUMNS: f32 = 700.0;
const THREE_COLUMNS: f32 = 1100.0;
/// Room below a section of shortcuts, and below each of its rows.
const SECTION_GAP: f32 = 12.0;
const ROW_GAP: f32 = 6.0;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const COPYRIGHT: &str = concat!("© 2026 ", env!("CARGO_PKG_AUTHORS"));

/// The help page's tabs.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Page {
    /// Every shortcut.
    #[default]
    Keys,
    /// What the gamepad's buttons do (CER-93).
    Gamepad,
    /// How to work with Cerno.
    Tips,
    /// Version, licence, links to report a problem or suggest an idea.
    About,
}

impl Page {
    pub const ALL: [Page; 4] = [Self::Keys, Self::Gamepad, Self::Tips, Self::About];

    /// The page to the right (`→`), from the last one round to the first.
    pub fn next(self) -> Self {
        let at = Self::ALL.iter().position(|p| *p == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }

    /// The page to the left (`←`).
    pub fn prev(self) -> Self {
        let at = Self::ALL.iter().position(|p| *p == self).unwrap_or(0);
        Self::ALL[(at + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HelpOutput {
    pub close: bool,
    pub open_folder: bool,
    pub language: bool,
    /// Another tab was clicked.
    pub page: Option<Page>,
    /// About Cerno: "Open data folder" (where `crash.log` is).
    pub open_data_folder: bool,
    /// About Cerno: "Check now".
    pub check_updates: bool,
    /// The start screen: a folder of the list, by its place.
    pub open_recent: Option<usize>,
}

/// Modal page over the whole window; a click beside the card closes it. `update`: what About
/// Cerno says about updates. `pad_scale`: how much larger the gamepad's page is drawn while the
/// gamepad is in use (as far as the window has the room).
pub fn overlay(
    ctx: &Context,
    window: Rect,
    page: Page,
    t: &Texts,
    update: &UpdateLine,
    pad_scale: f32,
) -> HelpOutput {
    Area::new(Id::unique("help"))
        .order(Order::Foreground)
        .fixed_pos(window.min)
        .show(ctx, |ui| {
            let backdrop = ui.allocate_rect(window, Sense::click());
            ui.painter().rect_filled(window, 0.0, tokens::SCRIM);
            let extra = Extra {
                setup: Setup::READY,
                update: Some(update),
                recent: &[],
                pad_scale,
            };
            let mut out = card_with_content(ui, window, false, page, t, extra);
            out.close |= backdrop.clicked();
            out
        })
        .inner
}

/// What is set up for writing marks and for the aesthetics, for the start screen's line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setup {
    pub exiftool: bool,
    pub aesthetics: bool,
}

impl Setup {
    pub const READY: Self = Self {
        exiftool: true,
        aesthetics: true,
    };
}

/// About Cerno's update section: the state of the check, and a newer version's link (its
/// label, its page).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateLine {
    pub status: String,
    pub release: Option<(String, String)>,
    /// A check runs: *Check now* waits.
    pub checking: bool,
}

/// What a page says besides the fixed texts.
#[derive(Clone, Copy)]
struct Extra<'a> {
    setup: Setup,
    update: Option<&'a UpdateLine>,
    /// The start screen's folders opened last, each with whether it is there.
    recent: &'a [(PathBuf, bool)],
    pad_scale: f32,
}

/// The start screen: the "Open folder" button, the folders opened last (`recent`, each with
/// whether it is there) and the first keys, centred in `rect`; a line names what is still
/// missing and where to get it.
pub fn welcome(
    ui: &mut Ui,
    rect: Rect,
    t: &Texts,
    setup: Setup,
    recent: &[(PathBuf, bool)],
) -> HelpOutput {
    let extra = Extra {
        setup,
        update: None,
        recent,
        pad_scale: 1.0,
    };
    card_with_content(ui, rect, true, Page::Keys, t, extra)
}

/// The card, centred in `space`: as high as its content was last frame, at most the space.
/// Each page remembers its own height, so switching does not flicker.
fn card_with_content(
    ui: &mut Ui,
    space: Rect,
    welcome: bool,
    page: Page,
    t: &Texts,
    extra: Extra<'_>,
) -> HelpOutput {
    const MARGIN_Y: f32 = 20.0;
    let height_id = Id::unique(("help-height", welcome, page));
    let max_height = (space.height() - 48.0).max(200.0);
    let height = ui
        .data(|d| d.get_temp::<f32>(height_id))
        .map_or(max_height, |content| {
            (content + 2.0 * MARGIN_Y).min(max_height)
        });
    let widest = if welcome {
        WELCOME_WIDTH
    } else if page == Page::Gamepad {
        MAX_WIDTH * extra.pad_scale
    } else {
        MAX_WIDTH
    };
    let card = Rect::from_center_size(
        space.center(),
        vec2((space.width() - 48.0).clamp(200.0, widest), height),
    );
    // Swallows clicks on the card, so only the backdrop closes the page.
    ui.interact(card, Id::unique(("help-card", welcome)), Sense::click());
    theme::paint_card(ui.painter(), card, radius::XL);
    let mut inner = ui.new_child(
        UiBuilder::new()
            .max_rect(card.shrink2(vec2(PAD, MARGIN_Y)))
            .id_salt(("help", welcome)),
    );
    // Not `content_size`: without auto-shrinking it is at least the visible area.
    let (out, content_height) = ScrollArea::vertical()
        .auto_shrink(false)
        .show(&mut inner, |ui| content(ui, welcome, page, t, extra))
        .inner;
    if ui.data(|d| d.get_temp::<f32>(height_id)) != Some(content_height) {
        ui.data_mut(|d| d.insert_temp(height_id, content_height));
        ui.ctx().request_repaint();
    }
    out
}

/// The page's room, from its `top` down to `bottom`. Not `allocate_space`: that starts below the
/// widgets put on the page, so the start screen scrolled by its button's place although all of
/// it was in sight.
fn take_room(ui: &mut Ui, top: Pos2, width: f32, bottom: f32) {
    ui.expand_to_include_rect(Rect::from_min_size(top, vec2(width, bottom - top.y)));
}

/// Draws the page; returns what was clicked and the height it needs.
fn content(
    ui: &mut Ui,
    welcome: bool,
    page: Page,
    t: &Texts,
    extra: Extra<'_>,
) -> (HelpOutput, f32) {
    let setup = extra.setup;
    let mut out = HelpOutput::default();
    let top = ui.cursor().min;
    let width = ui.available_width();
    let (left, right) = (top.x, top.x + width);
    let painter = ui.painter().clone();
    let mut y = top.y + 4.0;

    // Header: "Cerno 0.7.0 · Help", language flag and (over the photos) a close button.
    let title = painter.layout_no_wrap("Cerno".into(), theme::strong(text::TITLE), tokens::TEXT);
    let title_height = title.size().y;
    let title_width = title.size().x;
    painter.galley(pos2(left, y), title, tokens::TEXT);
    let subtitle = if welcome {
        env!("CARGO_PKG_VERSION").to_owned()
    } else {
        format!("{}   ·   {}", env!("CARGO_PKG_VERSION"), t.help_title)
    };
    painter.text(
        pos2(left + title_width + 10.0, y + title_height - 6.0),
        Align2::LEFT_BOTTOM,
        subtitle,
        FontId::proportional(text::BODY),
        tokens::MUTED,
    );
    let mut x = right;
    if !welcome {
        let area = Rect::from_min_size(pos2(x - 28.0, y), vec2(28.0, 28.0));
        x -= 34.0;
        if header_button(ui, area, t.help_close, |p, c, color| {
            icons::close(p, c, icons::BAR, color);
        }) {
            out.close = true;
        }
    }
    // The language as a quiet word (the flag only shows while switching).
    let name = painter.layout_no_wrap(
        i18n::current().name().to_owned(),
        FontId::proportional(text::BODY),
        tokens::MUTED,
    );
    let area = Rect::from_min_size(
        pos2(x - name.size().x - 16.0, y),
        vec2(name.size().x + 16.0, 28.0),
    );
    let tooltip = format!(
        "{} ({})",
        (t.button_language)(i18n::current().name()),
        i18n::with_ctrl("L")
    );
    if header_button(ui, area, &tooltip, |p, c, color| {
        p.text(
            c,
            Align2::CENTER_CENTER,
            i18n::current().name(),
            FontId::proportional(text::BODY),
            color,
        );
    }) {
        out.language = true;
    }
    y += title_height + 12.0;

    if !welcome {
        let strip = Rect::from_min_size(pos2(left, y), vec2(width, 34.0));
        painter.hline(
            strip.x_range(),
            strip.bottom() - 0.5,
            Stroke::new(1.0, tokens::LINE),
        );
        let labels = [
            t.help_tab_keys,
            t.help_tab_pad,
            t.help_tab_tips,
            t.help_tab_about,
        ];
        let current = Page::ALL.iter().position(|p| *p == page).unwrap_or(0);
        if let Some(i) = tabs::strip(
            ui,
            strip,
            &labels,
            current,
            Id::unique("help-tab"),
            Widths::Natural,
        ) {
            out.page = Some(Page::ALL[i]);
        }
        y = strip.bottom() + 16.0;
    }
    // What Cerno is and where marks go: on the tips page, so the shortcuts page holds only
    // the keys (it fits 1280 × 800 that way).
    let intro = |y: f32, text: &str| {
        let galley = painter.layout(
            i18n::keep_together(text),
            FontId::proportional(text::BODY),
            tokens::TEXT,
            width.min(760.0),
        );
        let height = galley.size().y;
        painter.galley(pos2(left, y), galley, tokens::TEXT);
        y + height + 18.0
    };
    if page == Page::Tips && !welcome {
        y = intro(y, t.help_intro);
        y = tips(&painter, left, y, width, &t.help_tips);
        y = footer(&painter, left, y, width, t);
        take_room(ui, top, width, y);
        return (out, y - top.y);
    }
    if page == Page::Gamepad && !welcome {
        // What the window has room for, beside the header and the notes.
        let room = ui.ctx().content_rect().height() - 230.0;
        let scale = extra.pad_scale.min(room / 430.0).max(1.0);
        y = super::gamepad::page(&painter, left, y, width, t, scale);
        y = footer(&painter, left, y, width, t);
        take_room(ui, top, width, y);
        return (out, y - top.y);
    }
    if page == Page::About && !welcome {
        let space = Rect::from_min_size(pos2(left, y), vec2(width.min(760.0), f32::INFINITY));
        let mut column = ui.new_child(
            UiBuilder::new()
                .max_rect(space)
                .layout(Layout::top_down(Align::Min)),
        );
        about(&mut column, &mut out, t, extra.update);
        y = footer(&painter, left, column.min_rect().bottom() + 18.0, width, t);
        take_room(ui, top, width, y);
        return (out, y - top.y);
    }

    if welcome {
        y = intro(y, t.welcome_intro);
        // The button, the way without it beside – or under it, where the language is wordier.
        let button = Rect::from_min_size(pos2(left, y), vec2(200.0, theme::CONTROL));
        out.open_folder = ui
            .put(button, theme::primary_button(t.open_folder))
            .clicked();
        let hint = painter.layout_no_wrap(
            t.help_drop.to_owned(),
            FontId::proportional(text::SMALL),
            tokens::MUTED,
        );
        let hint_height = hint.size().y;
        y = if button.right() + 14.0 + hint.size().x <= right {
            let at = pos2(button.right() + 14.0, button.center().y - hint_height / 2.0);
            painter.galley(at, hint, tokens::MUTED);
            button.bottom() + 22.0
        } else {
            painter.galley(pos2(left, button.bottom() + 8.0), hint, tokens::MUTED);
            button.bottom() + 8.0 + hint_height + 18.0
        };
        if !extra.recent.is_empty() {
            let galley = painter.layout_job(theme::overline_job(t.welcome_recent, tokens::MUTED));
            painter.galley(pos2(left, y), galley, tokens::MUTED);
            y += 22.0;
            for (at, (path, there)) in extra.recent.iter().enumerate() {
                let row = Rect::from_min_size(pos2(left - 8.0, y), vec2(width + 16.0, RECENT_ROW));
                if recent_row(ui, &painter, row, at, path, *there, t) {
                    out.open_recent = Some(at);
                }
                y += RECENT_ROW + 2.0;
            }
            y += 8.0;
            painter.hline(left..=right, y, Stroke::new(1.0, tokens::LINE));
            y += 14.0;
        }
        // Only the keys to begin with, in one line; `H` shows the rest.
        y = key_strip(&painter, left, y, width, &t.welcome_keys) + 14.0;
        if setup != Setup::READY {
            let line = painter.layout(
                i18n::keep_together(&(t.setup_line)(setup.exiftool, setup.aesthetics)),
                FontId::proportional(text::SMALL),
                tokens::MUTED,
                width - 22.0,
            );
            let height = line.size().y;
            icons::glyph(
                &painter,
                pos2(left + 7.0, y + 8.0),
                ALERT,
                icons::INLINE,
                tokens::STATUS_WARN,
            );
            painter.galley(pos2(left + 22.0, y + 1.0), line, tokens::MUTED);
            y += height + 8.0;
        }
        take_room(ui, top, width, y);
        return (out, y - top.y);
    }

    // Shortcuts by task in reading order, cut into columns of about the same height: three on
    // wide windows (so the page needs no scrolling), else two. The heights are measured as the
    // sections will be drawn – merged rows wrap their key caps – in the language shown.
    let sections: &[KeySection] = &t.help_keys;
    let count = if width >= THREE_COLUMNS {
        3
    } else if width >= TWO_COLUMNS {
        2
    } else {
        1
    };
    let gap = 36.0;
    let column_width = (width - gap * (count - 1) as f32) / count as f32;
    let heights: Vec<f32> = sections
        .iter()
        .map(|(title, rows)| {
            section(&painter, 0.0, 0.0, column_width, title, rows, false) + SECTION_GAP
        })
        .collect();
    let mut bottom = y;
    for (i, column) in even_columns(&heights, count).into_iter().enumerate() {
        let x = left + i as f32 * (column_width + gap);
        let mut cy = y;
        for (title, rows) in &sections[column] {
            cy = section(&painter, x, cy, column_width, title, rows, true) + SECTION_GAP;
        }
        bottom = bottom.max(cy);
    }
    y = footer(&painter, left, bottom, width, t);
    take_room(ui, top, width, y);
    (out, y - top.y)
}

/// About Cerno: what it is, version, copyright, licence and source; where to report a problem
/// or suggest an idea – a GitHub issue with version and system filled in, never a path or a
/// photo's name – and the third parties. The links only open the browser; Cerno sends nothing.
fn about(ui: &mut Ui, out: &mut HelpOutput, t: &Texts, update: Option<&UpdateLine>) {
    let body = |text: &str, color| {
        RichText::new(i18n::keep_together(text))
            .font(FontId::proportional(text::BODY))
            .color(color)
    };
    let paragraph = |ui: &mut Ui, text: &str| ui.add(Label::new(body(text, tokens::TEXT)).wrap());
    let heading = |ui: &mut Ui, title: &str| {
        ui.add_space(14.0);
        ui.label(theme::overline(title));
    };
    ui.spacing_mut().item_spacing.y = 6.0;
    paragraph(ui, t.about_intro);
    ui.add_space(8.0);
    Grid::new("about-facts")
        .num_columns(2)
        .spacing(vec2(24.0, 6.0))
        .show(ui, |ui| {
            for (label, value) in [
                (t.about_version, VERSION),
                ("Copyright", COPYRIGHT),
                (t.about_license, env!("CARGO_PKG_LICENSE")),
            ] {
                ui.label(body(label, tokens::MUTED));
                ui.label(body(value, tokens::TEXT));
                ui.end_row();
            }
            ui.label(body(t.about_source, tokens::MUTED));
            ui.add(link(REPOSITORY.trim_start_matches("https://"), REPOSITORY));
            ui.end_row();
        });

    // Updates: what is asked, that it can be turned off, where the check stands.
    if let Some(update) = update {
        heading(ui, t.about_updates);
        paragraph(ui, t.about_updates_text);
        ui.horizontal(|ui| {
            ui.label(body(&update.status, tokens::TEXT));
            ui.add_space(18.0);
            let button = theme::secondary_button(t.update_check_now);
            if ui.add_enabled(!update.checking, button).clicked() {
                out.check_updates = true;
            }
            if let Some((label, url)) = &update.release {
                ui.add_space(18.0);
                ui.add(link(label, url));
            }
        });
    }

    heading(ui, t.about_bugs);
    paragraph(ui, t.about_bugs_text);
    ui.horizontal(|ui| {
        let report = issue_url("bug_report.yml", VERSION, &crate::system::name());
        ui.add(link(t.about_bug_link, &report));
        ui.add_space(18.0);
        let folder = crate::paths::data_dir()
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        if ui
            .add(theme::secondary_button(t.about_open_data))
            .on_hover_text(folder)
            .clicked()
        {
            out.open_data_folder = true;
        }
    });

    heading(ui, t.about_wishes);
    paragraph(ui, t.about_wishes_text);
    let wish = issue_url("feature_request.yml", VERSION, &crate::system::name());
    ui.add(link(t.about_wish_link, &wish));

    heading(ui, t.about_third_party);
    paragraph(ui, t.about_third_party_text);
    ui.add(link(t.about_third_party_link, &third_party_url(VERSION)));
}

/// A link that opens in the browser, in the accent colour (interaction) so it reads as one.
fn link(label: &str, url: &str) -> Hyperlink {
    Hyperlink::from_label_and_url(
        RichText::new(label)
            .font(FontId::proportional(text::BODY))
            .color(tokens::ACCENT),
        url,
    )
    .open_in_new_tab(true)
}

/// A new GitHub issue from one of the repository's forms, with the version and the system
/// filled in (the forms' field ids).
fn issue_url(template: &str, version: &str, system: &str) -> String {
    format!(
        "{REPOSITORY}/issues/new?template={template}&version={}&os={}",
        encode(version),
        encode(system)
    )
}

/// The list of third parties as it was for this version.
fn third_party_url(version: &str) -> String {
    format!("{REPOSITORY}/blob/v{version}/THIRD_PARTY.md")
}

/// Percent-encodes everything but the unreserved characters of a URL.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// "←/→ switches the page · Esc, H or F1 closes this page"; returns the bottom.
fn footer(painter: &Painter, left: f32, y: f32, width: f32, t: &Texts) -> f32 {
    painter.text(
        pos2(left + width / 2.0, y + 4.0),
        Align2::CENTER_TOP,
        format!("{}   ·   {}", t.help_pages_hint, t.help_close),
        FontId::proportional(text::SMALL),
        tokens::MUTED,
    );
    y + 24.0
}

/// The tips: their sections in columns like the shortcuts, each tip a paragraph with a dot in
/// front. Returns the bottom.
fn tips(painter: &Painter, left: f32, y: f32, width: f32, sections: &[TipSection]) -> f32 {
    let columns: Vec<&[TipSection]> = if width >= THREE_COLUMNS {
        balanced(sections, 3)
    } else if width >= TWO_COLUMNS {
        balanced(sections, 2)
    } else {
        vec![sections]
    };
    let gap = 36.0;
    let column_width = (width - gap * (columns.len() - 1) as f32) / columns.len() as f32;
    let mut bottom = y;
    for (i, column) in columns.iter().enumerate() {
        let x = left + i as f32 * (column_width + gap);
        let mut cy = y;
        for (title, paragraphs) in column.iter() {
            let galley = painter.layout_job(theme::overline_job(title, tokens::MUTED));
            painter.galley(pos2(x, cy), galley, tokens::MUTED);
            cy += 22.0;
            for paragraph in paragraphs.iter() {
                cy = bullet(painter, x, cy, column_width, paragraph);
            }
            cy += 14.0;
        }
        bottom = bottom.max(cy);
    }
    bottom
}

/// A paragraph with a dot in front; returns the bottom.
fn bullet(painter: &Painter, x: f32, y: f32, width: f32, text: &str) -> f32 {
    scaled_bullet(painter, pos2(x, y), width, text, 1.0)
}

/// The same `k` times as large.
pub(super) fn scaled_bullet(painter: &Painter, at: Pos2, width: f32, text: &str, k: f32) -> f32 {
    let galley = painter.layout(
        i18n::keep_together(text),
        FontId::proportional(text::BODY * k),
        tokens::TEXT,
        width - 14.0 * k,
    );
    painter.circle_filled(at + vec2(3.0, 9.0) * k, 2.0 * k, tokens::MUTED);
    let height = galley.size().y;
    painter.galley(at + vec2(14.0 * k, 0.0), galley, tokens::TEXT);
    at.y + height + 6.0 * k
}

/// The sections in reading order, cut into `columns` columns of about the same height – by
/// their text, not their number, so one long section doesn't make a column run on.
fn balanced(sections: &[TipSection], columns: usize) -> Vec<&[TipSection]> {
    let weight = |(_, paragraphs): &TipSection| {
        1.0 + paragraphs
            .iter()
            .map(|paragraph| 1.0 + paragraph.len() as f32 / 80.0)
            .sum::<f32>()
    };
    let target = sections.iter().map(weight).sum::<f32>() / columns.max(1) as f32;
    let mut out = Vec::new();
    let (mut start, mut filled) = (0, 0.0);
    for (i, section) in sections.iter().enumerate() {
        let w = weight(section);
        // A new column when more than half of this section would land past the target.
        if i > start && out.len() + 1 < columns && filled + w / 2.0 > target {
            out.push(&sections[start..i]);
            (start, filled) = (i, 0.0);
        }
        filled += w;
    }
    out.push(&sections[start..]);
    out
}

/// The sections (their `heights`) cut into `columns` runs in reading order, so that the
/// tallest column is as short as it can be. Returns each column's range of sections.
fn even_columns(heights: &[f32], columns: usize) -> Vec<std::ops::Range<usize>> {
    /// The best cut of `heights[from..]` into `left` columns: the tallest column, the starts.
    fn best(heights: &[f32], from: usize, left: usize) -> (f32, Vec<usize>) {
        let rest: f32 = heights[from..].iter().sum();
        if left <= 1 || heights.len() - from <= 1 {
            return (rest, vec![from]);
        }
        let mut top = (rest, vec![from]);
        let mut first = 0.0;
        for end in from + 1..heights.len() {
            first += heights[end - 1];
            let (tallest, mut starts) = best(heights, end, left - 1);
            let tallest = tallest.max(first);
            if tallest < top.0 {
                starts.insert(0, from);
                top = (tallest, starts);
            }
        }
        top
    }
    if heights.is_empty() {
        return Vec::new();
    }
    let starts = best(heights, 0, columns.max(1)).1;
    starts
        .iter()
        .enumerate()
        .map(|(i, &start)| start..starts.get(i + 1).copied().unwrap_or(heights.len()))
        .collect()
}

/// Section title and its rows; returns the bottom. `draw: false` only measures.
/// One folder of the start screen's list: icon, name over path, its key at the right end. A
/// folder that is gone is greyed out and says why; returns whether it was clicked.
fn recent_row(
    ui: &Ui,
    painter: &Painter,
    row: Rect,
    at: usize,
    path: &Path,
    there: bool,
    t: &Texts,
) -> bool {
    let sense = if there {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(row, Id::unique(("recent-folder", at)), sense);
    if there && response.hovered() {
        painter.rect_filled(row, radius::MD, tokens::HOVER);
    }
    let (strong, muted) = if there {
        (tokens::TEXT, tokens::MUTED)
    } else {
        (tokens::DISABLED, tokens::DISABLED)
    };
    let centre = row.center().y;
    icons::glyph(
        painter,
        pos2(row.left() + 18.0, centre),
        FOLDER_OPEN,
        icons::BAR,
        muted,
    );
    let cap = painter.layout_no_wrap(
        (at + 1).to_string(),
        FontId::proportional(text::SMALL),
        muted,
    );
    let cap_rect = Rect::from_min_size(
        pos2(
            row.right() - 8.0 - cap.size().x - 14.0,
            centre - (cap.size().y + 6.0) / 2.0,
        ),
        cap.size() + vec2(14.0, 6.0),
    );
    painter.rect_filled(cap_rect, radius::SM, tokens::SURFACE_MUTED);
    painter.rect_stroke(
        cap_rect,
        radius::SM,
        Stroke::new(1.0, tokens::LINE),
        StrokeKind::Inside,
    );
    painter.galley(cap_rect.min + vec2(7.0, 3.0), cap, muted);
    let x = row.left() + 38.0;
    let room = cap_rect.left() - 12.0 - x;
    let name = one_line(
        painter,
        crate::recent::name_of(path),
        theme::strong(text::BODY),
        strong,
        room,
    );
    let where_ = one_line(
        painter,
        path.to_string_lossy().into_owned(),
        FontId::proportional(text::SMALL),
        muted,
        room,
    );
    let height = name.size().y + 1.0 + where_.size().y;
    let name_y = centre - height / 2.0;
    let path_y = name_y + name.size().y + 1.0;
    painter.galley(pos2(x, name_y), name, strong);
    painter.galley(pos2(x, path_y), where_, muted);
    if there {
        response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    } else {
        response.on_hover_text(t.welcome_recent_missing);
        false
    }
}

/// `text` in one line of at most `width`, cut with "…" where it is longer.
fn one_line(
    painter: &Painter,
    text: String,
    font: FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text, font, color);
    job.wrap = TextWrapping {
        max_width: width.max(20.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    painter.layout_job(job)
}

/// The start screen's keys in one line – one key cap (`← →` side by side) and a word each –,
/// wrapping where the language is wordier; returns the bottom.
fn key_strip(painter: &Painter, left: f32, top: f32, width: f32, rows: &[HelpRow]) -> f32 {
    let (mut x, mut y) = (left, top);
    let mut line: f32 = 0.0;
    for (keys, what) in rows {
        let cap = painter.layout_no_wrap(
            keys.replace(", ", " "),
            FontId::proportional(text::SMALL),
            tokens::TEXT,
        );
        let label = painter.layout_no_wrap(
            (*what).to_owned(),
            FontId::proportional(text::SMALL),
            tokens::MUTED,
        );
        let cap_size = cap.size() + vec2(14.0, 6.0);
        let label_width = label.size().x;
        if x > left && x + cap_size.x + 6.0 + label_width > left + width {
            x = left;
            y += line + 8.0;
        }
        let rect = Rect::from_min_size(pos2(x, y), cap_size);
        painter.rect_filled(rect, radius::SM, tokens::SURFACE_MUTED);
        painter.rect_stroke(
            rect,
            radius::SM,
            Stroke::new(1.0, tokens::LINE),
            StrokeKind::Inside,
        );
        painter.galley(rect.min + vec2(7.0, 3.0), cap, tokens::TEXT);
        line = line.max(rect.height());
        let label_y = y + (rect.height() - label.size().y) / 2.0;
        painter.galley(pos2(rect.right() + 6.0, label_y), label, tokens::MUTED);
        x = rect.right() + 6.0 + label_width + 14.0;
    }
    y + line
}

fn section(
    painter: &Painter,
    x: f32,
    y: f32,
    width: f32,
    title: &str,
    rows: &[HelpRow],
    draw: bool,
) -> f32 {
    let mut y = y;
    if !title.is_empty() {
        if draw {
            let galley = painter.layout_job(theme::overline_job(title, tokens::MUTED));
            painter.galley(pos2(x, y), galley, tokens::MUTED);
        }
        y += 22.0;
    }
    let keys_width = (width * 0.40).min(190.0);
    for (keys, action) in rows {
        let caps_height = keycaps(painter, pos2(x, y), keys_width, keys, draw);
        let description = painter.layout(
            i18n::keep_together(action),
            FontId::proportional(text::BODY),
            tokens::TEXT,
            width - keys_width - 12.0,
        );
        let description_height = description.size().y;
        if draw {
            painter.galley(
                pos2(x + keys_width + 12.0, y + 3.0),
                description,
                tokens::TEXT,
            );
        }
        y += caps_height.max(description_height + 3.0) + ROW_GAP;
    }
    y
}

/// Keys of one row as key caps, wrapping within `max_width`; returns the height used.
/// `draw: false` only measures.
fn keycaps(painter: &Painter, origin: Pos2, max_width: f32, keys: &str, draw: bool) -> f32 {
    const GAP: f32 = 5.0;
    let (mut x, mut y) = (origin.x, origin.y);
    let mut line_height: f32 = 0.0;
    for key in keys.split(", ") {
        let galley = painter.layout_no_wrap(
            key.to_owned(),
            FontId::proportional(text::SMALL),
            tokens::TEXT,
        );
        let size = galley.size() + vec2(14.0, 6.0);
        if x > origin.x && x + size.x > origin.x + max_width {
            x = origin.x;
            y += line_height + GAP;
        }
        if draw {
            let cap = Rect::from_min_size(pos2(x, y), size);
            painter.rect_filled(cap, 4.0, tokens::SURFACE_MUTED);
            painter.rect_stroke(cap, 4.0, Stroke::new(1.0, tokens::LINE), StrokeKind::Inside);
            painter.galley(cap.min + vec2(7.0, 3.0), galley, tokens::TEXT);
        }
        x += size.x + GAP;
        line_height = line_height.max(size.y);
    }
    y + line_height - origin.y
}

fn header_button(
    ui: &Ui,
    area: Rect,
    tooltip: &str,
    paint: impl FnOnce(&Painter, Pos2, Color32),
) -> bool {
    let response = ui
        .interact(
            area,
            ui.scope_id().with(("help-button", tooltip)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    let painter = ui.painter();
    icons::button_background(painter, area, response.hovered(), false);
    let color = if response.hovered() {
        tokens::ACCENT_STRONG
    } else {
        tokens::MUTED
    };
    paint(painter, area.center(), color);
    response.on_hover_text(tooltip).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{
        Event, Modifiers, MouseWheelSource, MouseWheelUnit, RawInput, Shape, TouchPhase,
    };

    /// The start screen is a small card that fits a 1280 × 720 window without scrolling.
    #[test]
    fn start_screen_fits_a_small_window() {
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0));
        // A full list of folders opened lately, one of them gone.
        let recent: Vec<(PathBuf, bool)> = (0..crate::recent::MAX)
            .map(|i| {
                (
                    PathBuf::from(format!("/Bilder/2026/Ordner mit einem langen Namen {i}")),
                    i != 3,
                )
            })
            .collect();
        for lang in i18n::Lang::ALL {
            let ctx = crate::theme::test_context();
            // The card takes the content height of the previous frame.
            for _ in 0..2 {
                let mut output = ctx.run_ui(
                    RawInput {
                        screen_rect: Some(window),
                        ..Default::default()
                    },
                    |ui| {
                        let setup = Setup {
                            exiftool: false,
                            aesthetics: false,
                        };
                        welcome(ui, window, lang.texts(), setup, &recent);
                    },
                );
                output.textures_delta.clear();
            }
            let content = ctx
                .data(|d| d.get_temp::<f32>(Id::unique(("help-height", true, Page::Keys))))
                .expect("content height");
            assert!(
                content + 40.0 <= window.height() - 48.0,
                "{lang:?}: start screen needs {content} px"
            );
            // Nothing to scroll: the wheel moves nothing.
            let places = |events: Vec<Event>| {
                let mut output = ctx.run_ui(
                    RawInput {
                        screen_rect: Some(window),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        welcome(ui, window, lang.texts(), Setup::READY, &recent);
                    },
                );
                output.textures_delta.clear();
                let texts = output.shapes.iter().filter_map(|shape| match &shape.shape {
                    Shape::Text(text) => Some(text.pos),
                    _ => None,
                });
                texts.collect::<Vec<Pos2>>()
            };
            // Without the warning line the card takes its new height first.
            for _ in 0..3 {
                places(Vec::new());
            }
            let before = places(vec![Event::PointerMoved(window.center())]);
            for _ in 0..10 {
                places(vec![Event::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta: vec2(0.0, -60.0),
                    phase: TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                    source: MouseWheelSource::Unknown,
                }]);
            }
            assert_eq!(places(Vec::new()), before, "{lang:?}: it scrolled");
        }
    }

    #[test]
    fn the_arrows_go_round_the_pages() {
        assert_eq!(Page::Keys.next(), Page::Gamepad);
        assert_eq!(Page::Gamepad.next(), Page::Tips);
        assert_eq!(Page::Tips.next(), Page::About);
        assert_eq!(Page::About.next(), Page::Keys);
        assert_eq!(Page::Keys.prev(), Page::About);
        for page in Page::ALL {
            assert_eq!(page.next().prev(), page);
        }
    }

    /// The forms get the version and the system – nothing else, and encoded.
    #[test]
    fn a_report_carries_version_and_system() {
        assert_eq!(
            issue_url("bug_report.yml", "1.8.1", "Ubuntu 24.04.1 LTS (x86_64)"),
            "https://github.com/fly2nbc-oss/Cerno/issues/new?template=bug_report.yml\
             &version=1.8.1&os=Ubuntu%2024.04.1%20LTS%20%28x86_64%29"
        );
        assert_eq!(encode("Ä&b=c"), "%C3%84%26b%3Dc");
        assert_eq!(
            third_party_url("1.8.1"),
            "https://github.com/fly2nbc-oss/Cerno/blob/v1.8.1/THIRD_PARTY.md"
        );
        assert!(COPYRIGHT.ends_with("fly2nbc-oss"), "{COPYRIGHT}");
    }

    /// Every page – the shortcuts, the tips, the gamepad and About – fits a full HD window without
    /// scrolling, in every language (handed in: tests never switch the language); the
    /// shortcuts also fit 1280 × 800 (`page_height`).
    #[test]
    fn every_page_fits_a_full_hd_window_in_every_language() {
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1080.0));
        for lang in i18n::Lang::ALL {
            for page in Page::ALL {
                let ctx = crate::theme::test_context();
                for _ in 0..2 {
                    let mut output = ctx.run_ui(
                        RawInput {
                            screen_rect: Some(window),
                            ..Default::default()
                        },
                        |ui| {
                            // The longest the update section gets: a newer version's link.
                            let update = UpdateLine {
                                status: (lang.texts().update_newer)("10.10.10"),
                                release: Some((
                                    (lang.texts().cmd_update_download)("10.10.10"),
                                    "https://example.org".to_owned(),
                                )),
                                checking: false,
                            };
                            overlay(ui.ctx(), window, page, lang.texts(), &update, 1.0);
                        },
                    );
                    output.textures_delta.clear();
                }
                let content = ctx
                    .data(|d| d.get_temp::<f32>(Id::unique(("help-height", false, page))))
                    .expect("content height");
                assert!(
                    content + 40.0 <= window.height() - 48.0,
                    "{lang:?} {page:?} needs {content} px"
                );
            }
        }
    }

    /// A shortcut's description is a few words; what it means in detail is in the tips.
    #[test]
    fn shortcut_descriptions_stay_short() {
        for lang in i18n::Lang::ALL {
            let t = lang.texts();
            let rows = t
                .help_keys
                .iter()
                .flat_map(|(_, rows)| rows.iter())
                .chain(&t.welcome_keys);
            for (keys, description) in rows {
                assert!(
                    description.chars().count() <= 40,
                    "{lang:?} {keys}: {description}"
                );
            }
        }
    }

    /// The content height of a help page drawn over `window`.
    fn page_height(window: Rect, lang: i18n::Lang, page: Page) -> f32 {
        let ctx = crate::theme::test_context();
        let update = UpdateLine {
            status: String::new(),
            release: None,
            checking: false,
        };
        for _ in 0..2 {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(window),
                    ..Default::default()
                },
                |ui| {
                    overlay(ui.ctx(), window, page, lang.texts(), &update, 1.0);
                },
            );
            output.textures_delta.clear();
        }
        ctx.data(|d| d.get_temp::<f32>(Id::unique(("help-height", false, page))))
            .expect("content height")
    }

    /// The shortcuts fit a 1280 × 800 window without scrolling, in every language (three
    /// columns there). The test's fonts are egui's own, not Segoe UI: the screen check looks
    /// at the real ones.
    #[test]
    fn the_shortcuts_fit_a_1280_by_800_window() {
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));
        for lang in i18n::Lang::ALL {
            let content = page_height(window, lang, Page::Keys);
            assert!(
                content + 40.0 <= window.height() - 48.0,
                "{lang:?} needs {content} px"
            );
        }
    }

    /// The gamepad's drawing with its labels beside it fits there too, and four tabs fit the
    /// narrowest window.
    #[test]
    fn the_gamepad_page_fits_small_windows() {
        for lang in i18n::Lang::ALL {
            let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));
            let content = page_height(window, lang, Page::Gamepad);
            assert!(
                content + 40.0 <= window.height() - 48.0,
                "{lang:?} needs {content} px"
            );
            let ctx = crate::theme::test_context();
            let t = lang.texts();
            let mut tabs = 0.0;
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                tabs = [
                    t.help_tab_keys,
                    t.help_tab_tips,
                    t.help_tab_pad,
                    t.help_tab_about,
                ]
                .iter()
                .map(|label| {
                    let font = theme::strong(text::BODY);
                    let galley =
                        ui.painter()
                            .layout_no_wrap((*label).to_owned(), font, tokens::TEXT);
                    galley.size().x + 36.0
                })
                .sum();
            });
            output.textures_delta.clear();
            assert!(tabs < 640.0 - 120.0, "{lang:?}: tabs take {tabs} px");
        }
    }

    /// The columns keep the reading order, none is empty, and the tallest is as short as a
    /// cut can make it.
    #[test]
    fn shortcut_columns_are_even_and_keep_the_order() {
        let heights = [3.0, 5.0, 4.0, 4.0, 4.0, 6.0, 3.0, 5.0, 5.0, 5.0];
        assert_eq!(even_columns(&heights, 3), vec![0..4, 4..7, 7..10]);
        assert_eq!(even_columns(&heights, 2), vec![0..5, 5..10]);
        assert_eq!(even_columns(&heights, 1), vec![0..10]);
        assert_eq!(even_columns(&[1.0, 9.0, 1.0], 2), vec![0..1, 1..3]);
        assert_eq!(even_columns(&[2.0], 3), vec![0..1]);
    }

    #[test]
    fn tips_columns_are_balanced_and_keep_the_order() {
        let t = i18n::Lang::En.texts();
        for columns in [2, 3] {
            let split = balanced(&t.help_tips, columns);
            assert_eq!(split.len(), columns);
            assert!(split.iter().all(|column| !column.is_empty()));
            let joined: Vec<_> = split.concat();
            assert_eq!(joined, t.help_tips.to_vec());
        }
    }
}
