//! What the settings' sections *AI models* and *Data* hold: which model is installed and where
//! it runs, download, delete and resetting the prediction; ExifTool (which writes the marks),
//! the index and where the files are.

use eframe::egui::{Align, FontId, Label, Layout, RichText, Ui, vec2};

use crate::analysis::Status;
use crate::analysis::manifest::Pack;
use crate::i18n;
use crate::theme::{self, text, tokens};
use crate::ui::details::model_note;
use crate::ui::settings::{folder, muted};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ModelsOutput {
    /// "Download ExifTool" (Windows).
    pub download_exiftool: bool,
    pub download: bool,
    pub reset_taste: bool,
    pub delete_models: bool,
    /// *Index ▸ Check and compact*.
    pub check_index: bool,
    /// *Open data folder*.
    pub open_data_folder: bool,
}

/// The index file's row: its size (`None`: the in-memory fallback, nothing to look after)
/// and, while the work runs, what it does.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IndexRow {
    pub size: Option<u64>,
    pub busy: Option<&'static str>,
}

/// What the ExifTool row says.
#[derive(Debug, Clone, PartialEq)]
pub enum ExifToolRow {
    /// Its version (empty before it has started), whether Cerno downloaded it or it came with
    /// the Windows package.
    Ready {
        version: String,
        downloaded: bool,
        bundled: bool,
    },
    /// `download`: Cerno offers it (Windows); `command`: the one that installs it (Linux, when
    /// the distribution is known), copied by a button.
    Missing {
        download: bool,
        command: Option<String>,
    },
    TooOld {
        version: String,
        download: bool,
    },
    /// Cerno downloaded it, and pins a newer one now (`tools::EXIFTOOL_VERSION`): offered.
    Outdated {
        version: String,
    },
    Downloading {
        percent: f32,
    },
}

/// The download button's label and tooltip for what is missing: aesthetics as a whole, or
/// V2.5 alone once CLIP is there – the same action either way.
pub fn download_label(missing: &[Pack]) -> (&'static str, String) {
    let t = i18n::t();
    let size = i18n::size(missing.iter().map(|pack| pack.bytes()).sum());
    if missing.contains(&Pack::Clip) {
        (t.enable_aesthetics, (t.enable_aesthetics_tooltip)(&size))
    } else {
        (t.add_v25, (t.add_v25_tooltip)(&size))
    }
}

/// The big button of *AI models*: what it loads, with its size (in the label, not only in a
/// tooltip – the review of 2027-01-01).
pub fn download_button_label(missing: &[Pack]) -> String {
    let t = i18n::t();
    let size = i18n::size(missing.iter().map(|pack| pack.bytes()).sum());
    let label = if missing.contains(&Pack::Clip) {
        t.btn_setup_aesthetics
    } else {
        t.add_v25.trim_end_matches('…')
    };
    format!("{label} ({size})")
}

/// The settings' *AI models*: first what they are for and the download, then under *Details*
/// which is there and where it runs, what the prediction learned from, reset and delete –
/// greyed out while there is nothing to reset or delete.
pub fn models(ui: &mut Ui, status: &Status, out: &mut ModelsOutput) {
    let t = i18n::t();
    ui.add(
        Label::new(
            RichText::new(i18n::keep_together(t.models_intro))
                .font(FontId::proportional(text::BODY))
                .color(tokens::TEXT),
        )
        .wrap(),
    );
    ui.add_space(14.0);
    let missing = status.missing();
    if !missing.is_empty() {
        let (_, tooltip) = download_label(&missing);
        if ui
            .add(theme::primary_button(&download_button_label(&missing)))
            .on_hover_text(tooltip)
            .clicked()
        {
            out.download = true;
        }
        ui.add_space(18.0);
    }

    ui.label(
        RichText::new(t.models_details)
            .font(theme::strong(text::BODY))
            .color(tokens::MUTED),
    );
    ui.add_space(6.0);
    let taste = match status.taste.model {
        Some((n, error)) if error.is_finite() => (t.taste_trained)(n, error),
        Some((n, _)) => (t.taste_photos)(n),
        None => t.taste_untrained.to_owned(),
    };
    for (label, value) in [
        ("CLIP", model_note(&status.aesthetics)),
        ("V2.5", model_note(&status.v25)),
        (t.model_faces, model_note(&status.faces)),
        (t.model_personal, taste),
    ] {
        row(ui, label, &value);
    }
    // The count above is more than the photos with stars: rejected ones count too (as 0 ★).
    let sources = status.taste.sources;
    if status.taste.examples > 0 {
        ui.add_space(4.0);
        let sources = (t.taste_sources)(sources.stars, sources.rejected);
        ui.add(Label::new(muted(&sources)).wrap());
    }
    ui.add_space(8.0);
    ui.add(Label::new(muted(t.explain_models)).wrap());
    ui.add_space(18.0);

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        // Nothing learned yet: nothing to forget.
        let learned = status.taste.examples > 0 || status.taste.model.is_some();
        if ui
            .add_enabled(learned, theme::secondary_button(t.btn_reset_taste))
            .clicked()
        {
            out.reset_taste = true;
        }
        // Nothing to delete while files are being downloaded or removed, or none is there.
        let deletable = !status.busy() && status.installed_bytes() > 0;
        if ui
            .add_enabled(deletable, theme::secondary_button(t.btn_delete_models))
            .clicked()
        {
            out.delete_models = true;
        }
    });
}

