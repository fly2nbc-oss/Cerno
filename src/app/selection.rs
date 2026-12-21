//! The selection (CER-89, the owner's choice A of 2026-12-20): photos chosen for the next
//! action on many – copy, move, delete, rename – and nothing else. Unlike pinning (`V`) it is
//! kept nowhere: not in a file, not in the index; it lasts while the folder stays open.
//!
//! `S` selects the current photo or lets it go, `Shift+S` selects and moves on, `Ctrl+A`
//! selects every photo shown; `Ctrl` + click selects a cell or lets it go, `Shift` + click
//! the cells from the last one clicked; `Esc` lets every photo go. While photos are
//! selected the menu's rows on many act on the selected photos the filter shows, and say so.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use eframe::egui;

use crate::i18n;
use crate::ui::marquee;

use crate::view::FilterKind;

use super::CernoApp;
use super::command::Command;
use super::gate::Change;
use super::notice::Notice;
use super::undo::Entry;

/// The selected photos, and where a range starts.
#[derive(Debug, Default)]
pub(super) struct Selection {
    paths: HashSet<PathBuf>,
    /// The photo selected or let go last by a click or a key: `Shift` + click selects from
    /// here.
    anchor: Option<PathBuf>,
    /// The current photo when the anchor was set: once another photo is current, a
    /// `Shift` + click runs from that one instead (as in the Explorer).
    anchor_for: Option<PathBuf>,
    /// While a selection rectangle is drawn: what was selected before it – the frame adds to
    /// that.
    before_drag: Option<HashSet<PathBuf>>,
}

impl Selection {
    pub(super) fn contains(&self, path: &Path) -> bool {
        self.paths.contains(path)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    fn iter(&self) -> impl Iterator<Item = &PathBuf> {
        self.paths.iter()
    }

    pub(super) fn clear(&mut self) {
        self.paths.clear();
        self.anchor = None;
        self.anchor_for = None;
        self.before_drag = None;
    }

    /// A selection rectangle begins: it adds to what is selected (the owner's decision of
    /// 2026-12-20).
    fn begin_drag(&mut self) {
        self.before_drag = Some(self.paths.clone());
    }

    /// The rectangle touches `paths` now: what was selected before it and these.
    fn drag_to(&mut self, paths: &[PathBuf]) {
        if self.before_drag.is_none() {
            self.begin_drag();
        }
        let Some(before) = &self.before_drag else {
            return;
        };
        self.paths.clone_from(before);
        self.paths.extend(paths.iter().cloned());
    }

    /// Selects `path` or lets it go; whether it is selected now.
    fn toggle(&mut self, path: &Path) -> bool {
        self.anchor = Some(path.to_path_buf());
        if self.paths.remove(path) {
            false
        } else {
            self.paths.insert(path.to_path_buf());
            true
        }
    }

    fn insert(&mut self, path: &Path) {
        self.anchor = Some(path.to_path_buf());
        self.paths.insert(path.to_path_buf());
    }

    /// Selects every one of `paths` (a range or all shown); the anchor stays.
    fn extend<'a>(&mut self, paths: impl IntoIterator<Item = &'a PathBuf>) {
        self.paths.extend(paths.into_iter().cloned());
    }

    /// Only what is still among `paths` (the folder opened again, a deletion through).
    pub(super) fn retain(&mut self, paths: &[PathBuf]) {
        if self.paths.is_empty() {
            return;
        }
        let there: HashSet<&PathBuf> = paths.iter().collect();
        self.paths.retain(|path| there.contains(path));
        if self.anchor.as_ref().is_some_and(|a| !there.contains(a)) {
            self.anchor = None;
        }
    }

    /// A photo moved or renamed stays selected under its new name.
    pub(super) fn follow(&mut self, from: &Path, to: &Path) {
        if self.paths.remove(from) {
            self.paths.insert(to.to_path_buf());
        }
        if self.anchor.as_deref() == Some(from) {
            self.anchor = Some(to.to_path_buf());
        }
    }
}

/// The range a `Shift` + click selects in `paths`: from the anchor's place to `index`, both
/// included; without an anchor in the view only `index`.
pub(super) fn range(paths: &[PathBuf], anchor: Option<&Path>, index: usize) -> Vec<usize> {
    let from = anchor
        .and_then(|anchor| paths.iter().position(|p| p == anchor))
        .unwrap_or(index);
    let (a, b) = if from <= index {
        (from, index)
    } else {
        (index, from)
    };
    (a..=b.min(paths.len().saturating_sub(1))).collect()
}

impl CernoApp {
    pub(super) fn is_selected(&self, path: &Path) -> bool {
        self.selection.contains(path)
    }

    /// Whether a photo of the folder still there is selected: one moved away or set aside
    /// counts no more, so the actions on many don't act on nothing.
    pub(super) fn has_selection(&self) -> bool {
        self.selection
            .iter()
            .any(|path| self.folder.all_index.contains_key(path) && !self.is_deleted(path))
    }

