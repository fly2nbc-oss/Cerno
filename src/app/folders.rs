//! The left bar's folder tab from the app's side (CER-88, the owner's decisions of
//! 2026-12-19): the tabs *Menu | Folders*, the tree following the open folder, `F9` / `F10`
//! (the bar on that tab, or away), and the folder mode (`Ctrl+F9`) – the tab from the keyboard,
//! like the filter mode: a frame Cerno paints on one row (never egui's focus), `↑`/`↓`,
//! `Home`/`End` move it, `→`/`←` unfold and fold (or step into a folder and back out), `Enter`
//! opens the folder and ends the mode, `Alt+↑` opens the open folder's parent and stays, `Esc`
//! or `Ctrl+F9` end it (`Esc` brings back a deletion counting down first, as everywhere). The
//! photo's keys rest meanwhile. The row it ended on is where it starts again, for the session.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, Rect};

use crate::folders::{self, Fold, Line, Tree};
use crate::ui::folders::{self as tab_ui, Tab};
use crate::ui::icons::Panel;

use super::CernoApp;
use super::command::Command;

/// The setting that keeps the left bar's tab.
pub(super) const SETTING: &str = "side_bar_tab";

/// A row of the folder tab, by what it shows – it stays on its folder while the tree changes
/// around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Spot {
    /// A recently opened folder (the list's row, not the tree's).
    Recent(PathBuf),
    Folder(PathBuf),
}

/// What one key asks for in the folder mode (`keys::read_folder_keys`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Up,
    Down,
    First,
    Last,
    /// `→`: unfold, or into an unfolded folder's first subfolder.
    Unfold,
    /// `←`: fold, or out to the parent folder's line.
    Fold,
    /// `Enter`: open the folder and end the mode.
    Open,
    /// `Alt+↑`: open the open folder's parent; the mode stays.
    Parent,
    /// `Esc`: a deletion counting down comes back first; else the mode ends.
    Escape,
    /// `Ctrl+F9`.
    End,
    /// `F9`: the mode ends and the folder tab goes.
    Hide,
}

/// The folder tab's state.
#[derive(Default)]
pub(super) struct FolderTab {
    /// Made the first time the tab shows: the drives are asked for then.
    tree: Option<Tree>,
    /// The open folder the tree last unfolded to.
    revealed: Option<PathBuf>,
    /// The folder mode's frame while the mode is on.
    pub(super) frame: Option<Spot>,
    /// Where the mode ended last: it starts there again (this session).
    last: Option<Spot>,
    /// The frame moved by a key: the rows scroll so it shows.
    scroll: bool,
    /// The folder a click, `Enter` or `Alt+↑` asked for: `Command::OpenFolder` opens it.
    pending: Option<PathBuf>,
    /// *Recently opened* as it shows: held while the pointer is over the tab or the folder
    /// mode is on, so opening a folder moves no row under the pointer (R1); it catches up
    /// once the pointer leaves.
    recent: Vec<(PathBuf, bool)>,
    /// How many of them have room (`tab_ui::recent_room`); none known before the first frame.
    room: Option<usize>,
    /// The pointer was over the tab in the last frame.
    hovered: bool,
    /// The bottom of the grid's folder bar in this frame: hints and the filter mode's pill
    /// stand below it.
    pub(super) bar_bottom: Option<f32>,
    /// The tab scrolls to the open folder's line once it is there: after a folder opened and
    /// when the tab shows.
    reveal: bool,
}

impl FolderTab {
    /// Tests: a tree of their own instead of the computer's drives.
    #[cfg(test)]
    pub(super) fn use_tree(&mut self, tree: Tree) {
        self.tree = Some(tree);
    }

    pub(super) fn is_on(&self) -> bool {
        self.frame.is_some()
    }

    pub(super) fn end(&mut self) {
        if let Some(spot) = self.frame.take() {
            self.last = Some(spot);
        }
    }
}

/// The row `spot` stands on: the recent folders first, then the tree's lines.
pub(super) fn row_of(spot: &Spot, recent: &[(PathBuf, bool)], lines: &[Line]) -> Option<usize> {
    match spot {
        Spot::Recent(path) => recent.iter().position(|(p, _)| folders::same(p, path)),
        Spot::Folder(path) => lines
            .iter()
            .position(|line| folders::same(&line.path, path))
            .map(|k| recent.len() + k),
    }
}

