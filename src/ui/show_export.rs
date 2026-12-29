//! The photo show as a file: its name, folder, size and format. `Enter` writes it in the
//! background; while one is being written the card shows how far it is.

use std::path::Path;

use eframe::egui::{
    Align, Align2, Context, Id, Key, Label, Layout, Modifiers, ProgressBar, Rect, RichText,
    ScrollArea, TextEdit, Ui, vec2,
};

use super::show::{Choice, segments, small};
use crate::i18n;
use crate::theme::{self, text, tokens};
use crate::ui::modal;

const WIDTH: f32 = 520.0;

pub struct View<'a> {
    /// Without `.mp4`.
    pub name: &'a mut String,
    /// Why the name can't be.
    pub name_error: Option<String>,
    pub folder: &'a Path,
    pub sizes: Vec<Choice>,
    pub codecs: Vec<Choice>,
    /// `2:44 · 60 pictures a second · about 330 MB`.
    pub line: String,
    /// Why it can't start.
    pub blocked: Option<String>,
    /// One is being written: how far it is, 0..=1, and in words.
    pub running: Option<(f32, String)>,
    /// One was written since Cerno started: it can be shown.
    pub written: bool,
}

#[derive(Debug, Default)]
pub struct Output {
    pub size: Option<usize>,
    pub codec: Option<usize>,
    pub pick_folder: bool,
    pub start: bool,
    pub cancel: bool,
    pub reveal: bool,
    /// To the show's card.
    pub back: bool,
}

pub fn show(ctx: &Context, window: Rect, view: &mut View<'_>) -> Output {
    let t = i18n::t();
    let typing = ctx.egui_wants_keyboard_input();
    let (enter, escape, across, down) = ctx.input_mut(|i| {
        let mut key = |key| !typing && i.consume_key(Modifiers::NONE, key);
        let across = i8::from(key(Key::ArrowRight)) - i8::from(key(Key::ArrowLeft));
        let down = key(Key::ArrowDown) | key(Key::ArrowUp);
        (
            i.consume_key(Modifiers::NONE, Key::Enter),
            // In the name's field `Esc` only leaves the field.
            !typing && i.consume_key(Modifiers::NONE, Key::Escape),
            across,
            down,
        )
    });
    let running = view.running.is_some();
    let modal = modal::show(ctx, window, Id::unique("show-export"), WIDTH, |ui| {
        let mut out = Output::default();
        let top_right = ui.max_rect().right_top() + vec2(8.0, -8.0);
        ui.label(
            RichText::new(t.export_title)
                .font(theme::strong(text::VALUE))
                .color(tokens::TEXT),
        );
        out.back = modal::close_button(ui, top_right, t.btn_close);
        ui.add_space(12.0);
        match &view.running {
            Some((done, words)) => {
                ui.label(RichText::new(words).color(tokens::TEXT));
                ui.add_space(8.0);
                ui.add(
                    ProgressBar::new(*done)
                        .desired_height(4.0)
                        .fill(tokens::ACCENT),
                );
                ui.add_space(8.0);
                ui.add(Label::new(small(i18n::keep_together(t.export_goes_on))).wrap());
            }
            None => {
                // In a small window the choices scroll, the buttons stay in sight.
                let height = modal::list_height(ui, window, f32::INFINITY, 84.0);
                ScrollArea::vertical()
                    .max_height(height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| choices(ui, view, &mut out));
            }
        }
        ui.add_space(24.0);
        modal::buttons(ui, |ui| {
            if running {
                out.cancel = ui.add(theme::danger_button(t.export_cancel)).clicked();
            } else {
                let start = theme::primary_button(t.export_start);
                let start = ui.add_enabled(view.blocked.is_none(), start);
                out.start = match &view.blocked {
                    Some(why) => start.on_disabled_hover_text(why),
                    None => start.on_hover_text("Enter"),
                }
                .clicked();
            }
            let back = theme::secondary_button(t.export_back).min_width(100.0);
            out.back |= ui.add(back).clicked();
            if view.written {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    out.reveal = ui.add(theme::secondary_button(t.export_reveal)).clicked();
                });
            }
        });
        out
    });
    let mut out = modal.inner;
    if !running {
        out.start |= enter && view.blocked.is_none();
        let step = |choices: &[Choice], by: i8| {
            let on = choices.iter().position(|choice| choice.on)?;
            let to = on.checked_add_signed(isize::from(by))?;
            choices.get(to).is_some_and(|c| c.enabled).then_some(to)
        };
        if across != 0 {
            out.size = step(&view.sizes, across);
        }
        if down {
            out.codec = step(&view.codecs, 1).or_else(|| step(&view.codecs, -1));
        }
    }
    out.back |= escape || modal.outside;
    out
}

fn choices(ui: &mut Ui, view: &mut View<'_>, out: &mut Output) {
    let t = i18n::t();
    ui.label(small(t.export_name));
    ui.horizontal(|ui| {
        let width = ui.available_width() - 44.0;
        let mut field = TextEdit::singleline(view.name).align(Align2::LEFT_CENTER);
        if view.name_error.is_some() {
            field = field.text_color(tokens::STATUS_ERROR);
        }
        theme::field_scope(ui, |ui| ui.add_sized(vec2(width, theme::CONTROL), field));
        ui.label(RichText::new(".mp4").color(tokens::MUTED));
    });
    // Always its room, so nothing moves while typing.
    let error = view.name_error.as_deref().unwrap_or(" ");
    ui.label(small(error).color(tokens::STATUS_ERROR));
    ui.label(small(t.export_folder));
    ui.horizontal(|ui| {
        ui.set_min_height(theme::COMPACT);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let change = theme::secondary_button(t.show_folder_change).compact();
            out.pick_folder = ui.add(change.min_width(76.0)).clicked();
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let folder = view.folder.to_string_lossy();
                ui.add(Label::new(RichText::new(folder.as_ref()).color(tokens::TEXT)).truncate())
                    .on_hover_text(folder);
            });
        });
    });
    ui.add_space(8.0);
    ui.label(small(t.export_size));
    out.size = segments(ui, "export-size", &view.sizes);
    ui.add_space(8.0);
    ui.label(small(t.export_codec));
    out.codec = segments(ui, "export-codec", &view.codecs);
    ui.add_space(12.0);
    ui.add(Label::new(RichText::new(&view.line).color(tokens::TEXT)).wrap());
    ui.add(Label::new(small(i18n::keep_together(t.export_rights))).wrap());
}
