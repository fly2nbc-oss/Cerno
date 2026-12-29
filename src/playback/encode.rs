//! Writing the photo show into a file (feature `video`): the encoders of the system, a video
//! read frame by frame, and a piece's sound in stereo.
//!
//! Cerno ships no H.264 or HEVC encoder of its own: Windows has them in Media Foundation (the
//! graphics card's, else Microsoft's), Linux through its distribution's GStreamer plugins.

use anyhow::{Context as _, Result, anyhow, bail};
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;

use super::*;

/// Samples a second of the file's sound.
pub const RATE: u32 = 48_000;
/// This many frames wait in front of the encoder, and so many bytes of sound (two seconds).
const FRAMES_AHEAD: u64 = 6;
const SOUND_AHEAD: u64 = RATE as u64 * 8 * 2;
/// An encoder that takes nothing for this long is stuck.
const STUCK: Duration = Duration::from_secs(60);

/// What a file is made of.
#[derive(Debug, Clone, Copy)]
pub struct Format {
    pub codec: Codec,
    pub size: [u32; 2],
    pub fps: u32,
    /// In kbit/s.
    pub video_rate: u32,
    pub audio_rate: u32,
}

/// The encoders of this system for `codec`, the one to try first in front.
fn encoders(codec: Codec) -> Vec<String> {
    if cfg!(windows) {
        // `mfh264enc` is the graphics card's when it has one; a second one is numbered
        // (`mfh264device1enc`): Microsoft's.
        let start = match codec {
            Codec::H264 => "mfh264",
            Codec::Hevc => "mfh265",
        };
        let mut names: Vec<String> = gst::Registry::get()
            .features(gst::ElementFactory::static_type())
            .into_iter()
            .map(|feature| feature.name().to_string())
            .filter(|name| name.starts_with(start) && name.ends_with("enc"))
            .collect();
        names.sort_by_key(|name| (name.len(), name.clone()));
        return names;
    }
    let names: &[&str] = match codec {
        Codec::H264 => &["nvh264enc", "vah264enc", "x264enc", "openh264enc"],
        Codec::Hevc => &["nvh265enc", "vah265enc", "x265enc"],
    };
    names
        .iter()
        .filter(|name| gst::ElementFactory::find(name).is_some())
        .map(|name| (*name).to_owned())
        .collect()
}

pub(super) fn can_encode(codec: Codec) -> bool {
    engine::init().is_ok()
        && !encoders(codec).is_empty()
        && gst::ElementFactory::find("mp4mux").is_some()
        && sound_encoder().is_some()
}

fn sound_encoder() -> Option<&'static str> {
    ["avenc_aac", "mfaacenc", "fdkaacenc", "voaacenc"]
        .into_iter()
        .find(|name| gst::ElementFactory::find(name).is_some())
}

/// The first encoder that really encodes: a driver may list one and refuse it.
pub fn choose_encoder(format: &Format) -> Result<String> {
    engine::init()?;
    let mut last = anyhow!("this system has no encoder for {:?}", format.codec);
    for name in encoders(format.codec) {
        let tried = Encoder::start(&name, format, None).and_then(|mut encoder| {
            let black = vec![0; format.size[0] as usize * format.size[1] as usize * 4];
            for _ in 0..5 {
                encoder.picture(black.clone(), &|| true)?;
            }
            let quiet = vec![0.0; RATE as usize / format.fps as usize * 5 * 2];
            encoder.sound().push(quiet, &|| true)?;
            encoder.sound().end();
            encoder.finish(&|| true)
        });
        match tried {
            Ok(()) => return Ok(name),
            Err(err) => {
                log::warn!("photo show: {name}: {err:#}");
                last = err;
            }
        }
    }
    Err(last)
}

/// The file being written.
pub struct Encoder {
    pipeline: gst::Pipeline,
    video: gst_app::AppSrc,
    audio: gst_app::AppSrc,
    fps: u32,
    frames: u64,
}

/// Its sound, for a thread of its own.
pub struct SoundIn {
    source: gst_app::AppSrc,
    bus: gst::Bus,
    done: u64,
}

fn failed(bus: &gst::Bus) -> Result<()> {
    // Looked at, not taken: both threads and the end ask.
    match bus.peek() {
        Some(message) => match message.view() {
            gst::MessageView::Error(err) => {
                bail!("{} ({:?})", err.error(), err.debug().unwrap_or_default())
            }
            _ => Ok(()),
        },
        None => Ok(()),
    }
}

