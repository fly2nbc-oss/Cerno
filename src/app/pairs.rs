//! RAW + JPG as one photo (`crate::pairs`): the switch, the marks the user sets going into the
//! RAW too, and the note in the info bar and the cell where the RAW's own marks differ from
//! the JPEG's. A RAW's marks are known from its XMP sidecar only – the RAW itself is not read,
//! so a pair whose RAW has none (or a DNG, which keeps its marks inside) shows no difference.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use eframe::egui;

use crate::i18n;
use crate::metadata::{self, Description, Label, Rating};
use crate::pairs::Rules;
use crate::quicktime;
use crate::sidecar;

use super::CernoApp;
use super::notice::Notice;
use super::undo;

/// The saved switch; on unless it was turned off.
pub(super) const SETTING: &str = "raw_jpeg_pairs";

/// *Live Photos as one photo*; on unless it was turned off.
pub(super) const LIVE_SETTING: &str = "live_photo_pairs";

/// Which pairs the folder makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Modes {
    pub(super) raw: bool,
    pub(super) live: bool,
}

/// A `.MOV` beside a picture of its name is a Live Photo's clip – Apple's identifier, or a few
/// seconds long; a few box headers are read, never the video. An online-only clip is not read
/// (reading its headers would fetch it, CER-83): it stays a video of its own until it is local
/// and the folder opens again.
fn live_clip(path: &Path) -> bool {
    !crate::cloud::at(path) && quicktime::read(path).is_ok_and(|movie| movie.is_live_clip())
}

impl Modes {
    pub(super) fn rules(self) -> Rules<'static> {
        Rules {
            raw: self.raw,
            motion: self.live.then_some(&live_clip as &dyn Fn(&Path) -> bool),
        }
    }
}

impl super::browse::Folder {
    pub(super) fn modes(&self) -> Modes {
        Modes {
            raw: self.pair_mode,
            live: self.live_mode,
        }
    }
}

/// What a RAW's sidecar says: its rating and colour.
type Marks = (Rating, Option<Label>);

#[derive(Default)]
pub(super) struct RawMarks {
    known: HashMap<PathBuf, Marks>,
    rx: Option<mpsc::Receiver<HashMap<PathBuf, Marks>>>,
}

impl CernoApp {
    /// A folder opened: the sidecars of its pairs' RAWs are read on a thread.
    pub(super) fn scan_raw_marks(&mut self) {
        self.folder.raw_marks = RawMarks::default();
        let raws: Vec<PathBuf> = self
            .folder
            .all
            .iter()
            .filter_map(|jpeg| self.folder.pairs.raw(jpeg))
            .filter(|raw| sidecar::applies(raw))
            .map(Path::to_path_buf)
            .collect();
        if raws.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("cerno-raw-marks".into())
            .spawn(move || {
                let found = raws
                    .into_iter()
                    .filter_map(|raw| {
                        let meta = metadata::read(&sidecar::read_local(&raw)?);
                        Some((raw, (meta.rating.value, meta.label.known())))
                    })
                    .collect();
                let _ = tx.send(found);
            });
        match spawned {
            Ok(_) => self.folder.raw_marks.rx = Some(rx),
            Err(err) => log::warn!("raw marks: {err}"),
        }
    }

