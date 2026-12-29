//! The photo show's card (`T`): the running preview on the left, on the right what is worth
//! choosing. Everything has a value already, so `Enter` starts it.

use std::path::Path;

use eframe::egui::{
    Align, Align2, Context, FontId, Id, Key, Label, Layout, Modifiers, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, TextEdit, TextureHandle, Ui, pos2, style::ScrollStyle, vec2,
};

use crate::i18n;
use crate::theme::{self, icon, text, tokens};
use crate::ui::{icons, modal};

const WIDTH: f32 = 900.0;
/// The right column is as high as this whatever it shows, so nothing moves on the card.
const HEIGHT: f32 = 354.0;
const PIECES: f32 = 112.0;
const PIECE_ROW: f32 = 24.0;
const SHOT_ROW: f32 = 34.0;
const STRIP: f32 = 34.0;

/// A choice of one among a few.
pub struct Choice {
    pub label: String,
    pub hint: &'static str,
    pub on: bool,
    pub enabled: bool,
}

pub struct PieceRow {
    pub name: String,
    /// `3:42 · 104 BPM`, or what is wrong with it.
    pub info: String,
    pub ticked: bool,
    pub readable: bool,
}

/// A photo that is not in the show, or was put in by hand.
pub struct ShotRow {
    pub shot: usize,
    pub name: String,
    pub why: &'static str,
    pub ticked: bool,
    pub thumb: Option<TextureHandle>,
}

pub struct View<'a> {
    pub from: Vec<Choice>,
    pub styles: Vec<Choice>,
    pub tempos: Vec<Choice>,
    pub sounds: Vec<Choice>,
    /// The music folder, once one is chosen.
    pub folder: Option<&'a Path>,
    pub pieces: Vec<PieceRow>,
    /// `7:45 · 126 of 180 photos · 12 videos`.
    pub line: String,
    /// What else there is to say: the piece proposed, the music repeated.
    pub note: Option<String>,
    /// The note proposes a piece: a button adds it.
    pub proposes: bool,
    pub left_out: usize,
    /// The list of the photos left out, while it is open.
    pub shots: Option<Vec<ShotRow>>,
    pub title: &'a mut String,
    /// Why it can't start.
    pub blocked: Option<&'static str>,
}

/// What was chosen this frame.
#[derive(Debug, Default)]
pub struct Output {
    pub from: Option<usize>,
    pub style: Option<usize>,
    pub tempo: Option<usize>,
    pub sound: Option<usize>,
    pub pick_folder: bool,
    pub piece: Option<usize>,
    pub add: bool,
    pub shot: Option<usize>,
    pub list: bool,
    pub start: bool,
    pub close: bool,
}

