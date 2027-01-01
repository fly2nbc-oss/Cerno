//! Side panel with analysis values of the current photo. Each row explains itself when the
//! pointer rests on it; only the CLIP attributes fold out (they are further values).

use std::path::Path;

use eframe::egui::{
    Align, Color32, CursorIcon, FontId, Hyperlink, Id, Label, Layout, Rect, Response, RichText,
    ScrollArea, Sense, Stroke, Ui, UiBuilder, vec2,
};

use crate::analysis::{ModelState, Status, aesthetic, exposure};
use crate::db::Scores;
use crate::histogram::RgbHistogram;
use crate::i18n;
use crate::library;
use crate::metadata;
use crate::overlay;
use crate::playback::MediaInfo;
use crate::raw;
use crate::theme::{self, text, tokens};
use crate::ui::{icons, video_controls};
use crate::view::{self, CameraPick};

pub const WIDTH: f32 = 320.0;
const PAD: f32 = 16.0;
const BAR_HEIGHT: f32 = 4.0;
const ROW_INNER: f32 = 6.0;
const HIST_HEIGHT: f32 = 72.0;

/// `Tab` shows or hides the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailsMode {
    Off,
    On,
}

impl DetailsMode {
    pub fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "off" => Some(Self::Off),
            "on" => Some(Self::On),
            _ => None,
        }
    }
}

/// What the panel shows: the analysis values, what acts on the photo (*Edit*, CER-89) or the
/// photo's comment and keywords (`Ctrl+Tab` steps between them). Its faces are `F8`'s grid over the photo – the faces tab is gone since
/// 1.10, a saved `faces` opens the values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailsTab {
    Values,
    /// What acts on the photo shown: the rows that were the menu's *This photo* (CER-89).
    Edit,
    Description,
}

impl DetailsTab {
    pub const ALL: [Self; 3] = [Self::Values, Self::Edit, Self::Description];

    /// The tab to the right (`Ctrl+Tab`), from the last one round to the first.
    pub fn next(self) -> Self {
        let at = Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }

    /// The tab to the left (`Ctrl+Shift+Tab`).
    pub fn prev(self) -> Self {
        let at = Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0);
        Self::ALL[(at + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Values => "values",
            Self::Edit => "edit",
            Self::Description => "description",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tab| tab.id() == id)
    }
}

/// Height of the tab strip at the top of the panel.
pub const TABS_HEIGHT: f32 = 34.0;

/// The tabs at the top of the panel. Returns another tab when it was clicked.
pub fn tabs(ui: &mut Ui, rect: Rect, current: DetailsTab) -> Option<DetailsTab> {
    let t = i18n::t();
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, tokens::SURFACE);
    let line = Stroke::new(1.0, tokens::LINE);
    painter.vline(rect.left() + 0.5, rect.y_range(), line);
    painter.hline(rect.x_range(), rect.bottom() - 0.5, line);
    let labels = DetailsTab::ALL.map(|tab| match tab {
        DetailsTab::Values => t.tab_values,
        DetailsTab::Edit => t.tab_edit,
        DetailsTab::Description => t.tab_description,
    });
    let index = DetailsTab::ALL
        .iter()
        .position(|tab| *tab == current)
        .unwrap_or(0);
    crate::ui::tabs::strip(
        ui,
        rect,
        &labels,
        index,
        Id::unique("details-tab"),
        crate::ui::tabs::Widths::Equal,
    )
    .and_then(|i| DetailsTab::ALL.get(i).copied())
}

pub struct Details<'a> {
    /// The photo's file: the button in the File section's title copies its path.
    pub path: &'a Path,
    pub scores: Option<Scores>,
    pub personal: Option<f32>,
    /// The whole frame and the eyes on their fixed scales (`view::Sharpness`), 0..=1.
    pub frame_sharpness: Option<f32>,
    pub eyes_sharpness: Option<f32>,
    pub attributes: Option<[f32; 6]>,
    pub histogram: Option<&'a RgbHistogram>,
    pub status: &'a Status,
    /// Original size in pixels and how long the display image took to load.
    pub file: Option<([u32; 2], u128)>,
    /// The file's size in bytes – photos and videos.
    pub file_bytes: Option<u64>,
    /// A JPEG's estimated quality and chroma subsampling.
    pub jpeg: Option<crate::jpeg_info::JpegInfo>,
    /// A RAW file: the pixels, the histogram and the exposure are its embedded JPEG preview's.
    pub raw_preview: bool,
    /// GPS position (latitude, longitude) from the EXIF data.
    pub position: Option<(f64, f64)>,
    /// A video's streams (`playback::probe`): shown instead of the size and load time.
    pub media: Option<&'a MediaInfo>,
    /// The file is a video: it gets no analysis, so only the File section shows.
    pub video: bool,
    /// What the check overlay shows; its eye is lit in that section.
    pub overlay: overlay::Mode,
    /// The photo's camera, when the analysis knows it: a row in File with the camera filter's
    /// button.
    pub camera: Option<CameraRow>,
}

/// Details › File's camera row: the camera as the filter bar's camera box names it, and the
/// button beside it that shows only its photos.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraRow {
    pub label: String,
    /// What the button chooses: the model, or the body when the model is split.
    pub pick: CameraPick,
    /// The camera filter shows only this camera now; a click shows every camera again.
    pub on: bool,
    /// Why the button takes no click (one camera in the folder).
    pub blocked: Option<&'static str>,
}

struct Value {
    text: String,
    fill: Option<f32>,
    warn: bool,
}

impl Value {
    fn score(text: String, fill: f32) -> Self {
        Self {
            text,
            fill: Some(fill),
            warn: false,
        }
    }

    /// A share of 0..=1 as `62 %` with its bar.
    fn percent(share: f32) -> Self {
        Self::score(format!("{:.0} %", share * 100.0), share)
    }

    fn note(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            fill: None,
            warn: false,
        }
    }
}

/// What a click in the panel asks for.
#[derive(Default)]
pub struct Output {
    /// The overlay an eye asks for (a lit eye turns it off).
    pub overlay: Option<overlay::Mode>,
    /// The File title's folder button: show the file in the file manager.
    pub reveal: bool,
    /// The camera row's button: only this camera's photos, or (while on) every camera again.
    pub camera: bool,
}

