//! Online-only photos from the app's side (CER-83, `crate::cloud`): the hint while the opened
//! photo is fetched, and the flag going once it was read – then the analysis takes it up.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::i18n;
use crate::loader::Lookup;

use super::CernoApp;
use super::notice::Notice;

#[derive(Default)]
pub(super) struct CloudWatch {
    /// The photo the hint was shown for: once per photo, not every frame.
    pub(super) hinted: Option<PathBuf>,
    /// Read, asked again, still online only (a provider that does not keep it, or not yet):
    /// asked again every `ASK_AGAIN` while on screen. Read once, its faces and a video's
    /// streams may be read too (`fetched`).
    still: HashMap<PathBuf, Instant>,
    /// The current photo of the last frame.
    current: Option<PathBuf>,
}

/// How often a photo read but still flagged is asked again while on screen.
const ASK_AGAIN: Duration = Duration::from_secs(2);

impl CloudWatch {
    /// A new folder.
    pub(super) fn forget(&mut self) {
        self.hinted = None;
        self.still.clear();
        self.current = None;
    }
}

impl CernoApp {
    /// Whether the photos on screen are opened: not while the grid or the scene view shows –
    /// its cursor is no opened photo –, but under the faces grid, which the user asked for.
    fn photos_opened(&self) -> bool {
        !self.viewer.grid || self.viewer.faces.grid_open
    }

    /// Whether reading `path` fetches nothing: not online only, or read by the loader already
    /// (its bytes came down even where the flag stays) – faces and a video's streams wait for it.
    pub(super) fn fetched(&self, path: &Path) -> bool {
        !self.cloud.contains(path) || self.cloud_watch.still.contains_key(path)
    }

    /// Every frame, for the photos on screen: an opened online-only photo still loading gets
    /// the hint, one read is asked again – local now, its flag goes and the analysis takes it
    /// up. Nothing to do in a folder without online-only photos.
    pub(super) fn watch_cloud(&mut self) {
        if self.cloud.len() == 0 {
            return;
        }
        let opened = self.photos_opened();
        self.loader.set_opened(opened);
        let current = self.view.get(self.current).cloned();
        if current != self.cloud_watch.current {
            self.cloud_watch.current = current;
        }
        let mut on_screen = vec![self.current];
        on_screen.extend(self.others_on_screen());
        for index in on_screen {
            let Some(path) = self.view.get(index).cloned() else {
                continue;
            };
            if !self.cloud.contains(&path)
                || self
                    .cloud_watch
                    .still
                    .get(&path)
                    .is_some_and(|asked| asked.elapsed() < ASK_AGAIN)
            {
                continue;
            }
            match self.loader.get(index) {
                Lookup::Ready(_) => {
                    if self.cloud.recheck(&path) {
                        self.cloud_watch.still.remove(&path);
                        self.analyzer.revisit(&path);
                    } else {
                        self.cloud_watch.still.insert(path, Instant::now());
                    }
                }
                // The grid's cursor is not opened: nothing is fetched for it.
                Lookup::Pending
                    if opened
                        && index == self.current
                        && self.cloud_watch.hinted.as_ref() != Some(&path) =>
                {
                    self.cloud_watch.hinted = Some(path);
                    // Another message (an error, the hint where the folder was left) stays.
                    if self.notice.is_none() {
                        self.notice = Some(Notice::hint(i18n::t().cloud_loading));
                    }
                }
                Lookup::Pending | Lookup::Failed(_) => {}
            }
        }
    }
}