    /// The selected photos the view shows, in its order – what an action on many takes while
    /// photos are selected. Deleted photos (the 🗑 box) never count.
    pub(super) fn selected_shown(&self) -> Vec<PathBuf> {
        if !self.has_selection() {
            return Vec::new();
        }
        self.view
            .iter()
            .filter(|path| self.is_selected(path) && !self.is_deleted(path))
            .cloned()
            .collect()
    }

    /// Selected photos of the folder that a filter hides: the rows name them, the action
    /// leaves them (the owner's decision E4).
    pub(super) fn selected_hidden(&self) -> usize {
        if !self.has_selection() {
            return 0;
        }
        let shown: HashSet<&PathBuf> = self.view.iter().collect();
        self.folder
            .all
            .iter()
            .filter(|path| {
                self.is_selected(path) && !shown.contains(path) && !self.is_deleted(path)
            })
            .count()
    }

    /// What an action on many takes: the selected photos shown, or – with none selected –
    /// every photo shown. Deleted photos stay where they are.
    pub(super) fn bulk_targets(&self) -> Vec<PathBuf> {
        if !self.has_selection() {
            self.view
                .iter()
                .filter(|path| !self.is_deleted(path))
                .cloned()
                .collect()
        } else {
            self.selected_shown()
        }
    }

    /// A click on a cell of the filmstrip, the grid or the scenes: with `Ctrl` it selects the
    /// photo or lets it go, with `Shift` it selects the cells from the last one (the current
    /// photo stays); a plain click does what it always did (`plain`).
    pub(super) fn cell_click(&mut self, ctx: &egui::Context, index: usize, plain: Command) {
        let modifiers = ctx.input(|i| i.modifiers);
        let command = match (modifiers.command, modifiers.shift) {
            (true, false) => Command::SelectAt {
                index,
                range: false,
            },
            (false, true) => Command::SelectAt { index, range: true },
            _ => plain,
        };
        self.click(ctx, command);
    }

    /// `S` selects the current photo or lets it go; `Shift+S` (`advance`) selects it and
    /// moves on.
    pub(super) fn toggle_selected(&mut self, ctx: &egui::Context, advance: bool) {
        let Some(path) = self.view.get(self.current).cloned() else {
            return;
        };
        if self.refuse_deleted(&path) {
            return;
        }
        if advance {
            self.selection.insert(&path);
        } else {
            self.selection.toggle(&path);
        }
        self.selection.anchor_for = Some(path);
        self.selection_changed(ctx, advance);
    }

    /// `Ctrl` + click (`range` false) selects cell `index` or lets it go; `Shift` + click
    /// selects the cells from the last one clicked to it. The current photo stays.
    pub(super) fn select_click(&mut self, ctx: &egui::Context, index: usize, range: bool) {
        let Some(path) = self.view.get(index).cloned() else {
            return;
        };
        if self.refuse_deleted(&path) {
            return;
        }
        let current = self.view.get(self.current).cloned();
        if range {
            // From the last photo clicked with `Ctrl` or `Shift` while this one stayed
            // current, else from the current photo.
            let from = if self.selection.anchor_for == current {
                self.selection.anchor.clone()
            } else {
                current.clone()
            };
            let at = self::range(&self.view.paths, from.as_deref(), index);
            let paths: Vec<PathBuf> = at
                .into_iter()
                .filter_map(|i| self.view.get(i).cloned())
                .filter(|p| !self.is_deleted(p))
                .collect();
            self.selection.extend(&paths);
            self.selection.anchor = Some(path);
        } else {
            self.selection.toggle(&path);
        }
        self.selection.anchor_for = current;
        self.selection_changed(ctx, false);
    }

    /// The selection rectangle of the grid or the scenes: the cells it touches are selected
    /// besides what was. The current photo stays; the filter *Selected* follows once the
    /// button is let go.
    pub(super) fn marquee(&mut self, ctx: &egui::Context, drag: marquee::Drag) {
        if drag.phase == marquee::Phase::Start {
            self.selection.begin_drag();
        }
        let paths: Vec<PathBuf> = drag
            .cells
            .iter()
            .filter_map(|&i| self.view.get(i))
            .filter(|path| !self.is_deleted(path))
            .cloned()
            .collect();
        self.selection.drag_to(&paths);
        if drag.phase == marquee::Phase::End {
            self.selection.before_drag = None;
            self.selection_changed(ctx, false);
        }
    }