/// Draws the panel. `attributes_open`: the CLIP attributes are folded out (a click on their
/// row toggles it).
pub fn draw(ui: &mut Ui, rect: Rect, d: &Details<'_>, attributes_open: &mut bool) -> Output {
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, tokens::SURFACE);
    painter.vline(
        rect.left() + 0.5,
        rect.y_range(),
        Stroke::new(1.0, tokens::LINE),
    );

    let mut panel = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("details"));
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(&mut panel, |ui| {
            ui.set_width(rect.width());
            ui.add_space(PAD);
            ui.spacing_mut().item_spacing.y = 4.0;
            // A video's would be its still picture's, whatever plays (the owner's word of
            // 2026-12-29).
            if let Some(hist) = d.histogram.filter(|_| !d.video) {
                histogram(ui, hist, d.raw_preview);
                ui.add_space(8.0);
            }
            let out = content(ui, d, attributes_open);
            ui.add_space(PAD);
            out
        })
        .inner
}

fn content(ui: &mut Ui, d: &Details<'_>, attributes_open: &mut bool) -> Output {
    // A video is never analysed: its score rows would wait for values that never come.
    let overlay = if d.video {
        None
    } else {
        analysis(ui, d, attributes_open)
    };
    let (reveal, camera) = file(ui, d);
    Output {
        overlay,
        reveal,
        camera,
    }
}

/// Aesthetics, For you, sharpness and exposure. Returns the overlay an eye asks for.
fn analysis(ui: &mut Ui, d: &Details<'_>, attributes_open: &mut bool) -> Option<overlay::Mode> {
    let t = i18n::t();
    let scores = d.scores.unwrap_or_default();
    let status = d.status;
    let taste = &status.taste;
    let model_value = |score: Option<f32>, state: &ModelState| match score {
        Some(v) => Value::percent(aesthetic::as_percent(v)),
        None => Value::note(model_note(state)),
    };

    section(ui, t.section_aesthetics);
    metric_row(
        ui,
        t.row_aesthetics,
        match aesthetic::combined(scores.aesthetic, scores.aesthetic25) {
            Some(v) => Value::percent(aesthetic::as_percent(v)),
            None => Value::note(model_note(&status.aesthetics)),
        },
        t.explain_aesthetics,
    );
    metric_row(
        ui,
        t.row_laion,
        model_value(scores.aesthetic, &status.aesthetics),
        t.explain_laion,
    );
    metric_row(
        ui,
        t.row_v25,
        model_value(scores.aesthetic25, &status.v25),
        t.explain_v25,
    );
    attributes(ui, d, attributes_open);

    section(ui, t.row_personal);
    metric_row(
        ui,
        t.row_personal,
        match (d.personal, taste.model) {
            (Some(v), _) => Value::score(format!("{v:.1} ★"), v / 5.0),
            (None, Some(_)) => Value::note(t.note_no_embedding),
            (None, None) => Value::note((t.note_learning)(
                taste.examples,
                crate::analysis::taste::MIN_EXAMPLES,
            )),
        },
        t.explain_personal,
    );

    let mut overlay = None;
    // The eye shows this section on the photo; a lit one turns the overlay off again.
    let mut eye = |ui: &mut Ui, title: &str, mode: overlay::Mode| {
        if section_with_eye(ui, title, d.overlay == mode) {
            overlay = Some(if d.overlay == mode {
                overlay::Mode::Off
            } else {
                mode
            });
        }
    };
    eye(ui, t.section_sharpness, overlay::Mode::Sharpness);
    metric_row(
        ui,
        t.row_frame,
        match d.frame_sharpness {
            Some(p) => Value {
                text: format!("{:.0} %", p * 100.0),
                fill: Some(p),
                warn: scores
                    .sharpness
                    .is_some_and(|raw| raw < view::BLURRY_FRAME_MAX),
            },
            None => Value::note(t.note_analysing),
        },
        t.explain_frame,
    );
    metric_row(
        ui,
        t.row_eyes,
        match (d.eyes_sharpness, scores.faces) {
            (Some(p), _) => Value {
                text: format!("{:.0} %", p * 100.0),
                fill: Some(p),
                warn: view::Sharpness.focus_missed(&scores),
            },
            (None, Some(0)) => Value::note(t.note_no_face),
            (None, Some(n)) => Value::note((t.note_faces_too_small)(n)),
            (None, None) => Value::note(t.note_analysing),
        },
        t.explain_eyes,
    );

    eye(
        ui,
        &of_preview(t.section_exposure, d.raw_preview),
        overlay::Mode::Exposure,
    );
    let clipped = |share: Option<f32>, limit: f32| match share {
        Some(s) => Value {
            text: format!("{:.1} %", s * 100.0),
            fill: Some((s / (limit * 4.0)).min(1.0)),
            warn: s > limit,
        },
        None => Value::note(t.note_analysing),
    };
    metric_row(
        ui,
        t.row_highlights,
        clipped(scores.highlights, exposure::HIGHLIGHTS_WARN),
        t.explain_highlights,
    );
    metric_row(
        ui,
        t.row_shadows,
        clipped(scores.shadows, exposure::SHADOWS_WARN),
        t.explain_shadows,
    );
    overlay
}

/// Size and load time, or a video's streams; the camera with its filter button; the GPS
/// position with its map links. The title carries a button that copies the file's path – the
/// tooltip shows which – and one that shows the file in the file manager. Whether the folder
/// button and the camera's button were clicked.
fn file(ui: &mut Ui, d: &Details<'_>) -> (bool, bool) {
    let t = i18n::t();
    let mut reveal = false;
    let mut camera = false;
    if d.file.is_some() || d.media.is_some() {
        let path = d.path.display().to_string();
        reveal = section_with(ui, t.section_file, |ui| {
            icons::copy_button(
                ui,
                vec2(22.0, 16.0),
                Id::unique("details_path_copied_until"),
                &path,
                &format!("{}\n{path}", t.copy_path),
                t.path_copied,
            );
            reveal_button(ui)
        });
        match (d.media, d.file) {
            (Some(media), _) => {
                for (label, value) in media_rows(media) {
                    plain_row(ui, label, value);
                }
            }
            (None, Some(([w, h], load_ms))) if d.raw_preview => {
                explained_row(
                    ui,
                    t.row_size,
                    format!("{w} × {h} ({})", t.preview_word),
                    t.explain_raw_preview,
                );
                // A preview this small can't show critical focus at 100 % (ticket CER-62).
                if let Some(px) = raw::small_preview(library::format_of(d.path), [w, h]) {
                    coloured_row(
                        ui,
                        t.row_sharpness_check,
                        t.small_preview_value.to_owned(),
                        &(t.small_preview_tooltip)(px),
                        tokens::STATUS_WARN,
                    );
                }
                plain_row(ui, t.row_load_time, format!("{load_ms} ms"));
            }
            (None, Some(([w, h], load_ms))) => {
                plain_row(ui, t.row_size, format!("{w} × {h}"));
                plain_row(ui, t.row_load_time, format!("{load_ms} ms"));
            }
            (None, None) => {}
        }
        if let Some(bytes) = d.file_bytes.filter(|bytes| *bytes > 0) {
            plain_row(ui, t.row_file_size, i18n::size(bytes));
        }
        if let Some(value) = d.jpeg.and_then(jpeg_value) {
            explained_row(ui, t.row_jpeg_quality, value, t.explain_jpeg_quality);
        }
        let incomplete = d.jpeg.is_some_and(|jpeg| !jpeg.complete)
            || d.scores
                .is_some_and(|scores| scores.truncated == Some(true));
        if incomplete {
            coloured_row(
                ui,
                t.row_complete,
                t.incomplete_value.to_owned(),
                t.incomplete_tooltip,
                tokens::STATUS_WARN,
            );
        }
        if let Some(row) = &d.camera {
            camera = camera_row(ui, row);
        }
        if let Some((lat, lon)) = d.position {
            plain_row(ui, t.row_location, i18n::coordinates(lat, lon));
            map_links(ui, (lat, lon));
        }
    }
    (reveal, camera)
}

