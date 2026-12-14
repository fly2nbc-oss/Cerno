//! Folders reopen where the user stopped (CER-84): the photo shown is kept per folder when the
//! folder is left (`take_library`) and at exit – never on every step – and a folder opened
//! again starts there (`resume::start_index`). A collection of pinned photos is no folder:
//! nothing is kept or used for it. The positions are kept with the switch off too; it only
//! decides whether they are used.

use std::path::{Path, PathBuf};

use crate::i18n;
use crate::resume::{self, Position};
use crate::view::View;

use super::CernoApp;
use super::notice::Notice;

impl CernoApp {
    /// The open folder is left: its current photo is kept as where it was left.
    pub(super) fn leave_folder(&self) {
        if let Some((dir, at)) = self.left_here() {
            self.keep_position(&dir, &at);
        }
    }

    /// The open folder and its current photo. Nothing for a collection, an empty view or a
    /// deleted photo shown through 🗑 (the row before stays).
    pub(super) fn left_here(&self) -> Option<(PathBuf, Position)> {
        if self.folder.collection {
            return None;
        }
        let dir = self.folder.dir.clone()?;
        let path = self
            .view
            .get(self.current)
            .filter(|path| !self.is_deleted(path))?;
        let at = Position {
            path: path.clone(),
            taken_ms: self.taken_ms(path),
        };
        Some((dir, at))
    }

    /// One row: `at` as where `dir` was left.
    pub(super) fn keep_position(&self, dir: &Path, at: &Position) {
        if let Err(err) = self.db.put_folder_position(&dir.to_string_lossy(), at) {
            log::warn!("cannot keep where the folder was left: {err:#}");
        }
    }

    /// Where `dir` was left, while *Continue at the last photo* is on.
    pub(super) fn left_at(&self, dir: &Path) -> Option<Position> {
        if !self.folder.resume {
            return None;
        }
        self.db
            .folder_position(&dir.to_string_lossy())
            .inspect_err(|err| log::warn!("cannot read where the folder was left: {err:#}"))
            .ok()
            .flatten()
    }

    /// The index in the freshly built `view` to start at for `left` (a RAW by its JPEG).
    pub(super) fn resume_index(&self, view: &View, left: Position) -> Option<usize> {
        let dir = self.folder.dir.as_deref()?;
        let path = self
            .folder
            .pairs
            .primary_of(&left.path)
            .map_or(left.path.clone(), Path::to_path_buf);
        let left = Position { path, ..left };
        resume::start_index(&view.paths, dir, &left, |path| self.taken_ms(path))
    }