/// What row `row` shows.
pub(super) fn spot_at(row: usize, recent: &[(PathBuf, bool)], lines: &[Line]) -> Option<Spot> {
    if row < recent.len() {
        Some(Spot::Recent(recent[row].0.clone()))
    } else {
        lines
            .get(row - recent.len())
            .map(|line| Spot::Folder(line.path.clone()))
    }
}

impl CernoApp {
    fn tree(&mut self) -> &mut Tree {
        self.folder_tab.tree.get_or_insert_with(Tree::new)
    }

    /// The open folder – none while the pinned photos of every folder show.
    fn open_dir(&self) -> Option<PathBuf> {
        (!self.folder.collection)
            .then(|| self.folder.dir.clone())
            .flatten()
    }

    /// The tree follows the open folder: its path unfolds once per folder opened.
    fn follow_open_folder(&mut self) {
        let Some(dir) = self.open_dir() else {
            return;
        };
        if self
            .folder_tab
            .revealed
            .as_deref()
            .is_some_and(|revealed| folders::same(revealed, &dir))
        {
            return;
        }
        self.tree().reveal(&dir);
        self.folder_tab.revealed = Some(dir);
        self.folder_tab.reveal = true;
    }

    /// The folder tab shows.
    pub(super) fn folders_shown(&self) -> bool {
        self.bar_shown(Panel::Left) && self.bars.left_tab == Tab::Folders
    }

    /// `F10` / `F9` / *Show folders*: the left bar on `tab` – or, when it shows that tab
    /// already, away. A left bar that gave way to the details panel in a narrow window comes
    /// to the front (CER-92).
    pub(super) fn show_left_tab(&mut self, tab: Tab) {
        if self.bar_shown(Panel::Left) && self.bars.left_tab == tab {
            self.bars.side_bar = false;
            self.folder_tab.end();
        } else {
            self.set_left_tab(tab);
            self.open_side_bar();
            self.bars.gave_way = None;
        }
        self.save_panels();
    }

    /// A tab clicked, or chosen by a key; the menu's tab ends the folder mode.
    pub(super) fn set_left_tab(&mut self, tab: Tab) {
        if tab == Tab::Menu {
            self.folder_tab.end();
        }
        if tab == Tab::Folders && !self.folders_shown() {
            self.folder_tab.reveal = true;
        }
        if self.bars.left_tab != tab {
            self.bars.left_tab = tab;
            self.db.put_setting(SETTING, tab.id());
        }
    }

    /// `Ctrl+F9`: the folder mode on – the folder tab shows, the frame on the row it ended on
    /// last, else on the open folder – or off again. The filter mode makes way.
    pub(super) fn toggle_folder_mode(&mut self) {
        if self.folder_tab.is_on() {
            self.folder_tab.end();
            return;
        }
        self.filter_mode.end();
        self.open_side_bar();
        self.bars.gave_way = None;
        self.set_left_tab(Tab::Folders);
        self.save_panels();
        self.follow_open_folder();
        let start = self
            .folder_tab
            .last
            .clone()
            .or_else(|| self.open_dir().map(Spot::Folder))
            .or_else(|| {
                self.folder
                    .recent
                    .first()
                    .map(|path| Spot::Recent(path.clone()))
            })
            .unwrap_or_else(|| Spot::Folder(PathBuf::new()));
        self.folder_tab.frame = Some(start);
        self.folder_tab.scroll = true;
    }

    /// The rows of the folder tab now: the recent folders and the tree's lines (answers that
    /// came in are taken first).
    fn folder_rows(&mut self) -> (Vec<(PathBuf, bool)>, Vec<Line>) {
        self.follow_open_folder();
        let tree = self.tree();
        tree.poll();
        let lines = tree.lines();
        let live = self.folder.recent_folders();
        let tab = &mut self.folder_tab;
        if tab.hovered || tab.frame.is_some() {
            // Held: only whether each is there follows.
            for (path, there) in &mut tab.recent {
                if let Some((_, now)) = live.iter().find(|(p, _)| folders::same(p, path)) {
                    *there = *now;
                }
            }
        } else {
            tab.recent = live;
            tab.recent.truncate(tab_ui::RECENT_MOST);
        }
        let room = tab.room.unwrap_or(tab_ui::RECENT_MOST);
        (tab.recent.iter().take(room).cloned().collect(), lines)
    }

