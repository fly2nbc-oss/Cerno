//! The folders opened last, for the start screen (CER-76): newest first, at most [`MAX`],
//! kept as one setting in the index (one path per line). Whether a folder is still there is
//! looked at off the UI thread – a network drive that is gone can take seconds to say so.
//! Pure, so it is tested here.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

/// The start screen shows this many; keys `1`–`8` open them.
pub const MAX: usize = 8;
/// The setting in the index.
pub const SETTING: &str = "recent_folders";

/// The list a setting holds; empty lines and anything past [`MAX`] are left out.
pub fn parse(text: &str) -> Vec<PathBuf> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(PathBuf::from)
        .take(MAX)
        .collect()
}

/// The setting for a list.
pub fn format(list: &[PathBuf]) -> String {
    list.iter()
        .map(|path| path.to_string_lossy())
        .collect::<Vec<_>>()
        .join("\n")
}

/// `dir` first, the others after it without another spelling of the same folder, at most
/// [`MAX`]. A path with a line break (possible on Linux) can't be kept in the setting: the list
/// stays as it is.
pub fn remember(list: &[PathBuf], dir: &Path) -> Vec<PathBuf> {
    if dir.to_string_lossy().contains(['\n', '\r']) {
        return list.to_vec();
    }
    std::iter::once(dir.to_path_buf())
        .chain(list.iter().filter(|path| !same(path, dir)).cloned())
        .take(MAX)
        .collect()
}

/// The same folder: Windows ignores case and the slash's direction, and a trailing separator.
pub(crate) fn same(a: &Path, b: &Path) -> bool {
    let plain = |path: &Path| {
        let text = path.to_string_lossy();
        let text = text.trim_end_matches(['/', '\\']);
        if cfg!(windows) {
            text.replace('/', "\\").to_lowercase()
        } else {
            text.to_owned()
        }
    };
    plain(a) == plain(b)
}

/// What the start screen shows of one folder: its name and where it lies.
pub fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Looks at every folder of `list` on a thread of its own: the answer comes in the list's
/// order, `true` where the folder is there.
pub fn look(list: Vec<PathBuf>) -> Receiver<Vec<bool>> {
    let (send, receive) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("recent folders".into())
        .spawn(move || {
            let there = list.iter().map(|path| path.is_dir()).collect();
            let _ = send.send(there);
        });
    if let Err(err) = spawned {
        log::warn!("recent folders: no thread to look at them: {err}");
    }
    receive
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<PathBuf> {
        list.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn the_newest_comes_first_and_none_twice() {
        let list = paths(&["/a", "/b", "/c"]);
        assert_eq!(remember(&list, Path::new("/b")), paths(&["/b", "/a", "/c"]));
        assert_eq!(
            remember(&list, Path::new("/d")),
            paths(&["/d", "/a", "/b", "/c"])
        );
        assert_eq!(
            remember(&list, Path::new("/a/")),
            paths(&["/a/", "/b", "/c"])
        );
    }

    #[test]
    fn at_most_eight_are_kept() {
        let list: Vec<PathBuf> = (0..MAX).map(|i| PathBuf::from(format!("/f{i}"))).collect();
        let kept = remember(&list, Path::new("/new"));
        assert_eq!(kept.len(), MAX);
        assert_eq!(kept[0], PathBuf::from("/new"));
        assert_eq!(kept[MAX - 1], PathBuf::from("/f6"));
        let text = (0..12)
            .map(|i| format!("/f{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(parse(&text).len(), MAX);
    }

    #[test]
    fn the_setting_goes_round() {
        let list = paths(&["/Bilder/2026 Herbst", "/Bilder/Urlaub Kreta"]);
        assert_eq!(parse(&format(&list)), list);
        assert!(parse("").is_empty());
        assert!(parse("\n\n").is_empty());
    }

    #[test]
    fn a_line_break_in_a_name_changes_nothing() {
        let list = paths(&["/a"]);
        assert_eq!(remember(&list, Path::new("/x\ny")), list);
    }

    #[cfg(windows)]
    #[test]
    fn windows_ignores_case_and_slashes() {
        let list = paths(&[r"D:\Bilder\Herbst", r"D:\Bilder\Kreta"]);
        assert_eq!(
            remember(&list, Path::new("d:/bilder/herbst")),
            paths(&["d:/bilder/herbst", r"D:\Bilder\Kreta"])
        );
    }

    #[test]
    fn a_folder_shows_its_name() {
        assert_eq!(name_of(Path::new("/Bilder/Urlaub Kreta")), "Urlaub Kreta");
        assert_eq!(name_of(Path::new("/")), "/");
    }

    #[test]
    fn the_look_answers_in_order() {
        let here = std::env::temp_dir();
        let gone = here.join("cerno-no-such-folder-for-this-test");
        let answer = look(vec![here, gone]).recv().expect("an answer");
        assert_eq!(answer, [true, false]);
    }
}
