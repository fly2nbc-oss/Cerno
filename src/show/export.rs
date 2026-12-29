//! The show as a file: the same plan and the same painting as in the window, frame by frame on
//! threads of its own. A slow computer takes longer, but leaves nothing out. The file gets its
//! name only when it is whole.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use eframe::egui;

use super::Style;
use super::plan::{Plan, Shot};
use super::stage::Source;
use crate::db::Db;
use crate::filelock::FileLocks;
use crate::playback::Codec;
use crate::sync::lock;

/// How large the file's pictures are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Size {
    Small,
    #[default]
    Hd,
    Uhd,
}

impl Size {
    pub const ALL: [Size; 3] = [Size::Small, Size::Hd, Size::Uhd];

    pub fn label(self) -> &'static str {
        match self {
            Size::Small => "720p",
            Size::Hd => "1080p",
            Size::Uhd => "4K",
        }
    }

    #[cfg_attr(not(feature = "video"), allow(dead_code))]
    pub fn pixels(self) -> [u32; 2] {
        match self {
            Size::Small => [1280, 720],
            Size::Hd => [1920, 1080],
            Size::Uhd => [3840, 2160],
        }
    }

    /// Slow movements are smooth at 60; in 4K older televisions don't keep up.
    pub fn fps(self) -> u32 {
        match self {
            Size::Hd => 60,
            Size::Small | Size::Uhd => 30,
        }
    }

    /// Pictures and sound, in kbit/s.
    pub fn rates(self, codec: Codec) -> [u32; 2] {
        let (h264, hevc, sound) = match self {
            Size::Small => (6_000, 4_000, 192),
            Size::Hd => (16_000, 10_000, 256),
            Size::Uhd => (45_000, 28_000, 320),
        };
        match codec {
            Codec::H264 => [h264, sound],
            Codec::Hevc => [hevc, sound],
        }
    }

    /// About this many bytes for `seconds` of show.
    pub fn bytes(self, codec: Codec, seconds: f64) -> u64 {
        let rate: u32 = self.rates(codec).iter().sum();
        (f64::from(rate) * 1000.0 / 8.0 * seconds) as u64
    }
}

/// Everything the file is made of.
#[cfg_attr(not(feature = "video"), allow(dead_code))]
pub struct Job {
    pub plan: Arc<Plan>,
    pub style: Style,
    pub title: String,
    pub sources: Vec<Source>,
    pub shots: Vec<Shot>,
    /// The pieces one after the other with their lengths.
    pub music: Vec<(PathBuf, f64)>,
    /// The videos are heard.
    pub speaks: bool,
    pub size: Size,
    pub codec: Codec,
    /// The finished file; it must not be there yet.
    pub file: PathBuf,
    pub files: Arc<FileLocks>,
    pub db: Arc<Db>,
}

#[derive(Default)]
struct Shared {
    /// Of a million.
    done: AtomicU32,
    cancel: AtomicBool,
    /// Set once: the file's size, or what went wrong. `Ok(None)`: broken off.
    outcome: Mutex<Option<Result<Option<u64>, String>>>,
}

/// An export that runs.
pub struct Export {
    pub file: PathBuf,
    /// The pictures and videos still needed: they must stay where they are.
    pub needs: std::collections::HashSet<PathBuf>,
    shared: Arc<Shared>,
    started: Instant,
    thread: Option<JoinHandle<()>>,
}

impl Export {
    /// Starts on a thread; `window` is woken as it goes on.
    pub fn start(window: &egui::Context, job: Job) -> std::io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let needs = job.plan.slots.iter().flat_map(|slot| &slot.shots);
        let needs = needs.map(|shot| job.sources[*shot].path.clone()).collect();
        let file = job.file.clone();
        let (theirs, wake) = (Arc::clone(&shared), window.clone());
        let thread = std::thread::Builder::new()
            .name("cerno-export".into())
            .spawn(move || {
                let started = Instant::now();
                let result = crate::decode::catch_panic(|| write(&job, &theirs, &wake));
                let result = match result {
                    _ if theirs.cancel.load(Ordering::Acquire) => Ok(None),
                    Ok(bytes) => {
                        log::info!(
                            "photo show: {} written in {:.1} s",
                            job.file.display(),
                            started.elapsed().as_secs_f32()
                        );
                        Ok(Some(bytes))
                    }
                    Err(err) => {
                        log::error!("photo show: {}: {err:#}", job.file.display());
                        Err(format!("{err:#}"))
                    }
                };
                *lock(&theirs.outcome) = Some(result);
                wake.request_repaint();
            })?;
        Ok(Self {
            file,
            needs,
            shared,
            started: Instant::now(),
            thread: Some(thread),
        })
    }

    /// 0..=1.
    pub fn done(&self) -> f32 {
        self.shared.done.load(Ordering::Relaxed) as f32 / 1e6
    }

    /// How long it still takes, once that can be told.
    pub fn left(&self) -> Option<Duration> {
        let (done, ran) = (self.done(), self.started.elapsed());
        (done > 0.02 && ran > Duration::from_secs(2))
            .then(|| ran.mul_f32((1.0 - done).max(0.0) / done))
    }

    pub fn cancel(&self) {
        self.shared.cancel.store(true, Ordering::Release);
    }

    pub fn cancelled(&self) -> bool {
        self.shared.cancel.load(Ordering::Acquire)
    }

    /// Once: the file's size, `None` when it was broken off, or what went wrong.
    pub fn outcome(&self) -> Option<Result<Option<u64>, String>> {
        lock(&self.shared.outcome).take()
    }
}

impl Drop for Export {
    /// Broken off, and the unfinished file is gone afterwards.
    fn drop(&mut self) {
        self.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// `dir/name.mp4`, or `name_1.mp4` … when that is taken.
pub fn free_file(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(format!("{name}.mp4"));
    if !first.exists() {
        return first;
    }
    (1..)
        .map(|n| dir.join(format!("{name}_{n}.mp4")))
        .find(|path| !path.exists())
        .unwrap_or(first)
}

#[cfg(not(feature = "video"))]
fn write(_: &Job, _: &Arc<Shared>, _: &egui::Context) -> anyhow::Result<u64> {
    anyhow::bail!("this build writes no videos (feature `video`)")
}

#[cfg(feature = "video")]
use render::write;

#[cfg(feature = "video")]
mod render;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_name_gets_a_number() {
        let dir = std::env::temp_dir().join(format!("cerno-export-name-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(free_file(&dir, "a.b"), dir.join("a.b.mp4"));
        std::fs::write(dir.join("a.b.mp4"), b"").unwrap();
        std::fs::write(dir.join("a.b_1.mp4"), b"").unwrap();
        assert_eq!(free_file(&dir, "a.b"), dir.join("a.b_2.mp4"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn hevc_is_smaller() {
        for size in Size::ALL {
            assert!(size.bytes(Codec::Hevc, 60.0) < size.bytes(Codec::H264, 60.0));
        }
        // A minute in 1080p: 122 MB.
        assert_eq!(Size::Hd.bytes(Codec::H264, 60.0) / 1_000_000, 121);
    }
}