/// Draws the card; `paint` draws the preview into the first room and the strip into the second.
pub fn show(
    ctx: &Context,
    window: Rect,
    view: &mut View<'_>,
    paint: impl FnOnce(&Ui, Rect, Rect),
) -> Output {
    let t = i18n::t();
    let typing = ctx.egui_wants_keyboard_input();
    let (enter, escape, t_key, l_key, left, right) = ctx.input_mut(|i| {
        let mut key = |key| !typing && i.consume_key(Modifiers::NONE, key);
        let (t_key, l_key) = (key(Key::T), key(Key::L));
        let (left, right) = (key(Key::ArrowLeft), key(Key::ArrowRight));
        (
            i.consume_key(Modifiers::NONE, Key::Enter),
            // In the title field `Esc` only leaves the field.
            !typing && i.consume_key(Modifiers::NONE, Key::Escape),
            t_key,
            l_key,
            left,
            right,
        )
    });
    let listing = view.shots.is_some();
    let modal = modal::show(ctx, window, Id::unique("show-card"), WIDTH, |ui| {
        let mut out = Output::default();
        let top_right = ui.max_rect().right_top() + vec2(8.0, -8.0);
        ui.label(
            RichText::new(t.cmd_show)
                .font(theme::strong(text::VALUE))
                .color(tokens::TEXT),
        );
        out.close = modal::close_button(ui, top_right, t.btn_close);
        ui.add_space(12.0);
        let full = ui.available_width();
        let left = (full * 0.52).min(440.0);
        // In a small window the right column scrolls, and the buttons stay in sight.
        let below = 12.0 + theme::CONTROL + 3.0 * ui.spacing().item_spacing.y;
        let height = modal::list_height(ui, window, HEIGHT, below);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(left, height), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left);
                preview(ui, view, paint, &mut out);
            });
            ui.add_space(16.0);
            let rest = ui.available_width();
            ui.allocate_ui_with_layout(vec2(rest, height), Layout::top_down(Align::Min), |ui| {
                ui.set_width(rest);
                ui.set_min_height(height);
                match &view.shots {
                    Some(shots) => shot_list(ui, shots, height, &mut out),
                    None if height < HEIGHT => {
                        // Always seen: nothing else says that more follows.
                        ui.spacing_mut().scroll = ScrollStyle::solid();
                        ScrollArea::vertical()
                            .id_salt("show-choices")
                            .max_height(height)
                            .auto_shrink([false, false])
                            .show(ui, |ui| choices(ui, view, &mut out));
                    }
                    None => choices(ui, view, &mut out),
                }
            });
        });
        ui.add_space(12.0);
        modal::buttons(ui, |ui| {
            let start = ui.add_enabled(view.blocked.is_none(), theme::primary_button(t.show_start));
            let start = match view.blocked {
                Some(why) => start.on_disabled_hover_text(why),
                None => start.on_hover_text("Enter"),
            };
            out.start = start.clicked();
            if ui.add(theme::secondary_button(t.btn_cancel)).clicked() {
                out.close = true;
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let keys = if listing {
                    t.show_keys_list
                } else {
                    t.show_keys
                };
                ui.add(Label::new(small(keys)).truncate());
            });
        });
        out
    });
    let mut out = modal.inner;
    out.start |= enter && view.blocked.is_none();
    // `L`: the photos left out.
    out.list |= l_key && (listing || view.left_out > 0);
    // `Esc` and `T` leave the list of the photos first.
    if escape || t_key {
        if listing {
            out.list = true;
        } else {
            out.close = true;
        }
    }
    out.close |= modal.outside;
    if (left || right)
        && let Some(on) = view.styles.iter().position(|style| style.on)
    {
        let count = view.styles.len();
        out.style = Some((on + if right { 1 } else { count - 1 }) % count);
    }
    out
}

fn small(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .font(FontId::proportional(text::SMALL))
        .color(tokens::MUTED)
}

fn preview(ui: &mut Ui, view: &View<'_>, paint: impl FnOnce(&Ui, Rect, Rect), out: &mut Output) {
    let t = i18n::t();
    let width = ui.available_width();
    // What the strip and the two lines below take, with the room between them.
    let rest = STRIP + 2.0 * theme::COMPACT + 20.0 + 3.0 * ui.spacing().item_spacing.y;
    let high = (width * 9.0 / 16.0).min((ui.max_rect().height() - rest).max(72.0));
    let (room, _) = ui.allocate_exact_size(vec2(width, high), Sense::hover());
    let picture = Rect::from_center_size(room.center(), vec2(high * 16.0 / 9.0, high));
    ui.add_space(8.0);
    let (strip, _) = ui.allocate_exact_size(vec2(width, STRIP), Sense::hover());
    paint(ui, picture, strip);
    ui.add_space(8.0);
    let line = |ui: &mut Ui| {
        ui.add(Label::new(RichText::new(&view.line).color(tokens::TEXT)).truncate());
    };
    ui.horizontal(|ui| {
        ui.set_min_height(theme::COMPACT);
        if view.left_out == 0 && view.shots.is_none() {
            return line(ui);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = if view.shots.is_some() {
                t.show_back.to_owned()
            } else {
                (t.show_left_out)(view.left_out)
            };
            let button = theme::secondary_button(&label).compact().min_width(110.0);
            out.list = ui
                .add(button)
                .on_hover_text(format!("{} (L)", t.show_left_hint))
                .clicked();
            // What is left of the line, so it ends before the button.
            ui.with_layout(Layout::left_to_right(Align::Center), line);
        });
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.set_min_height(theme::COMPACT);
        if let Some(note) = &view.note {
            let room = ui.available_width() - if view.proposes { 110.0 } else { 0.0 };
            ui.scope(|ui| {
                ui.set_max_width(room.max(60.0));
                ui.add(Label::new(small(note)).truncate())
                    .on_hover_text(note);
            });
            if view.proposes {
                out.add = ui
                    .add(
                        theme::secondary_button(t.show_add)
                            .compact()
                            .min_width(100.0),
                    )
                    .clicked();
            }
        }
    });
}

/// A row of choices under its name; the one chosen, by index.
fn row(ui: &mut Ui, name: &str, choices: &[Choice]) -> Option<usize> {
    ui.label(small(name));
    let chosen = segments(ui, name, choices);
    ui.add_space(8.0);
    chosen
}

