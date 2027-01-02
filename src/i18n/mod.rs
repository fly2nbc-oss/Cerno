//! UI languages: German, English, French, Spanish and Italian.
//!
//! Every language is one `Texts` literal, so a missing text is a compile error. Texts with
//! values are plain functions, which keeps the word order free per language and the
//! arguments type-checked. The current language is global (read on every frame, changed by
//! `L`); it starts as English, so tests are independent of the machine's locale.

use std::sync::atomic::{AtomicU8, Ordering};

mod de;
mod en;
mod es;
mod fr;
mod it;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    De,
    En,
    Fr,
    Es,
    It,
}

impl Lang {
    /// Order of `L`.
    pub const ALL: [Lang; 5] = [Self::De, Self::En, Self::Fr, Self::Es, Self::It];

    pub fn code(self) -> &'static str {
        match self {
            Self::De => "de",
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::It => "it",
        }
    }

    /// `de`, `de-DE`, `de_CH.UTF-8` → German.
    pub fn from_code(code: &str) -> Option<Self> {
        let primary = code.split(['-', '_', '.']).next()?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|l| l.code() == primary)
    }

    /// The language's own name.
    pub fn name(self) -> &'static str {
        match self {
            Self::De => "Deutsch",
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::It => "Italiano",
        }
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|l| *l == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::De => &de::TEXTS,
            Self::En => &en::TEXTS,
            Self::Fr => &fr::TEXTS,
            Self::Es => &es::TEXTS,
            Self::It => &it::TEXTS,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(1);

pub fn current() -> Lang {
    Lang::ALL
        .get(CURRENT.load(Ordering::Relaxed) as usize)
        .copied()
        .unwrap_or(Lang::En)
}

pub fn set(lang: Lang) {
    let index = Lang::ALL.iter().position(|l| *l == lang).unwrap_or(1);
    CURRENT.store(index as u8, Ordering::Relaxed);
}

/// Texts of the current language.
pub fn t() -> &'static Texts {
    current().texts()
}

/// The colour's name in the current language. The file still stores the English XMP name.
pub fn label_name(label: crate::metadata::Label) -> &'static str {
    use crate::metadata::Label;
    let t = t();
    match label {
        Label::Red => t.label_red,
        Label::Yellow => t.label_yellow,
        Label::Green => t.label_green,
        Label::Blue => t.label_blue,
        Label::Purple => t.label_purple,
    }
}

/// The system language if Cerno speaks it, otherwise English.
pub fn system_default() -> Lang {
    sys_locale::get_locale()
        .as_deref()
        .and_then(Lang::from_code)
        .unwrap_or(Lang::En)
}

/// How capture dates are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateStyle {
    /// 2026-09-12
    Iso,
    /// 12.09.2026 or 12/09/2026
    DayMonthYear(char),
}

/// `2026-09-12 14:03` (as `metadata` stores it) in the current language's style.
pub fn date(taken: &str) -> String {
    format_date(t(), taken)
}

fn format_date(t: &Texts, taken: &str) -> String {
    let style = t.date_style;
    let (Some(y), Some(m), Some(d)) = (taken.get(0..4), taken.get(5..7), taken.get(8..10)) else {
        return taken.to_owned();
    };
    let time = taken.get(10..).unwrap_or_default();
    match style {
        DateStyle::Iso => taken.to_owned(),
        DateStyle::DayMonthYear(sep) => format!("{d}{sep}{m}{sep}{y}{time}"),
    }
}

/// The day of a capture time in milliseconds (`12.09.2026`), without the time of day: the
/// grid's floating date.
pub fn format_day(t: &Texts, ms: i64) -> String {
    let taken = crate::metadata::format_millis(ms);
    format_date(t, taken.get(..10).unwrap_or(&taken))
}

/// `48.52160° N, 9.05760° E` with the language's compass letters.
pub fn coordinates(lat: f64, lon: f64) -> String {
    format_coordinates(t(), lat, lon)
}

fn format_coordinates(t: &Texts, lat: f64, lon: f64) -> String {
    let [north, south, east, west] = t.compass;
    format!(
        "{:.5}° {}, {:.5}° {}",
        lat.abs(),
        if lat < 0.0 { south } else { north },
        lon.abs(),
        if lon < 0.0 { west } else { east },
    )
}

/// `850 MB` / `4.1 GB` with this language's unit (French `Go`); 1 GB = 10⁹ bytes.
pub fn size(bytes: u64) -> String {
    format_sizes(t(), None, bytes)
}

/// `1.2 / 8.4 GB`: both in the unit of the total.
pub fn sizes(done: u64, total: u64) -> String {
    format_sizes(t(), Some(done), total)
}

fn format_sizes(t: &Texts, done: Option<u64>, total: u64) -> String {
    let [kb, mb, gb] = t.size_units;
    let (scale, unit, decimals) = match total {
        0..1_000_000 => (1e3, kb, 0),
        1_000_000..10_000_000 => (1e6, mb, 1),
        10_000_000..1_000_000_000 => (1e6, mb, 0),
        _ => (1e9, gb, 1),
    };
    let show = |bytes: u64| format!("{:.*}", decimals, bytes as f64 / scale);
    match done {
        Some(done) => format!("{} / {} {unit}", show(done), show(total)),
        None => format!("{} {unit}", show(total)),
    }
}

/// `Strg+Z` / `Ctrl+Z` with this language's key name.
pub fn with_ctrl(key: &str) -> String {
    format!("{}+{key}", t().key_ctrl)
}

/// `Umschalt+Tab` / `Shift+Tab` with this language's key name.
pub fn with_shift(key: &str) -> String {
    format!("{}+{key}", t().key_shift)
}

/// Glues "50 %", French "valeur :" and a menu path's "Settings ›" together, so wrapping never
/// leaves a lone sign at the start of a line (egui does not break at U+00A0).
pub fn keep_together(text: &str) -> String {
    let mut out = text.to_owned();
    for sign in ['%', ':', ';', '?', '!', '›', '▸'] {
        out = out.replace(&format!(" {sign}"), &format!("\u{a0}{sign}"));
    }
    out
}

/// One line of the help page: keys (comma-separated, each drawn as a key cap) and what they do.
pub type HelpRow = (&'static str, &'static str);

/// One section of the help page's shortcuts: a title and its rows. Every language has the same
/// sections with the same rows and the same number of keys per row (tested).
pub type KeySection = (&'static str, &'static [HelpRow]);