    /// `Ctrl+A`: every photo shown.
    pub(super) fn select_all(&mut self, ctx: &egui::Context) {
        let shown: Vec<PathBuf> = self
            .view
            .iter()
            .filter(|path| !self.is_deleted(path))
            .cloned()
            .collect();
        if shown.is_empty() {
            self.notice = Some(Notice::hint(i18n::t().no_match));
            return;
        }
        self.selection.extend(&shown);
        // The same counts as the info bar: selected photos a filter hides stay selected.
        self.notice = Some(Notice::hint((i18n::t().selected_count)(
            self.selected_shown().len(),
            self.selected_hidden(),
        )));
        self.selection_changed(ctx, false);
    }

    /// `Esc` at the end of its chain, the info bar's ×, the menu's row: every photo goes.
    pub(super) fn clear_selection(&mut self, ctx: &egui::Context) {
        if self.selection.is_empty() {
            return;
        }
        self.selection.clear();
        self.notice = Some(Notice::hint(i18n::t().selection_cleared));
        // The filter on nothing would hide every photo: it goes with the selection.
        if self.options.selected {
            self.change_options(ctx, |o| o.selected = false);
        }
    }

    /// The filter bar's *Selected* box: only the selected photos, or all again. With nothing
    /// selected it would hide every photo – a notice says why instead.
    pub(super) fn toggle_selected_filter(&mut self, ctx: &egui::Context) {
        if !self.options.selected && !self.has_selection() {
            self.notice = Some(Notice::hint(i18n::t().selection_none));
            return;
        }
        self.change_options(ctx, |o| o.selected = !o.selected);
    }

    /// *Pin the selection*: the selected photos shown are pinned (`V`), so a choice can
    /// outlast the session (the owner's decision E6). The selection stays.
    pub(super) fn pin_selection(&mut self, ctx: &egui::Context) {
        let paths = self.selected_shown();
        let mut pinned = 0;
        for path in paths {
            if self.is_pinned(&path) || !self.allowed(Change::Pin, Some(&path)) {
                continue;
            }
            if let Err(err) = self.db.set_pin(&path.to_string_lossy(), true) {
                self.notice = Some(Notice::error(format!("{err:#}")));
                return;
            }
            self.pins.insert(path.clone());
            self.marks.journal.push(Entry::Pin {
                path,
                before: false,
            });
            pinned += 1;
        }
        self.notice = Some(Notice::hint((i18n::t().selection_pinned)(pinned)));
        if pinned > 0 && self.options.filter.contains(FilterKind::Pinned) {
            let keep = self.view.get(self.current).cloned();
            self.rebuild_view(ctx, keep);
        }
    }

    /// A deleted photo (the 🗑 box) only looks: it takes no selection.
    fn refuse_deleted(&mut self, path: &Path) -> bool {
        let deleted = self.is_deleted(path);
        if deleted {
            self.notice = Some(Notice::hint(i18n::t().selection_deleted));
        }
        deleted
    }

    /// After a change: the filter follows (the current photo stays), `Shift+S` moves on.
    fn selection_changed(&mut self, ctx: &egui::Context, advance: bool) {
        if self.options.selected {
            let keep = self.view.get(self.current).cloned();
            self.rebuild_view(ctx, keep);
        }
        if advance {
            self.go_to(ctx, self.current.saturating_add(1), 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(n: usize) -> Vec<PathBuf> {
        (0..n)
            .map(|i| PathBuf::from(format!("/f/{i}.jpg")))
            .collect()
    }

    /// `Shift` + click selects from the last photo clicked, either way; without one only the
    /// cell clicked.
    #[test]
    fn a_range_runs_from_the_anchor() {
        let all = paths(6);
        assert_eq!(range(&all, Some(&all[1]), 4), vec![1, 2, 3, 4]);
        assert_eq!(range(&all, Some(&all[4]), 1), vec![1, 2, 3, 4]);
        assert_eq!(range(&all, None, 3), vec![3]);
        assert_eq!(
            range(&all, Some(Path::new("/elsewhere.jpg")), 2),
            vec![2],
            "an anchor the filter hides"
        );
    }

    #[test]
    fn a_photo_moved_stays_selected() {
        let mut selection = Selection::default();
        assert!(selection.toggle(Path::new("/a.jpg")));
        selection.follow(Path::new("/a.jpg"), Path::new("/b/a.jpg"));
        assert!(selection.contains(Path::new("/b/a.jpg")));
        assert!(!selection.contains(Path::new("/a.jpg")));
        assert!(!selection.toggle(Path::new("/b/a.jpg")), "again: let go");
        assert!(selection.is_empty());
    }

    /// A rectangle adds to what was selected; while it shrinks, what it left goes again.
    #[test]
    fn a_rectangle_selects_what_it_touches() {
        let all = paths(4);
        let mut selection = Selection::default();
        selection.insert(&all[0]);
        selection.begin_drag();
        selection.drag_to(&all[2..4]);
        selection.drag_to(&all[2..3]);
        let mut now: Vec<&PathBuf> = selection.iter().collect();
        now.sort();
        assert_eq!(now, vec![&all[0], &all[2]]);
    }
}