/// The design system's segment switch: one frame round the group, only the one chosen filled.
/// It takes no keyboard focus.
fn segments(ui: &mut Ui, salt: &str, choices: &[Choice]) -> Option<usize> {
    const INSET: f32 = 2.0;
    const PAD: f32 = 10.0;
    let room = ui.available_width();
    let widths = |ui: &Ui, size: f32| -> Vec<f32> {
        let font = FontId::proportional(size);
        let width = |choice: &Choice| {
            let text = choice.label.clone();
            let galley = ui
                .painter()
                .layout_no_wrap(text, font.clone(), tokens::TEXT);
            galley.size().x.ceil()
        };
        choices.iter().map(width).collect()
    };
    let count = choices.len().max(1) as f32;
    let left = |widths: &[f32]| (room - 2.0 * INSET - widths.iter().sum::<f32>()) / (2.0 * count);
    // Long words in a narrow window: smaller letters before the words touch.
    let (mut size, mut texts) = (text::BODY, widths(ui, text::BODY));
    if left(&texts) < 4.0 {
        (size, texts) = (text::SMALL, widths(ui, text::SMALL));
    }
    let pad = left(&texts).clamp(2.0, PAD);
    let total = texts.iter().map(|width| width + 2.0 * pad).sum::<f32>() + 2.0 * INSET;
    let group_size = vec2(total, theme::COMPACT + 2.0 * INSET);
    let (group, _) = ui.allocate_exact_size(group_size, Sense::hover());
    let line = Stroke::new(1.0, tokens::LINE);
    let painter = ui.painter().clone();
    painter.rect_stroke(group, theme::radius::LG, line, StrokeKind::Inside);
    let mut chosen = None;
    let mut x = group.left() + INSET;
    for (i, (choice, width)) in choices.iter().zip(&texts).enumerate() {
        let part = vec2(width + 2.0 * pad, theme::COMPACT);
        let rect = Rect::from_min_size(pos2(x, group.top() + INSET), part);
        x = rect.right();
        let id = ui.scope_id().with((salt, i));
        let response = ui
            .interact(rect, id, Sense::CLICK)
            .on_hover_text(choice.hint);
        let color = if !choice.enabled {
            tokens::DISABLED
        } else if choice.on {
            tokens::ACCENT_STRONG
        } else {
            tokens::TEXT
        };
        if choice.on {
            let edge = if choice.enabled {
                tokens::ACCENT
            } else {
                tokens::LINE
            };
            let fill = if choice.enabled {
                tokens::ACCENT_SUBTLE
            } else {
                tokens::SURFACE_MUTED
            };
            let edge = Stroke::new(1.0, edge);
            painter.rect(rect, theme::radius::MD, fill, edge, StrokeKind::Inside);
        } else if choice.enabled && response.hovered() {
            painter.rect_filled(rect, theme::radius::MD, tokens::SURFACE_PRESSED);
        }
        let font = FontId::proportional(size);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            &choice.label,
            font,
            color,
        );
        if response.clicked() && choice.enabled && !choice.on {
            chosen = Some(i);
        }
    }
    chosen
}

/// A whole row that can be clicked: lit under the pointer. Its content follows on top.
fn clickable(ui: &Ui, rect: Rect, id: impl eframe::egui::AsIdSalt, enabled: bool) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(id), Sense::CLICK);
    if enabled && response.contains_pointer() {
        ui.painter()
            .rect_filled(rect, theme::radius::MD, tokens::SURFACE_PRESSED);
    }
    enabled && response.clicked()
}

