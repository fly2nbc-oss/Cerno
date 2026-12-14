//! Online-only photos from the app's side (CER-83, `crate::cloud`): the hint while the opened
//! photo is fetched, and the flag going once it was read – then the analysis takes it up.

use std::collections::HashSet;
use std::path::PathBuf;

use crate::i18n;
use crate::loader::Lookup;

use super::CernoApp;
use super::notice::Notice;

#[derive(Default)]
pub(super) struct CloudWatch {
    /// The photo the hint was shown for: once per photo, not every frame.
    pub(super) hinted: Option<PathBuf>,
    /// Read, asked again, still online only (a provider that does not keep it): not asked
    /// again in this folder.
    still: HashSet<PathBuf>,
}

impl CloudWatch {
    /// A new folder.
    pub(super) fn forget(&mut self) {
        self.hinted = None;
        self.still.clear();
    }
}

impl CernoApp {
    /// Every frame, for the photos on screen: an opened online-only photo still loading gets
    /// the hint, one read is asked again – local now, its flag goes and the analysis takes it
    /// up. Nothing to do in a folder without online-only photos.
    pub(super) fn watch_cloud(&mut self) {
        if self.cloud.len() == 0 {
            return;
        }
        let mut on_screen = vec![self.current];
        on_screen.extend(self.others_on_screen());
        for index in on_screen {
            let Some(path) = self.view.get(index).cloned() else {
                continue;
            };
            if !self.cloud.contains(&path) || self.cloud_watch.still.contains(&path) {
                continue;
            }
            match self.loader.get(index) {
                Lookup::Ready(_) => {
                    if self.cloud.recheck(&path) {
                        self.analyzer.revisit(&path);
                    } else {
                        self.cloud_watch.still.insert(path);
                    }
                }
                // The grid's cursor is not opened: nothing is fetched for it.
                Lookup::Pending
                    if !self.viewer.grid
                        && index == self.current
                        && self.cloud_watch.hinted.as_ref() != Some(&path) =>
                {
                    self.cloud_watch.hinted = Some(path);
                    if !self.notice.as_ref().is_some_and(|notice| notice.error) {
                        self.notice = Some(Notice::hint(i18n::t().cloud_loading));
                    }
                }
                Lookup::Pending | Lookup::Failed(_) => {}
            }
        }
    }
}
