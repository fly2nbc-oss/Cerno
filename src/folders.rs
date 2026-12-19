//! The folder tab of the left bar (CER-88, the owner's decisions of 2026-12-19): a tree of the
//! computer's folders like the Explorer's – the drives (Linux: the home folder and `/`) and
//! below them the folders unfolded so far, the path to the open folder unfolded. A folder's
//! subfolders are read only when it unfolds, on a thread of its own: a network drive that is
//! gone can take seconds to answer, a cloud folder never downloads anything for a listing.
//! Hidden folders – `.originals` among them, on Windows also the system's hidden ones – and
//! folder links are left out, as when a folder is opened. Pure but the reading, so the tree is
//! tested here with a reader of its own.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};

/// What a line of the tree is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A drive, or `/`.
    Drive,
    /// The home folder (Linux).
    #[cfg_attr(windows, allow(dead_code, reason = "a root on Linux only"))]
    Home,
    Folder,
}

/// A line's chevron.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fold {
    /// Folded; its subfolders are not shown (perhaps not read yet).
    Closed,
    Open,
    /// Unfolded, its subfolders are being read.
    Reading,
    /// Read: it has no subfolders.
    Leaf,
    /// It could not be read (no access, a drive without a disc).
    Unreadable,
}

/// One line of the tree as it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub path: PathBuf,
    pub name: String,
    pub depth: usize,
    pub kind: Kind,
    pub fold: Fold,
}

/// What is known of one folder's subfolders.
#[derive(Debug, Default)]
struct Listing {
    /// The last answer; kept while the folder is read again, so nothing jumps meanwhile.
    children: Option<Vec<PathBuf>>,
    reading: bool,
    failed: bool,
}

/// Reads one folder's subfolders: `None` when it can't be read.
pub type Reader = fn(&Path) -> Option<Vec<PathBuf>>;

type Answer = (PathBuf, Option<Vec<PathBuf>>);

pub struct Tree {
    roots: Vec<(PathBuf, Kind)>,
    /// By [`key`].
    listings: HashMap<String, Listing>,
    /// The unfolded folders, by [`key`].
    open: HashSet<String>,
    /// The way to the folders revealed, by the parent's [`key`]: shown below it even when the
    /// listing leaves it out (a hidden folder such as `AppData` on the way).
    kept: HashMap<String, PathBuf>,
    read: Reader,
    /// Reading on threads (the app); tests read at once.
    threads: bool,
    send: Sender<Answer>,
    receive: Receiver<Answer>,
}

impl Tree {
    /// The computer's drives (Linux: the home folder and `/`), read on threads.
    pub fn new() -> Self {
        Self::with(system_roots(), subfolders, true)
    }

    pub fn with(roots: Vec<(PathBuf, Kind)>, read: Reader, threads: bool) -> Self {
        let (send, receive) = mpsc::channel();
        Self {
            roots,
            listings: HashMap::new(),
            open: HashSet::new(),
            kept: HashMap::new(),
            read,
            threads,
            send,
            receive,
        }
    }