/// Waits until fewer than `most` bytes stand in front of the encoder. `false`: broken off.
fn room(
    source: &gst_app::AppSrc,
    bus: &gst::Bus,
    most: u64,
    go_on: &dyn Fn() -> bool,
) -> Result<bool> {
    let since = std::time::Instant::now();
    loop {
        failed(bus)?;
        if !go_on() {
            return Ok(false);
        }
        if source.current_level_bytes() < most {
            return Ok(true);
        }
        if since.elapsed() > STUCK {
            bail!("the encoder stopped answering");
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn set_if_there(element: &gst::Element, property: &str, value: u32) {
    // The types differ from encoder to encoder: from text each takes its own.
    if element.has_property(property) {
        element.set_property_from_str(property, &value.to_string());
    }
}

impl Encoder {
    /// Writes into `file`, or – to try the encoder – nowhere.
    pub fn start(name: &str, format: &Format, file: Option<&Path>) -> Result<Self> {
        let [w, h] = format.size;
        let fps = format.fps;
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(6));
        let (parse, tag) = match format.codec {
            Codec::H264 => ("h264parse", "video/x-h264,stream-format=avc"),
            // As Apple's players want it.
            Codec::Hevc => ("h265parse", "video/x-h265,stream-format=hvc1"),
        };
        let sound = sound_encoder().context("no AAC encoder")?;
        // The head of the file comes first, so it plays while it still loads.
        let sink = match file {
            Some(_) => "mp4mux name=mux faststart=true ! filesink name=file",
            None => "mp4mux name=mux ! fakesink sync=false",
        };
        let pipeline = gst::parse::launch(&format!(
            "appsrc name=video format=time ! videoconvert n-threads={threads} ! \
             video/x-raw,format={{NV12,I420}},colorimetry=bt709 ! {name} name=encoder ! {parse} ! \
             {tag} ! queue ! mux. \
             appsrc name=audio format=time ! audioconvert ! {sound} name=sound ! aacparse ! \
             queue ! mux. {sink}"
        ))?
        .downcast::<gst::Pipeline>()
        .map_err(|_| anyhow!("no pipeline"))?;
        let part = |name: &str| pipeline.by_name(name).with_context(|| name.to_owned());
        if let Some(file) = file {
            part("file")?.set_property("location", file);
            // Beside the file, not on the system's drive: it is as large as the file.
            part("mux")?.set_property("faststart-file", beside(file));
        }
        let encoder = part("encoder")?;
        // OpenH264 alone counts in bits.
        let unit = if name.starts_with("openh264") {
            1000
        } else {
            1
        };
        set_if_there(&encoder, "bitrate", format.video_rate * unit);
        // Media Foundation's own choice differs from format to format, HEVC came out larger than
        // H.264. At a constant rate HEVC with 10 Mbit/s looks like H.264 with 16 (SSIM 0.9972
        // and 0.9973, AMD), and the size told before is the size written.
        if name.starts_with("mf") && encoder.has_property("rc-mode") {
            encoder.set_property_from_str("rc-mode", "cbr");
        }
        // A key frame every two seconds: jumping in the file stays quick.
        set_if_there(&encoder, "gop-size", fps * 2);
        set_if_there(&encoder, "key-int-max", fps * 2);
        part("sound")?.set_property_from_str("bitrate", &(format.audio_rate * 1000).to_string());
        let source = |name: &str, caps: gst::Caps| -> Result<gst_app::AppSrc> {
            let source = part(name)?
                .downcast::<gst_app::AppSrc>()
                .map_err(|_| anyhow!("no appsrc"))?;
            source.set_caps(Some(&caps));
            // `room` counts.
            source.set_max_bytes(0);
            Ok(source)
        };
        let video = gst::Caps::builder("video/x-raw")
            .field("format", "RGBA")
            .field("width", w as i32)
            .field("height", h as i32)
            .field("framerate", gst::Fraction::new(fps as i32, 1))
            .field("pixel-aspect-ratio", gst::Fraction::new(1, 1))
            .field("colorimetry", "sRGB")
            .build();
        let audio = gst::Caps::builder("audio/x-raw")
            .field("format", "F32LE")
            .field("rate", RATE as i32)
            .field("channels", 2)
            .field("layout", "interleaved")
            .build();
        let encoder = Self {
            video: source("video", video)?,
            audio: source("audio", audio)?,
            pipeline,
            fps,
            frames: 0,
        };
        if let Err(err) = encoder.pipeline.set_state(gst::State::Playing) {
            failed(&encoder.bus()?)?;
            return Err(err.into());
        }
        Ok(encoder)
    }

    fn bus(&self) -> Result<gst::Bus> {
        let bus = self.pipeline.bus().context("no bus")?;
        // Only errors and the end stay on it.
        bus.set_sync_handler(|_, message| match message.type_() {
            gst::MessageType::Error | gst::MessageType::Eos => gst::BusSyncReply::Pass,
            _ => gst::BusSyncReply::Drop,
        });
        Ok(bus)
    }

    pub fn sound(&self) -> SoundIn {
        SoundIn {
            source: self.audio.clone(),
            bus: self.pipeline.bus().unwrap_or_default(),
            done: 0,
        }
    }

    /// The next frame, RGBA without gaps. `false`: broken off.
    pub fn picture(&mut self, rgba: Vec<u8>, go_on: &dyn Fn() -> bool) -> Result<bool> {
        let bus = self.bus()?;
        let most = FRAMES_AHEAD * rgba.len() as u64;
        if !room(&self.video, &bus, most, go_on)? {
            return Ok(false);
        }
        let at =
            |frame: u64| gst::ClockTime::from_nseconds(frame * 1_000_000_000 / u64::from(self.fps));
        let (from, to) = (at(self.frames), at(self.frames + 1));
        let mut buffer = gst::Buffer::from_mut_slice(rgba);
        if let Some(buffer) = buffer.get_mut() {
            buffer.set_pts(from);
            buffer.set_duration(to - from);
        }
        if self.video.push_buffer(buffer).is_err() {
            failed(&bus)?;
            bail!("the encoder takes no more pictures");
        }
        self.frames += 1;
        Ok(true)
    }

    /// Everything is in: waits until the file is whole.
    pub fn finish(&self, go_on: &dyn Fn() -> bool) -> Result<()> {
        let _ = self.video.end_of_stream();
        let bus = self.bus()?;
        while go_on() {
            let Some(message) = bus.timed_pop(gst::ClockTime::from_mseconds(50)) else {
                continue;
            };
            match message.view() {
                gst::MessageView::Error(err) => {
                    bail!("{} ({:?})", err.error(), err.debug().unwrap_or_default())
                }
                gst::MessageView::Eos(..) => return Ok(()),
                _ => {}
            }
        }
        Ok(())
    }
}

/// The helper file the muxer keeps the pictures in until the head is known.
pub fn beside(file: &Path) -> std::path::PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(".mux");
    name.into()
}

impl Drop for Encoder {
    /// Afterwards the file is closed.
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

impl SoundIn {
    /// Left and right in turn. `false`: broken off.
    pub fn push(&mut self, samples: Vec<f32>, go_on: &dyn Fn() -> bool) -> Result<bool> {
        if !room(&self.source, &self.bus, SOUND_AHEAD, go_on)? {
            return Ok(false);
        }
        let at =
            |frame: u64| gst::ClockTime::from_nseconds(frame * 1_000_000_000 / u64::from(RATE));
        let to = self.done + samples.len() as u64 / 2;
        let bytes: Vec<u8> = samples.iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut buffer = gst::Buffer::from_mut_slice(bytes);
        if let Some(buffer) = buffer.get_mut() {
            buffer.set_pts(at(self.done));
            buffer.set_duration(at(to) - at(self.done));
        }
        self.done = to;
        if self.source.push_buffer(buffer).is_err() {
            failed(&self.bus)?;
            bail!("the encoder takes no more sound");
        }
        Ok(true)
    }

    pub fn end(&self) {
        let _ = self.source.end_of_stream();
    }
}

/// A video read frame by frame, as fast as it decodes.
pub struct Frames {
    playbin: gst::Element,
    sink: gst_app::AppSink,
    /// Read, but not due yet.
    next: Option<(f64, egui::ColorImage)>,
    ended: bool,
}

impl Frames {
    /// `path` from `from` seconds on, fitted into `target`; on the CPU when the graphics card
    /// refuses.
    pub fn open(path: &Path, from: f64, target: [u32; 2]) -> Result<Self> {
        engine::init()?;
        let gpu = cfg!(windows) && gst::ElementFactory::find("d3d12convert").is_some();
        let first = Self::open_on(gpu, path, from, target);
        match first {
            Err(err) if gpu => {
                log::warn!("photo show: {}: {err:#} – on the CPU", path.display());
                Self::open_on(false, path, from, target)
            }
            other => other,
        }
    }

    fn open_on(gpu: bool, path: &Path, from: f64, target: [u32; 2]) -> Result<Self> {
        let playbin = sound::playbin(path, "video")?;
        let bin = gst::parse::bin_from_description(&engine::sink_description(gpu, target), true)?;
        let sink = bin
            .by_name("sink")
            .and_downcast::<gst_app::AppSink>()
            .context("no appsink")?;
        sink.set_property("sync", false);
        sink.set_max_buffers(3);
        playbin.set_property("video-sink", &bin);
        let mut frames = Self {
            playbin,
            sink,
            next: None,
            ended: false,
        };
        let playbin = &frames.playbin;
        playbin.set_state(gst::State::Paused)?;
        let rolled_up = || match playbin.state(gst::ClockTime::from_seconds(10)) {
            (Ok(gst::StateChangeSuccess::Async), ..) => Err(anyhow!("no first frame")),
            (result, ..) => result.map(|_| ()).map_err(Into::into),
        };
        rolled_up()?;
        if from > 0.0 {
            let to = gst::ClockTime::from_nseconds((from * 1e9) as u64);
            playbin.seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE, to)?;
            rolled_up()?;
        }
        playbin.set_state(gst::State::Playing)?;
        frames.next = frames.read()?;
        Ok(frames)
    }

    fn read(&mut self) -> Result<Option<(f64, egui::ColorImage)>> {
        if self.ended {
            return Ok(None);
        }
        let Some(sample) = self.sink.try_pull_sample(gst::ClockTime::from_seconds(10)) else {
            self.ended = true;
            if !self.sink.is_eos() {
                bail!("the video stopped answering");
            }
            return Ok(None);
        };
        let pts = sample.buffer().and_then(|buffer| buffer.pts());
        let at = sample
            .segment()
            .and_then(|segment| segment.downcast_ref::<gst::ClockTime>())
            .and_then(|segment| segment.to_stream_time(pts?))
            .or(pts)
            .map_or(0.0, |t| t.nseconds() as f64 / 1e9);
        let image = engine::image_of(&sample).map_err(|_| anyhow!("an unreadable frame"))?;
        Ok(Some((at, image)))
    }

    /// The frame to show at `at` seconds of the video, when it is another than the last one.
    pub fn at(&mut self, at: f64) -> Result<Option<egui::ColorImage>> {
        let mut now = None;
        while self
            .next
            .as_ref()
            .is_some_and(|(due, _)| *due <= at + 0.002)
        {
            now = self.next.take().map(|(_, image)| image);
            self.next = self.read()?;
        }
        Ok(now)
    }
}

impl Drop for Frames {
    fn drop(&mut self) {
        let _ = self.playbin.set_state(gst::State::Null);
    }
}

/// Gets a stretch of stereo sound and its place in samples; `false` ends the run.
type Take<'a> = dyn FnMut(usize, &[[f32; 2]]) -> Result<bool> + 'a;

/// The sound of `path` in stereo at [`RATE`]: `take` gets each stretch with its place in
/// samples; `false` from it ends the run.
pub fn stereo(path: &Path, go_on: &dyn Fn() -> bool, take: &mut Take<'_>) -> Result<()> {
    let mut next = 0;
    sound::pull(
        path,
        "audio",
        "audio-sink",
        &format!(
            "audioconvert ! audioresample ! audio/x-raw,format=F32LE,channels=2,rate={RATE},\
             layout=interleaved ! appsink name=sink"
        ),
        go_on,
        &mut |sample| {
            let buffer = sample.buffer().context("no data")?;
            let map = buffer.map_readable()?;
            let samples: Vec<[f32; 2]> = map
                .as_slice()
                .as_chunks::<8>()
                .0
                .iter()
                .map(|b| {
                    let [a, b, c, d, e, f, g, h] = *b;
                    [
                        f32::from_le_bytes([a, b, c, d]),
                        f32::from_le_bytes([e, f, g, h]),
                    ]
                })
                .collect();
            // A video's sound may begin later than its picture.
            if next == 0
                && let Some(at) = buffer.pts()
            {
                next = (at.nseconds() as f64 / 1e9 * f64::from(RATE)) as usize;
            }
            let at = next;
            next += samples.len();
            take(at, &samples)
        },
    )
}

/// What a file holds, for the tests: its size, its length and its frames' brightness.
#[cfg(test)]
pub(crate) fn brightness(path: &Path, at: f64) -> Result<f32> {
    let mut frames = Frames::open(path, at, [320, 180])?;
    let image = frames.at(at + 1.0)?.context("no frame")?;
    let sum: u64 = image
        .pixels
        .iter()
        .map(|p| u64::from(p.r()) + u64::from(p.g()))
        .sum();
    Ok(sum as f32 / image.pixels.len() as f32 / 510.0)
}
