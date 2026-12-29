//! The four pieces Cerno brings along (CC0, `assets/music/README.md`). They are part of the
//! program and written into the data folder when the card opens: GStreamer plays files.

use std::path::{Path, PathBuf};

struct Builtin {
    /// Its file's name is its title.
    title: &'static str,
    artist: &'static str,
    #[cfg(all(feature = "video", not(test)))]
    bytes: &'static [u8],
}

macro_rules! piece {
    ($title:literal, $artist:literal, $file:literal) => {
        Builtin {
            title: $title,
            artist: $artist,
            #[cfg(all(feature = "video", not(test)))]
            bytes: include_bytes!(concat!("../../assets/music/", $file)),
        }
    };
}

/// From calm to driving.
const PIECES: [Builtin; 4] = [
    piece!("Vaporware", "The Cynic Project", "vaporware.opus"),
    piece!("Balance", "Komiku", "balance.opus"),
    piece!("Apple Cider", "Zane Little Music", "apple_cider.opus"),
    piece!("Rhythm Garden", "congusbongus", "rhythm_garden.opus"),
];

fn path_in(dir: &Path, piece: &Builtin) -> PathBuf {
    dir.join(format!("{}.opus", piece.title))
}

/// The pieces as files in the data folder. Without video support nothing plays them, and
/// tests stay out of the data folder.
#[cfg(any(not(feature = "video"), test))]
pub fn files() -> Vec<PathBuf> {
    Vec::new()
}

/// The pieces as files in the data folder; one that can't be written is left out.
#[cfg(all(feature = "video", not(test)))]
pub fn files() -> Vec<PathBuf> {
    let write = |dir: &Path, piece: &Builtin| -> std::io::Result<PathBuf> {
        let path = path_in(dir, piece);
        let there = std::fs::metadata(&path).is_ok_and(|m| m.len() == piece.bytes.len() as u64);
        if !there {
            // Under another name first: a half-written piece is never played.
            let part = path.with_extension("part");
            std::fs::write(&part, piece.bytes)?;
            std::fs::rename(&part, &path)?;
        }
        Ok(path)
    };
    let dir = match crate::paths::own_music_dir() {
        Ok(dir) => dir,
        Err(err) => {
            log::warn!("photo show: no folder for Cerno's own music: {err:#}");
            return Vec::new();
        }
    };
    if let Err(err) = std::fs::create_dir_all(&dir) {
        log::warn!("photo show: {}: {err}", dir.display());
        return Vec::new();
    }
    let written = PIECES.iter().filter_map(|piece| {
        write(&dir, piece)
            .inspect_err(|err| log::warn!("photo show: {}: {err}", piece.title))
            .ok()
    });
    written.collect()
}

/// Who made `path`, when it is one of Cerno's own pieces.
pub fn artist(path: &Path) -> Option<&'static str> {
    let dir = crate::paths::own_music_dir().ok()?;
    let own = PIECES.iter().find(|piece| path == path_in(&dir, piece))?;
    Some(own.artist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_own_piece_names_its_artist() {
        let dir = crate::paths::own_music_dir().expect("a data folder");
        assert_eq!(artist(&dir.join("Balance.opus")), Some("Komiku"));
        assert_eq!(artist(Path::new("Balance.opus")), None);
        assert!(files().is_empty(), "tests write nothing");
    }
}