    /// Answers that came in since; `true` when the tree changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok((path, answer)) = self.receive.try_recv() {
            self.take(&path, answer);
            changed = true;
        }
        changed
    }

    /// Whether some folder is still being read (the app keeps polling meanwhile).
    pub fn reading(&self) -> bool {
        self.listings.values().any(|l| l.reading)
    }

    fn take(&mut self, path: &Path, answer: Option<Vec<PathBuf>>) {
        let listing = self.listings.entry(key(path)).or_default();
        listing.reading = false;
        match answer {
            Some(children) => {
                listing.children = Some(children);
                listing.failed = false;
            }
            None => listing.failed = true,
        }
    }

    /// Reads `dir`'s subfolders (again), unless that is under way.
    fn request(&mut self, dir: &Path) {
        let listing = self.listings.entry(key(dir)).or_default();
        if listing.reading {
            return;
        }
        listing.reading = true;
        let read = self.read;
        if !self.threads {
            let answer = read(dir);
            self.take(dir, answer);
            return;
        }
        let send = self.send.clone();
        let path = dir.to_path_buf();
        let spawned = std::thread::Builder::new()
            .name("folder tree".into())
            .spawn(move || {
                let answer = read(&path);
                let _ = send.send((path, answer));
            });
        if let Err(err) = spawned {
            log::warn!("folder tree: no thread to read {}: {err}", dir.display());
            self.take(dir, None);
        }
    }

    /// `dir`'s subfolders as last read: `None` while it was never read or can't be.
    pub fn children(&self, dir: &Path) -> Option<&[PathBuf]> {
        self.listings.get(&key(dir))?.children.as_deref()
    }

    pub fn is_open(&self, dir: &Path) -> bool {
        self.open.contains(&key(dir))
    }

    /// Unfolds `dir` – reading it again, so a folder made meanwhile shows – or folds it.
    pub fn toggle(&mut self, dir: &Path) {
        if self.is_open(dir) {
            self.fold(dir);
        } else {
            self.unfold(dir);
        }
    }

    pub fn unfold(&mut self, dir: &Path) {
        self.open.insert(key(dir));
        self.request(dir);
    }

    pub fn fold(&mut self, dir: &Path) {
        self.open.remove(&key(dir));
    }

    /// The path to `dir` unfolds, `dir` too: its root – the deepest one above it (the home
    /// folder before `/`), or its own drive added when none is (a network share) – and every
    /// folder between. Each is read again.
    pub fn reveal(&mut self, dir: &Path) {
        let chain: Vec<&Path> = dir.ancestors().collect();
        let root = chain
            .iter()
            .find(|path| self.roots.iter().any(|(root, _)| same(root, path)))
            .copied();
        let root = match root {
            Some(root) => root,
            None => {
                let Some(top) = chain.last().copied() else {
                    return;
                };
                self.roots.push((top.to_path_buf(), Kind::Drive));
                top
            }
        };
        let from = chain
            .iter()
            .position(|path| *path == root)
            .unwrap_or(chain.len() - 1);
        for path in chain[..=from].iter().rev() {
            self.unfold(path);
        }
        for pair in chain[..=from].windows(2) {
            self.kept.insert(key(pair[1]), pair[0].to_path_buf());
        }
    }

    /// The tree's lines, root after root, each unfolded folder's subfolders below it.
    pub fn lines(&self) -> Vec<Line> {
        let mut out = Vec::new();
        for (root, kind) in &self.roots {
            self.push(root, *kind, 0, &mut out);
        }
        out
    }

    fn push(&self, path: &Path, kind: Kind, depth: usize, out: &mut Vec<Line>) {
        let k = key(path);
        let listing = self.listings.get(&k);
        let open = self.open.contains(&k);
        let children = listing.and_then(|l| l.children.as_ref());
        let fold = match (listing, children) {
            (Some(l), None) if l.failed => Fold::Unreadable,
            (Some(l), Some(c)) if c.is_empty() && !l.reading => Fold::Leaf,
            _ if !open => Fold::Closed,
            (_, Some(_)) => Fold::Open,
            _ => Fold::Reading,
        };
        out.push(Line {
            path: path.to_path_buf(),
            name: name_of(path, kind),
            depth,
            kind,
            fold,
        });
        if open && let Some(children) = children {
            let mut children = children.clone();
            if let Some(kept) = self.kept.get(&k)
                && !children.iter().any(|child| same(child, kept))
            {
                children.push(kept.clone());
                children.sort_by(|a, b| {
                    crate::library::natural_cmp(
                        &crate::library::file_name_lossy(a),
                        &crate::library::file_name_lossy(b),
                    )
                });
            }
            for child in &children {
                self.push(child, Kind::Folder, depth + 1, out);
            }
        }
    }
}

/// The line above `at` one level up: its parent folder's line.
pub fn parent_line(lines: &[Line], at: usize) -> Option<usize> {
    let depth = lines.get(at)?.depth.checked_sub(1)?;
    lines[..at].iter().rposition(|line| line.depth == depth)
}

/// How a line names its folder: a drive as `C:`, `/` as itself, else the folder's name.
fn name_of(path: &Path, kind: Kind) -> String {
    match (kind, path.file_name()) {
        (Kind::Drive, _) | (_, None) => {
            let text = path.to_string_lossy();
            let trimmed = text.trim_end_matches(['/', '\\']);
            if trimmed.is_empty() {
                text.into_owned()
            } else {
                trimmed.to_owned()
            }
        }
        (_, Some(name)) => name.to_string_lossy().into_owned(),
    }
}

/// The same folder however it is spelled (`recent::same`: Windows ignores case and the
/// slash's direction, and a trailing separator).
pub fn same(a: &Path, b: &Path) -> bool {
    key(a) == key(b)
}