/// "Camera  ILCE-7M4 ·4821  [filter]": the button shows only this camera's photos – lit in the
/// accent while it does, then a click shows every camera again. Greyed out with the reason
/// while the folder has one camera. Whether it was clicked.
fn camera_row(ui: &mut Ui, row: &CameraRow) -> bool {
    let t = i18n::t();
    ui.horizontal(|ui| {
        ui.add_space(PAD + 14.0);
        ui.add(
            Label::new(
                RichText::new(t.row_camera)
                    .font(FontId::proportional(text::SMALL))
                    .color(tokens::MUTED),
            )
            .selectable(false),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(PAD - 4.0);
            let clicked = camera_button(ui, row);
            ui.add(
                Label::new(
                    RichText::new(&row.label)
                        .font(FontId::proportional(text::SMALL))
                        .color(tokens::TEXT),
                )
                .selectable(false)
                .truncate(),
            );
            clicked
        })
        .inner
    })
    .inner
}

/// The camera row's filter button. It takes no keyboard focus (`Sense::CLICK`), so `Space`
/// never clicks it again.
fn camera_button(ui: &mut Ui, row: &CameraRow) -> bool {
    let t = i18n::t();
    let enabled = row.blocked.is_none();
    let sense = if enabled {
        Sense::CLICK
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(22.0, 16.0), sense);
    let hovered = enabled && response.hovered();
    icons::button_background(ui.painter(), rect, hovered, row.on);
    let colour = match (enabled, row.on || hovered) {
        (false, _) => tokens::LINE,
        (true, true) => tokens::ACCENT_STRONG,
        (true, false) => tokens::MUTED,
    };
    icons::glyph(
        ui.painter(),
        rect.center(),
        theme::icon::FILTER,
        icons::INLINE,
        colour,
    );
    let tooltip = match row.blocked {
        Some(reason) => format!("{}\n{reason}", t.camera_only_this),
        None if row.on => t.camera_show_all.to_owned(),
        None => t.camera_only_this.to_owned(),
    };
    let response = response.on_hover_text(tooltip);
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    } else {
        false
    }
}

/// A video's file rows: container, duration, the video stream (codec and HDR, size, frame
/// rate – "variable" when it states none –, bitrate – "≈" when estimated from the total), the
/// sound and the total bitrate.
fn media_rows(media: &MediaInfo) -> Vec<(&'static str, String)> {
    let t = i18n::t();
    let mut rows = Vec::new();
    if let Some(container) = &media.container {
        rows.push((t.row_container, container.clone()));
    }
    if let Some(duration) = media.duration {
        rows.push((t.row_duration, video_controls::clock(duration)));
    }
    if let Some(video) = &media.video {
        let codec = match video.hdr {
            Some(hdr) => format!("{} · HDR ({hdr})", video.codec),
            None => video.codec.clone(),
        };
        rows.push((t.row_video, codec));
        rows.push((t.row_size, format!("{} × {}", video.width, video.height)));
        rows.push((
            t.row_frame_rate,
            video
                .fps
                .map_or_else(|| t.variable_frame_rate.to_owned(), frame_rate),
        ));
        if let Some(rate) = video.bitrate {
            let approx = if video.bitrate_estimated { "≈ " } else { "" };
            rows.push((t.row_video_bitrate, format!("{approx}{}", bitrate(rate))));
        }
    }
    match &media.audio {
        Some(audio) => {
            let mut parts = vec![audio.codec.clone(), (t.channels)(audio.channels)];
            if audio.sample_rate > 0 {
                parts.push(format!("{} kHz", f64::from(audio.sample_rate) / 1000.0));
            }
            if let Some(language) = &audio.language {
                parts.push(language.clone());
            }
            rows.push((t.row_audio, parts.join(" · ")));
            if let Some(rate) = audio.bitrate {
                rows.push((t.row_audio_bitrate, bitrate(rate)));
            }
        }
        None => rows.push((t.row_audio, t.no_audio.to_owned())),
    }
    if let Some(rate) = media.bitrate {
        rows.push((t.row_bitrate, bitrate(rate)));
    }
    rows
}

/// `5.8 Mbit/s`, `128 kbit/s` (decimal point in every language, like the other values).
fn bitrate(bits_per_second: u64) -> String {
    if bits_per_second >= 1_000_000 {
        format!("{:.1} Mbit/s", bits_per_second as f64 / 1e6)
    } else {
        format!("{:.0} kbit/s", bits_per_second as f64 / 1e3)
    }
}

/// `30 fps`, `29.97 fps`.
fn frame_rate(fps: f64) -> String {
    if (fps - fps.round()).abs() < 0.005 {
        format!("{fps:.0} fps")
    } else {
        format!("{fps:.2} fps")
    }
}

/// A section title, with "(preview)" when it is about a RAW file's embedded JPEG.
fn of_preview(title: &str, raw_preview: bool) -> String {
    if raw_preview {
        format!("{title} ({})", i18n::t().preview_word)
    } else {
        title.to_owned()
    }
}

