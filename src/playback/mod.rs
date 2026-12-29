//! Playing a video inside Cerno (feature `video`). GStreamer's `playbin3` decodes it – on the
//! GPU where it can – and its sink turns each frame upright, converts it to RGBA and scales it
//! to fit the photo area (`width=[1,W],height=[1,H]`: GStreamer keeps the aspect itself and
//! never enlarges). An `appsink` at the presentation clock puts every frame into one egui
//! texture; the sound goes to the system's output. The file goes by URI and is never read
//! whole.
//!
//! On Windows the conversion runs on D3D12 (`d3d12convert`): on the CPU a 4K 10-bit HEVC clip
//! from a phone reached only 21–26 fps (PoC 2026-10-03), on the GPU 30 fps at a quarter of a
//! core. When that pipeline fails or stalls before its first frame, the CPU one is tried; a
//! CPU pipeline that stalls is tried once more.
//!
//! While a file plays Windows refuses to rename or move it, so a player is stopped before
//! anything moves the file; [`Release`] says when it is closed. Without the feature
//! [`Player::start`] fails and nothing else changes.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use eframe::egui;

/// Where the sound goes: the system's output, or nowhere (tests, the self-test). When the
/// system's output fails – no device (a remote session, nothing plugged in) – the video plays
/// on without sound and [`Status::silent`] says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(feature = "video"), allow(dead_code))]
pub enum Audio {
    Device,
    Silent,
    /// An output that fails as a missing device does (tests).
    #[cfg(test)]
    Broken,
}

/// What the controls show, read once per frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Status {
    /// No frame yet: the pipeline is being built or prerolls.
    pub starting: bool,
    pub playing: bool,
    /// The end is reached; playing again starts from the beginning.
    pub ended: bool,
    pub position: Duration,
    pub duration: Option<Duration>,
    /// The size of the frames in the texture.
    pub frame_size: Option<[u32; 2]>,
    /// One frame's length, from the frame rate.
    pub frame_time: Option<Duration>,
    /// The sound output failed: the video plays without sound.
    pub silent: bool,
    /// What turns, converts and scales the frames, once the first one is there.
    pub pipeline: Pipeline,
    pub error: Option<String>,
}

/// What converts and scales the frames of a video.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(not(feature = "video"), allow(dead_code))]
pub enum Pipeline {
    /// No frame yet.
    #[default]
    None,
    /// D3D12 (Windows).
    Gpu,
    /// The CPU: Linux, or D3D12 failed to start.
    Cpu,
    /// The CPU, after an attempt stalled before its first frame (D3D12, or the CPU itself).
    CpuAfterStall,
}

impl std::fmt::Display for Pipeline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::None => "none",
            Self::Gpu => "D3D12",
            Self::Cpu => "CPU",
            Self::CpuAfterStall => "CPU after a stall",
        })
    }
}