/// One section of the help page's tips: a title and its tips, a paragraph each.
pub type TipSection = (&'static str, &'static [&'static str]);

pub struct Texts {
    pub date_style: DateStyle,
    /// North, south, east, west.
    pub compass: [&'static str; 4],
    /// Kilobyte, megabyte, gigabyte (French `Ko`, `Mo`, `Go`).
    pub size_units: [&'static str; 3],
    /// Modifier key names as printed on this language's keyboards (`Strg`, `Umschalt`).
    pub key_ctrl: &'static str,
    pub key_shift: &'static str,
    /// The Delete key as printed on keyboards (menu shortcuts).
    pub key_delete: &'static str,

    // Toolbar.
    pub sort: fn(&str) -> String,
    pub filter_stars: fn(u8) -> String,
    pub filter_blurry: &'static str,
    pub filter_blurry_tooltip: &'static str,
    /// The later copy, not the first identical photo.
    pub filter_duplicate: &'static str,
    pub filter_duplicate_tooltip: &'static str,
    /// The filter for JPEGs that end inside their image data (`jpeg_info::is_complete`).
    pub filter_incomplete: &'static str,
    pub filter_incomplete_tooltip: &'static str,
    /// People filter (a face found / none): the menu row and the icon chip's tooltip.
    pub filter_people: &'static str,
    pub filter_no_people: &'static str,
    pub filter_people_tooltip: &'static str,
    /// The 🗑 box: photos deleted in Cerno, lying in `.originals`.
    pub filter_deleted: &'static str,
    /// The filter box of the photos marked in Cerno (`V`, CER-74).
    pub filter_pinned: &'static str,
    /// The pinned filter's tooltip names what `Alt+V` and `Ctrl+Shift+V` do (CER-81).
    pub pins_open_all: &'static str,
    pub pins_clear_all: &'static str,
    pub pin_filter_hint: &'static str,
    pub pin_set: &'static str,
    pub pin_cleared: &'static str,
    /// An online-only photo (CER-83): the cell's tooltip.
    pub cloud_only: &'static str,
    /// The hint while an online-only photo is fetched to be shown.
    pub cloud_loading: &'static str,
    pub pins_cleared: &'static str,
    pub pin_fact: &'static str,
    pub cmd_pin: &'static str,
    pub cmd_clear_pins: &'static str,
    /// *Pinned ▸ Show collection*: the collection (CER-74).
    pub cmd_open_pins: &'static str,
    /// The photo show: the menu row and the card's title.
    pub cmd_show: &'static str,
    pub show_hint: &'static str,
    pub show_photos: &'static str,
    /// Selection, shown, pinned.
    pub show_from: [&'static str; 3],
    pub show_from_hints: [&'static str; 3],
    pub show_music: &'static str,
    pub show_folder_pick: &'static str,
    pub show_folder_change: &'static str,
    pub show_folder_empty: &'static str,
    /// Under the list of pieces.
    pub show_drop: &'static str,
    pub show_style: &'static str,
    /// As `show::Style::ALL`.
    pub show_styles: [&'static str; 8],
    pub show_style_hints: [&'static str; 8],
    pub show_tempo: &'static str,
    /// As `show::plan::Tempo::ALL`.
    pub show_tempos: [&'static str; 3],
    /// The title over the start.
    pub show_name: &'static str,
    pub show_name_hint: &'static str,
    pub show_sound: &'static str,
    /// Off, soft.
    pub show_sounds: [&'static str; 2],
    pub show_sound_hint: &'static str,
    pub show_no_videos: &'static str,
    pub show_start: &'static str,
    /// The music is being analysed.
    pub show_listening: &'static str,
    /// Length, photos in the show, of how many, videos in it.
    pub show_line: fn(&str, usize, usize, usize, usize) -> String,
    /// The button to the pictures of the show, its tooltip and the card's title.
    pub show_choose: &'static str,
    pub show_choose_hint: &'static str,
    pub show_choose_title: &'static str,
    /// Every picture, those in the show, those out of it, the videos.
    pub show_choose_tabs: [&'static str; 4],
    /// Who chose the pictures: Cerno or the user.
    pub show_choose_auto: &'static str,
    pub show_choose_hand: &'static str,
    pub show_auto: &'static str,
    pub show_auto_hint: &'static str,
    pub show_done: &'static str,
    pub show_choose_keys: &'static str,
    /// As `show::plan::LeftOut`.
    pub show_reasons: [&'static str; 7],
    /// A further piece's name and length; whether everything fits then.
    pub show_suggest: fn(&str, &str, bool) -> String,
    pub show_add: &'static str,
    /// The ticked music starts over so that all photos fit.
    pub show_rounds: fn(usize) -> String,
    pub show_online: fn(usize) -> String,
    /// A piece that can't be opened.
    pub show_unplayable: &'static str,
    pub show_silent: &'static str,
    /// Under the card.
    pub show_keys: &'static str,
    /// Ends the running show: the × in its bar.
    pub show_end: &'static str,
    /// Plays the preview with its music (`Space`).
    pub show_hear: &'static str,
    /// Goes on without sound.
    pub show_hear_off: &'static str,
    /// Why there is nothing to hear.
    pub show_hear_none: &'static str,
    /// In the empty search field over a long list of pieces.
    pub show_search: &'static str,
    /// The show as a file: the button, its tooltip.
    pub show_export: &'static str,
    pub show_export_hint: &'static str,
    pub export_title: &'static str,
    pub export_name: &'static str,
    pub export_folder: &'static str,
    pub export_size: &'static str,
    /// 720p, 1080p, 4K.
    pub export_size_hints: [&'static str; 3],
    pub export_codec: &'static str,
    /// H.264, HEVC.
    pub export_codec_hints: [&'static str; 2],
    pub export_no_codec: &'static str,
    pub export_no_encoder: &'static str,
    /// Length, pictures a second, about how much the file takes.
    pub export_line: fn(&str, usize, &str) -> String,
    pub export_rights: &'static str,
    pub export_start: &'static str,
    pub export_back: &'static str,
    pub export_reveal: &'static str,
    /// Percent and the time left.
    pub export_progress: fn(usize, Option<&str>) -> String,
    pub export_goes_on: &'static str,
    pub export_cancel: &'static str,
    pub export_stopping: &'static str,
    /// File name, size, folder.
    pub export_done: fn(&str, &str, &str) -> String,
    pub export_cancelled: &'static str,
    pub export_failed: fn(&str) -> String,
    /// Cerno is being closed while an export runs.
    pub export_quit_title: &'static str,
    pub export_quit_text: &'static str,
    pub export_quit_no: &'static str,
    /// Why a photo can’t be moved, renamed or deleted.
    pub busy_exporting: &'static str,
    /// The collection's name: window title and where a folder's name would be.
    pub pins_title: &'static str,
    pub pins_hint: &'static str,
    pub pins_folder_only: &'static str,
    pub pins_none: &'static str,
    pub confirm_clear_pins_title: &'static str,
    pub confirm_clear_pins_text: fn(usize) -> String,
    pub btn_clear_pins: &'static str,
    pub filter_deleted_tooltip: &'static str,
    pub filter_deleted_none: &'static str,
    /// "without ✕": the rejected photos are hidden (menu row, tooltip title).
    pub filter_hide_rejected: &'static str,
    /// The word before the cross in the filter bar's "without ✕" box.
    pub filter_without: &'static str,
    pub filter_hide_rejected_tooltip: &'static str,
    pub menu_name_list: &'static str,
    pub name_list_title: &'static str,
    pub name_list_intro: &'static str,
    pub name_list_hint: &'static str,
    pub name_list_missing: &'static str,
    pub name_list_ambiguous: &'static str,
    pub name_list_apply: &'static str,
    pub name_list_chip_tooltip: &'static str,
    pub name_list_found: fn(usize, usize) -> String,
    pub name_list_chip: fn(usize, usize) -> String,
    /// The keyword filter (CER-68): the menu bar's row, the card, the chip.
    pub menu_keywords: &'static str,
    pub keywords_title: &'static str,
    pub keywords_intro: &'static str,
    pub keywords_search_hint: &'static str,
    /// The card's row for the photos without any keyword (also the chip's label).
    pub keywords_none: &'static str,
    pub keywords_empty: &'static str,
    /// Photos the analysis has not read yet: their keywords are not in the card.
    pub keywords_unread: fn(usize) -> String,
    pub keywords_chip: fn(&str) -> String,
    pub keywords_chip_tooltip: fn(&str) -> String,
    pub align_camera_hint: &'static str,
    pub align_needs_compare: &'static str,
    pub align_no_time: &'static str,
    pub align_same_camera: &'static str,
    pub menu_camera_time: &'static str,
    pub camera_time_title: &'static str,
    /// Menu bar › This photo: the rename card (`F2`).
    pub cmd_rename: &'static str,
    /// Menu bar › Photos shown: the rename card for every photo shown (`Shift+F2`).
    pub cmd_rename_all: &'static str,
    pub rename_title: &'static str,
    pub rename_all_title: fn(usize) -> String,
    /// The rename patterns in `rename::Pattern::ALL`'s order.
    pub rename_patterns: [&'static str; 4],
    pub rename_name: &'static str,
    pub rename_text: &'static str,
    pub rename_no_time: &'static str,
    pub rename_keeps: &'static str,
    pub rename_unchanged: &'static str,
    pub rename_apply: &'static str,
    pub rename_keys: &'static str,
    pub rename_empty: &'static str,
    pub rename_bad_char: fn(char) -> String,
    pub rename_reserved: &'static str,
    pub rename_ending: &'static str,
    pub rename_too_long: &'static str,
    pub rename_taken: &'static str,
    pub rename_nothing: &'static str,
    /// The batch card: how many photos of those shown get a new name.
    pub rename_count: fn(usize, usize) -> String,
    /// After a rename: renamed, skipped, and the first failure (name, error).
    pub rename_done: fn(usize, usize, &str, &str) -> String,
    pub camera_time_intro: &'static str,
    pub camera_time_reset: &'static str,
    pub camera_time_invalid: &'static str,
    pub camera_time_apply: &'static str,
    pub camera_time_none: &'static str,
    pub camera_time_applied: &'static str,
    pub camera_aligned: fn(&str, &str) -> String,
    pub camera_time_photos: fn(usize) -> String,
    pub camera_time_tooltip: fn(&str, &str) -> String,
    pub cmd_pairs: &'static str,
    pub pairs_hint: &'static str,
    /// Settings ▸ the update check's switch.
    pub cmd_update_check: &'static str,
    pub update_check_hint: &'static str,
    /// Once per new version: the version, and where its link is.
    pub update_available: fn(&str) -> String,
    /// The menu row (and the settings' link) to a newer version's page.
    pub cmd_update_download: fn(&str) -> String,
    /// The first start's card: may Cerno check for updates once a day?
    pub update_ask_title: &'static str,
    pub update_ask_text: &'static str,
    /// Its two buttons.
    pub btn_update_yes: &'static str,
    pub btn_update_no: &'static str,
    pub pairs_on: &'static str,
    pub pairs_off: &'static str,
    pub pair_badge: &'static str,
    /// Settings: an iPhone Live Photo's picture and clip as one photo (CER-73).
    pub cmd_live_pairs: &'static str,
    pub live_pairs_hint: &'static str,
    pub live_on: &'static str,
    pub live_off: &'static str,
    /// Settings: a folder reopens at the photo shown when it was left (CER-84).
    pub cmd_resume: &'static str,
    pub resume_setting_hint: &'static str,
    pub resume_on: &'static str,
    pub resume_off: &'static str,
    /// The hint when a folder reopens at the photo where it was left: name, position, count.
    pub resume_notice: fn(&str, usize, usize) -> String,
    /// The cell's badge of a Live Photo.
    pub live_badge: &'static str,
    pub live_note: &'static str,
    pub pair_edit_jpeg_only: &'static str,
    pub pair_raw_marks: fn(&str) -> String,
    pub filter_clear: &'static str,
    /// The filter bar's photos / videos box and the same rows in Filter ▸.
    pub media_all: &'static str,
    pub media_photos: &'static str,
    pub media_videos: &'static str,
    pub media_no_videos: &'static str,
    /// The filter bar's camera box: every camera, the default …
    pub camera_all: &'static str,
    /// … what it does …
    pub camera_tooltip: &'static str,
    /// … and why it is greyed out: one camera, or none known (yet).
    pub camera_one: &'static str,
    pub camera_none: &'static str,
    /// The filter bar's first box and Filter ▸ Best photos ▸: the best N photos.
    pub top_photos: fn(u16) -> String,
    /// What each Top level (10, 25, 50, 100, 250) is for, beside it in the list.
    pub top_purposes: [&'static str; 5],
    /// Tooltip of the first box: what it chooses, and how Top N picks.
    pub top_tooltip: &'static str,
    /// Why the action menu's delete row is greyed out while Top N is on.
    pub bulk_delete_top: &'static str,
    /// Top N greyed out while only the bin box is ticked of its group.
    pub top_only_deleted: &'static str,
    /// The bin box greyed out while Top N is on and it would stand alone in its group.
    pub deleted_with_top: &'static str,
    /// The filter bar's last box: only photos like the chosen one.
    pub filter_similar: &'static str,
    /// The filter mode's keys (`Ctrl+F`), under the box its frame stands on.
    pub filter_mode_hint: &'static str,
    /// The folder mode's keys (`Ctrl+F9`), under the folder its frame stands on.
    pub folder_mode_hint: &'static str,
    /// The filter mode in the filter bar button's tooltip, as in the help.
    pub filter_mode_name: &'static str,
    /// That box while it is on, with the (shortened) name of the photo it is about.
    pub filter_similar_to: fn(&str) -> String,
    pub menu_similar_to: fn(&str) -> String,
    /// Tooltip of the box; the threshold in percent.
    pub similar_tooltip: fn(f32) -> String,
    /// In the info bar while the filter is on: how alike the current photo is, in percent.
    pub similar_fact: fn(f32) -> String,
    /// Hints when `M` can't filter.
    pub similar_needs_model: &'static str,
    pub similar_not_analysed: &'static str,
    pub similar_none: fn(f32) -> String,
    pub refresh_order: &'static str,
    pub refresh_order_tooltip: &'static str,
    pub analyzing_progress: fn(usize, usize) -> String,
    pub enable_aesthetics: &'static str,
    pub enable_aesthetics_tooltip: fn(&str) -> String,
    /// Instead of `enable_aesthetics` when only V2.5 is missing.
    pub add_v25: &'static str,
    pub add_v25_tooltip: fn(&str) -> String,
    pub downloading_model: fn(f64) -> String,
    pub aesthetics_loading: &'static str,
    pub aesthetics_failed: &'static str,

    // Sorting and filtering.
    pub sort_name: &'static str,
    pub sort_rating: &'static str,
    pub sort_aesthetics: &'static str,
    pub sort_personal: &'static str,
    pub sort_sharpness: &'static str,
    pub sort_taken: &'static str,
    pub filter_unrated: &'static str,
    pub filter_rejected: &'static str,
    pub selection_delete: &'static str,
    /// The menu's rows on many photos; how many is in the group's title.
    pub bulk_copy: &'static str,
    pub bulk_move: &'static str,
    pub bulk_delete: &'static str,
    /// Tooltip of the delete row: what goes, and where.
    pub bulk_delete_hint: &'static str,
    /// The selection's filter box and its mark on a cell (CER-89).
    pub filter_selected: &'static str,
    /// What the selection is, in the selection box's tooltip and the menu's rows.
    pub selection_hint: &'static str,
    /// Nothing is selected: the box and the rows on the selection are greyed out.
    pub selection_none: &'static str,
    /// Why *Pin selection* is greyed out: every selected photo is hidden by the filter.
    pub selection_all_hidden: &'static str,
    /// A folder dropped on the window while a card is open (rename, a question …).
    pub drop_card_open: &'static str,
    /// The selection was let go.
    pub selection_cleared: &'static str,
    /// A deleted photo (the bin box) takes no selection.
    pub selection_deleted: &'static str,
    /// The info bar's selection count: a click lets every photo go.
    pub selection_clear_tooltip: &'static str,
    /// The rows on many while photos are selected.
    pub sel_bulk_hint: &'static str,
    pub cmd_select_all: &'static str,
    pub cmd_clear_selection: &'static str,
    pub cmd_pin_selection: &'static str,
    /// The selection's count: selected and shown, and hidden by a filter.
    pub selected_count: fn(usize, usize) -> String,
    /// *Pin selection*: how many were pinned.
    pub selection_pinned: fn(usize) -> String,
    pub delete_rejected_hint: &'static str,
    /// The action menu's row for the deleted photos the filter shows.
    pub bulk_restore: &'static str,
    pub bulk_restore_hint: &'static str,
    /// The filter bar's count while a filter is on: shown of all.
    pub photos_shown: fn(usize, usize) -> String,
    /// The filter bar's count without a filter.
    pub photos_count: fn(usize) -> String,
    pub photos_badge_tooltip: &'static str,
    /// The info bar's position while a filter hides photos and the filter bar is hidden: the photo, how many show, how many there are.
    pub filtered_position: fn(usize, usize, usize) -> String,
    /// Its tooltip; it names `Shift+F` (the key, named in this language).
    pub filtered_hint: fn(&str) -> String,
    /// The hint when `Shift+F` sets the filter aside (the key, named in this language).
    pub filter_aside_set: fn(&str) -> String,
    /// The info bar's mark while `Shift+F` has set the filter aside (the key, named in this
    /// language), its tooltip, and the hint when there is no filter to set aside.
    pub filter_aside_mark: fn(&str) -> String,
    pub filter_aside_hint: fn(&str) -> String,
    pub filter_aside_none: fn(&str) -> String,
    /// A photo opened directly that the filter hides: the filter went aside (name, key).
    pub filter_aside_opened: fn(&str, &str) -> String,
    /// The info bar while marks could not be written into their files: how many files (ticket CER-57); also the title of its card.
    pub unsaved_fact: fn(usize) -> String,
    /// Its tooltip.
    pub unsaved_tooltip: &'static str,
    /// The card of the marks not written: what happened.
    pub unsaved_text: &'static str,
    /// The same card when Cerno is closed: what quitting now means.
    pub unsaved_exit_text: &'static str,
    /// The card lists a few files; how many more there are.
    pub unsaved_more: fn(usize) -> String,
    /// While the card's try runs.
    pub unsaved_retrying: &'static str,
    /// The try from the card wrote everything.
    pub unsaved_all_saved: &'static str,
    pub label_red: &'static str,
    pub label_yellow: &'static str,
    pub label_green: &'static str,
    pub label_blue: &'static str,
    pub label_purple: &'static str,

    // Info bar.
    pub meter_aesthetics_tooltip: &'static str,
    pub meter_sharpness: &'static str,
    /// Beside the sharpness: the focus missed the eyes of the face (`view::Sharpness::focus_missed`).
    pub eyes_soft: &'static str,
    /// Tooltip of the mark beside the sharpness when the eyes are soft.
    pub eyes_soft_tooltip: &'static str,
    pub probably_blurry: &'static str,
    /// Beside the stars, and in a cell's tooltip: the JPEG ends inside its image data.
    pub incomplete_fact: &'static str,
    pub incomplete_tooltip: &'static str,
    pub analyzing: &'static str,
    pub saving: &'static str,
    /// Shown while auto-advance is on.
    pub auto_advance_on: &'static str,
    /// Position within a series, 1-based, and how many photos the series has.
    pub series_position: fn(u32, u32) -> String,
    pub duplicate_of: fn(&str) -> String,
    /// Marks a rejected photo (info bar, compare label).
    pub rejected: &'static str,
    /// Tooltip of a video's cell in the filmstrip (the play sign).
    pub filmstrip_video: &'static str,
    pub star_tooltip: fn(u8) -> String,
    /// Tooltip over the light stars: the prediction, 0..=5.
    pub personal_hint: fn(f32) -> String,
    pub zoom: fn(f32) -> String,
    /// The zoom of a RAW file: 100 % is the size of its preview, not of the sensor.
    pub zoom_preview: fn(f32) -> String,
    /// A RAW file's preview too small to judge sharpness (`raw::SMALL_PREVIEW_PX`), its long
    /// side in pixels: the tooltip of the zoom in the info bar and of the row in Details › File.
    pub small_preview_tooltip: fn(u32) -> String,
    pub digital_zoom: fn(f64) -> String,
    pub button_toolbar: &'static str,
    pub button_details: &'static str,
    pub button_filmstrip: &'static str,
    pub button_help: &'static str,
    /// The view switcher in the info bar: the photo, the grid, the faces of the photo.
    pub view_photo: &'static str,
    pub view_grid: &'static str,
    pub view_scenes: &'static str,
    pub view_faces: &'static str,
    /// Why the faces button is greyed out on a video.
    pub faces_video: &'static str,
    /// Why the filmstrip button is greyed out in the grid.
    pub filmstrip_in_grid: &'static str,
    /// The grid's floating date over photos without a capture time (they stand last in
    /// capture-time order).
    pub grid_no_date: &'static str,
    /// Why the filmstrip button is greyed out in the scene view.
    pub filmstrip_in_scenes: &'static str,
    /// Why the sort box is greyed out in the scene view (it is always capture-time order).
    pub sort_in_scenes: &'static str,
    /// The scene view's header over the photos without a capture time (they come last).
    pub scene_untimed: &'static str,
    /// The scene view's header over single photos collected in a row (each a scene of one).
    pub scene_singles: &'static str,
    /// The faces button's tooltip while the photo has faces large enough to judge.
    pub faces_button: fn(usize) -> String,
    /// The menu button's name: it switches the menu bar on the left.
    pub button_side_bar: &'static str,
    /// Short labels where the menu's are too long for the bar: the quarter turns' row, the
    /// compare row that sets a camera's clock, the overlay's two modes.
    pub bar_rotate: &'static str,
    pub bar_colour: &'static str,
    /// The stars row of *This photo* (☆, 1★–5★).
    pub bar_stars: &'static str,
    pub bar_align_camera: &'static str,
    pub bar_overlay_sharpness: &'static str,
    pub bar_overlay_exposure: &'static str,
    /// Why *Delete rejected* and *Put back* are greyed out: nothing to do.
    pub bar_none_rejected: &'static str,
    pub bar_none_deleted: &'static str,
    pub button_language: fn(&str) -> String,

    // The menu bar's rows.
    pub cmd_fullscreen: &'static str,
    pub cmd_compare: &'static str,
    pub cmd_quad: &'static str,
    pub cmd_zoom: &'static str,
    /// The menu bar's split view (`Alt+C`): the photo whole and at 100 % side by side.
    pub cmd_split: &'static str,
    /// View ▸ Overlay ▸ (`O`): marks on the photo.
    pub menu_overlay: &'static str,
    pub overlay_off: &'static str,
    pub overlay_sharpness: &'static str,
    pub overlay_exposure: &'static str,
    /// In the info bar while the overlay is on.
    pub overlay_fact_sharpness: &'static str,
    pub overlay_fact_exposure: &'static str,
    /// Hints when `O` switches, with the legend.
    pub overlay_hint_sharpness: &'static str,
    pub overlay_hint_exposure: &'static str,
    pub overlay_hint_off: &'static str,
    /// Tooltip of the eye next to Sharpness and Exposure in the details panel.
    pub overlay_show_on_photo: &'static str,
    pub cmd_reject: &'static str,
    pub cmd_delete_rejected: &'static str,
    pub cmd_auto_advance: &'static str,
    /// The gamepad (CER-93): *Settings*' switch, why it is greyed out, the first one's hint.
    pub cmd_pad_advance: &'static str,
    pub pad_advance_hint: &'static str,
    pub pad_none: &'static str,
    pub pad_found: &'static str,
    pub cmd_subfolders: &'static str,
    /// Hint after `Ctrl+U` (or the menu) turned subfolders on.
    pub subfolders_on: &'static str,
    pub subfolders_off: &'static str,
    pub menu_view: &'static str,
    /// Submenu of This photo: open it in another program (`E`).
    pub menu_external: &'static str,
    /// Pick a program file by hand (remembered).
    pub external_other: &'static str,
    /// Windows: the system's own "Open with" chooser – what is picked there is not remembered.
    pub external_chooser: &'static str,
    /// Linux, instead of `external_chooser`: `xdg-open` starts the default program, it shows no choice.
    pub external_default: &'static str,
    /// Shows the photo's file selected in Windows Explorer.
    pub reveal_explorer: &'static str,
    /// Linux: opens the photo's folder in the file manager.
    pub reveal_file_manager: &'static str,
    /// Title of the file dialog for another program.
    pub external_pick_title: &'static str,
    /// The photo is open in another program.
    pub external_opened: fn(&str) -> String,
    /// Another program saved the photo; Cerno shows the new version.
    pub external_reloaded: fn(&str) -> String,
    /// The program could not be started (or the original not be kept).
    pub external_failed: fn(&str) -> String,
    pub menu_language: &'static str,
    pub menu_models: &'static str,
    /// The settings window: its sections, *AI models* being `menu_models`.
    pub settings_general: &'static str,
    pub settings_photos: &'static str,
    pub settings_marking: &'static str,
    pub settings_data: &'static str,
    /// The settings window: a sentence below a switch, the paths in *Data*.
    pub auto_advance_hint: &'static str,
    pub exiftool_explain: &'static str,
    pub data_folder: &'static str,
    pub models_folder: &'static str,
    /// Menu group: sorting and filtering, and what acts on every photo the filter shows.
    pub menu_visible: &'static str,
    /// The same group while photos are selected (CER-89).
    pub menu_selection: &'static str,
    /// What acts on every photo of the folder, shown or not.
    pub menu_folder: &'static str,
    /// What acts on the pins of every folder.
    pub menu_pins: &'static str,
    /// The filters with a card of their own.
    pub menu_filter: &'static str,
    /// Behind the selection's count: selected photos the filter hides.
    pub menu_hidden: fn(usize) -> String,
    /// Menu group: auto advance, subfolders, language, models.
    pub menu_settings: &'static str,
    /// Colour label submenu: remove the colour.
    pub label_none: &'static str,

    // Crop and straighten (`R`), quarter turns.
    pub cmd_rotate_ccw: &'static str,
    pub cmd_rotate_cw: &'static str,
    pub cmd_crop: &'static str,
    pub cmd_undo: &'static str,
    pub edit_not_jpeg: &'static str,
    /// Tooltip of the play button over a video's frame.
    pub video_play_hint: &'static str,
    /// Tooltips of the video bar.
    pub video_play_pause: &'static str,
    pub video_mute: &'static str,
    pub video_volume: &'static str,
    /// The volume's tooltip while a Live Photo's clip plays: the arrows still browse there.
    pub video_volume_live: &'static str,
    /// Zoom keys or compare on a video.
    pub video_no_zoom: &'static str,
    pub video_no_compare: &'static str,
    /// Once per run: no sound device, the video plays without sound.
    pub video_no_sound: &'static str,
    /// The system's player could not be started.
    pub video_play_failed: fn(&str) -> String,
    pub edit_writing: &'static str,
    /// The edited photo is no longer the current one (a copy finished, a filter changed).
    pub edit_cancelled: &'static str,
    /// Why an action waits: one action at a time on a photo.
    pub busy_editing: &'static str,
    pub busy_copying: &'static str,
    pub busy_moving: &'static str,
    pub busy_renaming: &'static str,
    /// Every change waits while the index is being repaired.
    pub busy_repairing: &'static str,
    /// Zoomed in, the full resolution could not be read: the enlarged preview is shown.
    pub full_unavailable: &'static str,
    /// Why a deleted photo takes no mark or edit.
    pub busy_deleted: &'static str,
    /// Straighten, crop, quarter turns and Ctrl+Z are off while the index is the in-memory fallback.
    pub edit_needs_index: &'static str,
    /// Why stars, colours and edits are greyed out: no ExifTool.
    pub exiftool_missing: &'static str,
    pub exiftool_too_old: &'static str,
    pub exiftool_loading: &'static str,
    /// Linux: how to install ExifTool – the command for the distribution, if it is known.
    pub exiftool_install: fn(Option<&str>) -> String,
    pub edit_reencoded: &'static str,
    pub undo_done: &'static str,
    pub undo_nothing: &'static str,
    /// The menu's *Undo* row while the session's newest mark or edit is what `Ctrl+Z` takes
    /// back: what (`undo_what_*`), the photo's name.
    pub undo_mark_row: fn(&str, &str) -> String,
    pub undo_what_stars: &'static str,
    pub undo_what_reject: &'static str,
    pub undo_what_colour: &'static str,
    pub undo_what_edit: &'static str,
    pub undo_what_rename: &'static str,
    pub undo_what_pin: &'static str,
    /// After `Ctrl+Z` took a mark back: the photo's name, what it has now (`3 stars`,
    /// `Unrated`, `No colour`, a colour).
    pub undo_mark_done: fn(&str, &str) -> String,
    /// Puts the deleted photo shown back into its folder (`Ctrl+Z`).
    pub cmd_restore: &'static str,
    /// Photos put back, how many of them under a new name, and the (new) name of the first.
    pub restored: fn(usize, usize, &str) -> String,
    pub restore_failed: fn(usize, &str, &str) -> String,
    /// Beside the name in the info bar while a deleted photo shows.
    pub deleted_mark: &'static str,
    pub faces_loading: &'static str,
    pub faces_unknown: &'static str,
    pub faces_none: &'static str,
    pub faces_only_small: &'static str,
    pub faces_zoom_hint: &'static str,
    pub faces_grid_hint: &'static str,
    pub cmd_face_grid: &'static str,
    /// In the info bar while a RAW file shows: its embedded JPEG preview, not a development.
    pub raw_preview_fact: &'static str,
    /// After a size or a section title that is about a RAW file's preview.
    pub preview_word: &'static str,
    pub edit_failed: fn(&str) -> String,
    /// The banner hint while cropping and straightening (`R`).
    pub edit_hint_crop: &'static str,
    pub ratio_original: &'static str,
    pub crop_landscape: &'static str,
    pub crop_portrait: &'static str,

    // Photo area, compare mode and deletion.
    pub loading: &'static str,
    pub cannot_show: &'static str,
    pub no_match: &'static str,
    /// An open folder whose only photos were deleted (count).
    pub deleted_only: fn(usize) -> String,
    /// The button that ticks the bin box (count).
    pub deleted_show: fn(usize) -> String,
    /// `.originals` was opened and holds no deleted photo.
    pub aside_none: &'static str,
    /// `.originals` or a photo in it was opened: this many deleted photos show.
    pub aside_opened: fn(usize) -> String,
    /// A kept original was opened: the photo it belongs to shows.
    pub aside_kept: fn(&str) -> String,
    pub drop_to_open: &'static str,
    pub compare_left: &'static str,
    pub compare_right: &'static str,
    /// Filmstrip badge of the left photo in compare mode (one letter).
    pub compare_left_badge: &'static str,
    pub keeps_this: fn(&str) -> String,
    pub compare_needs_two: &'static str,
    /// `Shift+A` / `Shift+D` at the end of the view: the comparison ends.
    pub compare_last: &'static str,
    pub deleting: fn(usize) -> String,
    pub delete_failed: fn(usize, &str, &str) -> String,
    /// `true`: the eyes were measured, `false`: the whole photo; percent 0..100.
    pub blurry_tooltip: fn(bool, f32) -> String,

    // Notices and dialogs.
    pub db_unavailable: fn(&str) -> String,
    /// The thread that writes marks into the files has stopped (a crash): they are no longer saved.
    pub writer_stopped: &'static str,
    /// A key or menu command failed with an internal error; Cerno caught it and goes on.
    pub internal_error: &'static str,
    pub cannot_open: fn(&str, &str) -> String,
    pub no_photos_in: fn(&str) -> String,
    /// A file's marks could not be written (its name); Cerno tries again.
    pub rating_not_saved: fn(&str) -> String,
    pub open_folder: &'static str,
    pub transfer_copy_cmd: &'static str,
    pub transfer_move_cmd: &'static str,
    pub transfer_same_folder: &'static str,
    pub transfer_busy: &'static str,
    /// `moved`: the verb; then how many succeeded, how many were skipped, and the first
    /// failure (`name` and `error` empty when every file worked).
    pub transfer_done: fn(bool, usize, usize, &str, &str) -> String,
    /// While a copy or move runs: `moved`: the verb; the photo in progress (from 1) of how many;
    /// the sizes so far (`i18n::sizes`); a large file in progress as `name (4.1 GB)`, else empty.
    pub transfer_progress: fn(bool, usize, usize, &str, &str) -> String,
    /// A long rename's bar: the photo at, of the total.
    pub rename_progress: fn(usize, usize) -> String,
    pub download_title: &'static str,
    /// Which models are missing (CLIP, V2.5), and their size together.
    pub download_text: fn(bool, bool, &str) -> String,
    pub btn_download: &'static str,
    pub btn_cancel: &'static str,
    pub btn_close: &'static str,
    /// Write the marks not saved now.
    pub btn_retry: &'static str,
    /// Close Cerno although marks are not saved.
    pub btn_quit_anyway: &'static str,
    /// One-time hint after the first folder opens while the CLIP model is missing; the size
    /// of the missing models.
    pub aesthetics_offer: fn(&str) -> String,
    /// Windows, once: ExifTool is missing, where to get it.
    pub exiftool_offer: fn(&str) -> String,
    pub exiftool_title: &'static str,
    pub exiftool_text: fn(&str) -> String,

    // Details panel.
    pub section_aesthetics: &'static str,
    pub section_sharpness: &'static str,
    pub section_exposure: &'static str,
    pub section_attributes: &'static str,
    /// The combined score's row in the details panel (`aesthetic::combined`).
    pub row_aesthetics: &'static str,
    pub section_histogram: &'static str,
    pub section_file: &'static str,
    pub row_size: &'static str,
    pub row_load_time: &'static str,
    pub row_file_size: &'static str,
    pub row_jpeg_quality: &'static str,
    pub explain_jpeg_quality: &'static str,
    /// Details › File, only for a JPEG that ends inside its image data; its value is
    /// `incomplete_value`.
    pub row_complete: &'static str,
    pub incomplete_value: &'static str,
    pub explain_raw_preview: &'static str,
    /// Details › File, only for a RAW file whose preview is too small to judge sharpness; its
    /// value is `small_preview_value`, its tooltip `small_preview_tooltip`.
    pub row_sharpness_check: &'static str,
    pub small_preview_value: &'static str,
    /// The file section of a video (`playback::probe`).
    pub row_container: &'static str,
    pub row_duration: &'static str,
    pub row_video: &'static str,
    pub row_frame_rate: &'static str,
    pub row_video_bitrate: &'static str,
    pub row_audio: &'static str,
    pub row_audio_bitrate: &'static str,
    pub row_bitrate: &'static str,
    pub no_audio: &'static str,
    /// Details › File: the video states no fixed frame rate (phones record so).
    pub variable_frame_rate: &'static str,
    /// Sound channels: Mono, Stereo, 5.1 …
    pub channels: fn(u32) -> String,
    pub row_location: &'static str,
    /// Details › File: the photo's camera, with a button that shows only its photos …
    pub row_camera: &'static str,
    pub camera_only_this: &'static str,
    /// … and, while it filters, shows every camera again.
    pub camera_show_all: &'static str,
    /// Details panel tabs: the analysis values …
    pub tab_values: &'static str,
    /// The details panel's middle tab: what acts on the photo shown (CER-89).
    pub tab_edit: &'static str,
    /// The size buttons of the folder bar over the grid and the scenes (CER-89) …
    pub grid_size_small: &'static str,
    pub grid_size_medium: &'static str,
    pub grid_size_large: &'static str,
    /// … the second line of their tooltips …
    pub grid_size_wheel: &'static str,
    /// … and why they are greyed out over a folder without photos.
    pub grid_size_none: &'static str,
    /// … and the photo's comment and keywords.
    pub tab_description: &'static str,
    /// The left bar's tabs (CER-88): the menu …
    pub tab_menu: &'static str,
    /// … and the folders.
    pub tab_folders: &'static str,
    /// The folder tab's title over the tree (below *Recently opened*).
    pub folders_all: &'static str,
    /// A folder of the tree that can't be read (its tooltip).
    pub folders_unreadable: &'static str,
    /// The grid's folder bar (CER-88): the button one level up (its tooltip).
    pub folders_up: &'static str,
    /// The grid's folder bar: subfolders that don't fit (opens the folder tab).
    pub folders_more: fn(usize) -> String,
    pub section_comment: &'static str,
    pub section_keywords: &'static str,
    /// Placeholder of the empty comment field.
    pub comment_hint: &'static str,
    /// Placeholder of the field that adds a keyword.
    pub keyword_hint: &'static str,
    /// Tooltip of a keyword's ×.
    pub keyword_remove: &'static str,
    /// Tooltip of a keyword longer than IPTC IIM keeps (64 bytes): written whole anyway.
    pub keyword_too_long: &'static str,
    /// Under a comment longer than IPTC IIM keeps (2000 bytes): written whole anyway.
    pub comment_too_long: &'static str,
    /// Under the fields: how they are used and where the values go.
    pub description_note: &'static str,
    /// While the photo is still loading, its comment and keywords are not known yet.
    pub description_waiting: &'static str,
    pub row_laion: &'static str,
    pub row_v25: &'static str,
    pub row_personal: &'static str,
    pub row_frame: &'static str,
    pub row_eyes: &'static str,
    pub row_highlights: &'static str,
    pub row_shadows: &'static str,
    /// Same order as `analysis::attributes`.
    pub attributes: [&'static str; 6],
    pub explain_laion: &'static str,
    pub explain_v25: &'static str,
    pub explain_personal: &'static str,
    pub explain_aesthetics: &'static str,
    pub explain_frame: &'static str,
    pub explain_eyes: &'static str,
    pub explain_highlights: &'static str,
    pub explain_shadows: &'static str,
    pub explain_attributes: &'static str,
    /// Per attribute: the two descriptions that are compared.
    pub explain_attribute: [&'static str; 6],
    pub explain_models: &'static str,
    /// The settings' *AI models*, first: what they are for (the owner's decision of 2027-01-01); the technical rows follow under `models_details`.
    pub models_intro: &'static str,
    pub models_details: &'static str,
    pub note_no_embedding: &'static str,
    pub note_learning: fn(usize, usize) -> String,
    pub note_analysing: &'static str,
    pub note_no_face: &'static str,
    pub note_faces_too_small: fn(u8) -> String,
    pub note_needs_clip: &'static str,
    pub model_missing: &'static str,
    pub model_downloading: fn(f64) -> String,
    pub model_ready: &'static str,
    pub model_loading: &'static str,
    /// While "Delete models" waits for a running analysis and removes the files.
    pub model_removing: &'static str,
    pub model_failed: &'static str,
    pub model_faces: &'static str,
    pub model_personal: &'static str,
    pub taste_trained: fn(usize, f32) -> String,
    pub taste_photos: fn(usize) -> String,
    pub taste_untrained: &'static str,
    /// The settings' data: the ExifTool that runs – its version (empty before it has started) and
    /// whether Cerno downloaded it.
    pub exiftool_found: fn(&str, bool) -> String,
    pub exiftool_absent: &'static str,
    /// The ExifTool that came with the Windows package, beside `cerno.exe`.
    pub exiftool_bundled: fn(&str) -> String,
    /// Above the command that installs ExifTool (Linux), which a button copies.
    pub exiftool_install_with: &'static str,
    pub exiftool_old_state: fn(&str) -> String,
    pub exiftool_downloading: fn(f32) -> String,
    pub btn_exiftool: fn(&str) -> String,
    /// A downloaded ExifTool older than the pinned one: its version, the newer one.
    pub exiftool_outdated: fn(&str, &str) -> String,
    /// The button for it: the newer version, the size.
    pub btn_exiftool_update: fn(&str, &str) -> String,
    /// Once per newer version: the running version, the newer one.
    pub exiftool_update_hint: fn(&str, &str) -> String,
    /// Models card: where the prediction's examples come from (stars, rejected, deleted).
    pub taste_sources: fn(usize, usize) -> String,
    pub btn_reset_taste: &'static str,
    pub btn_delete_models: &'static str,
    /// The settings' data: the index file's row.
    pub index_label: &'static str,
    /// Its button: check the index, keep a copy, make it smaller.
    pub btn_check_index: &'static str,
    pub check_index_tooltip: &'static str,
    /// Why the button is greyed out: the index file could not be opened.
    pub index_in_memory: &'static str,
    /// The row while the work runs.
    pub index_checking: &'static str,
    pub index_repairing: &'static str,
    /// The card when the check found damage.
    pub confirm_repair_index_title: &'static str,
    pub btn_repair_index: &'static str,
    /// After a repair that carried every row over.
    pub index_repaired: &'static str,
    /// The check found nothing: the size before and after.
    pub index_compacted: fn(&str, &str) -> String,
    /// The card's text: how many problems the check found.
    pub confirm_repair_index_text: fn(usize) -> String,
    /// After a repair that left rows behind: the tables.
    pub index_repaired_lost: fn(&str) -> String,
    /// The work failed; the index is as it was.
    pub index_failed: fn(&str) -> String,
    /// Hint once the model files are gone.
    pub models_deleted: &'static str,
    pub models_downloaded: &'static str,
    pub download_failed: fn(&str) -> String,
    pub exiftool_ready: &'static str,
    pub exiftool_failed: fn(&str) -> String,
    /// Tooltip on the buttons that copy a path (the models folder, the photo in Details › File).
    pub copy_path: &'static str,
    /// Shown briefly after such a button copied it.
    pub path_copied: &'static str,
    pub confirm_reset_taste_title: &'static str,
    pub confirm_reset_taste_text: &'static str,
    pub confirm_delete_models_title: &'static str,
    pub confirm_delete_models_text: fn(&str) -> String,

    // Help page and start screen.
    pub help_title: &'static str,
    pub help_intro: &'static str,
    pub help_drop: &'static str,
    pub help_close: &'static str,
    /// The help page's tabs.
    pub help_tab_keys: &'static str,
    pub help_tab_tips: &'static str,
    pub help_pages_hint: &'static str,
    pub settings_about: &'static str,
    /// The help's gamepad page: its drawing's labels and what is said below it.
    pub help_tab_pad: &'static str,
    pub pad_intro: &'static str,
    /// Every button's name, what it does and a detail – in the order of `ui::gamepad`'s places:
    /// LT, LB, the left stick, the D-pad, Back; RT, RB, Y, B, A, X, the right stick, Start.
    pub pad_labels: [[&'static str; 3]; 13],
    /// The quick menu's last row: the help's gamepad page.
    pub pad_buttons: &'static str,
    /// Under the quick menu, behind the button's name: A.
    pub pad_choose: &'static str,
    /// Under the quick menu, behind the button's name: B.
    pub pad_close: &'static str,
    pub pad_notes: [&'static str; 3],
    pub about_intro: &'static str,
    pub about_version: &'static str,
    pub about_license: &'static str,
    pub about_source: &'static str,
    pub about_bugs: &'static str,
    pub about_bugs_text: &'static str,
    pub about_bug_link: &'static str,
    pub about_open_data: &'static str,
    pub about_wishes: &'static str,
    pub about_wishes_text: &'static str,
    pub about_wish_link: &'static str,
    /// The card after a run that ended badly (`app::crash`).
    pub crash_title: &'static str,
    pub crash_text: &'static str,
    /// … the aesthetics models ran on the card: this run keeps them on the CPU.
    pub crash_gpu: &'static str,
    /// … for the second time: they stay on the CPU.
    pub crash_gpu_always: &'static str,
    /// Where to look, and where to report it.
    pub crash_where: &'static str,
    pub btn_keep_cpu: &'static str,
    pub btn_crash_close: &'static str,
    /// *Settings ▸ AI models*: the aesthetics models on the CPU (`gpu::ANALYSIS_ON_CPU`).
    pub cmd_analysis_cpu: &'static str,
    pub analysis_cpu_hint: &'static str,
    /// Why the switch is greyed out where there is no graphics card path.
    #[cfg_attr(any(windows, feature = "webgpu"), allow(dead_code))]
    pub analysis_cpu_fixed: &'static str,
    /// The last message the crashed run noted.
    pub crash_last: fn(&str) -> String,
    pub about_third_party: &'static str,
    pub about_third_party_text: &'static str,
    pub about_third_party_link: &'static str,
    pub update_never: &'static str,
    pub update_checking: &'static str,
    pub update_current: &'static str,
    pub update_failed: &'static str,
    pub update_newer: fn(&str) -> String,
    pub update_check_now: &'static str,
    /// The tips page: how to work with Cerno, seven short sections (the last one explains the
    /// shortcuts' details).
    pub help_tips: [TipSection; 7],
    /// Start screen: one sentence, the keys to begin with in one line (`H` for the rest),
    /// and the folders opened last (CER-76); a missing one says why it is greyed out.
    pub welcome_intro: &'static str,
    pub welcome_keys: [HelpRow; 6],
    pub welcome_recent: &'static str,
    pub welcome_recent_missing: &'static str,
    /// Start screen, only while something is missing: *First steps* – a row for the marks (ExifTool) and one for the aesthetics models, each with its use, its state and a button (the owner's decision of 2027-01-01).
    pub setup_title: &'static str,
    pub setup_marks: &'static str,
    pub setup_marks_why: &'static str,
    pub setup_aesthetics: &'static str,
    pub setup_aesthetics_why: fn(&str) -> String,
    pub setup_ready: &'static str,
    pub setup_loading: fn(f32) -> String,
    pub setup_too_old: &'static str,
    pub btn_setup_aesthetics: &'static str,
    pub btn_copy_command: &'static str,
    pub command_copied: &'static str,
    /// The shortcuts page, by task in reading order: browse, rate and sort out, views, compare,
    /// zoom and check, panels, filter, edit, video, more. Keys of one family share a row
    /// (`0 – 5`, `F5 – F8`, `F, Alt+3`); `Shift+…` says once what Shift adds.
    pub help_keys: [KeySection; 10],
}

impl Texts {
    /// *Show in Explorer* on Windows; elsewhere the folder opens in the file manager.
    pub fn reveal(&self) -> &'static str {
        if cfg!(windows) {
            self.reveal_explorer
        } else {
            self.reveal_file_manager
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_cycle() {
        assert_eq!(Lang::from_code("de-DE"), Some(Lang::De));
        assert_eq!(Lang::from_code("es_ES.UTF-8"), Some(Lang::Es));
        assert_eq!(Lang::from_code("FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_code("pt-BR"), None);
        let mut lang = Lang::De;
        for expected in [Lang::En, Lang::Fr, Lang::Es, Lang::It, Lang::De] {
            lang = lang.next();
            assert_eq!(lang, expected);
        }
    }

    /// One pinned photo is no plural with a "1" in front.
    #[test]
    fn one_photo_is_one() {
        for lang in Lang::ALL {
            let t = lang.texts();
            let one = (t.confirm_clear_pins_text)(1);
            assert!(!one.contains('1'), "{lang:?}: {one}");
            assert!((t.confirm_clear_pins_text)(3).contains('3'), "{lang:?}");
        }
    }

    /// Every language keeps the values it is given (a template that drops one is a bug).
    #[test]
    fn texts_show_their_values() {
        for lang in Lang::ALL {
            let t = lang.texts();
            let name = lang.name();
            assert!((t.sort)("X").contains('X'), "{name}");
            assert!((t.filter_stars)(1).contains('1'), "{name}");
            assert!((t.filter_stars)(3).contains('3'), "{name}");
            let resume = (t.resume_notice)("IMG_0412.jpg", 412, 1500);
            assert!(
                resume.contains("IMG_0412.jpg")
                    && resume.contains("412")
                    && resume.contains("1500"),
                "{name}"
            );
            assert!((t.aside_opened)(12).contains("12"), "{name}");
            assert!((t.aside_opened)(1).contains('1'), "{name}");
            assert!((t.aside_kept)("IMG_7.jpg").contains("IMG_7.jpg"), "{name}");
            let progress = (t.analyzing_progress)(4, 9);
            assert!(progress.contains('4') && progress.contains('9'), "{name}");
            assert!((t.downloading_model)(42.0).contains("42"), "{name}");
            assert!((t.faces_button)(3).contains('3'), "{name}");
            assert!((t.faces_button)(1).contains('1'), "{name}");
            let row = (t.undo_mark_row)(t.undo_what_stars, "IMG_7.jpg");
            assert!(
                row.contains(t.undo_what_stars) && row.contains("IMG_7"),
                "{name}"
            );
            let done = (t.undo_mark_done)("IMG_7.jpg", "3");
            assert!(done.contains("IMG_7") && done.contains('3'), "{name}");
            let moved = (t.transfer_done)(true, 4, 2, "a.jpg", "busy");
            assert!(
                moved.contains('4')
                    && moved.contains('2')
                    && moved.contains("a.jpg")
                    && moved.contains("busy"),
                "{name}"
            );
            let copied = (t.transfer_done)(false, 1, 0, "", "");
            assert!(copied.contains('1') && copied.contains('0'), "{name}");
            let moving = (t.transfer_progress)(true, 12, 340, "1.2 / 8.4 GB", "V.MP4 (4.1 GB)");
            assert!(
                moving.contains("12")
                    && moving.contains("340")
                    && moving.contains("1.2 / 8.4 GB")
                    && moving.contains("V.MP4 (4.1 GB)"),
                "{name}"
            );
            assert!(
                (t.transfer_progress)(false, 1, 2, "3 / 5 KB", "").contains("3 / 5 KB"),
                "{name}"
            );
            assert!((t.rename_progress)(12, 340).contains("12 / 340"), "{name}");
            let opened = (t.filter_aside_opened)("IMG_1.jpg", "Shift+F");
            assert!(
                opened.contains("IMG_1.jpg") && opened.contains("Shift+F"),
                "{name}"
            );
            assert!((t.star_tooltip)(4).contains('4'), "{name}");
            assert!((t.personal_hint)(2.4).contains("2.4"), "{name}");
            assert!((t.zoom)(250.0).contains("250"), "{name}");
            assert!((t.zoom_preview)(100.0).contains("100"), "{name}");
            assert!(
                (t.small_preview_tooltip)(1616).contains("1616 px"),
                "{name}"
            );
            assert!((t.keywords_unread)(12).contains("12"), "{name}");
            assert!(
                (t.keywords_chip)("Bodensee +2").contains("Bodensee +2"),
                "{name}"
            );
            assert!(
                (t.keywords_chip_tooltip)("Bodensee, Familie").contains("Bodensee, Familie"),
                "{name}"
            );
            for list in [t.name_list_found, t.name_list_chip] {
                let text = list(23, 25);
                assert!(text.contains("23") && text.contains("25"), "{name}");
            }
            let aligned = (t.camera_aligned)("Pixel 7a", "+2:09:37");
            assert!(
                aligned.contains("Pixel 7a") && aligned.contains("+2:09:37"),
                "{name}"
            );
            let adjusted = (t.camera_time_tooltip)("24.08.2026 11:55", "+2:09:37");
            assert!(
                adjusted.contains("24.08.2026 11:55") && adjusted.contains("+2:09:37"),
                "{name}"
            );
            assert!((t.camera_time_photos)(312).contains("312"), "{name}");
            assert!((t.pair_raw_marks)("5 ★").contains("5 ★"), "{name}");
            let back = (t.restored)(6, 2, "IMG_1 (2).jpg");
            assert!(back.contains('6') && back.contains('2'), "{name}");
            assert!(
                (t.restored)(1, 0, "IMG_1.jpg").contains("IMG_1.jpg"),
                "{name}"
            );
            assert!(
                (t.restored)(1, 1, "IMG_1 (2).jpg").contains("IMG_1 (2).jpg"),
                "{name}"
            );
            let failed = (t.restore_failed)(3, "b.jpg", "busy");
            assert!(
                failed.contains('3') && failed.contains("b.jpg") && failed.contains("busy"),
                "{name}"
            );
            assert!((t.digital_zoom)(2.0).contains('2'), "{name}");
            assert!((t.button_language)(name).contains(name), "{name}");
            assert!((t.photos_count)(12).contains("12"), "{name}");
            assert!((t.photos_shown)(12, 340).contains("12"), "{name}");
            assert!((t.top_photos)(50).contains("50"), "{name}");
            assert!((t.photos_shown)(12, 340).contains("340"), "{name}");
            let filtered = (t.filtered_position)(3, 12, 340);
            assert!(
                filtered.starts_with("3 / 12") && filtered.ends_with("340"),
                "{name}"
            );
            for aside in [
                t.filter_aside_mark,
                t.filter_aside_hint,
                t.filter_aside_none,
                t.filter_aside_set,
                t.filtered_hint,
            ] {
                assert!(aside("Shift+F").contains("Shift+F"), "{name}");
            }
            // The filter bar's own key stands in the sentence itself (`F`; `T` until 1.16, CER-86).
            let hint = (t.filtered_hint)("…");
            let names = |key: &str| hint.split(|c: char| !c.is_alphanumeric()).any(|w| w == key);
            assert!(names("F") && !names("T"), "{name}: {hint}");
            assert!((t.deleting)(3).contains(".originals"), "{name}");
            let series = (t.series_position)(3, 7);
            assert!(series.contains('3') && series.contains('7'), "{name}");
            assert!((t.duplicate_of)("a.jpg").contains("a.jpg"), "{name}");
            assert!((t.filter_similar_to)("a.jpg").contains("a.jpg"), "{name}");
            assert!((t.menu_similar_to)("a.jpg").contains("a.jpg"), "{name}");
            assert!((t.similar_tooltip)(85.0).contains("85"), "{name}");
            assert!((t.similar_fact)(93.4).contains("93"), "{name}");
            assert!((t.similar_none)(85.0).contains("85"), "{name}");
            assert!((t.keeps_this)("A").contains('A'), "{name}");
            assert!((t.deleting)(1).contains('1'), "{name}");
            assert!((t.deleting)(12).contains("12"), "{name}");
            let failed = (t.delete_failed)(2, "a.jpg", "busy");
            assert!(failed.contains('2') && failed.contains("a.jpg") && failed.contains("busy"));
            assert!((t.blurry_tooltip)(true, 12.0).contains("12"), "{name}");
            assert!((t.blurry_tooltip)(false, 7.0).contains('7'), "{name}");
            assert!((t.db_unavailable)("disk").contains("disk"), "{name}");
            let open = (t.cannot_open)("D:/x", "gone");
            assert!(open.contains("D:/x") && open.contains("gone"), "{name}");
            assert!((t.no_photos_in)("D:/x").contains("D:/x"), "{name}");
            assert!((t.rating_not_saved)("a.jpg").contains("a.jpg"), "{name}");
            assert!((t.unsaved_fact)(1).starts_with('1'), "{name}");
            assert!((t.unsaved_fact)(12).starts_with("12"), "{name}");
            assert!((t.unsaved_more)(3).contains('3'), "{name}");
            let apt = "sudo apt install libimage-exiftool-perl";
            assert!((t.exiftool_install)(Some(apt)).contains(apt), "{name}");
            assert!((t.exiftool_install)(None).contains("exiftool"), "{name}");
            for with_size in [t.exiftool_offer, t.exiftool_text, t.btn_exiftool] {
                assert!(with_size("11.2 MB").contains("11.2 MB"), "{name}");
            }
            assert!((t.exiftool_failed)("timeout").contains("timeout"), "{name}");
            assert_eq!(
                (t.exiftool_found)("13.59", true).matches("13.59").count(),
                1
            );
            assert!(!(t.exiftool_found)("", false).is_empty(), "{name}");
            assert!((t.exiftool_old_state)("12.10").contains("12.10"), "{name}");
            let outdated = (t.exiftool_outdated)("13.50", "13.59");
            assert!(
                outdated.contains("13.50") && outdated.contains("13.59"),
                "{name}"
            );
            let button = (t.btn_exiftool_update)("13.59", "11 MB");
            assert!(
                button.contains("13.59") && button.contains("11 MB"),
                "{name}"
            );
            let hint = (t.exiftool_update_hint)("13.50", "13.59");
            assert!(hint.contains("13.50") && hint.contains("13.59"), "{name}");
            assert!(hint.contains(&format!("{}+,", t.key_ctrl)), "{name}");
            assert!((t.exiftool_downloading)(42.0).contains("42"), "{name}");
            let both = (t.download_text)(true, true, "2.9 GB");
            assert!(
                both.contains("2.9 GB") && both.contains("CLIP") && both.contains("V2.5"),
                "{name}"
            );
            let v25 = (t.download_text)(false, true, "1.7 GB");
            assert!(v25.contains("1.7 GB") && !v25.contains("CLIP"), "{name}");
            for with_size in [
                t.enable_aesthetics_tooltip,
                t.add_v25_tooltip,
                t.aesthetics_offer,
                t.confirm_delete_models_text,
            ] {
                assert!(with_size("1.7 GB").contains("1.7 GB"), "{name}");
            }
            assert!((t.download_failed)("timeout").contains("timeout"), "{name}");
            let learning = (t.note_learning)(3, 15);
            assert!(learning.contains('3') && learning.contains("15"), "{name}");
            assert!((t.note_faces_too_small)(2).contains('2'), "{name}");
            assert!((t.model_downloading)(42.0).contains("42"), "{name}");
            let trained = (t.taste_trained)(30, 0.7);
            assert!(trained.contains("30") && trained.contains("0.7"), "{name}");
            assert!((t.taste_photos)(30).contains("30"), "{name}");
            let sources = (t.taste_sources)(167, 2);
            assert!(["167", " 2 "].iter().all(|n| sources.contains(n)), "{name}");
            assert!((t.edit_failed)("locked").contains("locked"), "{name}");
            assert!((t.video_play_failed)("no app").contains("no app"), "{name}");
            assert!((t.external_opened)("GIMP").contains("GIMP"), "{name}");
            assert!((t.external_reloaded)("a.jpg").contains("a.jpg"), "{name}");
            assert!((t.external_failed)("gone").contains("gone"), "{name}");
            assert_eq!(t.compare_left_badge.chars().count(), 1, "{name}");
        }
    }

    #[test]
    fn help_rows_are_filled() {
        for lang in Lang::ALL {
            let t = lang.texts();
            let rows = t
                .help_keys
                .iter()
                .flat_map(|(_, rows)| rows.iter())
                .chain(&t.welcome_keys);
            for (keys, action) in rows {
                assert!(!keys.trim().is_empty() && !action.trim().is_empty());
            }
            assert!(t.help_keys.iter().all(|(title, _)| !title.is_empty()));
            for (title, tips) in &t.help_tips {
                assert!(!title.is_empty() && !tips.is_empty());
                assert!(tips.iter().all(|tip| !tip.trim().is_empty()));
            }
            assert!(!t.help_tab_keys.is_empty() && !t.help_tab_tips.is_empty());
            assert!(!t.settings_about.is_empty());
        }
    }

    /// Every language's shortcuts page names the same keys as the English one: the same rows
    /// in each section, as many key caps per row, and the keys every layout spells alike
    /// (letters, digits, F-keys, Alt+…, arrows) word for word.
    #[test]
    fn the_shortcuts_have_the_same_scope_in_every_language() {
        let en = Lang::En.texts();
        let alike = |cap: &str| {
            cap.chars().count() <= 2
                || cap
                    .strip_prefix('F')
                    .is_some_and(|n| n.parse::<u8>().is_ok())
                || cap.contains(" – ")
                || cap.starts_with("Alt+")
        };
        for lang in Lang::ALL {
            let t = lang.texts();
            for ((_, rows), (_, en_rows)) in t.help_keys.iter().zip(&en.help_keys) {
                assert_eq!(rows.len(), en_rows.len(), "{lang:?}");
                // The language's own name for the key: no `Ctrl+F9` among the `Strg+…`.
                if t.key_ctrl != "Ctrl" {
                    for (keys, _) in rows.iter() {
                        assert!(!keys.contains("Ctrl+"), "{lang:?} {keys}");
                    }
                }
                for ((keys, _), (en_keys, _)) in rows.iter().zip(en_rows.iter()) {
                    let caps: Vec<&str> = keys.split(", ").collect();
                    let en_caps: Vec<&str> = en_keys.split(", ").collect();
                    assert_eq!(caps.len(), en_caps.len(), "{lang:?} {keys}");
                    for (cap, en_cap) in caps.iter().zip(&en_caps) {
                        if alike(en_cap) {
                            assert_eq!(cap, en_cap, "{lang:?} {keys}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn signs_stay_with_their_word() {
        assert_eq!(
            keep_together("50 % – valeur : oui ?"),
            "50\u{a0}% – valeur\u{a0}: oui\u{a0}?"
        );
        assert_eq!(keep_together("1–10; x"), "1–10; x");
        assert_eq!(
            keep_together("Settings › Check for updates"),
            "Settings\u{a0}› Check for updates"
        );
    }

    #[test]
    fn sizes_take_the_unit_of_the_total() {
        let (en, fr) = (Lang::En.texts(), Lang::Fr.texts());
        assert_eq!(format_sizes(en, None, 4_100_000_000), "4.1 GB");
        assert_eq!(format_sizes(fr, None, 4_100_000_000), "4.1 Go");
        assert_eq!(format_sizes(en, None, 850_000_000), "850 MB");
        assert_eq!(format_sizes(en, None, 3_400_000), "3.4 MB");
        assert_eq!(format_sizes(en, None, 12_000), "12 KB");
        assert_eq!(
            format_sizes(en, Some(1_200_000_000), 8_400_000_000),
            "1.2 / 8.4 GB"
        );
        assert_eq!(format_sizes(en, Some(0), 0), "0 / 0 KB");
    }

    #[test]
    fn dates_and_coordinates() {
        // Tests never switch the global language: they run in parallel.
        let (de, en) = (Lang::De.texts(), Lang::En.texts());
        assert_eq!(format_date(de, "2026-09-12 14:03"), "12.09.2026 14:03");
        assert_eq!(format_date(en, "2026-09-12 14:03"), "2026-09-12 14:03");
        assert_eq!(format_date(de, "odd"), "odd");
        // 2026-09-12 23:59 UTC: the day alone, in the language's style.
        let ms = 1_789_257_540_000;
        assert_eq!(format_day(de, ms), "12.09.2026");
        assert_eq!(format_day(en, ms), "2026-09-12");
        assert_eq!(
            format_coordinates(de, 48.5216, -9.0576),
            "48.52160° N, 9.05760° W"
        );
        assert_eq!(
            format_coordinates(de, -33.9, 151.2),
            "33.90000° S, 151.20000° O"
        );
    }
}
