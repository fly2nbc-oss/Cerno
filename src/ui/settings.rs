//! The settings (`Ctrl+,`): one card, its sections on the left, on the right the section with a
//! sentence below each switch. Everything applies at once. The card keeps its size whatever
//! section shows, so nothing moves under the pointer.

use eframe::egui::{
    Align, Align2, Context, CursorIcon, FontId, Id, InputState, Key, Label, Layout, Modifiers,
    Rect, RichText, ScrollArea, Sense, Ui, UiBuilder, pos2, vec2,
};

use crate::analysis::Status;
use crate::i18n;
use crate::theme::{self, radius, text, tokens};
use crate::ui::about::{about, link};
use crate::ui::models::{self, ExifToolRow, IndexRow, ModelsOutput};
use crate::ui::palette::{self, Row};
use crate::ui::show::{Choice, segments};
use crate::ui::{icons, modal};

const WIDTH: f32 = 760.0;
/// The room of the sections and their content – *About Cerno* fits; in a low window what there is.
const HEIGHT: f32 = 510.0;
const NAV: f32 = 168.0;
const NAV_ROW: f32 = 32.0;
const GAP: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Section {
    #[default]
    General,
    Photos,
    Marking,
    Models,
    /// ExifTool, the index, where the data is.
    Data,
    /// About Cerno (`I`).
    About,
}

impl Section {
    pub const ALL: [Self; 6] = [
        Self::General,
        Self::Photos,
        Self::Marking,
        Self::Models,
        Self::Data,
        Self::About,
    ];

    fn name(self) -> &'static str {
        let t = i18n::t();
        match self {
            Self::General => t.settings_general,
            Self::Photos => t.settings_photos,
            Self::Marking => t.settings_marking,
            Self::Models => t.menu_models,
            Self::Data => t.settings_data,
            Self::About => t.settings_about,
        }
    }

    /// The one `steps` further, staying at the ends.
    fn step(self, steps: isize) -> Self {
        let at = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[at.saturating_add_signed(steps).min(Self::ALL.len() - 1)]
    }
}

/// Below the update switch: the state of the check, and a newer version's link (its label, its
/// page).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateLine {
    pub status: String,
    pub release: Option<(String, String)>,
    /// A check runs: *Check now* waits.
    pub checking: bool,
}

/// What the card shows; a row's hint is the sentence below it.
pub struct View<'a, A> {
    pub section: Section,
    /// One of them ticked.
    pub languages: Vec<Row<A>>,
    /// The switches of *General*, *Photos*, *Rating* and *AI models*.
    pub switches: Vec<Row<A>>,
    /// Shown in *General*, below the update switch – its last one.
    pub update: &'a UpdateLine,
    pub status: &'a Status,
    pub exiftool: &'a ExifToolRow,
    pub index: &'a IndexRow,
}

#[derive(Debug)]
pub struct Output<A> {
    pub close: bool,
    /// Another section was chosen.
    pub section: Option<Section>,
    pub run: Option<A>,
    /// *Check now*.
    pub check_updates: bool,
    pub models: ModelsOutput,
}

pub fn show<A: Copy>(ctx: &Context, window: Rect, view: &View<'_, A>) -> Output<A> {
    let (escape, steps) = ctx.input_mut(|i| {
        let mut take = |key| InputState::count_and_consume_key(i, Modifiers::NONE, key) as isize;
        let (up, down) = (take(Key::ArrowUp), take(Key::ArrowDown));
        (take(Key::Escape) > 0, down - up)
    });
    let modal = modal::show(ctx, window, Id::unique("settings"), WIDTH, |ui| {
        content(ui, window, view)
    });
    let mut out = modal.inner;
    out.close |= escape || modal.outside;
    if steps != 0 {
        out.section = Some(view.section.step(steps));
    }
    out.section = out.section.filter(|section| *section != view.section);
    out
}

