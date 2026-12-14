//! Folders reopen at the photo where the user stopped (CER-84): the photo shown when a folder
//! was left – another folder, the pinned photos, exit – is kept per folder in the index
//! (`db/positions.rs`), never in a photo. Opening the folder again starts there; when that photo
//! is gone or the filter hides it, at the next one by capture time, without times by name.
//! Pure, so it is tested here.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use crate::library;

/// The switch in the index (*Settings ▸ Continue at the last photo*, on by default).
pub const SETTING: &str = "resume_folders";
/// The index keeps the newest this many folders.
pub const MAX: usize = 500;

/// Where a folder was left: the photo and its capture time (camera offsets added), if known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub path: PathBuf,
    pub taken_ms: Option<i64>,
}

/// The index in `view` to start at for `left`, the place a folder below `dir` was left: the
/// photo itself; else the first one taken at or after it; else (no times on one side) the first
/// one after it by name. Past the end of the folder, the last one. `None` for an empty view.
pub fn start_index(
    view: &[PathBuf],
    dir: &Path,
    left: &Position,
    taken_of: impl Fn(&Path) -> Option<i64>,
) -> Option<usize> {
    if view.is_empty() {
        return None;
    }
    if let Some(at) = view.iter().position(|path| *path == left.path) {
        return Some(at);
    }
    let timed: Vec<(usize, i64)> = left
        .taken_ms
        .map(|_| {
            view.iter()
                .enumerate()
                .filter_map(|(i, path)| taken_of(path).map(|ms| (i, ms)))
                .collect()
        })
        .unwrap_or_default();
    if let Some(left_ms) = left.taken_ms
        && !timed.is_empty()
    {
        // Equal times: the one shown first.
        let next = timed
            .iter()
            .filter(|(_, ms)| *ms >= left_ms)
            .min_by_key(|(i, ms)| (*ms, *i));
        let last = || {
            timed
                .iter()
                .max_by_key(|(i, ms)| (*ms, std::cmp::Reverse(*i)))
        };
        return next.or_else(last).map(|(i, _)| *i);
    }
    let left_key = library::relative_key(dir, &left.path);
    let keys: Vec<String> = view
        .iter()
        .map(|path| library::relative_key(dir, path))
        .collect();
    let by_name = |a: &&String, b: &&String| library::natural_cmp(a, b).then_with(|| a.cmp(b));
    let next = keys
        .iter()
        .filter(|key| by_name(key, &&left_key) == Ordering::Greater)
        .min_by(by_name);
    let pick = next.or_else(|| keys.iter().max_by(by_name))?;
    keys.iter().position(|key| std::ptr::eq(key, pick))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn dir() -> PathBuf {
        PathBuf::from("/photos")
    }

    fn view(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(|name| dir().join(name)).collect()
    }

    fn left(name: &str, taken_ms: Option<i64>) -> Position {
        Position {
            path: dir().join(name),
            taken_ms,
        }
    }

    fn times(pairs: &[(&str, i64)]) -> HashMap<PathBuf, i64> {
        pairs
            .iter()
            .map(|(name, ms)| (dir().join(name), *ms))
            .collect()
    }

    #[test]
    fn the_photo_itself_when_it_shows() {
        let shown = view(&["IMG_3.jpg", "IMG_1.jpg", "IMG_2.jpg"]);
        let at = start_index(&shown, &dir(), &left("IMG_1.jpg", None), |_| None);
        assert_eq!(at, Some(1));
    }

    /// Gone or hidden by the filter: the next one by capture time, whatever the sort.
    #[test]
    fn otherwise_the_next_by_capture_time() {
        let shown = view(&["IMG_9.jpg", "IMG_1.jpg", "IMG_5.jpg", "IMG_7.jpg"]);
        let taken = times(&[
            ("IMG_9.jpg", 900),
            ("IMG_1.jpg", 100),
            ("IMG_5.jpg", 500),
            ("IMG_7.jpg", 700),
        ]);
        let time = |p: &Path| taken.get(p).copied();
        let at = start_index(&shown, &dir(), &left("IMG_4.jpg", Some(400)), time);
        assert_eq!(at, Some(2), "IMG_5, taken next");
        let at = start_index(&shown, &dir(), &left("IMG_4.jpg", Some(500)), time);
        assert_eq!(at, Some(2), "taken at the same moment");
        let at = start_index(&shown, &dir(), &left("IMG_99.jpg", Some(5000)), time);
        assert_eq!(at, Some(0), "after the last: the last one taken");
    }

    /// Photos without a capture time are passed over while others have one.
    #[test]
    fn photos_without_a_time_are_passed_over() {
        let shown = view(&["IMG_2.jpg", "IMG_8.jpg"]);
        let taken = times(&[("IMG_8.jpg", 800)]);
        let at = start_index(&shown, &dir(), &left("IMG_3.jpg", Some(300)), |p| {
            taken.get(p).copied()
        });
        assert_eq!(at, Some(1));
    }

    /// No time on either side: the next one by name, in natural order.
    #[test]
    fn without_times_the_next_by_name() {
        let shown = view(&["IMG_12.jpg", "IMG_2.jpg", "IMG_100.jpg"]);
        let at = start_index(&shown, &dir(), &left("IMG_10.jpg", None), |_| None);
        assert_eq!(at, Some(0), "IMG_12 follows IMG_10");
        let at = start_index(&shown, &dir(), &left("IMG_10.jpg", Some(5)), |_| None);
        assert_eq!(at, Some(0), "no photo shown has a time");
        let at = start_index(&shown, &dir(), &left("IMG_500.jpg", None), |_| None);
        assert_eq!(at, Some(2), "after the last name: the last one");
        let at = start_index(&shown, &dir(), &left("IMG_1.jpg", None), |_| None);
        assert_eq!(at, Some(1));
    }

    /// Subfolders: names compare below the open folder, folders first.
    #[test]
    fn names_compare_below_the_folder() {
        let shown = view(&["a/IMG_1.jpg", "b/IMG_1.jpg"]);
        let at = start_index(&shown, &dir(), &left("a/IMG_2.jpg", None), |_| None);
        assert_eq!(at, Some(1));
    }

    #[test]
    fn nothing_in_an_empty_view() {
        assert_eq!(
            start_index(&[], &dir(), &left("IMG_1.jpg", Some(1)), |_| Some(1)),
            None
        );
    }
}