/// The settings' *Data*: ExifTool, the index, the folders.
pub fn data(ui: &mut Ui, exiftool: &ExifToolRow, index: &IndexRow, out: &mut ModelsOutput) {
    let t = i18n::t();
    out.download_exiftool = exiftool_row(ui, exiftool);
    ui.add_space(20.0);
    out.check_index = index_row(ui, index);
    ui.add_space(4.0);
    ui.add(Label::new(muted(t.check_index_tooltip)).wrap());
    ui.add_space(20.0);
    if let Ok(dir) = crate::paths::data_dir() {
        folder(ui, t.data_folder, &dir);
        ui.add_space(8.0);
    }
    if let Ok(dir) = crate::paths::models_dir() {
        folder(ui, t.models_folder, &dir);
        ui.add_space(12.0);
    }
    out.open_data_folder = ui.add(theme::secondary_button(t.about_open_data)).clicked();
}

/// ExifTool first: without it no mark is saved. A missing one gets its button (Windows) or
/// the install command (Linux) right there. `true`: the button was clicked.
fn exiftool_row(ui: &mut Ui, exiftool: &ExifToolRow) -> bool {
    let t = i18n::t();
    let (value, download) = match exiftool {
        ExifToolRow::Ready {
            version,
            bundled: true,
            ..
        } => ((t.exiftool_bundled)(version), false),
        ExifToolRow::Ready {
            version,
            downloaded,
            ..
        } => ((t.exiftool_found)(version, *downloaded), false),
        ExifToolRow::Missing { download, .. } => (t.exiftool_absent.to_owned(), *download),
        ExifToolRow::TooOld { version, download } => ((t.exiftool_old_state)(version), *download),
        ExifToolRow::Outdated { version } => (
            (t.exiftool_outdated)(version, crate::tools::EXIFTOOL_VERSION),
            true,
        ),
        ExifToolRow::Downloading { percent } => ((t.exiftool_downloading)(*percent), false),
    };
    row(ui, "ExifTool", &value);
    // What it is for first, then how to get it.
    ui.add_space(2.0);
    ui.add(Label::new(muted(t.exiftool_explain)).wrap());
    if let ExifToolRow::Missing {
        download: false,
        command,
    } = exiftool
    {
        ui.add_space(4.0);
        match command {
            Some(command) => {
                ui.add(Label::new(muted(t.exiftool_install_with)).wrap());
                ui.horizontal(|ui| {
                    let button = 24.0;
                    let width = (ui.available_width() - button - 8.0).max(40.0);
                    ui.allocate_ui_with_layout(
                        vec2(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            let text = RichText::new(command).font(FontId::monospace(text::SMALL));
                            ui.add(Label::new(text.color(tokens::TEXT)).wrap());
                        },
                    );
                    crate::ui::icons::copy_button(
                        ui,
                        vec2(button, button),
                        eframe::egui::Id::unique("exiftool-command-copied"),
                        command,
                        t.btn_copy_command,
                        t.command_copied,
                    );
                });
            }
            None => {
                ui.add(Label::new(muted(&(t.exiftool_install)(None))).wrap());
            }
        }
    }
    if !download {
        return false;
    }
    let size = i18n::size(crate::tools::EXIFTOOL.bytes);
    let label = if matches!(exiftool, ExifToolRow::Outdated { .. }) {
        (t.btn_exiftool_update)(crate::tools::EXIFTOOL_VERSION, &size)
    } else {
        (t.btn_exiftool)(&size)
    };
    ui.add_space(4.0);
    ui.add(theme::primary_button(&label)).clicked()
}