fn content<A: Copy>(ui: &mut Ui, window: Rect, view: &View<'_, A>) -> Output<A> {
    let t = i18n::t();
    let mut out = Output {
        close: false,
        section: None,
        run: None,
        check_updates: false,
        models: ModelsOutput::default(),
    };
    let top_right = ui.max_rect().right_top() + vec2(8.0, -8.0);
    ui.label(
        RichText::new(t.menu_settings)
            .font(theme::strong(text::VALUE))
            .color(tokens::TEXT),
    );
    out.close = modal::close_button(ui, top_right, t.btn_close);
    ui.add_space(14.0);

    let height = modal::list_height(ui, window, HEIGHT, 0.0);
    let (room, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    out.section = navigation(ui, room, view.section, |section| needs_doing(view, section));
    ui.painter().vline(
        room.left() + NAV + GAP / 2.0,
        room.y_range(),
        (1.0, tokens::LINE),
    );
    let right = Rect::from_min_max(pos2(room.left() + NAV + GAP, room.top()), room.max);
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(right)
            .layout(Layout::top_down(Align::Min)),
    );
    // Each section scrolls for itself and only when it doesn't fit.
    ScrollArea::vertical()
        .id_salt(("settings-section", view.section.name()))
        .max_height(height)
        .auto_shrink([false, false])
        .show(&mut child, |ui| section(ui, view, &mut out));
    out
}

/// Something is missing there: ExifTool (*Data*) or an aesthetics model (*AI models*). Its row
/// gets a dot, so the list says where to look (the review of 2027-01-01).
fn needs_doing<A>(view: &View<'_, A>, section: Section) -> bool {
    match section {
        Section::Models => !view.status.missing().is_empty(),
        Section::Data => matches!(
            view.exiftool,
            ExifToolRow::Missing { .. } | ExifToolRow::TooOld { .. }
        ),
        _ => false,
    }
}

/// The sections, a dot where something is missing; the one clicked.
fn navigation(
    ui: &Ui,
    room: Rect,
    current: Section,
    needs_doing: impl Fn(Section) -> bool,
) -> Option<Section> {
    let mut clicked = None;
    // In a very low window the rows come closer, so the last one stays in sight.
    let step = (NAV_ROW + 4.0).min(room.height() / Section::ALL.len() as f32);
    for (i, section) in Section::ALL.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(room.left(), room.top() + i as f32 * step),
            vec2(NAV, NAV_ROW.min(step)),
        );
        let response = ui
            .interact(rect, ui.scope_id().with(("section", i)), Sense::CLICK)
            .on_hover_cursor(CursorIcon::PointingHand);
        let on = section == current;
        let fill = if on {
            Some(tokens::ACCENT_SUBTLE)
        } else {
            response.hovered().then_some(tokens::HOVER)
        };
        if let Some(fill) = fill {
            ui.painter().rect_filled(rect, radius::MD, fill);
        }
        ui.painter().text(
            pos2(rect.left() + 12.0, rect.center().y),
            Align2::LEFT_CENTER,
            section.name(),
            FontId::proportional(text::BODY),
            tokens::TEXT,
        );
        if needs_doing(section) {
            ui.painter().circle_filled(
                pos2(rect.right() - 14.0, rect.center().y),
                4.0,
                tokens::STATUS_WARN,
            );
        }
        if response.clicked() {
            clicked = Some(section);
        }
    }
    clicked
}

fn section<A: Copy>(ui: &mut Ui, view: &View<'_, A>, out: &mut Output<A>) {
    match view.section {
        Section::Models => {
            models::models(ui, view.status, &mut out.models);
            ui.add_space(20.0);
            for (i, row) in view.switches.iter().enumerate() {
                out.run = out.run.or(switch(ui, i, row));
            }
        }
        Section::Data => {
            models::data(ui, view.exiftool, view.index, &mut out.models);
        }
        Section::About => about(ui),
        Section::General | Section::Photos | Section::Marking => {
            if view.section == Section::General {
                // In line with the switches' boxes.
                out.run = ui
                    .horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space(9.0);
                        ui.vertical(|ui| languages(ui, &view.languages)).inner
                    })
                    .inner;
                ui.add_space(20.0);
            }
            for (i, row) in view.switches.iter().enumerate() {
                out.run = out.run.or(switch(ui, i, row));
            }
            if view.section == Section::General {
                out.check_updates = update(ui, view.update);
            }
        }
    }
}

fn languages<A: Copy>(ui: &mut Ui, rows: &[Row<A>]) -> Option<A> {
    ui.label(
        RichText::new(i18n::t().menu_language)
            .font(FontId::proportional(text::BODY))
            .color(tokens::TEXT),
    );
    ui.add_space(6.0);
    let choices: Vec<Choice> = rows
        .iter()
        .map(|row| Choice {
            label: row.label.clone(),
            hint: "",
            on: row.mark == palette::Mark::Choice(true),
            enabled: true,
        })
        .collect();
    segments(ui, "language", &choices)
        .and_then(|i| rows.get(i))
        .map(|row| row.action)
}