/// What a video file holds, for the details panel ([`probe`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MediaInfo {
    /// The container as GStreamer names it ("ISO MP4/M4A", "Matroska").
    pub container: Option<String>,
    pub duration: Option<Duration>,
    /// All streams together, in bits per second: the file size over the duration.
    pub bitrate: Option<u64>,
    pub video: Option<VideoStream>,
    pub audio: Option<AudioStream>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VideoStream {
    /// "H.264 (High Profile)", "H.265 (Main 10 Profile)".
    pub codec: String,
    pub width: u32,
    pub height: u32,
    /// `None` when the stream states no fixed rate: GStreamer's `0/1`, a variable frame rate,
    /// as phones record.
    pub fps: Option<f64>,
    /// "HLG" or "PQ" for HDR video.
    pub hdr: Option<&'static str>,
    /// Bits per second. Most files don't say: then it is the total minus the sound, and
    /// `bitrate_estimated` is set.
    pub bitrate: Option<u64>,
    pub bitrate_estimated: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AudioStream {
    /// "MPEG-4 AAC", "AC-3 (ATSC A/52)".
    pub codec: String,
    pub channels: u32,
    pub sample_rate: u32,
    /// Bits per second, when the file says.
    pub bitrate: Option<u64>,
    pub language: Option<String>,
}

/// Reads what `path` holds – container, duration, the first video and sound stream – without
/// playing it (GStreamer's discoverer; a few hundred milliseconds, so off the UI thread).
pub fn probe(path: &Path) -> Result<MediaInfo, String> {
    #[cfg(feature = "video")]
    return engine::probe(path);
    #[cfg(not(feature = "video"))]
    {
        let _ = path;
        Err("this build plays no videos (feature `video`)".to_owned())
    }
}

/// Says when a stopped player has closed its file.
#[derive(Clone, Debug, Default)]
pub struct Release(Arc<AtomicBool>);

impl Release {
    pub fn done(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    #[cfg_attr(not(feature = "video"), allow(dead_code))]
    fn set(&self) {
        self.0.store(true, Ordering::Release);
    }
}

/// Where Cerno's own GStreamer lives (the Windows package carries it beside the exe): its
/// plugins only, and a registry in Cerno's data folder – a GStreamer installed on the system
/// is left alone. Call before any thread starts (it sets environment variables).
pub fn configure_environment() {
    #[cfg(feature = "video")]
    engine::configure_environment();
}

/// Loads GStreamer in the background (the first plugin scan takes seconds), so `Enter` on a
/// video finds it ready.
pub fn warm_up() {
    #[cfg(feature = "video")]
    engine::warm_up();
}

/// One look at a video while it runs: how much changed since the look before, and how much
/// detail it shows (0..=1 each).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Movement {
    /// Seconds.
    pub at: f64,
    pub change: f32,
    pub detail: f32,
}

/// The sound of `path`, mono at `rate`, for the photo show's beat model. Takes a second or
/// two, so off the UI thread; `go_on` ends it early.
pub fn samples(path: &Path, rate: u32, go_on: &dyn Fn() -> bool) -> Result<Vec<f32>, String> {
    #[cfg(feature = "video")]
    return sound::samples(path, rate, go_on).map_err(|err| format!("{err:#}"));
    #[cfg(not(feature = "video"))]
    {
        let _ = (path, rate, go_on);
        Err("this build plays no music (feature `video`)".to_owned())
    }
}

/// How a video moves, about six looks a second: the photo show takes its best part.
pub fn movement(path: &Path, go_on: &dyn Fn() -> bool) -> Result<Vec<Movement>, String> {
    #[cfg(feature = "video")]
    return sound::movement(path, go_on).map_err(|err| format!("{err:#}"));
    #[cfg(not(feature = "video"))]
    {
        let _ = (path, go_on);
        Err("this build plays no videos (feature `video`)".to_owned())
    }
}

/// How a file's pictures are packed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Codec {
    /// Plays everywhere.
    #[default]
    H264,
    /// Smaller; older devices and some browsers don't play it.
    Hevc,
}

/// Whether this system can write `codec` into a file. Waits for GStreamer, so off the UI
/// thread.
pub fn can_encode(codec: Codec) -> bool {
    #[cfg(feature = "video")]
    return encode::can_encode(codec);
    #[cfg(not(feature = "video"))]
    {
        let _ = codec;
        false
    }
}

/// GStreamer loaded – waiting for a load in progress – before a video frame is taken
/// (`frames`, `video`).
pub fn ready() -> Result<(), String> {
    #[cfg(feature = "video")]
    return engine::init().map_err(|err| format!("{err:#}"));
    #[cfg(not(feature = "video"))]
    Err("this build plays no videos (feature `video`)".to_owned())
}

/// `cerno --check-video <file>`: plays a second of the file without a window and sound, jumps
/// to its end and reports the pipeline and what decoded it. For the package tests.
pub fn self_test(path: &Path) -> Result<String, String> {
    #[cfg(feature = "video")]
    return engine::self_test(path);
    #[cfg(not(feature = "video"))]
    {
        let _ = path;
        Err("this build plays no videos (feature `video`)".to_owned())
    }
}

/// Tests that build GStreamer pipelines take turns. On the Windows runners D3D12 runs on WARP,
/// Windows' software device, and with pipelines started side by side the player test
/// sometimes showed no first frame (2 of 4 runs at 1.12.0; never alone, never on a GPU).
#[cfg(all(test, feature = "video"))]
pub(crate) fn test_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    crate::sync::lock(&LOCK)
}

#[cfg(feature = "video")]
pub use engine::Player;
#[cfg(feature = "video")]
pub use sound::Music;

#[cfg(not(feature = "video"))]
mod stub;
#[cfg(not(feature = "video"))]
pub use stub::{Music, Player};

#[cfg(feature = "video")]
pub mod encode;
#[cfg(feature = "video")]
mod engine;
#[cfg(feature = "video")]
mod sound;

#[cfg(all(test, feature = "video"))]
mod tests;
