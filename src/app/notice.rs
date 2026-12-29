//! Messages over the photo: hints, errors, "working" notes, the deletion countdown and the
//! copy progress.

use std::time::{Duration, Instant};

use eframe::egui::{self, Rect};

use crate::i18n;
use crate::library;
use crate::transfer::{Mode as TransferMode, Snapshot};
use crate::ui::overlays;

use super::CernoApp;

/// How long a hint stays at least (longer ones a little longer), and how long it fades.
const NOTICE_TIME: Duration = Duration::from_secs(5);
const NOTICE_FADE: Duration = Duration::from_millis(400);

/// A file this large gets its name in the copy progress: it takes a while on its own, and
/// the bar only moves once it is done.
const BIG_FILE: u64 = 100_000_000;

/// `Copying 12 / 340 photos – 1.2 / 8.4 GB`, plus the name of a large file in progress.
/// A rename shows its bar once it has run this long.
const RENAME_BAR_AFTER: std::time::Duration = std::time::Duration::from_millis(500);

fn transfer_text(mode: TransferMode, progress: &Snapshot) -> String {
    let at = (progress.files_done + 1).min(progress.files_total);
    if mode == TransferMode::Rename {
        return (i18n::t().rename_progress)(at, progress.files_total);
    }
    // Until the worker starts (it waits for rating writes) the sizes are not known.
    let sizes = if progress.bytes_total == 0 && progress.files_done == 0 {
        "…".to_owned()
    } else {
        i18n::sizes(progress.bytes_done, progress.bytes_total)
    };
    let file = match &progress.current {
        Some((path, size)) if *size >= BIG_FILE => {
            format!("{} ({})", library::file_name_lossy(path), i18n::size(*size))
        }
        _ => String::new(),
    };
    (i18n::t().transfer_progress)(
        mode == TransferMode::Move,
        at,
        progress.files_total,
        &sizes,
        &file,
    )
}

/// A message over the photo. Hints fade on their own; errors stay until Esc or a click;
/// "working" messages stay until the work is done.
pub(super) struct Notice {
    pub(super) text: String,
    pub(super) error: bool,
    /// When a hint is gone; `None` keeps the message.
    until: Option<Instant>,
}

impl Notice {
    pub(super) fn hint(text: impl Into<String>) -> Self {
        let text = text.into();
        let reading = Duration::from_millis(60 * text.chars().count() as u64);
        Self {
            until: Some(Instant::now() + NOTICE_TIME.max(reading).min(NOTICE_TIME * 2)),
            text,
            error: false,
        }
    }

    pub(super) fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: true,
            until: None,
        }
    }

    pub(super) fn working(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: false,
            until: None,
        }
    }

    /// 1 while shown, fading to 0 at the end; `None` once gone.
    fn opacity(&self, now: Instant) -> Option<f32> {
        let Some(until) = self.until else {
            return Some(1.0);
        };
        let left = until.checked_duration_since(now)?;
        Some((left.as_secs_f32() / NOTICE_FADE.as_secs_f32()).min(1.0))
    }
}

/// What stands at the top centre of the photo area this frame, top to bottom: the filter
/// mode's pill, then a notice ([`overlays::stack_top`] – the grid's floating date goes below
/// both).
pub(super) struct TopStack {
    /// The filter or folder mode's caption, its keys and where its pill stands.
    pub(super) pill: Option<(String, &'static str, Rect)>,
    /// Where the notice's card starts: below the pill while it shows.
    pub(super) notice_top: f32,
    /// The notice's card while one shows.
    pub(super) notice: Option<Rect>,
}

impl TopStack {
    /// The bottom of the lowest thing stacked there.
    pub(super) fn bottom(&self) -> Option<f32> {
        self.notice
            .or(self.pill.as_ref().map(|(_, _, rect)| *rect))
            .map(|rect| rect.bottom())
    }
}

impl CernoApp {
    /// What stands at the top of `area`: the filter mode's pill – not while a list of the filter
    /// bar is open below a box, which stands there with keys of its own, nor while one of the
    /// bar's combo boxes is open –, then the notice.
    pub(super) fn top_stack(&mut self, painter: &egui::Painter, area: Rect) -> TopStack {
        let list_open = self.layer.is_filter_list() || egui::Popup::is_any_open(painter.ctx());
        let pill = if list_open {
            None
        } else {
            self.mode_pill().map(|(caption, hint)| {
                let rect = overlays::filter_mode_rect(painter, area, &caption, hint);
                (caption, hint, rect)
            })
        };
        let notice_top = overlays::stack_top(area, pill.as_ref().map(|(_, _, rect)| rect.bottom()));
        let scale = self.gamepad.scale;
        let notice = self
            .notice_on_screen()
            .map(|text| overlays::notice_rect(painter, area, notice_top, text, scale));
        TopStack {
            pill,
            notice_top,
            notice,
        }
    }

