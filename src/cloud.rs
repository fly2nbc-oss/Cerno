//! Online-only files (CER-83): a folder that OneDrive (Files On-Demand), Dropbox or iCloud
//! keeps in the cloud lists every photo with its name, size and date, but its content is
//! fetched when a program reads it. Cerno tells them by their attributes alone – from the
//! folder listing, never by opening one – and reads such a photo only when it is opened (the
//! current photo outside the grid, or one shown beside it); prefetch, thumbnails, the analysis
//! and Live Photo pairing pass it over. Once read, the provider keeps it on the disk: its
//! attributes are looked at again and the flag goes, so the analysis takes it up.
//!
//! Windows only: the cloud providers there mark a placeholder with the attributes below. Linux
//! has no general mechanism (each sync client works its own way), so nothing is flagged there.
//! Cerno names no provider and asks none – no API, no account.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::sync::lock;

/// `FILE_ATTRIBUTE_OFFLINE` (0x1000): "the data of a file is not available immediately" –
/// hierarchical storage, older sync clients; `attrib +O` sets it. Win32 *File Attribute
/// Constants*; the value is the `windows` crate's (`Win32::Storage::FileSystem`).
#[cfg_attr(not(windows), allow(dead_code))]
pub const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
/// `FILE_ATTRIBUTE_RECALL_ON_OPEN` (0x40000): the file has no local copy, opening it fetches
/// it (Win32 *File Attribute Constants*).
#[cfg_attr(not(windows), allow(dead_code))]
pub const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
/// `FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS` (0x400000): not fully present locally, reading it
/// fetches it – what the Cloud Files API (OneDrive, Dropbox, iCloud) sets on a placeholder
/// (Win32 *File Attribute Constants*).
#[cfg_attr(not(windows), allow(dead_code))]
pub const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

/// Whether a file with these attributes is kept online only: reading it would fetch it.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn online_only(attributes: u32) -> bool {
    attributes
        & (FILE_ATTRIBUTE_OFFLINE
            | FILE_ATTRIBUTE_RECALL_ON_OPEN
            | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
        != 0
}

/// The same from metadata the folder listing already has (`DirEntry::metadata` on Windows
/// comes with the name – no second call per file). Always false elsewhere.
pub fn of_metadata(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        online_only(meta.file_attributes())
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}

/// Whether the file at `path` is online only now. `GetFileAttributesW` asks the file system
/// without opening the file, so not even a recall-on-open placeholder is fetched. A path that
/// cannot be asked counts as local (reading it then fails as before). Always false elsewhere.
pub fn at(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::Storage::FileSystem::{GetFileAttributesW, INVALID_FILE_ATTRIBUTES};
        use windows::core::HSTRING;
        // SAFETY: a nul-terminated wide string that lives across the call.
        let attributes = unsafe { GetFileAttributesW(&HSTRING::from(path.as_os_str())) };
        attributes != INVALID_FILE_ATTRIBUTES && online_only(attributes)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        false
    }
}

/// Whether `path` is there and on the disk: one attribute call, no open. `false` for a missing
/// file too, so a sidecar that isn't there costs no second call. Off Windows always `true`:
/// nothing is kept online only there, and the read itself finds a missing file.
pub fn local(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::Storage::FileSystem::{GetFileAttributesW, INVALID_FILE_ATTRIBUTES};
        use windows::core::HSTRING;
        // SAFETY: a nul-terminated wide string that lives across the call.
        let attributes = unsafe { GetFileAttributesW(&HSTRING::from(path.as_os_str())) };
        attributes != INVALID_FILE_ATTRIBUTES && !online_only(attributes)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        true
    }
}

/// The online-only photos of the folder shown, shared by the UI, the loader, the thumbnails
/// and the analysis. Holds only the flagged paths, so an ordinary folder costs one atomic load
/// per question.
#[derive(Default)]
pub struct Cloud {
    paths: Mutex<HashSet<PathBuf>>,
    /// `paths` is not empty – asked without the lock.
    any: AtomicBool,
}

impl Cloud {
    /// A new folder: these are its online-only photos.
    pub fn replace(&self, paths: HashSet<PathBuf>) {
        let mut held = lock(&self.paths);
        *held = paths;
        self.any.store(!held.is_empty(), Ordering::Release);
    }

    /// More online-only photos of the folder shown (deleted photos listed, photos put back).
    pub fn extend(&self, paths: impl IntoIterator<Item = PathBuf>) {
        let mut held = lock(&self.paths);
        held.extend(paths);
        self.any.store(!held.is_empty(), Ordering::Release);
    }

    pub fn contains(&self, path: &Path) -> bool {
        self.any.load(Ordering::Acquire) && lock(&self.paths).contains(path)
    }

    pub fn len(&self) -> usize {
        if self.any.load(Ordering::Acquire) {
            lock(&self.paths).len()
        } else {
            0
        }
    }

    /// A flagged photo was read: whether it is still online only. Its attributes are asked
    /// again; once the provider keeps it on the disk the flag goes (true when it went).
    pub fn recheck(&self, path: &Path) -> bool {
        if !self.contains(path) || at(path) {
            return false;
        }
        self.forget(path);
        true
    }