fn histogram(ui: &mut Ui, hist: &RgbHistogram, raw_preview: bool) {
    let t = i18n::t();
    section(ui, &of_preview(t.section_histogram, raw_preview));
    let width = ui.available_width() - 2.0 * PAD;
    let (rect, _) = ui.allocate_exact_size(vec2(width, HIST_HEIGHT), Sense::hover());
    let rect = rect.translate(vec2(PAD, 0.0));
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, crate::theme::radius::SM, tokens::SURFACE_MUTED);
    let max = hist
        .iter()
        .flat_map(|channel| channel.iter())
        .copied()
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let colours = [
        Color32::from_rgba_unmultiplied(0xe0, 0x5a, 0x4e, 140),
        Color32::from_rgba_unmultiplied(0x6a, 0xc4, 0x6a, 140),
        Color32::from_rgba_unmultiplied(0x5b, 0x8e, 0xc4, 140),
    ];
    let bar_w = rect.width() / 256.0;
    for (channel, colour) in hist.iter().zip(colours) {
        for (bin, &count) in channel.iter().enumerate() {
            if count == 0 {
                continue;
            }
            let h = rect.height() * (count as f32 / max);
            let x = rect.left() + bar_w * bin as f32;
            let y = rect.bottom() - h;
            painter.rect_filled(
                Rect::from_min_max(
                    eframe::egui::pos2(x, y),
                    eframe::egui::pos2(x + bar_w.max(1.0), rect.bottom()),
                ),
                0.0,
                colour,
            );
        }
    }
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add_space(PAD);
        ui.label(theme::overline(title));
    });
    ui.add_space(2.0);
}

/// A section title with the eye that shows the section's values on the photo. Whether the
/// eye was clicked.
fn section_with_eye(ui: &mut Ui, title: &str, on: bool) -> bool {
    section_with(ui, title, |ui| {
        let (rect, response) = ui.allocate_exact_size(vec2(22.0, 14.0), Sense::click());
        let colour = if on {
            tokens::ACCENT
        } else if response.hovered() {
            tokens::TEXT
        } else {
            tokens::MUTED
        };
        icons::eye(ui.painter(), rect.center(), colour);
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(i18n::t().overlay_show_on_photo)
            .clicked()
    })
}

/// The folder button left of the copy button: the file in the file manager. It takes no
/// keyboard focus (`Sense::CLICK`), so `Space` never clicks it again.
fn reveal_button(ui: &mut Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(22.0, 16.0), Sense::CLICK);
    let hovered = response.hovered();
    icons::button_background(ui.painter(), rect, hovered, false);
    icons::glyph(
        ui.painter(),
        rect.center(),
        theme::icon::FOLDER_OPEN,
        icons::INLINE,
        if hovered {
            tokens::ACCENT_STRONG
        } else {
            tokens::MUTED
        },
    );
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(i18n::t().reveal())
        .clicked()
}

/// A section title with a small button at the right, like the values below it.
fn section_with<R>(ui: &mut Ui, title: &str, button: impl FnOnce(&mut Ui) -> R) -> R {
    ui.add_space(6.0);
    let inner = ui
        .horizontal(|ui| {
            ui.add_space(PAD);
            ui.label(theme::overline(title));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(PAD);
                button(ui)
            })
            .inner
        })
        .inner;
    ui.add_space(2.0);
    inner
}

/// Label and value with its bar; the explanation shows while the pointer rests on the row.
fn metric_row(ui: &mut Ui, label: &str, value: Value, explain: &str) {
    let explain = i18n::keep_together(explain);
    ui.horizontal(|ui| {
        ui.add_space(PAD + 14.0);
        // Not selectable: a selectable label takes the pointer, and the row's tooltip with it.
        ui.add(
            Label::new(
                RichText::new(label)
                    .font(FontId::proportional(text::BODY))
                    .color(tokens::TEXT),
            )
            .selectable(false),
        )
        .on_hover_text(&explain);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(PAD);
            paint_value(ui, &value).on_hover_text(&explain);
        });
    })
    .response
    .interact(Sense::hover())
    .on_hover_text(&explain);
    if value.fill.is_some() {
        value_bar(ui, &value);
    }
    ui.add_space(4.0);
}

/// The one row that folds out: the six CLIP attributes, each a value of its own.
fn attributes(ui: &mut Ui, d: &Details<'_>, open: &mut bool) {
    let t = i18n::t();
    let response = ui
        .horizontal(|ui| {
            ui.add_space(PAD);
            let (chevron, _) = ui.allocate_exact_size(vec2(14.0, 18.0), Sense::hover());
            icons::chevron(ui.painter(), chevron.center(), *open, tokens::MUTED);
            ui.add(
                Label::new(
                    RichText::new(t.section_attributes)
                        .font(FontId::proportional(text::BODY))
                        .color(tokens::TEXT),
                )
                .selectable(false),
            );
        })
        .response
        .interact(Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(i18n::keep_together(t.explain_attributes));
    if response.clicked() {
        *open = !*open;
        ui.ctx().request_repaint();
    }
    ui.add_space(4.0);
    if !*open {
        return;
    }
    for (i, name) in t.attributes.iter().enumerate() {
        let value = match d.attributes {
            Some(a) => Value::percent(a[i]),
            None => Value::note(t.note_needs_clip),
        };
        ui.horizontal(|ui| {
            ui.add_space(PAD + 14.0);
            ui.label(RichText::new(*name).font(FontId::proportional(text::SMALL)))
                .on_hover_text(t.explain_attribute[i]);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(PAD);
                paint_value(ui, &value);
            });
        });
        if value.fill.is_some() {
            value_bar(ui, &value);
        }
        ui.add_space(4.0);
    }
    ui.add_space(ROW_INNER);
}

/// "≈ 92 · 4:2:0": the estimated quality and the subsampling, what of them the file tells.
fn jpeg_value(jpeg: crate::jpeg_info::JpegInfo) -> Option<String> {
    let parts: Vec<String> = [
        jpeg.quality.map(|q| format!("≈ {q}")),
        jpeg.subsampling.map(str::to_owned),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// A plain row that explains itself while the pointer rests on it.
fn explained_row(ui: &mut Ui, label: &str, value: String, explain: &str) {
    coloured_row(ui, label, value, explain, tokens::TEXT);
}

/// A row whose explanation is its tooltip, the value in `colour` (a warning's status colour).
fn coloured_row(ui: &mut Ui, label: &str, value: String, explain: &str, colour: Color32) {
    let explain = i18n::keep_together(explain);
    ui.horizontal(|ui| {
        ui.add_space(PAD + 14.0);
        // Not selectable: a selectable label takes the pointer, and the row's tooltip with it.
        ui.add(
            Label::new(
                RichText::new(label)
                    .font(FontId::proportional(text::SMALL))
                    .color(tokens::MUTED),
            )
            .selectable(false),
        )
        .on_hover_text(&explain);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(PAD);
            ui.add(
                Label::new(
                    RichText::new(value)
                        .font(FontId::proportional(text::SMALL))
                        .color(colour),
                )
                .selectable(false),
            )
            .on_hover_text(&explain);
        });
    })
    .response
    .interact(Sense::hover())
    .on_hover_text(&explain);
    ui.add_space(2.0);
}

