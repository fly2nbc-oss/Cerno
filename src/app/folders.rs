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

use super::CernoApp;
use super::command::Command;

/// The setting that keeps the left bar's tab.
pub(super) const SETTING: &str = "side_bar_tab";

/// A row of the folder tab, by what it shows – it stays on its folder while the tree changes
/// around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Spot {
    /// A recently opened folder, by its place in the list.
    Recent(usize),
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
        Spot::Recent(at) => (*at < recent.len()).then_some(*at),
        Spot::Folder(path) => lines
            .iter()
            .position(|line| folders::same(&line.path, path))
            .map(|k| recent.len() + k),
    }
}

/// What row `row` shows.
pub(super) fn spot_at(row: usize, recent: &[(PathBuf, bool)], lines: &[Line]) -> Option<Spot> {
    if row < recent.len() {
        Some(Spot::Recent(row))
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
    }

    /// The folder tab shows.
    pub(super) fn folders_shown(&self) -> bool {
        self.bars.side_bar && self.bars.left_tab == Tab::Folders
    }

    /// `F10` / `F9` / *Show folders*: the left bar on `tab` – or, when it shows that tab
    /// already, away.
    pub(super) fn show_left_tab(&mut self, tab: Tab) {
        if self.bars.side_bar && self.bars.left_tab == tab {
            self.bars.side_bar = false;
            self.folder_tab.end();
        } else {
            self.bars.side_bar = true;
            self.set_left_tab(tab);
        }
        self.save_panels();
    }

    /// A tab clicked, or chosen by a key; the menu's tab ends the folder mode.
    pub(super) fn set_left_tab(&mut self, tab: Tab) {
        if tab == Tab::Menu {
            self.folder_tab.end();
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
        self.bars.side_bar = true;
        self.set_left_tab(Tab::Folders);
        self.save_panels();
        self.follow_open_folder();
        let start = self
            .folder_tab
            .last
            .clone()
            .or_else(|| self.open_dir().map(Spot::Folder))
            .unwrap_or(Spot::Recent(0));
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
        (self.folder.recent_folders(), lines)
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
        let shown = tab_ui::Shown {
            recent: &recent,
            lines: &lines,
            current: current.as_deref(),
            frame,
            scroll: std::mem::take(&mut self.folder_tab.scroll),
        };
        let out = tab_ui::draw(ui, rect, &shown);
        if let Some(row) = out.row
            && self.folder_tab.is_on()
        {
            self.folder_tab.frame = spot_at(row, &recent, &lines);
        }
        if let Some(path) = out.toggle {
            self.tree().toggle(&path);
        }
        if let Some(at) = out.open_recent {
            self.click(&ctx, Command::OpenRecent(at));
        }
        if let Some(path) = out.open {
            self.folder_tab.pending = Some(path);
            self.click(&ctx, Command::OpenFolder);
        }
    }

    /// `Command::OpenFolder`: the folder the tab asked for – not again when it is open already.
    pub(super) fn open_pending_folder(&mut self, ctx: &egui::Context) {
        let Some(path) = self.folder_tab.pending.take() else {
            return;
        };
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
                        None if recent.get(at).is_some_and(|(_, there)| *there) => {
                            self.folder_tab.end();
                            self.click(ctx, Command::OpenRecent(at));
                        }
                        None => {}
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
            Spot::Recent(at) => self
                .folder
                .recent
                .get(*at)
                .map(|path| crate::recent::name_of(path))
                .unwrap_or_default(),
            Spot::Folder(path) => crate::recent::name_of(path),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folders::Kind;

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
        assert_eq!(row_of(&Spot::Recent(0), &recent, &lines), Some(0));
        assert_eq!(row_of(&Spot::Recent(3), &recent, &lines), None);
        assert_eq!(
            row_of(&Spot::Folder("/d/a".into()), &recent, &lines),
            Some(2)
        );
        assert_eq!(spot_at(0, &recent, &lines), Some(Spot::Recent(0)));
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