/// A folder's key: one spelling of it.
fn key(path: &Path) -> String {
    let text = path.to_string_lossy();
    let text = if cfg!(windows) {
        text.replace('/', "\\").to_lowercase()
    } else {
        text.into_owned()
    };
    let trimmed = text.trim_end_matches(['/', '\\']);
    // A drive's root keeps its separator: `c:` alone is the drive's current folder.
    if trimmed.is_empty() || trimmed.ends_with(':') {
        text
    } else {
        trimmed.to_owned()
    }
}

/// `dir`'s subfolders in natural order: no hidden ones, no links.
pub fn subfolders(dir: &Path) -> Option<Vec<PathBuf>> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut found: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| !hidden_by_system(entry))
        .map(|entry| entry.path())
        .filter(|path| !crate::library::is_hidden(path))
        .collect();
    found.sort_by(|a, b| {
        crate::library::natural_cmp(
            &crate::library::file_name_lossy(a),
            &crate::library::file_name_lossy(b),
        )
    });
    Some(found)
}

/// Windows' hidden and system folders (`$RECYCLE.BIN`, *System Volume Information*): the
/// listing carries the attributes, so asking costs nothing.
#[cfg(windows)]
fn hidden_by_system(entry: &std::fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN: u32 = 0x2;
    const SYSTEM: u32 = 0x4;
    entry
        .metadata()
        .is_ok_and(|meta| meta.file_attributes() & (HIDDEN | SYSTEM) != 0)
}

#[cfg(not(windows))]
fn hidden_by_system(_entry: &std::fs::DirEntry) -> bool {
    false
}

/// The tree's roots: the drives Windows knows – a bit mask, no drive is touched – or the home
/// folder and `/`.
#[cfg(windows)]
fn system_roots() -> Vec<(PathBuf, Kind)> {
    // SAFETY: no arguments, returns a bit mask.
    let mask = unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() };
    (0..26u8)
        .filter(|bit| mask & (1 << bit) != 0)
        .map(|bit| {
            (
                PathBuf::from(format!("{}:\\", char::from(b'A' + bit))),
                Kind::Drive,
            )
        })
        .collect()
}