/// Muted label and a plain value, without a bar or a fold.
fn plain_row(ui: &mut Ui, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.add_space(PAD + 14.0);
        ui.label(
            RichText::new(label)
                .font(FontId::proportional(text::SMALL))
                .color(tokens::MUTED),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(PAD);
            ui.label(
                RichText::new(value)
                    .font(FontId::proportional(text::SMALL))
                    .color(tokens::TEXT),
            );
        });
    });
    ui.add_space(2.0);
}

/// `Google Maps · OpenStreetMap` under the coordinates, right-aligned like the values. A click
/// opens the browser – and sends the position to that service.
fn map_links(ui: &mut Ui, position: (f64, f64)) {
    let link = |label: &str, url: String| {
        Hyperlink::from_label_and_url(
            RichText::new(label).font(FontId::proportional(text::SMALL)),
            url,
        )
        .open_in_new_tab(true)
    };
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(PAD);
            ui.add(link("OpenStreetMap", metadata::osm_url(position)));
            ui.label(
                RichText::new("·")
                    .font(FontId::proportional(text::SMALL))
                    .color(tokens::MUTED),
            );
            ui.add(link("Google Maps", metadata::maps_url(position)));
        });
    });
    ui.add_space(2.0);
}

fn paint_value(ui: &mut Ui, value: &Value) -> Response {
    let colour = if value.warn {
        tokens::STATUS_WARN
    } else {
        tokens::TEXT
    };
    let size = if value.fill.is_some() {
        text::LARGE
    } else {
        text::SMALL
    };
    let text_colour = if value.fill.is_some() {
        colour
    } else {
        tokens::MUTED
    };
    ui.add(
        Label::new(
            RichText::new(value.text.clone())
                .font(FontId::proportional(size))
                .color(text_colour),
        )
        .selectable(false),
    )
}

fn value_bar(ui: &mut Ui, value: &Value) {
    let Some(fill) = value.fill else {
        return;
    };
    let width = ui.available_width() - 2.0 * PAD;
    let (rect, _) = ui.allocate_exact_size(vec2(width, BAR_HEIGHT + 4.0), Sense::hover());
    let track = rect.translate(vec2(PAD, 2.0)).shrink2(vec2(0.0, 0.0));
    let track = Rect::from_min_size(track.min, vec2(track.width(), BAR_HEIGHT));
    let painter = ui.painter();
    painter.rect_filled(track, crate::theme::radius::PILL, tokens::LINE);
    let bar_colour = if value.warn {
        tokens::STATUS_WARN
    } else {
        tokens::ACCENT
    };
    painter.rect_filled(
        Rect::from_min_size(
            track.min,
            vec2(track.width() * fill.clamp(0.0, 1.0), BAR_HEIGHT),
        ),
        crate::theme::radius::PILL,
        bar_colour,
    );
}