    pub(super) fn poll_raw_marks(&mut self) {
        if let Some(found) = self
            .folder
            .raw_marks
            .rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.folder.raw_marks.rx = None;
            self.folder.raw_marks.known = found;
        }
    }

    /// The RAW of `path`'s pair holds other marks than the JPEG – which, as a short text
    /// (`RAW: 5 Sterne, Rot`).
    fn raw_marks_differ(&self, path: &Path) -> Option<String> {
        let raw = self.folder.pairs.raw(path)?;
        let (rating, label) = *self.folder.raw_marks.known.get(raw)?;
        let t = i18n::t();
        let mut parts = Vec::new();
        if rating != self.rating_of(path, None) {
            parts.push(undo::rating_word(t, rating));
        }
        if label != self.label_of(path, None) {
            parts.push(undo::label_word(t, label).to_owned());
        }
        (!parts.is_empty()).then(|| (t.pair_raw_marks)(&parts.join(", ")))
    }

    /// What the sidecar of `path`'s RAW says, when `path` is a pair's JPEG and it is known.
    pub(super) fn companion_marks(&self, path: &Path) -> Option<(Rating, Option<Label>)> {
        let raw = self.folder.pairs.raw(path)?;
        self.folder.raw_marks.known.get(raw).copied()
    }

    /// What the cell's badge, the info bar and the tooltip say about a pair – `RAW+JPG` and
    /// the RAW's marks where they differ, or `LIVE` – and whether they differ.
    pub(super) fn pair_note(&self, path: &Path) -> Option<(&'static str, String, bool)> {
        let t = i18n::t();
        if self.folder.pairs.motion(path).is_some() {
            return Some((t.live_badge, t.live_note.to_owned(), false));
        }
        self.folder
            .pairs
            .companion(path)
            .or_else(|| self.deleted.companion(path))?;
        let badge = t.pair_badge;
        Some(match self.raw_marks_differ(path) {
            Some(differ) => (badge, format!("{badge} – {differ}"), true),
            None => (badge, badge.to_owned(), false),
        })
    }

    /// Stars the user set on a pair go into its RAW too: from now on both agree on them.
    pub(super) fn rate_companion(&mut self, path: &Path, rating: Rating) {
        let Some(raw) = self.folder.pairs.raw(path).map(Path::to_path_buf) else {
            return;
        };
        self.writer.set(raw.clone(), rating);
        let label = self.label_of(path, None);
        self.folder
            .raw_marks
            .known
            .entry(raw)
            .and_modify(|marks| marks.0 = rating)
            .or_insert((rating, label));
    }

    /// A colour the user set on a pair goes into its RAW too.
    pub(super) fn label_companion(&mut self, path: &Path, label: Option<Label>) {
        let Some(raw) = self.folder.pairs.raw(path).map(Path::to_path_buf) else {
            return;
        };
        self.writer.set_label(raw.clone(), label);
        let rating = self.rating_of(path, None);
        self.folder
            .raw_marks
            .known
            .entry(raw)
            .and_modify(|marks| marks.1 = label)
            .or_insert((rating, label));
    }

    /// A comment and keywords the user set on a pair go into its RAW too.
    pub(super) fn describe_companion(&mut self, path: &Path, description: &Description) {
        if let Some(raw) = self.folder.pairs.raw(path).map(Path::to_path_buf) {
            self.writer.set_description(raw, description.clone());
        }
    }

    /// Settings ▸ *Live Photos as one photo* (on by default): the folder opens again.
    pub(super) fn toggle_live_pairs(&mut self, ctx: &egui::Context) {
        self.folder.live_mode = !self.folder.live_mode;
        self.db.put_flag(LIVE_SETTING, self.folder.live_mode);
        let at = self
            .view
            .get(self.current)
            .filter(|path| !self.is_deleted(path))
            .cloned()
            .or_else(|| self.folder.dir.clone());
        if let Some(at) = at {
            self.reopen(ctx, &at);
        }
        if self.notice.is_none() {
            let t = i18n::t();
            self.notice = Some(Notice::hint(if self.folder.live_mode {
                t.live_on
            } else {
                t.live_off
            }));
        }
    }

    /// Settings ▸ *RAW+JPG as one photo* (on by default): the folder opens again, at the
    /// photo shown – a RAW by its JPEG.
    pub(super) fn toggle_pairs(&mut self, ctx: &egui::Context) {
        self.folder.pair_mode = !self.folder.pair_mode;
        self.db.put_flag(SETTING, self.folder.pair_mode);
        let at = self
            .view
            .get(self.current)
            .filter(|path| !self.is_deleted(path))
            .cloned()
            .or_else(|| self.folder.dir.clone());
        if let Some(at) = at {
            self.reopen(ctx, &at);
        }
        // An error or "no photos here" from opening says more.
        if self.notice.is_none() {
            let t = i18n::t();
            self.notice = Some(Notice::hint(if self.folder.pair_mode {
                t.pairs_on
            } else {
                t.pairs_off
            }));
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// CER-83: an online-only clip is not read – reading its box headers would fetch it – so
    /// it stays a video of its own; the same clip on the disk pairs. `attrib +O` stands in for
    /// a cloud placeholder.
    #[test]
    fn an_online_only_clip_is_not_read_for_pairing() {
        let dir = std::env::temp_dir().join(format!("cerno-live-cloud-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let picture = dir.join("IMG_1.jpg");
        let clip = dir.join("IMG_1.MOV");
        std::fs::copy("tests/fixtures/tiny.jpg", &picture).unwrap();
        std::fs::write(&clip, crate::quicktime::tests::live_clip(3, true)).unwrap();
        let modes = Modes {
            raw: false,
            live: true,
        };
        let pair = || {
            crate::pairs::pair_up(
                vec![picture.clone(), clip.clone()],
                Path::to_path_buf,
                &modes.rules(),
            )
        };
        let (shown, pairs) = pair();
        assert_eq!(shown, std::slice::from_ref(&picture));
        assert_eq!(pairs.motion(&picture), Some(clip.as_path()));

        crate::cloud::test_support::set_offline(&clip, true).unwrap();
        let (shown, pairs) = pair();
        assert_eq!(
            shown,
            [picture.clone(), clip.clone()],
            "the clip shows alone"
        );
        assert_eq!(pairs.motion(&picture), None);

        crate::cloud::test_support::set_offline(&clip, false).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// Marks on a pair and `Ctrl+Z` (CER-92).
#[cfg(test)]
mod mark_tests {
    use eframe::egui::{Key, Modifiers};

    use super::super::harness::Harness;
    use super::super::undo::Entry;
    use crate::metadata::{Label, Rating};

    /// A pair's JPEG has five stars, its RAW two: `5` changes only the RAW and is recorded
    /// all the same, and `Ctrl+Z` gives the RAW its two back – the entry before stays. The
    /// same for a colour (CER-92).
    #[test]
    fn a_mark_that_changes_only_the_raw_can_be_taken_back() {
        let mut h = Harness::new(2);
        h.app.marks.auto_advance = false;
        h.settle();
        let jpeg = h.app.view.paths[0].clone();
        let raw = jpeg.with_extension("dng");
        std::fs::write(&raw, b"raw").unwrap();
        h.app.folder.pairs.insert(jpeg.clone(), raw.clone());
        h.app.marks.ratings.insert(jpeg.clone(), Rating::Stars(5));
        h.app.marks.labels.insert(jpeg.clone(), Some(Label::Red));
        h.app
            .folder
            .raw_marks
            .known
            .insert(raw.clone(), (Rating::Stars(2), None));
        h.app.marks.journal.push(Entry::Edit { path: jpeg.clone() });

        h.press(Key::Num5, Modifiers::NONE);
        assert_eq!(h.app.folder.raw_marks.known[&raw].0, Rating::Stars(5));
        assert!(matches!(
            h.app.marks.journal.newest(),
            Some(Entry::Rating { .. })
        ));
        h.press(Key::Z, Modifiers::COMMAND);
        assert_eq!(h.app.folder.raw_marks.known[&raw].0, Rating::Stars(2));
        assert_eq!(h.app.marks.ratings.get(&jpeg), Some(&Rating::Stars(5)));
        assert_eq!(
            h.app.marks.journal.newest(),
            Some(&Entry::Edit { path: jpeg.clone() }),
            "the entry before stays"
        );

        let ctx = h.ctx.clone();
        h.app.set_label(&ctx, Some(Label::Red), false);
        assert_eq!(h.app.folder.raw_marks.known[&raw].1, Some(Label::Red));
        assert!(matches!(
            h.app.marks.journal.newest(),
            Some(Entry::Label { .. })
        ));
        h.press(Key::Z, Modifiers::COMMAND);
        assert_eq!(h.app.folder.raw_marks.known[&raw].1, None);
    }
}