/// *Check now*, where the check stands and a newer version's page. The button comes first: the
/// state's length changes with a click. `true`: clicked.
fn update(ui: &mut Ui, update: &UpdateLine) -> bool {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 8.0);
        ui.add_space(30.0);
        let button = theme::secondary_button(i18n::t().update_check_now);
        let clicked = ui.add_enabled(!update.checking, button).clicked();
        ui.add_space(14.0);
        ui.label(muted(&update.status).color(tokens::TEXT));
        if let Some((label, url)) = &update.release {
            ui.add_space(14.0);
            ui.add(link(label, url));
        }
        clicked
    })
    .inner
}

/// A switch with its sentence – or why it can't be used now – below it.
fn switch<A: Copy>(ui: &mut Ui, index: usize, row: &Row<A>) -> Option<A> {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
    // The sentence stands below: no tooltip that says it again.
    let bare = Row {
        hint: None,
        ..row.clone()
    };
    let id = ui.scope_id().with(("switch", index));
    let clicked = palette::bar_row(ui, rect, id, &bare, false, false).clicked;
    if let Some(sentence) = row.disabled.or(row.hint) {
        ui.horizontal_top(|ui| {
            ui.add_space(30.0);
            ui.vertical(|ui| {
                ui.set_width(width - 40.0);
                ui.add(Label::new(muted(sentence)).wrap());
            });
        });
    }
    ui.add_space(14.0);
    (clicked && row.disabled.is_none()).then_some(row.action)
}

/// An explaining sentence.
pub(super) fn muted(sentence: &str) -> RichText {
    RichText::new(i18n::keep_together(sentence))
        .font(FontId::proportional(text::BODY))
        .color(tokens::MUTED)
}

/// A folder's name and path, with a button that copies the path.
pub(super) fn folder(ui: &mut Ui, name: &str, path: &std::path::Path) {
    let t = i18n::t();
    let shown = path.display().to_string();
    ui.label(muted(name));
    ui.horizontal(|ui| {
        let button = 24.0;
        let width = (ui.available_width() - button - 8.0).max(40.0);
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            let path = RichText::new(&shown).font(FontId::proportional(text::SMALL));
            ui.add(Label::new(path.color(tokens::TEXT)).wrap());
        });
        icons::copy_button(
            ui,
            vec2(button, button),
            Id::unique(("path-copied", name)),
            &shown,
            t.copy_path,
            t.path_copied,
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sections_end_at_both_ends() {
        assert_eq!(Section::General.step(-1), Section::General);
        assert_eq!(Section::General.step(1), Section::Photos);
        assert_eq!(Section::About.step(1), Section::About);
        assert_eq!(Section::About.step(-5), Section::General);
    }

    /// No section moves the card: its height is the same in each, whatever it holds.
    #[test]
    fn the_card_keeps_its_height() {
        use eframe::egui::RawInput;
        let ctx = theme::test_context();
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 800.0));
        let status = models::tests::status(
            crate::analysis::ModelState::Missing,
            crate::analysis::ModelState::Missing,
        );
        let exiftool = ExifToolRow::Missing {
            download: true,
            command: None,
        };
        // The longest the update line gets: a newer version's link.
        let update = UpdateLine {
            status: (i18n::t().update_newer)("10.10.10"),
            release: Some((
                (i18n::t().cmd_update_download)("10.10.10"),
                "https://example.org".to_owned(),
            )),
            checking: false,
        };
        let mut heights = Vec::new();
        for section in Section::ALL {
            for _ in 0..3 {
                let view = View {
                    section,
                    languages: vec![Row::new(0, "English", None).choice(true)],
                    switches: vec![Row::new(1, "A switch", None).toggle(true).hint("Why"); 3],
                    update: &update,
                    status: &status,
                    exiftool: &exiftool,
                    index: &IndexRow::default(),
                };
                let input = RawInput {
                    screen_rect: Some(window),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    show(ui.ctx(), window, &view);
                });
                output.textures_delta.clear();
            }
            let id = Id::unique("settings").with("height");
            heights.push(ctx.data(|d| d.get_temp::<f32>(id)).expect("a card"));
        }
        assert!(
            heights.iter().all(|h| (h - heights[0]).abs() < 0.5),
            "{heights:?}"
        );
    }
}