/// A model's state as a short word (`bereit`, `DirectML`, `lädt 42 %` …).
pub fn model_note(state: &ModelState) -> String {
    let t = i18n::t();
    match state {
        ModelState::Missing => t.model_missing.to_owned(),
        ModelState::Downloading { received, total } => {
            (t.model_downloading)(*received as f64 / (*total).max(1) as f64 * 100.0)
        }
        ModelState::Available => t.model_ready.to_owned(),
        ModelState::Loading => t.model_loading.to_owned(),
        ModelState::Ready { backend } => (*backend).to_owned(),
        ModelState::Failed(_) => t.model_failed.to_owned(),
        ModelState::Removing => t.model_removing.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Ctrl+Tab` goes round the three tabs, `Ctrl+Shift+Tab` back; the faces tab's saved id
    /// opens none (the values show).
    #[test]
    fn the_tabs_go_round() {
        use DetailsTab::*;
        assert_eq!(Values.next(), Edit);
        assert_eq!(Edit.next(), Description);
        assert_eq!(Description.next(), Values);
        assert_eq!(Values.prev(), Description);
        for tab in DetailsTab::ALL {
            assert_eq!(tab.next().prev(), tab);
            assert_eq!(DetailsTab::from_id(tab.id()), Some(tab));
        }
        assert_eq!(DetailsTab::from_id("faces"), None);
    }

    /// The three tab labels fit a third of the panel in every language (CER-89).
    #[test]
    fn the_tab_labels_fit() {
        let ctx = crate::theme::test_context();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            let painter = ui.painter();
            for lang in crate::i18n::Lang::ALL {
                let t = lang.texts();
                for label in [t.tab_values, t.tab_edit, t.tab_description] {
                    let width = painter
                        .layout_no_wrap(
                            label.to_owned(),
                            crate::theme::strong(text::BODY),
                            tokens::TEXT,
                        )
                        .size()
                        .x;
                    assert!(width * 1.05 < WIDTH / 3.0 - 12.0, "{label}: {width}");
                }
            }
        });
        output.textures_delta.clear();
    }
    use crate::analysis::TasteStatus;
    use eframe::egui::{
        Event, Modifiers, OutputCommand, PointerButton, RawInput, Shape, pos2, vec2,
    };

    fn status() -> Status {
        Status {
            done: 0,
            total: 0,
            aesthetics: ModelState::Missing,
            v25: ModelState::Missing,
            faces: ModelState::Missing,
            taste: TasteStatus {
                examples: 0,
                sources: Default::default(),
                model: None,
            },
        }
    }

    #[test]
    fn details_mode_ids_round_trip() {
        assert_eq!(DetailsMode::from_id("on"), Some(DetailsMode::On));
        assert_eq!(DetailsMode::from_id("off"), Some(DetailsMode::Off));
        assert_eq!(DetailsMode::from_id("explained"), None);
    }

    fn details_with_scores(status: &Status) -> Details<'_> {
        Details {
            path: Path::new("D:/Fotos/IMG_1.jpg"),
            scores: Some(Scores {
                sharpness: Some(1.0),
                aesthetic: Some(5.0),
                aesthetic25: Some(6.0),
                highlights: Some(0.0),
                shadows: Some(0.0),
                eyes: None,
                faces: Some(0),
                truncated: Some(false),
            }),
            personal: Some(2.8),
            frame_sharpness: Some(0.62),
            eyes_sharpness: None,
            attributes: Some([0.5; 6]),
            histogram: None,
            status,
            file: None,
            file_bytes: None,
            jpeg: None,
            raw_preview: false,
            position: None,
            media: None,
            video: false,
            overlay: overlay::Mode::Off,
            camera: None,
        }
    }

    fn texts(output: &eframe::egui::FullOutput) -> Vec<(String, Rect)> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Text(text) => {
                    Some((text.galley.text().to_owned(), text.visual_bounding_rect()))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn clip_fold_shows_attribute_labels() {
        let status = status();
        let details = details_with_scores(&status);
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
        let shows_quality = |mut open: bool| {
            let ctx = crate::theme::test_context();
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| {
                    draw(ui, screen, &details, &mut open);
                },
            );
            output.textures_delta.clear();
            texts(&output)
                .iter()
                .any(|(text, _)| text.contains("Overall quality"))
        };
        assert!(
            shows_quality(true),
            "CLIP attributes visible when folded out"
        );
        assert!(!shows_quality(false), "and hidden otherwise");
    }

    /// Every value is drawn and stays inside the panel, the attributes folded out too; the
    /// scores are percentages on the fixed scale.
    #[test]
    fn values_stay_inside_the_panel() {
        let ctx = crate::theme::test_context();
        let status = status();
        let details = details_with_scores(&status);
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 2400.0));
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH * 3.0, 2400.0));
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                draw(ui, panel, &details, &mut true);
            },
        );
        output.textures_delta.clear();
        let texts = texts(&output);
        // Aesthetics (5.0 + 6.0) / 2 = 5.5 → 58 %, LAION 5.0 → 50 %, V2.5 6.0 → 67 %.
        for value in ["58 %", "50 %", "67 %", "2.8 ★", "62 %"] {
            assert!(
                texts.iter().any(|(text, _)| text == value),
                "value {value} is drawn"
            );
        }
        for (text, rect) in &texts {
            assert!(
                rect.right() <= panel.right() + 0.5,
                "{text:?} ends at {} beyond the panel ({})",
                rect.right(),
                panel.right()
            );
        }
    }

    /// Nothing folds out under a value any more: the explanation is the row's tooltip.
    #[test]
    fn a_row_explains_itself_on_hover() {
        let ctx = crate::theme::test_context();
        ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
        let status = status();
        let details = details_with_scores(&status);
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
        let frame = |events: Vec<Event>, time: f64| {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(panel),
                    events,
                    time: Some(time),
                    ..Default::default()
                },
                |ui| {
                    draw(ui, panel, &details, &mut false);
                },
            );
            output.textures_delta.clear();
            output
        };
        let explanation = i18n::keep_together(i18n::t().explain_v25);
        let first = frame(Vec::new(), 0.0);
        let shown = texts(&first);
        assert!(
            !shown.iter().any(|(text, _)| *text == explanation),
            "no explanation without the pointer"
        );
        let row = shown
            .iter()
            .find(|(text, _)| text == "V2.5 (SigLIP)")
            .map(|(_, rect)| rect.center())
            .expect("the V2.5 row is drawn");
        // egui waits until the pointer rests before it shows a tooltip.
        frame(vec![Event::PointerMoved(row)], 0.1);
        let mut hovered = Vec::new();
        for n in 1..6 {
            hovered = texts(&frame(Vec::new(), 0.1 + f64::from(n) * 0.3));
        }
        assert!(
            hovered.iter().any(|(text, _)| *text == explanation),
            "the explanation shows while the pointer rests on the row"
        );
    }

    /// A RAW whose preview is too small to judge sharpness says so in File, under its size and
    /// in the warning colour; a full-size preview and a JPEG of that size don't (CER-62).
    #[test]
    fn a_small_preview_is_named_under_its_size() {
        let status = status();
        let rows = |path: &str, raw_preview: bool, size: [u32; 2]| {
            let details = Details {
                path: Path::new(path),
                scores: None,
                personal: None,
                frame_sharpness: None,
                eyes_sharpness: None,
                attributes: None,
                histogram: None,
                status: &status,
                file: Some((size, 40)),
                file_bytes: None,
                jpeg: None,
                raw_preview,
                position: None,
                media: None,
                video: false,
                overlay: overlay::Mode::Off,
                camera: None,
            };
            let ctx = crate::theme::test_context();
            let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(panel),
                    ..Default::default()
                },
                |ui| {
                    draw(ui, panel, &details, &mut false);
                },
            );
            output.textures_delta.clear();
            output
                .shapes
                .into_iter()
                .filter_map(|clipped| match clipped.shape {
                    Shape::Text(text) => Some((
                        text.galley.text().to_owned(),
                        text.visual_bounding_rect(),
                        text.galley.job.sections[0].format.color,
                    )),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let t = i18n::t();
        let small = rows("D:/Fotos/DSC_1.ARW", true, [1616, 1080]);
        let find = |wanted: &str| {
            small
                .iter()
                .find(|(text, _, _)| text == wanted)
                .unwrap_or_else(|| panic!("{wanted:?} is drawn"))
        };
        let size = find("1616 × 1080 (preview)");
        let (_, label, _) = find(t.row_sharpness_check);
        let (_, value, colour) = find(t.small_preview_value);
        assert!(label.top() > size.1.bottom(), "under the size");
        assert!(value.right() <= WIDTH, "inside the panel");
        assert!(label.right() < value.left(), "label and value apart");
        assert_eq!(*colour, tokens::STATUS_WARN);
        for (path, raw_preview, size) in [
            ("D:/Fotos/DSC_1.ARW", true, [6000, 4000]),
            ("D:/Fotos/IMG_1.dng", true, [4032, 3024]),
            ("D:/Fotos/IMG_1.jpg", false, [1616, 1080]),
        ] {
            assert!(
                !rows(path, raw_preview, size)
                    .iter()
                    .any(|(text, _, _)| text == t.small_preview_value),
                "{path} {size:?}"
            );
        }
        assert!(
            rows("D:/Fotos/IMG_1.DNG", true, [1024, 768])
                .iter()
                .any(|(text, _, _)| text == t.small_preview_value),
            "a DNG too"
        );
    }

    /// The row's label and value fit beside each other in every language.
    #[test]
    fn the_small_preview_row_fits_in_every_language() {
        let ctx = crate::theme::test_context();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            let painter = ui.painter();
            let width = |text: &str| {
                painter
                    .layout_no_wrap(
                        text.to_owned(),
                        FontId::proportional(text::SMALL),
                        tokens::TEXT,
                    )
                    .size()
                    .x
                    * 1.05
            };
            let room = WIDTH - (PAD + 14.0) - PAD - 8.0;
            for lang in i18n::Lang::ALL {
                let t = lang.texts();
                let needed = width(t.row_sharpness_check) + width(t.small_preview_value);
                assert!(needed <= room, "{lang:?}: {needed} > {room}");
            }
        });
        output.textures_delta.clear();
    }

    /// The File section shows the coordinates and links them to both maps; a click opens the
    /// browser with that map (egui reports it, nothing is opened in a test).
    #[test]
    fn file_section_links_the_position_to_both_maps() {
        let ctx = crate::theme::test_context();
        let status = status();
        let position = (48.5216, -9.0576);
        let details = Details {
            path: Path::new("D:/Fotos/IMG_1.jpg"),
            scores: None,
            personal: None,
            frame_sharpness: None,
            eyes_sharpness: None,
            attributes: None,
            histogram: None,
            status: &status,
            file: Some(([6000, 4000], 120)),
            file_bytes: None,
            jpeg: None,
            raw_preview: false,
            position: Some(position),
            media: None,
            video: false,
            overlay: overlay::Mode::Off,
            camera: None,
        };
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
        let frame = |events: Vec<Event>| {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(panel),
                    events,
                    ..Default::default()
                },
                |ui| {
                    draw(ui, panel, &details, &mut false);
                },
            );
            output.textures_delta.clear();
            output
        };
        let output = frame(Vec::new());
        let texts: Vec<(String, Rect)> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Text(text) => {
                    Some((text.galley.text().to_owned(), text.visual_bounding_rect()))
                }
                _ => None,
            })
            .collect();
        let find = |wanted: &str| {
            texts
                .iter()
                .find(|(text, _)| text == wanted)
                .map(|(_, rect)| *rect)
                .unwrap_or_else(|| panic!("{wanted:?} is drawn"))
        };
        find("48.52160° N, 9.05760° W");
        find("Google Maps");
        let osm = find("OpenStreetMap");
        assert!(
            osm.right() <= panel.right(),
            "the link stays inside the panel"
        );

        let at = osm.center();
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(at)]);
        frame(vec![button(true)]);
        let opened: Vec<String> = frame(vec![button(false)])
            .platform_output
            .commands
            .into_iter()
            .filter_map(|command| match command {
                OutputCommand::OpenUrl(open) => Some(open.url),
                _ => None,
            })
            .collect();
        assert_eq!(opened, [metadata::osm_url(position)]);
    }

    /// The button at the right of the File section's title copies the photo's path.
    #[test]
    fn the_file_title_copies_the_path() {
        let ctx = crate::theme::test_context();
        let status = status();
        let details = Details {
            file: Some(([6000, 4000], 120)),
            ..details_with_scores(&status)
        };
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
        let frame = |events: Vec<Event>| {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(panel),
                    events,
                    ..Default::default()
                },
                |ui| {
                    draw(ui, panel, &details, &mut false);
                },
            );
            output.textures_delta.clear();
            output
        };
        let title = texts(&frame(Vec::new()))
            .into_iter()
            .find(|(text, _)| text == "FILE")
            .map(|(_, rect)| rect)
            .expect("the File section is drawn");
        let at = pos2(panel.right() - PAD - 11.0, title.center().y);
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(at)]);
        frame(vec![button(true)]);
        let copied: Vec<String> = frame(vec![button(false)])
            .platform_output
            .commands
            .into_iter()
            .filter_map(|command| match command {
                OutputCommand::CopyText(text) => Some(text),
                _ => None,
            })
            .collect();
        assert_eq!(copied, ["D:/Fotos/IMG_1.jpg"]);
    }

    /// The folder button left of the copy button asks to show the file in the file manager –
    /// once, without copying anything or keeping the keyboard focus (ticket CER-55, U6).
    #[test]
    fn the_file_title_shows_the_file_in_the_file_manager() {
        let ctx = crate::theme::test_context();
        let status = status();
        let details = Details {
            file: Some(([6000, 4000], 120)),
            ..details_with_scores(&status)
        };
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
        let frame = |events: Vec<Event>| {
            let mut reveal = false;
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(panel),
                    events,
                    ..Default::default()
                },
                |ui| reveal = draw(ui, panel, &details, &mut false).reveal,
            );
            output.textures_delta.clear();
            (output, reveal)
        };
        let title = texts(&frame(Vec::new()).0)
            .into_iter()
            .find(|(text, _)| text == "FILE")
            .map(|(_, rect)| rect)
            .expect("the File section is drawn");
        // Right of it the copy button (22 wide), then egui's item spacing.
        let spacing = ctx.global_style().spacing.item_spacing.x;
        let at = pos2(
            panel.right() - PAD - 22.0 - spacing - 11.0,
            title.center().y,
        );
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let asked: Vec<bool> = [
            vec![Event::PointerMoved(at)],
            vec![button(true)],
            vec![button(false)],
            Vec::new(),
        ]
        .into_iter()
        .map(|events| {
            let (output, reveal) = frame(events);
            assert!(
                !output
                    .platform_output
                    .commands
                    .iter()
                    .any(|command| matches!(command, OutputCommand::CopyText(_)))
            );
            reveal
        })
        .collect();
        assert_eq!(asked, [false, false, true, false]);
        assert!(ctx.memory(|m| m.focused().is_none()));
    }

    /// Details › File names the photo's camera as the camera box does; the filter button
    /// beside it asks for that camera's photos – greyed out (one camera in the folder) it takes
    /// no click – and never keeps the keyboard focus.
    #[test]
    fn the_camera_row_filters_by_its_camera() {
        let status = status();
        let click_camera = |blocked: Option<&'static str>| {
            let ctx = crate::theme::test_context();
            let details = Details {
                file: Some(([6000, 4000], 120)),
                camera: Some(CameraRow {
                    label: "ILCE-7M4 ·4821".to_owned(),
                    pick: CameraPick {
                        model: 1,
                        serial: Some(2),
                    },
                    on: false,
                    blocked,
                }),
                ..details_with_scores(&status)
            };
            let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
            let frame = |events: Vec<Event>| {
                let mut out = Output::default();
                let mut output = ctx.run_ui(
                    RawInput {
                        screen_rect: Some(panel),
                        events,
                        ..Default::default()
                    },
                    |ui| out = draw(ui, panel, &details, &mut false),
                );
                output.textures_delta.clear();
                (output, out.camera)
            };
            let drawn = texts(&frame(Vec::new()).0);
            let row = drawn
                .iter()
                .find(|(text, _)| text == "Camera")
                .map(|(_, rect)| *rect)
                .expect("the camera row is drawn");
            assert!(drawn.iter().any(|(text, _)| text == "ILCE-7M4 ·4821"));
            let at = pos2(panel.right() - (PAD - 4.0) - 11.0, row.center().y);
            let button = |pressed| Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let asked: Vec<bool> = [
                vec![Event::PointerMoved(at)],
                vec![button(true)],
                vec![button(false)],
                Vec::new(),
            ]
            .into_iter()
            .map(|events| frame(events).1)
            .collect();
            assert!(ctx.memory(|m| m.focused().is_none()));
            asked
        };
        assert_eq!(click_camera(None), [false, false, true, false]);
        assert_eq!(
            click_camera(Some("one camera")),
            [false, false, false, false]
        );
    }

    /// The histogram is a photo's; a video has none.
    #[test]
    fn a_video_has_no_histogram() {
        let ctx = crate::theme::test_context();
        let status = status();
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
        let histogram = crate::histogram::compute(&[90, 120, 200].repeat(64));
        let shapes = |video: bool, histogram: Option<&RgbHistogram>| {
            let details = Details {
                path: Path::new("D:/Fotos/IMG_1.mp4"),
                scores: None,
                personal: None,
                frame_sharpness: None,
                eyes_sharpness: None,
                attributes: None,
                histogram,
                status: &status,
                file: None,
                file_bytes: None,
                jpeg: None,
                raw_preview: false,
                position: None,
                media: None,
                video,
                overlay: overlay::Mode::Off,
                camera: None,
            };
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(panel),
                    ..Default::default()
                },
                |ui| {
                    draw(ui, panel, &details, &mut false);
                },
            );
            output.textures_delta.clear();
            output.shapes.len()
        };
        assert_eq!(shapes(true, Some(&histogram)), shapes(true, None));
        assert!(shapes(false, Some(&histogram)) > shapes(false, None));
    }

    /// The eye next to "Sharpness" turns the sharpness overlay on, and off again when lit.
    #[test]
    fn the_eye_switches_the_overlay() {
        let ctx = crate::theme::test_context();
        let status = status();
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
        let run = |mode: overlay::Mode, events: Vec<Event>| {
            let details = Details {
                path: Path::new("D:/Fotos/IMG_1.jpg"),
                scores: None,
                personal: None,
                frame_sharpness: None,
                eyes_sharpness: None,
                attributes: None,
                histogram: None,
                status: &status,
                file: None,
                file_bytes: None,
                jpeg: None,
                raw_preview: false,
                position: None,
                media: None,
                video: false,
                overlay: mode,
                camera: None,
            };
            let mut chosen = None;
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(panel),
                    events,
                    ..Default::default()
                },
                |ui| chosen = draw(ui, panel, &details, &mut false).overlay,
            );
            output.textures_delta.clear();
            (output, chosen)
        };
        let (output, _) = run(overlay::Mode::Off, Vec::new());
        let title = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Text(text) if text.galley.text().starts_with("SHARPNESS") => {
                    Some(text.visual_bounding_rect())
                }
                _ => None,
            })
            .expect("the sharpness section is drawn");
        let eye = pos2(panel.right() - PAD - 11.0, title.center().y);
        let click = |mode| {
            let button = |pressed| Event::PointerButton {
                pos: eye,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            run(mode, vec![Event::PointerMoved(eye)]);
            run(mode, vec![button(true)]);
            run(mode, vec![button(false)]).1
        };
        assert_eq!(click(overlay::Mode::Off), Some(overlay::Mode::Sharpness));
        assert_eq!(click(overlay::Mode::Sharpness), Some(overlay::Mode::Off));
        assert_eq!(
            click(overlay::Mode::Exposure),
            Some(overlay::Mode::Sharpness),
            "from the other overlay straight to this one"
        );
    }

    #[test]
    fn a_video_lists_its_streams() {
        use crate::playback::{AudioStream, VideoStream};
        let media = MediaInfo {
            container: Some("ISO MP4/M4A".into()),
            duration: Some(std::time::Duration::from_secs(75)),
            bitrate: Some(12_400_000),
            video: Some(VideoStream {
                codec: "H.265 (Main 10 Profile)".into(),
                width: 3840,
                height: 2160,
                fps: Some(29.97),
                hdr: Some("HLG"),
                bitrate: Some(12_200_000),
                bitrate_estimated: true,
            }),
            audio: Some(AudioStream {
                codec: "MPEG-4 AAC".into(),
                channels: 2,
                sample_rate: 48_000,
                bitrate: Some(192_000),
                language: None,
            }),
        };
        // Tests never switch the language: English.
        let rows: Vec<String> = media_rows(&media)
            .into_iter()
            .map(|(label, value)| format!("{label}: {value}"))
            .collect();
        assert_eq!(
            rows,
            [
                "Container: ISO MP4/M4A",
                "Duration: 1:15",
                "Video: H.265 (Main 10 Profile) · HDR (HLG)",
                "Size: 3840 × 2160",
                "Frame rate: 29.97 fps",
                "Video bitrate: ≈ 12.2 Mbit/s",
                "Audio: MPEG-4 AAC · Stereo · 48 kHz",
                "Audio bitrate: 192 kbit/s",
                "Total bitrate: 12.4 Mbit/s",
            ]
        );
        let silent = MediaInfo {
            audio: None,
            ..MediaInfo::default()
        };
        assert_eq!(
            media_rows(&silent)
                .into_iter()
                .map(|(_, value)| value)
                .collect::<Vec<_>>(),
            ["no audio track"]
        );
        assert_eq!(frame_rate(30.0), "30 fps");
        assert_eq!(bitrate(950_000), "950 kbit/s");
        // Phones record at a variable rate: GStreamer states none.
        let phone = MediaInfo {
            video: Some(VideoStream::default()),
            ..MediaInfo::default()
        };
        assert!(
            media_rows(&phone)
                .iter()
                .any(|(label, value)| *label == "Frame rate" && value == "variable")
        );
    }

    /// A video is never analysed: no score section waits for values, only File shows.
    #[test]
    fn a_video_shows_only_its_file() {
        let ctx = crate::theme::test_context();
        let status = status();
        let media = MediaInfo {
            container: Some("MP4".into()),
            ..MediaInfo::default()
        };
        let details = Details {
            path: Path::new("D:/Fotos/IMG_1.jpg"),
            scores: None,
            personal: None,
            frame_sharpness: None,
            eyes_sharpness: None,
            attributes: None,
            histogram: None,
            status: &status,
            file: Some(([1920, 1080], 40)),
            file_bytes: None,
            jpeg: None,
            raw_preview: false,
            position: None,
            media: Some(&media),
            video: true,
            overlay: overlay::Mode::Off,
            camera: None,
        };
        let panel = Rect::from_min_size(pos2(0.0, 0.0), vec2(WIDTH, 1200.0));
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(panel),
                ..Default::default()
            },
            |ui| {
                draw(ui, panel, &details, &mut false);
            },
        );
        output.textures_delta.clear();
        let shown: Vec<String> = texts(&output).into_iter().map(|(text, _)| text).collect();
        for gone in [
            "AESTHETICS",
            "PREDICTION",
            "SHARPNESS",
            "EXPOSURE",
            "Prediction",
        ] {
            assert!(
                !shown.iter().any(|text| text.starts_with(gone)),
                "{gone} is not drawn: {shown:?}"
            );
        }
        assert!(shown.iter().any(|text| text == "FILE"), "{shown:?}");
        assert!(shown.iter().any(|text| text == "MP4"), "{shown:?}");
    }
}