    /// The left bar: its tabs, then the menu or the folders.
    pub(super) fn draw_left_bar(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        frames: &[crate::ui::viewer::Frame],
    ) {
        let (tabs, body) = rect.split_top_bottom_at_y(rect.top() + tab_ui::TABS_HEIGHT);
        if let Some(tab) = tab_ui::tabs(ui, tabs, self.bars.left_tab) {
            self.set_left_tab(tab);
        }
        match self.bars.left_tab {
            Tab::Menu => self.draw_side_bar(ui, body, frames),
            Tab::Folders => self.draw_folder_tab(ui, body),
        }
    }

    fn draw_folder_tab(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        self.folder_tab.room = Some(tab_ui::recent_room(rect.height()));
        let (recent, lines) = self.folder_rows();
        if self.tree().reading() {
            // Answers come from threads: look again soon.
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        let frame = self
            .folder_tab
            .frame
            .as_ref()
            .map(|spot| row_of(spot, &recent, &lines).unwrap_or(0));
        let current = self.open_dir();
        // Once the open folder's line is there (its parents may still be read).
        let reveal = self.folder_tab.reveal
            && current
                .as_deref()
                .is_some_and(|dir| lines.iter().any(|line| folders::same(&line.path, dir)));
        if reveal {
            self.folder_tab.reveal = false;
        }
        let shown = tab_ui::Shown {
            reveal,
            recent: &recent,
            lines: &lines,
            current: current.as_deref(),
            frame,
            scroll: std::mem::take(&mut self.folder_tab.scroll),
        };
        let out = tab_ui::draw(ui, rect, &shown);
        self.folder_tab.hovered = ctx
            .pointer_latest_pos()
            .is_some_and(|pos| rect.contains(pos));
        if let Some(row) = out.row
            && self.folder_tab.is_on()
        {
            self.folder_tab.frame = spot_at(row, &recent, &lines);
        }
        if out.open_folder {
            self.click(&ctx, Command::Open);
        }
        if let Some(path) = out.toggle {
            self.tree().toggle(&path);
        }
        if let Some(path) = out
            .open_recent
            .and_then(|at| recent.get(at).map(|(path, _)| path.clone()))
            .or(out.open)
        {
            self.folder_tab.pending = Some(path);
            self.click(&ctx, Command::OpenFolder);
        }
    }

    /// The folder bar over the grid and the scenes (CER-88, CER-89): one level up, the open
    /// folder's subfolders and the cell sizes. Returns what is left of `rect` for the photos;
    /// no open folder (the pinned photos of every folder), no bar.
    pub(super) fn draw_grid_folders(&mut self, ui: &mut egui::Ui, rect: Rect) -> Rect {
        let Some(dir) = self.open_dir() else {
            return rect;
        };
        self.follow_open_folder();
        let tree = self.tree();
        tree.poll();
        let children = tree.children(&dir).map(<[PathBuf]>::to_vec);
        if tree.reading() {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
        // A drive without subfolders keeps the bar too: the sizes are on it (CER-89).
        let parent = dir.parent();
        let (bar, rest) = rect.split_top_bottom_at_y(rect.top() + tab_ui::BAR);
        self.folder_tab.bar_bottom = Some(bar.bottom());
        let step = (!self.folder.library.is_empty()).then_some(self.viewer.cell_step());
        let click = tab_ui::grid_bar(
            ui,
            bar,
            parent,
            children.as_deref().unwrap_or_default(),
            step,
        );
        let covered = self.layer.is_help() || self.layer.is_list();
        match click {
            _ if covered => {}
            Some(tab_ui::BarClick::Open(path)) => {
                let ctx = ui.ctx().clone();
                self.folder_tab.pending = Some(path);
                self.click(&ctx, Command::OpenFolder);
            }
            Some(tab_ui::BarClick::More) if !self.folders_shown() => {
                self.show_left_tab(Tab::Folders);
            }
            Some(tab_ui::BarClick::Size(step)) => {
                let ctx = ui.ctx().clone();
                self.click(&ctx, Command::SetGridStep(step));
            }
            Some(tab_ui::BarClick::More) | None => {}
        }
        rest
    }

    /// `Command::OpenFolder`: the folder the tab asked for – not again when it is open already.
    pub(super) fn open_pending_folder(&mut self, ctx: &egui::Context) {
        let Some(path) = self.folder_tab.pending.take() else {
            return;
        };
        // Straighten or crop is open: `Enter` or `Esc` first (the same reason as elsewhere).
        if self.edits.session.is_some() {
            self.notice = Some(super::notice::Notice::hint(
                super::gate::Blocked::Editing.hint(),
            ));
            return;
        }
        if self
            .open_dir()
            .is_some_and(|open| folders::same(&open, &path))
        {
            return;
        }
        self.open(ctx, &path);
    }

    /// The keys of one frame in the folder mode, in their order.
    pub(super) fn handle_folder_keys(&mut self, ctx: &egui::Context, actions: &[Action]) {
        for &action in actions {
            if !self.folder_tab.is_on() {
                return;
            }
            let (recent, lines) = self.folder_rows();
            let count = recent.len() + lines.len();
            let at = self
                .folder_tab
                .frame
                .as_ref()
                .and_then(|spot| row_of(spot, &recent, &lines))
                .unwrap_or(0);
            let line = at
                .checked_sub(recent.len())
                .and_then(|k| lines.get(k).map(|line| (k, line)));
            let go = |app: &mut Self, row: usize| {
                if let Some(spot) = spot_at(row, &recent, &lines) {
                    app.folder_tab.frame = Some(spot);
                    app.folder_tab.scroll = true;
                }
            };
            match action {
                Action::Up => go(self, at.saturating_sub(1)),
                Action::Down => go(self, (at + 1).min(count.saturating_sub(1))),
                Action::First => go(self, 0),
                Action::Last => go(self, count.saturating_sub(1)),
                Action::Unfold => match line {
                    Some((_, line)) if line.fold == Fold::Closed => {
                        let path = line.path.clone();
                        self.tree().unfold(&path);
                    }
                    Some((k, line))
                        if lines.get(k + 1).is_some_and(|next| next.depth > line.depth) =>
                    {
                        go(self, at + 1);
                    }
                    _ => {}
                },
                Action::Fold => match line {
                    Some((_, line)) if matches!(line.fold, Fold::Open | Fold::Reading) => {
                        let path = line.path.clone();
                        self.tree().fold(&path);
                    }
                    Some((k, _)) => {
                        if let Some(parent) = folders::parent_line(&lines, k) {
                            go(self, recent.len() + parent);
                        }
                    }
                    None => {}
                },
                Action::Open => {
                    match line {
                        Some((_, line)) if line.fold != Fold::Unreadable => {
                            self.folder_tab.end();
                            self.folder_tab.pending = Some(line.path.clone());
                            self.click(ctx, Command::OpenFolder);
                        }
                        Some(_) => {}
                        None => {
                            if let Some((path, true)) = recent.get(at) {
                                self.folder_tab.end();
                                self.folder_tab.pending = Some(path.clone());
                                self.click(ctx, Command::OpenFolder);
                            }
                        }
                    }
                    return;
                }
                Action::Parent => {
                    let Some(parent) = self
                        .open_dir()
                        .and_then(|dir| dir.parent().map(Path::to_path_buf))
                    else {
                        continue;
                    };
                    self.folder_tab.frame = Some(Spot::Folder(parent.clone()));
                    self.folder_tab.scroll = true;
                    self.folder_tab.pending = Some(parent);
                    self.click(ctx, Command::OpenFolder);
                }
                // The deletion countdown comes first in the `Esc` chain, as in the filter mode.
                Action::Escape if self.deletions.countdown(Instant::now()).is_some() => {
                    self.undo_deletions(ctx);
                }
                Action::Escape | Action::End => {
                    self.folder_tab.end();
                    return;
                }
                Action::Hide => {
                    self.folder_tab.end();
                    self.show_left_tab(Tab::Folders);
                    return;
                }
            }
        }
    }

    /// The pill's caption while the folder mode is on: the folder its frame stands on.
    pub(super) fn folder_mode_caption(&self) -> Option<String> {
        Some(match self.folder_tab.frame.as_ref()? {
            Spot::Recent(path) | Spot::Folder(path) => crate::recent::name_of(path),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folders::Kind;
    use crate::metadata::Rating;
    use eframe::egui::{Key, Modifiers};

    use super::super::harness::Harness;

    /// The harness's folder with two subfolders, `A` (empty) and `B` (one photo), as the
    /// tree's only root.
    fn harness() -> (Harness, PathBuf, PathBuf) {
        let mut h = Harness::new(3);
        let (a, b) = (h.dir.join("A"), h.dir.join("B"));
        std::fs::create_dir_all(&a).expect("A");
        std::fs::create_dir_all(&b).expect("B");
        std::fs::copy("tests/fixtures/tiny.jpg", b.join("IMG_9.jpg")).expect("photo in B");
        let tree = Tree::with(
            vec![(h.dir.clone(), Kind::Drive)],
            crate::folders::subfolders,
            false,
        );
        h.app.folder_tab.use_tree(tree);
        h.settle();
        (h, a, b)
    }

    /// While the pointer is over the tab, *Recently opened* holds still – a folder opened
    /// from it doesn't push the rows down under the pointer –, then catches up.
    #[test]
    fn the_recent_list_holds_still_under_the_pointer() {
        let (mut h, _, b) = harness();
        h.press(Key::F9, Modifiers::NONE);
        h.settle();
        let before = h.app.folder_tab.recent.clone();
        h.app.folder_tab.hovered = true;
        h.app.folder_tab.pending = Some(b.clone());
        let ctx = h.ctx.clone();
        h.app.open_pending_folder(&ctx);
        assert!(h.app.folder.recent.iter().any(|p| folders::same(p, &b)));
        h.frame(Vec::new());
        assert_eq!(h.app.folder_tab.recent, before, "held");
        // No pointer over it any more (the frame found none): it catches up.
        h.frame(Vec::new());
        assert!(folders::same(&h.app.folder_tab.recent[0].0, &b));
    }

    /// Five recent folders at most, fewer in a low window – there the tree keeps its lines.
    #[test]
    fn the_folder_tab_shows_five_recent_folders_at_most() {
        let (mut h, _, _) = harness();
        let many: Vec<PathBuf> = (0..8).map(|i| h.dir.join(format!("R{i}"))).collect();
        h.app.folder.recent = many.clone();
        h.app.folder.recent_there = Some(vec![true; 8]);
        h.app.folder.recent_look = None;
        h.press(Key::F9, Modifiers::NONE);
        h.settle();
        let shown = h.app.folder_rows().0;
        assert!(shown.len() <= tab_ui::RECENT_MOST && !shown.is_empty());
        assert_eq!(shown[0].0, many[0]);
        assert_eq!(h.app.folder_tab.recent.len(), tab_ui::RECENT_MOST);
        assert_eq!(h.app.folder.recent.len(), 8, "the start screen keeps all");
        assert_eq!(tab_ui::recent_room(1000.0), 5);
        assert_eq!(tab_ui::recent_room(300.0), 2);
        assert_eq!(tab_ui::recent_room(100.0), 1);
    }

    /// A folder opened from the tab while a deletion counts down: as with *Open folder* the
    /// countdown goes on and the photo is set aside at its end.
    #[test]
    fn a_folder_opens_while_a_deletion_counts_down() {
        let (mut h, _, b) = harness();
        let ctx = h.ctx.clone();
        let first = h.app.view.paths[0].clone();
        h.press(Key::Delete, Modifiers::NONE);
        assert!(
            h.app
                .deletions
                .countdown(std::time::Instant::now())
                .is_some()
        );
        h.app.folder_tab.pending = Some(b.clone());
        h.app.open_pending_folder(&ctx);
        h.settle();
        assert!(
            h.app
                .folder
                .dir
                .as_deref()
                .is_some_and(|dir| folders::same(dir, &b))
        );
        assert_eq!(
            h.app
                .deletions
                .countdown(std::time::Instant::now())
                .map(|(n, _)| n),
            Some(1),
            "the countdown goes on"
        );
        assert!(first.exists(), "nothing set aside yet");
    }

    /// The deletion ends while the other folder is open: the photo is set aside where it was,
    /// and the other folder's 🗑 box knows nothing of it (CER-92).
    #[test]
    fn a_deletion_that_ends_in_another_folder_stays_out_of_it() {
        let (mut h, _, b) = harness();
        let ctx = h.ctx.clone();
        let first = h.app.view.paths[0].clone();
        h.press(Key::Delete, Modifiers::NONE);
        h.app.folder_tab.pending = Some(b.clone());
        h.app.open_pending_folder(&ctx);
        h.settle();
        let later = std::time::Instant::now() + std::time::Duration::from_secs(6);
        assert!(h.app.deletions.tick(later, || {}));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        // The photo stays hidden until the outcome is taken in.
        while h.app.deletions.is_hidden(&first) && std::time::Instant::now() < until {
            h.frame(Vec::new());
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!h.app.deletions.is_hidden(&first), "the deletion ended");
        assert!(!h.app.has_deleted(), "not B's");
        assert!(!h.app.folder.all.contains(&first));
    }

    /// A folder dropped on the window while the rename card is open opens nothing – the
    /// card's photos and their RAWs belong to the folder it was opened in (CER-92); once the
    /// card is closed, the same drop opens it.
    #[test]
    fn a_folder_dropped_over_an_open_card_waits() {
        let (mut h, _, b) = harness();
        h.press(Key::F2, Modifiers::NONE);
        assert_eq!(h.layer(), "rename");
        h.drop_on_window(&b);
        assert_eq!(h.layer(), "rename", "the card stays");
        assert_eq!(h.app.folder.dir.as_deref(), Some(h.dir.as_path()));
        assert!(h.app.notice.is_some(), "and says why");
        h.press(Key::Escape, Modifiers::NONE);
        h.drop_on_window(&b);
        assert!(
            h.app
                .folder
                .dir
                .as_deref()
                .is_some_and(|dir| folders::same(dir, &b))
        );
    }

    /// A comment still in its field when another folder opens is taken first – with its own
    /// folder's pairs, so its RAW gets it too (CER-92).
    #[test]
    fn a_comment_being_typed_is_kept_when_another_folder_opens() {
        let (mut h, _, b) = harness();
        let ctx = h.ctx.clone();
        let first = h.app.view.paths[0].clone();
        h.app.drafts.path = Some(first.clone());
        h.app.drafts.base = Some(crate::metadata::Description::default());
        h.app.drafts.comment = "Sunset".to_owned();
        h.app.folder_tab.pending = Some(b);
        h.app.open_pending_folder(&ctx);
        assert_eq!(
            h.app
                .marks
                .descriptions
                .get(&first)
                .map(|d| d.comment.as_str()),
            Some("Sunset")
        );
    }

    /// A folder without photos shows the folder bar (in any view), and so does a grid the
    /// filter emptied: the way to another folder stays.
    #[test]
    fn an_empty_folder_and_an_empty_filter_keep_the_folder_bar() {
        let (mut h, a, _) = harness();
        let ctx = h.ctx.clone();
        h.press(Key::F6, Modifiers::NONE);
        h.app.change_options(&ctx, |options| {
            options.filter.set(crate::view::FilterKind::Stars(5), true);
        });
        h.settle();
        assert!(h.app.view.is_empty(), "the filter hides every photo");
        assert!(h.app.folder_tab.bar_bottom.is_some(), "an emptied grid");
        h.app.folder_tab.pending = Some(a.clone());
        h.app.open_pending_folder(&ctx);
        h.press(Key::F6, Modifiers::NONE);
        h.settle();
        assert!(h.app.folder.all.is_empty());
        assert!(
            h.app.folder_tab.bar_bottom.is_some(),
            "a folder without photos"
        );
    }

    /// The grid has the folder bar on top, the photos below it; the single view has none.
    #[test]
    fn the_grid_shows_the_folder_bar() {
        let (mut h, _, _) = harness();
        h.press(Key::F6, Modifiers::NONE);
        h.settle();
        let bottom = h.app.folder_tab.bar_bottom.expect("the bar shows");
        assert_eq!(bottom, h.app.layout(h.window()).area.top() + tab_ui::BAR);
        // Marks still work in the grid.
        h.press(Key::X, Modifiers::NONE);
        assert_eq!(h.rating_of(0), Some(Rating::Rejected));
        h.press(Key::F6, Modifiers::NONE);
        h.settle();
        assert_eq!(h.app.folder_tab.bar_bottom, None);
    }

    fn line(path: &str, depth: usize) -> Line {
        Line {
            path: PathBuf::from(path),
            name: path.to_owned(),
            depth,
            kind: Kind::Folder,
            fold: Fold::Closed,
        }
    }

    #[test]
    fn a_spot_stays_on_its_folder() {
        let recent = vec![(PathBuf::from("/r"), true)];
        let lines = vec![line("/d", 0), line("/d/a", 1)];
        assert_eq!(row_of(&Spot::Recent("/r".into()), &recent, &lines), Some(0));
        assert_eq!(row_of(&Spot::Recent("/gone".into()), &recent, &lines), None);
        assert_eq!(
            row_of(&Spot::Folder("/d/a".into()), &recent, &lines),
            Some(2)
        );
        assert_eq!(spot_at(0, &recent, &lines), Some(Spot::Recent("/r".into())));
        assert_eq!(spot_at(1, &recent, &lines), Some(Spot::Folder("/d".into())));
        assert_eq!(spot_at(3, &recent, &lines), None);
        // A line more above it: the spot moves along with its folder.
        let more = vec![line("/c", 0), line("/d", 0), line("/d/a", 1)];
        assert_eq!(
            row_of(&Spot::Folder("/d/a".into()), &recent, &more),
            Some(3)
        );
    }
}