/// The index file: its size and *Check and compact* – greyed out with the reason while the
/// work runs or without a file. `true`: clicked.
fn index_row(ui: &mut Ui, index: &IndexRow) -> bool {
    let t = i18n::t();
    let value = match (index.busy, index.size) {
        (Some(busy), _) => busy.to_owned(),
        (None, Some(size)) => i18n::size(size),
        (None, None) => "–".to_owned(),
    };
    let mut clicked = false;
    ui.horizontal(|ui| {
        // The label level with the button.
        ui.set_min_height(theme::CONTROL);
        ui.label(
            RichText::new(t.index_label)
                .font(FontId::proportional(text::BODY))
                .color(tokens::MUTED),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let enabled = index.busy.is_none() && index.size.is_some();
            let tooltip = if index.size.is_some() {
                t.check_index_tooltip
            } else {
                t.index_in_memory
            };
            clicked = ui
                .add_enabled(enabled, theme::secondary_button(t.btn_check_index))
                .on_hover_text(tooltip)
                .on_disabled_hover_text(tooltip)
                .clicked();
            ui.add_space(8.0);
            ui.label(
                RichText::new(value)
                    .font(FontId::proportional(text::BODY))
                    .color(tokens::TEXT),
            );
        });
    });
    clicked
}

fn row(ui: &mut Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .font(FontId::proportional(text::BODY))
                .color(tokens::MUTED),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .font(FontId::proportional(text::BODY))
                    .color(tokens::TEXT),
            );
        });
    });
    ui.add_space(2.0);
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::analysis::{ModelState, TasteStatus};
    use eframe::egui::{Event, RawInput, Rect, pos2};

    pub(crate) fn status(aesthetics: ModelState, v25: ModelState) -> Status {
        Status {
            done: 0,
            total: 0,
            aesthetics,
            v25,
            faces: ModelState::Missing,
            taste: TasteStatus {
                examples: 0,
                sources: Default::default(),
                model: None,
            },
        }
    }

    fn index() -> IndexRow {
        IndexRow {
            size: Some(189 << 20),
            busy: None,
        }
    }

    fn run(status: &Status, events: Vec<Event>) -> (ModelsOutput, Vec<String>) {
        let ready = ExifToolRow::Ready {
            version: "13.59".into(),
            downloaded: true,
            bundled: false,
        };
        run_with(status, &ready, events)
    }

    fn run_with(
        status: &Status,
        exiftool: &ExifToolRow,
        events: Vec<Event>,
    ) -> (ModelsOutput, Vec<String>) {
        run_index(status, exiftool, &index(), events)
    }

    fn run_index(
        status: &Status,
        exiftool: &ExifToolRow,
        index: &IndexRow,
        events: Vec<Event>,
    ) -> (ModelsOutput, Vec<String>) {
        let ctx = crate::theme::test_context();
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 700.0));
        let mut out = ModelsOutput::default();
        let input = RawInput {
            screen_rect: Some(window),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            models(ui, status, &mut out);
            data(ui, exiftool, index, &mut out);
        });
        output.textures_delta.clear();
        let texts = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                eframe::egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        (out, texts)
    }

    #[test]
    fn offers_the_download_only_while_a_model_is_missing() {
        let t = crate::i18n::Lang::En.texts();
        let (_, missing) = run(
            &status(ModelState::Missing, ModelState::Missing),
            Vec::new(),
        );
        let starts =
            |texts: &[String], label: &str| texts.iter().any(|text| text.starts_with(label));
        assert!(starts(&missing, t.btn_setup_aesthetics), "{missing:?}");
        assert!(
            missing.iter().any(|text| text.contains("2.9 GB")),
            "{missing:?}"
        );
        // Nothing there: nothing to delete.
        assert!(missing.iter().any(|text| text == t.btn_delete_models));
        // CLIP is there, V2.5 is not: the same button, for V2.5.
        let (_, v25) = run(
            &status(ModelState::Available, ModelState::Missing),
            Vec::new(),
        );
        assert!(!starts(&v25, t.btn_setup_aesthetics));
        assert!(starts(&v25, t.add_v25.trim_end_matches('…')), "{v25:?}");
        let (_, ready) = run(
            &status(ModelState::Available, ModelState::Available),
            Vec::new(),
        );
        assert!(!starts(&ready, t.btn_setup_aesthetics) && !starts(&ready, "Load V2.5"));
        assert!(ready.iter().any(|text| text == t.btn_delete_models));
        // While one downloads, the other waits: no button.
        let downloading = ModelState::Downloading {
            received: 5,
            total: 10,
        };
        let (_, busy) = run(&status(downloading, ModelState::Missing), Vec::new());
        assert!(!starts(&busy, t.btn_setup_aesthetics) && !starts(&busy, "Load V2.5"));
    }

    /// The prediction's count is more than the photos with stars: the card says what it is.
    #[test]
    fn the_card_says_what_the_prediction_learns_from() {
        let t = crate::i18n::Lang::En.texts();
        let mut learning = status(ModelState::Available, ModelState::Available);
        let (_, untrained) = run(&learning, Vec::new());
        let breakdown = (t.taste_sources)(167, 2);
        assert!(!untrained.iter().any(|text| text.contains("Learned from")));
        learning.taste = TasteStatus {
            examples: 169,
            sources: crate::db::TasteSources {
                stars: 167,
                rejected: 2,
            },
            model: Some((169, 0.8)),
        };
        let (_, trained) = run(&learning, Vec::new());
        assert!(
            trained
                .iter()
                .any(|text| *text == crate::i18n::keep_together(&breakdown)),
            "{trained:?}"
        );
    }

    #[test]
    fn the_label_names_what_is_missing() {
        let t = crate::i18n::Lang::En.texts();
        // Tests never switch the language: `download_label` reads English.
        let (label, tooltip) = download_label(&[Pack::Clip, Pack::V25]);
        assert_eq!(label, t.enable_aesthetics);
        assert!(tooltip.contains("2.9 GB"), "{tooltip}");
        let (label, tooltip) = download_label(&[Pack::V25]);
        assert_eq!(label, t.add_v25);
        assert!(tooltip.contains("1.7 GB"), "{tooltip}");
    }

    /// The ExifTool row: its version, or the button (Windows) or the install command (Linux).
    #[test]
    fn the_exiftool_row_offers_what_is_missing() {
        let t = crate::i18n::Lang::En.texts();
        let models = status(ModelState::Available, ModelState::Available);
        let size = crate::i18n::size(crate::tools::EXIFTOOL.bytes);
        let button = (t.btn_exiftool)(&size);
        let (_, ready) = run(&models, Vec::new());
        assert!(
            ready
                .iter()
                .any(|text| *text == (t.exiftool_found)("13.59", true))
        );
        assert!(!ready.contains(&button));
        let missing = ExifToolRow::Missing {
            download: true,
            command: None,
        };
        let (_, windows) = run_with(&models, &missing, Vec::new());
        assert!(windows.contains(&button), "{windows:?}");
        assert!(windows.iter().any(|text| text == t.exiftool_absent));
        let command = "sudo apt install libimage-exiftool-perl".to_owned();
        let linux = ExifToolRow::Missing {
            download: false,
            command: Some(command.clone()),
        };
        let (_, linux) = run_with(&models, &linux, Vec::new());
        assert!(!linux.contains(&button));
        // The command alone, to be copied.
        assert!(linux.contains(&command), "{linux:?}");
        let old = ExifToolRow::TooOld {
            version: "12.10".into(),
            download: true,
        };
        let (_, old) = run_with(&models, &old, Vec::new());
        assert!(old.contains(&(t.exiftool_old_state)("12.10")) && old.contains(&button));
        let loading = ExifToolRow::Downloading { percent: 42.0 };
        let (_, loading) = run_with(&models, &loading, Vec::new());
        assert!(loading.contains(&(t.exiftool_downloading)(42.0)));
        // A downloaded one older than the pin: the newer version on the row and the button.
        let outdated = ExifToolRow::Outdated {
            version: "13.50".into(),
        };
        let newer = crate::tools::EXIFTOOL_VERSION;
        let (_, outdated) = run_with(&models, &outdated, Vec::new());
        assert!(
            outdated.contains(&(t.exiftool_outdated)("13.50", newer))
                && outdated.contains(&(t.btn_exiftool_update)(newer, &size)),
            "{outdated:?}"
        );
    }

    /// The index row: its size and the button; while the work runs, what it does.
    #[test]
    fn the_index_row_shows_its_size_or_the_work() {
        let t = crate::i18n::Lang::En.texts();
        let status = status(ModelState::Missing, ModelState::Missing);
        let ready = ExifToolRow::Ready {
            version: "13.59".into(),
            downloaded: true,
            bundled: false,
        };
        let (_, texts) = run_index(&status, &ready, &index(), Vec::new());
        assert!(texts.iter().any(|s| s == t.index_label), "{texts:?}");
        assert!(texts.iter().any(|s| s == t.btn_check_index));
        assert!(texts.contains(&crate::i18n::size(189 << 20)));
        let busy = IndexRow {
            size: Some(189 << 20),
            busy: Some(t.index_checking),
        };
        let (_, texts) = run_index(&status, &ready, &busy, Vec::new());
        assert!(texts.iter().any(|s| s == t.index_checking));
    }
}