    /// The flag of `path` goes.
    fn forget(&self, path: &Path) {
        let mut held = lock(&self.paths);
        if held.remove(path) {
            self.any.store(!held.is_empty(), Ordering::Release);
        }
    }

    /// A photo was renamed or moved within the folder: the flag goes with it.
    pub fn rename(&self, from: &Path, to: &Path) {
        let mut held = lock(&self.paths);
        if held.remove(from) {
            held.insert(to.to_path_buf());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cloud_attributes_mean_online_only() {
        const ARCHIVE: u32 = 0x20;
        const READONLY: u32 = 0x1;
        const PINNED: u32 = 0x8_0000;
        const UNPINNED: u32 = 0x10_0000;
        assert!(!online_only(0));
        assert!(!online_only(ARCHIVE | READONLY));
        // Kept on the device ("always keep") or just fetched: local.
        assert!(!online_only(ARCHIVE | PINNED));
        // OneDrive's online-only placeholder.
        assert!(online_only(
            ARCHIVE | UNPINNED | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS
        ));
        assert!(online_only(FILE_ATTRIBUTE_RECALL_ON_OPEN));
        assert!(online_only(ARCHIVE | FILE_ATTRIBUTE_OFFLINE));
    }

    /// The values are Win32's, as the `windows` crate states them.
    #[cfg(windows)]
    #[test]
    fn the_constants_are_win32s() {
        use windows::Win32::Storage::FileSystem as fs;
        assert_eq!(FILE_ATTRIBUTE_OFFLINE, fs::FILE_ATTRIBUTE_OFFLINE.0);
        assert_eq!(
            FILE_ATTRIBUTE_RECALL_ON_OPEN,
            fs::FILE_ATTRIBUTE_RECALL_ON_OPEN.0
        );
        assert_eq!(
            FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
            fs::FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0
        );
    }

    #[test]
    fn a_flag_goes_once_the_file_is_local_and_follows_a_rename() {
        let cloud = Cloud::default();
        assert!(!cloud.contains(Path::new("a.jpg")));
        assert_eq!(cloud.len(), 0);
        // These paths do not exist: asked again, they count as local.
        cloud.replace(HashSet::from([
            PathBuf::from("cloud-test/a.jpg"),
            PathBuf::from("cloud-test/b.jpg"),
        ]));
        assert!(cloud.contains(Path::new("cloud-test/a.jpg")));
        assert!(!cloud.contains(Path::new("cloud-test/c.jpg")));
        assert!(cloud.recheck(Path::new("cloud-test/a.jpg")));
        assert!(!cloud.contains(Path::new("cloud-test/a.jpg")));
        assert_eq!(cloud.len(), 1);
        assert!(
            !cloud.recheck(Path::new("cloud-test/a.jpg")),
            "gone already"
        );
        cloud.rename(Path::new("cloud-test/b.jpg"), Path::new("cloud-test/d.jpg"));
        assert!(cloud.contains(Path::new("cloud-test/d.jpg")));
        assert!(!cloud.contains(Path::new("cloud-test/b.jpg")));
        cloud.replace(HashSet::new());
        assert!(!cloud.contains(Path::new("cloud-test/d.jpg")));
    }

    /// `attrib +O` (`FILE_ATTRIBUTE_OFFLINE`) stands in for a cloud placeholder on NTFS: the
    /// file stays readable, but its attributes say "online only".
    #[cfg(windows)]
    #[test]
    fn an_offline_file_is_online_only_until_its_attribute_goes() {
        let dir = std::env::temp_dir().join(format!("cerno-cloud-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.jpg");
        std::fs::copy("tests/fixtures/tiny.jpg", &path).unwrap();
        assert!(!at(&path));
        test_support::set_offline(&path, true).unwrap();
        assert!(at(&path));
        assert!(of_metadata(&std::fs::metadata(&path).unwrap()));
        let cloud = Cloud::default();
        cloud.replace(HashSet::from([path.clone()]));
        assert!(!cloud.recheck(&path), "still offline");
        test_support::set_offline(&path, false).unwrap();
        assert!(cloud.recheck(&path));
        assert!(!cloud.contains(&path));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// Test helpers: a temporary stand-in for a cloud placeholder.
#[cfg(all(test, windows))]
pub mod test_support {
    use std::path::Path;

    /// Sets or clears `FILE_ATTRIBUTE_OFFLINE` (what `attrib +O` / `-O` does).
    pub fn set_offline(path: &Path, on: bool) -> windows::core::Result<()> {
        use windows::Win32::Storage::FileSystem::{
            FILE_FLAGS_AND_ATTRIBUTES, GetFileAttributesW, SetFileAttributesW,
        };
        use windows::core::HSTRING;
        let name = HSTRING::from(path.as_os_str());
        // SAFETY: a nul-terminated wide string that lives across both calls.
        unsafe {
            let attributes = GetFileAttributesW(&name);
            let attributes = if on {
                attributes | super::FILE_ATTRIBUTE_OFFLINE
            } else {
                attributes & !super::FILE_ATTRIBUTE_OFFLINE
            };
            SetFileAttributesW(&name, FILE_FLAGS_AND_ATTRIBUTES(attributes))
        }
    }
}