#[cfg(not(windows))]
fn system_roots() -> Vec<(PathBuf, Kind)> {
    let mut roots = Vec::new();
    if let Some(home) = directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf()) {
        roots.push((home, Kind::Home));
    }
    roots.push((PathBuf::from("/"), Kind::Drive));
    roots
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up disk: `/d` holds `Fotos` and `Musik`, `Fotos` holds `2025` and `2026`, `2026`
    /// holds `Herbst`; `/locked` can't be read.
    fn disk(dir: &Path) -> Option<Vec<PathBuf>> {
        let names: &[&str] = match dir.to_str()?.replace('\\', "/").as_str() {
            "/" => &["elsewhere"],
            "/elsewhere" => &["x"],
            "/d" => &["Fotos", "Musik"],
            "/d/Fotos" => &["2025", "2026"],
            "/d/Fotos/2026" => &["Herbst"],
            "/locked" => return None,
            _ => &[],
        };
        Some(names.iter().map(|name| dir.join(name)).collect())
    }

    fn tree() -> Tree {
        Tree::with(
            vec![
                (PathBuf::from("/d"), Kind::Drive),
                (PathBuf::from("/locked"), Kind::Drive),
            ],
            disk,
            false,
        )
    }

    fn shown(tree: &Tree) -> Vec<(usize, String, Fold)> {
        tree.lines()
            .into_iter()
            .map(|line| (line.depth, line.name, line.fold))
            .collect()
    }

    #[test]
    fn the_drives_come_folded() {
        let tree = tree();
        assert_eq!(
            shown(&tree),
            [
                (0, "/d".to_owned(), Fold::Closed),
                (0, "/locked".to_owned(), Fold::Closed)
            ]
        );
    }

    #[test]
    fn unfolding_reads_and_shows_the_subfolders() {
        let mut tree = tree();
        tree.toggle(Path::new("/d"));
        assert_eq!(
            shown(&tree),
            [
                (0, "/d".to_owned(), Fold::Open),
                (1, "Fotos".to_owned(), Fold::Closed),
                (1, "Musik".to_owned(), Fold::Closed),
                (0, "/locked".to_owned(), Fold::Closed),
            ]
        );
        // Folded again: the subfolders go, the drive knows it has some.
        tree.toggle(Path::new("/d"));
        assert_eq!(shown(&tree)[0], (0, "/d".to_owned(), Fold::Closed));
        assert_eq!(shown(&tree).len(), 2);
        // A folder without subfolders has no chevron once read; one that can't be read says so.
        tree.toggle(Path::new("/d"));
        tree.toggle(Path::new("/d/Musik"));
        assert_eq!(shown(&tree)[2], (1, "Musik".to_owned(), Fold::Leaf));
        tree.toggle(Path::new("/locked"));
        assert_eq!(
            shown(&tree).last().cloned(),
            Some((0, "/locked".to_owned(), Fold::Unreadable))
        );
    }

    #[test]
    fn the_open_folder_shows_unfolded() {
        let mut tree = tree();
        tree.reveal(Path::new("/d/Fotos/2026"));
        assert_eq!(
            shown(&tree),
            [
                (0, "/d".to_owned(), Fold::Open),
                (1, "Fotos".to_owned(), Fold::Open),
                (2, "2025".to_owned(), Fold::Closed),
                (2, "2026".to_owned(), Fold::Open),
                (3, "Herbst".to_owned(), Fold::Closed),
                (1, "Musik".to_owned(), Fold::Closed),
                (0, "/locked".to_owned(), Fold::Closed),
            ]
        );
        // A hidden folder on the way shows all the same (the disk lists no `/d/.privat`).
        let mut hidden = self::tree();
        hidden.reveal(Path::new("/d/.privat/x"));
        assert!(
            hidden
                .lines()
                .iter()
                .any(|line| same(&line.path, Path::new("/d/.privat/x")))
        );
        // A folder under no root brings its own.
        tree.reveal(Path::new("/elsewhere/x"));
        let lines = tree.lines();
        let last = lines.last().expect("lines");
        assert!(same(&last.path, Path::new("/elsewhere/x")), "{last:?}");
        assert_eq!(
            lines.iter().filter(|l| l.depth == 0).count(),
            3,
            "the new root"
        );
    }

    #[test]
    fn the_deepest_root_holds_a_folder() {
        let mut tree = Tree::with(
            vec![
                (PathBuf::from("/d/Fotos"), Kind::Home),
                (PathBuf::from("/d"), Kind::Drive),
            ],
            disk,
            false,
        );
        tree.reveal(Path::new("/d/Fotos/2026"));
        assert!(tree.is_open(Path::new("/d/Fotos")));
        assert!(
            !tree.is_open(Path::new("/d")),
            "under the home folder, not the drive"
        );
    }

    #[test]
    fn a_parent_is_the_line_one_level_up() {
        let mut tree = tree();
        tree.reveal(Path::new("/d/Fotos/2026"));
        let lines = tree.lines();
        assert_eq!(parent_line(&lines, 4), Some(3), "Herbst in 2026");
        assert_eq!(parent_line(&lines, 5), Some(0), "Musik on the drive");
        assert_eq!(parent_line(&lines, 0), None);
    }

    #[test]
    fn answers_from_threads_come_in() {
        let mut tree = Tree::with(vec![(PathBuf::from("/d"), Kind::Drive)], disk, true);
        tree.unfold(Path::new("/d"));
        assert_eq!(tree.lines()[0].fold, Fold::Reading);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while tree.reading() && std::time::Instant::now() < deadline {
            tree.poll();
            std::thread::yield_now();
        }
        assert_eq!(tree.lines().len(), 3);
    }

    #[test]
    fn subfolders_leave_out_hidden_ones_and_files() {
        let dir = std::env::temp_dir().join(format!("cerno-folders-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for sub in ["b10", "b2", ".originals", ".hidden"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        std::fs::write(dir.join("photo.jpg"), b"x").unwrap();
        let found = subfolders(&dir).unwrap();
        let names: Vec<String> = found
            .iter()
            .map(|p| crate::library::file_name_lossy(p))
            .collect();
        assert_eq!(
            names,
            ["b2", "b10"],
            "natural order, no hidden ones, no files"
        );
        assert_eq!(subfolders(&dir.join("missing")), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn names_and_spellings() {
        assert_eq!(name_of(Path::new("/"), Kind::Drive), "/");
        assert_eq!(name_of(Path::new("/d/Fotos"), Kind::Folder), "Fotos");
        assert!(same(Path::new("/d/Fotos/"), Path::new("/d/Fotos")));
        assert!(!same(Path::new("/d/Fotos"), Path::new("/d")));
        if cfg!(windows) {
            assert_eq!(name_of(Path::new("C:\\"), Kind::Drive), "C:");
            assert!(same(Path::new("c:/Fotos"), Path::new("C:\\fotos\\")));
            assert_eq!(key(Path::new("C:\\")), "c:\\");
        }
    }
}