    /// *Settings ▸ Continue at the last photo* on or off; the open folder stays as it is.
    pub(super) fn toggle_resume(&mut self) {
        self.folder.resume = !self.folder.resume;
        self.db.put_flag(resume::SETTING, self.folder.resume);
        let t = i18n::t();
        self.notice = Some(Notice::hint(if self.folder.resume {
            t.resume_on
        } else {
            t.resume_off
        }));
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::super::harness::Harness;

    /// A second folder of copies of the fixture, gone with the test.
    struct Other(PathBuf);

    impl Other {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("cerno-resume-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("temp folder");
            for n in 1..=2 {
                std::fs::copy("tests/fixtures/tiny.jpg", dir.join(format!("DSC_{n}.jpg")))
                    .expect("fixture copy");
            }
            Self(dir)
        }
    }

    impl Drop for Other {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn current_name(h: &Harness) -> String {
        h.app
            .view
            .get(h.app.current)
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Left at the fourth photo for another folder, the folder reopens there with a hint
    /// naming the photo; a photo opened directly wins.
    #[test]
    fn a_folder_reopens_where_it_was_left() {
        let mut h = Harness::new(6);
        let ctx = h.ctx.clone();
        let dir = h.app.folder.dir.clone().expect("the folder");
        let other = Other::new("reopen");
        h.app.go_to(&ctx, 3, 1);
        assert_eq!(current_name(&h), "IMG_4.jpg");

        h.app.open(&ctx, &other.0);
        assert_eq!(
            current_name(&h),
            "DSC_1.jpg",
            "a new folder starts at the top"
        );
        h.app.open(&ctx, &dir);
        h.settle();
        assert_eq!(current_name(&h), "IMG_4.jpg");
        let notice = h.app.notice.as_ref().expect("the hint");
        assert!(
            notice.text.contains("IMG_4.jpg") && notice.text.contains("4 of 6"),
            "{}",
            notice.text
        );

        // The other folder was left at its second photo; a photo opened directly wins there.
        h.app.go_to(&ctx, 1, 1);
        h.app.open(&ctx, &other.0);
        h.app.go_to(&ctx, 1, 1);
        h.app.open(&ctx, &dir.join("IMG_5.jpg"));
        assert_eq!(current_name(&h), "IMG_5.jpg");
        assert!(
            h.app.notice.is_none(),
            "no hint for a photo opened directly"
        );
        h.app.open(&ctx, &other.0);
        assert_eq!(current_name(&h), "DSC_2.jpg");
    }

    /// The first photo needs no hint; with the switch off a folder starts at the top.
    #[test]
    fn the_switch_off_starts_at_the_top() {
        let mut h = Harness::new(4);
        let ctx = h.ctx.clone();
        let dir = h.app.folder.dir.clone().expect("the folder");
        let other = Other::new("switch");
        h.app.open(&ctx, &other.0);
        h.app.open(&ctx, &dir);
        assert_eq!(current_name(&h), "IMG_1.jpg");
        assert!(h.app.notice.is_none(), "no hint at the first photo");

        h.app.go_to(&ctx, 2, 1);
        h.app.open(&ctx, &other.0);
        h.app.toggle_resume();
        assert_eq!(
            h.app.db.setting(crate::resume::SETTING).as_deref(),
            Some("0")
        );
        h.app.open(&ctx, &dir);
        assert_eq!(current_name(&h), "IMG_1.jpg");
        // Where a folder is left is kept with the switch off too.
        h.app.go_to(&ctx, 1, 1);
        h.app.open(&ctx, &other.0);
        h.app.toggle_resume();
        h.app.open(&ctx, &dir);
        assert_eq!(
            current_name(&h),
            "IMG_2.jpg",
            "kept while the switch was off"
        );
    }

    /// A photo that is gone: the next one by name (the copies have no capture time).
    #[test]
    fn a_photo_gone_starts_at_the_next() {
        let mut h = Harness::new(5);
        let ctx = h.ctx.clone();
        let dir = h.app.folder.dir.clone().expect("the folder");
        let other = Other::new("gone");
        h.app.go_to(&ctx, 2, 1);
        h.app.open(&ctx, &other.0);
        std::fs::remove_file(dir.join("IMG_3.jpg")).expect("removed");
        h.app.open(&ctx, &dir);
        assert_eq!(current_name(&h), "IMG_4.jpg");
    }

    /// The pinned photos of every folder are no folder: entering them leaves the folder, but
    /// leaving them keeps nothing – not even for their common folder.
    #[test]
    fn a_collection_keeps_nothing() {
        use eframe::egui::{Key, Modifiers};
        let mut h = Harness::new(4);
        let ctx = h.ctx.clone();
        let dir = h.app.folder.dir.clone().expect("the folder");
        let other = Other::new("collection");
        let left = |h: &Harness| {
            h.app
                .db
                .folder_position(&dir.to_string_lossy())
                .expect("readable")
                .map(|at| at.path)
        };
        h.app.go_to(&ctx, 1, 1);
        h.press(Key::V, Modifiers::NONE);
        h.app.go_to(&ctx, 3, 1);
        h.press(Key::V, Modifiers::NONE);
        h.app.open_pins(&ctx);
        assert!(h.app.folder.collection);
        assert_eq!(h.app.folder.dir.as_deref(), Some(dir.as_path()));
        assert_eq!(left(&h), Some(dir.join("IMG_4.jpg")));
        h.app.go_to(&ctx, 0, -1);
        assert_eq!(current_name(&h), "IMG_2.jpg");
        h.app.open(&ctx, &other.0);
        assert_eq!(
            left(&h),
            Some(dir.join("IMG_4.jpg")),
            "the collection kept nothing"
        );
    }
}