    /// The pill of the mode that is on: the filter mode's box or the folder mode's folder
    /// (CER-88), with the mode's keys.
    fn mode_pill(&mut self) -> Option<(String, &'static str)> {
        let t = i18n::t();
        if let Some(caption) = self.filter_mode_caption() {
            return Some((caption, t.filter_mode_hint));
        }
        self.folder_mode_caption()
            .map(|caption| (caption, t.folder_mode_hint))
    }

    /// The notice's text while it is on screen (it is drawn at the top of the photo area).
    pub(super) fn notice_on_screen(&self) -> Option<&str> {
        self.notice
            .as_ref()
            .filter(|notice| notice.opacity(Instant::now()).is_some())
            .map(|notice| notice.text.as_str())
    }

    /// The deletion countdown and the copy progress – stacked above a video's play button –,
    /// the filter mode's pill at the top, then the notice below it. Marks that could not be
    /// written show in the info bar (`app::unsaved`).
    pub(super) fn draw_messages(&mut self, ui: &egui::Ui, mut area: Rect) {
        // Below the grid's folder bar.
        if let Some(bottom) = self.folder_tab.bar_bottom {
            area.min.y = area.min.y.max(bottom);
        }
        let mut slot = usize::from(self.video_on_screen(area));
        if let Some((count, left)) = self.deletions.countdown(Instant::now()) {
            let scale = self.gamepad.scale;
            let centre = overlays::bottom_slot(area, slot);
            overlays::delete_countdown(ui, centre, count, left, scale);
            // A countdown twice as high takes two places.
            slot += scale.ceil() as usize;
        }
        // A rename takes a blink: a bar only for one that takes longer (CER-92).
        let long = self
            .transfers
            .running_for()
            .is_some_and(|ran| ran >= RENAME_BAR_AFTER);
        if let Some((mode, progress)) = self
            .transfers
            .progress()
            .filter(|(mode, _)| *mode != TransferMode::Rename || long)
        {
            overlays::transfer_progress(
                ui,
                overlays::bottom_slot(area, slot),
                transfer_text(mode, &progress),
                progress.fraction(),
            );
            slot += 1;
        }
        self.draw_export_progress(ui, overlays::bottom_slot(area, slot));
        // The filter mode (`Ctrl+F`): the box the frame stands on, and its keys – at the top,
        // under the filter bar.
        let stack = self.top_stack(ui.painter(), area);
        if let Some((caption, hint, _)) = &stack.pill {
            overlays::filter_mode(ui, area, caption, hint);
        }
        let now = Instant::now();
        let opacity = self.notice.as_ref().and_then(|n| n.opacity(now));
        if opacity.is_none() {
            self.notice = None;
        }
        let message = match (&self.notice, opacity) {
            (Some(notice), Some(opacity)) => Some((notice.text.as_str(), notice.error, opacity)),
            _ => None,
        };
        if overlays::notices(ui, area, stack.notice_top, message, self.gamepad.scale) {
            self.notice = None;
        }
        if let Some(until) = self.notice.as_ref().and_then(|n| n.until) {
            // Wake up for the fade and to remove the hint.
            let left = until.saturating_duration_since(now);
            ui.ctx().request_repaint_after(
                left.saturating_sub(NOTICE_FADE)
                    .max(Duration::from_millis(16)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_fade_and_errors_stay() {
        let now = Instant::now();
        let hint = Notice::hint("3 copied, 0 skipped");
        assert_eq!(hint.opacity(now), Some(1.0));
        assert!(
            hint.opacity(now + NOTICE_TIME - NOTICE_FADE / 2)
                .is_some_and(|o| o < 1.0)
        );
        assert_eq!(hint.opacity(now + NOTICE_TIME * 3), None);
        let error = Notice::error("Could not delete 1 photo");
        assert_eq!(error.opacity(now + NOTICE_TIME * 3), Some(1.0));
        let working = Notice::working("Writing the photo…");
        assert_eq!(working.opacity(now + NOTICE_TIME * 3), Some(1.0));
    }

    /// Tests never switch the language, so the texts are English.
    #[test]
    fn the_copy_progress_names_the_photo_and_a_large_file() {
        let waiting = Snapshot {
            files_total: 340,
            ..Snapshot::default()
        };
        assert_eq!(
            transfer_text(TransferMode::Copy, &waiting),
            "Copying 1 / 340 photos – …"
        );
        let running = Snapshot {
            files_total: 340,
            files_done: 11,
            bytes_total: 8_400_000_000,
            bytes_done: 1_200_000_000,
            current: Some(("D:/100CANON/MVI_0001.MP4".into(), 4_100_000_000)),
        };
        assert_eq!(
            transfer_text(TransferMode::Move, &running),
            "Moving 12 / 340 photos – 1.2 / 8.4 GB – MVI_0001.MP4 (4.1 GB)"
        );
        let small = Snapshot {
            current: Some(("D:/IMG_1.JPG".into(), 5_000_000)),
            ..running
        };
        assert!(!transfer_text(TransferMode::Copy, &small).contains("IMG_1"));
        let done = Snapshot {
            files_done: 340,
            current: None,
            ..small
        };
        assert!(transfer_text(TransferMode::Copy, &done).starts_with("Copying 340 / 340"));
    }
}