fn choices(ui: &mut Ui, view: &mut View<'_>, out: &mut Output) {
    let t = i18n::t();
    out.from = row(ui, t.show_photos, &view.from);
    ui.horizontal(|ui| {
        ui.set_min_height(theme::COMPACT);
        ui.label(small(t.show_music));
        if let Some(folder) = &view.folder {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let change = theme::secondary_button(t.show_folder_change)
                    .compact()
                    .min_width(76.0);
                out.pick_folder = ui.add(change).clicked();
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let (mark, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                    let center = mark.center();
                    icons::glyph(ui.painter(), center, icon::FOLDER, 14.0, tokens::MUTED);
                    // The name alone: a long path would show its beginning only.
                    let name = folder.file_name().unwrap_or(folder.as_os_str());
                    ui.add(Label::new(name.to_string_lossy()).truncate())
                        .on_hover_text(folder.to_string_lossy());
                });
            });
        }
    });
    let (room, _) = ui.allocate_exact_size(vec2(ui.available_width(), PIECES), Sense::hover());
    ui.painter()
        .rect_filled(room, theme::radius::MD, tokens::SURFACE);
    let mut inner = ui.new_child(
        eframe::egui::UiBuilder::new()
            .max_rect(room.shrink2(vec2(8.0, 4.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    if view.pieces.is_empty() {
        inner.add_space(16.0);
        inner.vertical_centered(|ui| {
            if view.folder.is_none() {
                out.pick_folder = ui
                    .add(theme::secondary_button(t.show_folder_pick))
                    .clicked();
            } else {
                ui.label(RichText::new(t.show_folder_empty).color(tokens::MUTED));
            }
            ui.add_space(6.0);
            ui.label(small(t.show_drop));
        });
    } else {
        inner.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical()
            .id_salt("show-pieces")
            .auto_shrink([false, false])
            .show_rows(&mut inner, PIECE_ROW, view.pieces.len(), |ui, range| {
                for i in range {
                    if piece(ui, &view.pieces[i], i) {
                        out.piece = Some(i);
                    }
                }
            });
    }
    ui.add_space(8.0);
    out.style = row(ui, t.show_style, &view.styles);
    out.tempo = row(ui, t.show_tempo, &view.tempos);
    ui.horizontal_top(|ui| {
        let half = (ui.available_width() - 16.0) / 2.0;
        ui.vertical(|ui| {
            ui.set_width(half);
            ui.label(small(t.show_name));
            theme::field_scope(ui, |ui| {
                ui.add_sized(
                    vec2(half, theme::CONTROL),
                    TextEdit::singleline(view.title).align(Align2::LEFT_CENTER),
                )
            })
            .on_hover_text(t.show_name_hint);
        });
        ui.add_space(8.0);
        ui.vertical(|ui| {
            out.sound = row(ui, t.show_sound, &view.sounds);
        });
    });
}

/// A piece: its tick, its name, its length and tempo at the right edge.
fn piece(ui: &mut Ui, piece: &PieceRow, index: usize) -> bool {
    let size = vec2(ui.available_width(), PIECE_ROW);
    let row = Rect::from_min_size(ui.cursor().min, size);
    let clicked = clickable(ui, row, ("piece", index), piece.readable);
    let ticked = ui.allocate_ui_with_layout(
        vec2(ui.available_width(), PIECE_ROW),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.add_space(8.0);
            ui.add(Label::new(small(&piece.info)).selectable(false));
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let mut ticked = piece.ticked;
                ui.add_enabled_ui(piece.readable, |ui| {
                    ui.style_mut().wrap_mode = Some(eframe::egui::TextWrapMode::Truncate);
                    ui.checkbox(&mut ticked, &piece.name).clicked()
                })
                .inner
            })
            .inner
        },
    );
    clicked || ticked.inner
}

fn shot_list(ui: &mut Ui, shots: &[ShotRow], height: f32, out: &mut Output) {
    let t = i18n::t();
    ui.label(small(t.show_left_hint));
    ui.add_space(4.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    ScrollArea::vertical()
        .id_salt("show-left-out")
        .max_height(height - 24.0)
        .auto_shrink([false, false])
        .show_rows(ui, SHOT_ROW, shots.len(), |ui, range| {
            for shot in &shots[range] {
                let size = vec2(ui.available_width(), SHOT_ROW);
                let row = Rect::from_min_size(ui.cursor().min, size);
                if clickable(ui, row, ("shot", shot.shot), true) {
                    out.shot = Some(shot.shot);
                }
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), SHOT_ROW),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let mut ticked = shot.ticked;
                        if ui.checkbox(&mut ticked, "").clicked() {
                            out.shot = Some(shot.shot);
                        }
                        let (rect, _) = ui.allocate_exact_size(vec2(44.0, 30.0), Sense::hover());
                        if let Some(thumb) = &shot.thumb {
                            cover(ui.painter(), rect, thumb);
                        }
                        ui.vertical(|ui| {
                            ui.add_space(2.0);
                            ui.add(Label::new(&shot.name).truncate().selectable(false));
                            ui.add(Label::new(small(shot.why)).truncate().selectable(false));
                        });
                    },
                );
            }
        });
}

/// `texture` filling `rect`, its middle in sight.
pub fn cover(painter: &eframe::egui::Painter, rect: Rect, texture: &TextureHandle) {
    let size = texture.size_vec2();
    let scale = (rect.width() / size.x).max(rect.height() / size.y);
    let share = rect.size() / (size * scale);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), share);
    painter.image(texture.id(), rect, uv, eframe::egui::Color32::WHITE);
}
