//! Music for the photo show (feature `video`): a piece's samples for the beat model, a video's
//! movement over time, and the player that carries the show's clock.

use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{Context as _, Result, anyhow, bail};
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;
use gstreamer_video as gst_video;
use gstreamer_video::prelude::*;

use super::*;
use crate::sync::lock;

/// Longer pieces are cut here: an hour of mono samples for the model is 300 MB.
const LONGEST: Duration = Duration::from_secs(20 * 60);

/// `playbin3` for one kind of stream only: a cover picture in a music file or a video's sound
/// are not decoded.
pub(super) fn playbin(path: &Path, flags: &str) -> Result<gst::Element> {
    let uri = gst::glib::filename_to_uri(path, None).context("the file name is no URI")?;
    let playbin = gst::ElementFactory::make("playbin3")
        .property("uri", uri.as_str())
        .build()?;
    playbin.set_property_from_str("flags", flags);
    Ok(playbin)
}

/// Runs `path` through `sink` as fast as it decodes, handing each sample to `take`; `false`
/// from it, or from `go_on`, ends the run early.
pub(super) fn pull(
    path: &Path,
    flags: &str,
    property: &str,
    sink: &str,
    go_on: &dyn Fn() -> bool,
    take: &mut dyn FnMut(&gst::Sample) -> Result<bool>,
) -> Result<()> {
    engine::init()?;
    let playbin = playbin(path, flags)?;
    let bin = gst::parse::bin_from_description(sink, true)?;
    let appsink = bin
        .by_name("sink")
        .and_downcast::<gst_app::AppSink>()
        .context("no appsink")?;
    appsink.set_property("sync", false);
    appsink.set_max_buffers(8);
    playbin.set_property(property, &bin);
    let bus = playbin.bus().context("no bus")?;
    /// Down again whatever happens.
    struct Down(gst::Element);
    impl Drop for Down {
        fn drop(&mut self) {
            let _ = self.0.set_state(gst::State::Null);
        }
    }
    let down = Down(playbin);
    // An error, or the end (`None`): `is_eos` also holds for a sink not started yet.
    let news = |wait: Duration| {
        bus.timed_pop_filtered(
            gst::ClockTime::from_mseconds(wait.as_millis() as u64),
            &[gst::MessageType::Error, gst::MessageType::Eos],
        )
        .map(|message| match message.view() {
            gst::MessageView::Error(err) => Some(anyhow!("{}", err.error())),
            _ => None,
        })
    };
    if let Err(err) = down.0.set_state(gst::State::Playing) {
        return Err(news(Duration::ZERO).flatten().unwrap_or_else(|| err.into()));
    }
    let mut idle = Duration::ZERO;
    const WAIT: Duration = Duration::from_millis(20);
    loop {
        if !go_on() {
            return Ok(());
        }
        if let Some(sample) = appsink.try_pull_sample(gst::ClockTime::from_mseconds(80)) {
            idle = Duration::ZERO;
            if !take(&sample)? {
                return Ok(());
            }
            continue;
        }
        match news(WAIT) {
            Some(Some(err)) => return Err(err),
            Some(None) => return Ok(()),
            None => idle += WAIT,
        }
        if idle > Duration::from_secs(10) {
            bail!("the file stopped answering");
        }
    }
}

pub(super) fn samples(path: &Path, rate: u32, go_on: &dyn Fn() -> bool) -> Result<Vec<f32>> {
    let mut out: Vec<f32> = Vec::new();
    let longest = LONGEST.as_secs() as usize * rate as usize;
    pull(
        path,
        "audio",
        "audio-sink",
        &format!(
            "audioconvert ! audioresample ! audio/x-raw,format=F32LE,channels=1,rate={rate},\
             layout=interleaved ! appsink name=sink"
        ),
        go_on,
        &mut |sample| {
            let buffer = sample.buffer().context("no data")?;
            let map = buffer.map_readable()?;
            out.extend(
                map.as_slice()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|bytes| f32::from_le_bytes(*bytes)),
            );
            Ok(out.len() < longest)
        },
    )?;
    if out.is_empty() && go_on() {
        bail!("no sound in the file");
    }
    out.truncate(longest);
    Ok(out)
}

/// The size of the frames the movement is measured on.
const SMALL: [usize; 2] = [96, 54];

pub(super) fn movement(path: &Path, go_on: &dyn Fn() -> bool) -> Result<Vec<Movement>> {
    let mut out: Vec<Movement> = Vec::new();
    let mut before: Vec<u8> = Vec::new();
    let [w, h] = SMALL;
    pull(
        path,
        "video",
        "video-sink",
        // One pixel a cell, not a fit: only change matters, not the shape.
        &format!(
            "videoconvertscale ! video/x-raw,format=GRAY8,width={w},height={h} ! \
             appsink name=sink"
        ),
        go_on,
        &mut |sample| {
            let buffer = sample.buffer().context("no data")?;
            let at = buffer.pts().map_or(0.0, |t| t.nseconds() as f64 / 1e9);
            // Six a second are enough.
            if out.last().is_some_and(|last| at - last.at < 1.0 / 6.5) && !before.is_empty() {
                return Ok(true);
            }
            let info = gst_video::VideoInfo::from_caps(sample.caps().context("no format")?)?;
            let frame = gst_video::VideoFrameRef::from_buffer_ref_readable(buffer, &info)?;
            let stride = frame.info().stride()[0] as usize;
            let data = frame.plane_data(0)?;
            let now: Vec<u8> = (0..h)
                .flat_map(|row| data[row * stride..row * stride + w].iter().copied())
                .collect();
            out.push(measure(at, &now, &before, w));
            before = now;
            Ok(true)
        },
    )?;
    if out.is_empty() && go_on() {
        bail!("no picture in the file");
    }
    Ok(out)
}

/// How much changed since the frame before, and how sharp this one is.
fn measure(at: f64, now: &[u8], before: &[u8], w: usize) -> Movement {
    let mean = |sum: u64| sum as f32 / now.len().max(1) as f32 / 255.0;
    let change = now
        .iter()
        .zip(before)
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    let detail = now
        .chunks(w)
        .flat_map(|row| row.windows(2))
        .map(|pair| u64::from(pair[0].abs_diff(pair[1])))
        .sum();
    Movement {
        at,
        change: mean(change),
        detail: mean(detail),
    }
}

/// One piece of the playlist, rolled up or playing.
struct Deck {
    playbin: gst::Element,
    sink: gst::Element,
}

struct State {
    /// The piece playing, and the next one waiting on its first sample.
    index: usize,
    deck: Option<Deck>,
    next: Option<Deck>,
    playing: bool,
    ended: bool,
    volume: f32,
    audio: Audio,
    /// The last place read: while a piece starts or seeks it states none.
    last: f64,
    error: Option<String>,
}

/// Plays pieces one after another; the place in all of them together is the show's clock.
pub struct Music {
    files: Vec<PathBuf>,
    /// Where each piece starts, and the end of the last, in seconds.
    starts: Vec<f64>,
    state: Mutex<State>,
}

impl Music {
    /// `files` with their lengths in seconds. Starts paused, at the beginning.
    pub fn new(files: Vec<(PathBuf, f64)>, volume: f32, audio: Audio) -> Result<Self, String> {
        engine::init().map_err(|err| format!("{err:#}"))?;
        let mut starts = vec![0.0];
        for (_, seconds) in &files {
            starts.push(starts[starts.len() - 1] + seconds);
        }
        let music = Self {
            files: files.into_iter().map(|(path, _)| path).collect(),
            starts,
            state: Mutex::new(State {
                index: 0,
                deck: None,
                next: None,
                playing: false,
                ended: false,
                volume,
                audio,
                last: 0.0,
                error: None,
            }),
        };
        music.go_to(0, 0.0);
        let failed = lock(&music.state).error.take();
        failed.map_or(Ok(music), Err)
    }

    fn deck(&self, index: usize, volume: f32, audio: Audio) -> Result<Option<Deck>> {
        let Some(path) = self.files.get(index) else {
            return Ok(None);
        };
        let playbin = playbin(path, "audio+soft-volume")?;
        let sink = engine::audio_sink(audio)?;
        playbin.set_property("audio-sink", &sink);
        engine::apply_volume(&playbin, volume, false);
        playbin.set_state(gst::State::Paused)?;
        Ok(Some(Deck { playbin, sink }))
    }

    /// Puts piece `index` on, `at` seconds in, and rolls up the next.
    fn go_to(&self, index: usize, at: f64) {
        let mut state = lock(&self.state);
        let (volume, audio) = (state.volume, state.audio);
        // The next piece is ready already, unless this is a jump.
        let ready = state.next.take().filter(|_| index == state.index + 1);
        let deck = match ready {
            Some(deck) => Ok(Some(deck)),
            None => self.deck(index, volume, audio),
        };
        take_down(state.deck.take());
        // The sound output may refuse at once: the show goes on without one.
        let deck = match deck {
            Err(err) if audio != Audio::Silent => {
                log::warn!("photo show: {err:#} – trying without sound");
                state.audio = Audio::Silent;
                self.deck(index, volume, Audio::Silent)
            }
            other => other,
        };
        let audio = state.audio;
        match deck {
            Ok(Some(deck)) => {
                if at > 0.0 {
                    // A seek needs the piece rolled up.
                    let _ = deck.playbin.state(gst::ClockTime::from_seconds(3));
                    let to = gst::ClockTime::from_nseconds((at * 1e9) as u64);
                    let flags = gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE;
                    if let Err(err) = deck.playbin.seek_simple(flags, to) {
                        log::warn!("photo show: seek: {err}");
                    }
                }
                if state.playing {
                    let _ = deck.playbin.set_state(gst::State::Playing);
                }
                state.deck = Some(deck);
                state.ended = false;
            }
            Ok(None) => state.ended = true,
            Err(err) => state.error = Some(format!("{err:#}")),
        }
        state.index = index;
        state.last = self.starts.get(index).copied().unwrap_or_default() + at;
        state.next = self.deck(index + 1, volume, audio).unwrap_or_default();
    }

    /// The place in the whole playlist, in seconds; moves on to the next piece at an end. Asked
    /// once a frame.
    pub fn position(&self) -> f64 {
        enum Then {
            Stay,
            Next,
            Silent,
        }
        let mut state = lock(&self.state);
        let index = state.index;
        let start = self.starts[index.min(self.starts.len() - 1)];
        let end = self.starts[(index + 1).min(self.starts.len() - 1)];
        let mut then = Then::Stay;
        if let Some(deck) = &state.deck
            && let Some(bus) = deck.playbin.bus()
        {
            while let Some(message) = bus.pop() {
                match message.view() {
                    gst::MessageView::Eos(..) => then = Then::Next,
                    gst::MessageView::Error(err) => {
                        log::warn!("photo show: {} ({:?})", err.error(), err.debug());
                        // No sound output: the show goes on without one.
                        then = if state.audio != Audio::Silent
                            && engine::from_sound(err, &deck.sink)
                        {
                            Then::Silent
                        } else {
                            Then::Next
                        };
                        break;
                    }
                    _ => {}
                }
            }
        }
        if let Some(at) = state
            .deck
            .as_ref()
            .and_then(|deck| deck.playbin.query_position::<gst::ClockTime>())
        {
            let at = start + at.nseconds() as f64 / 1e9;
            state.last = at.clamp(start, end);
        }
        let last = state.last;
        match then {
            Then::Stay => last,
            Then::Next => {
                drop(state);
                self.go_to(index + 1, 0.0);
                end
            }
            Then::Silent => {
                state.audio = Audio::Silent;
                take_down(state.next.take());
                drop(state);
                self.go_to(index, last - start);
                last
            }
        }
    }

    pub fn play(&self, on: bool) {
        let mut state = lock(&self.state);
        if std::mem::replace(&mut state.playing, on) == on {
            return;
        }
        if let Some(deck) = &state.deck {
            let to = if on {
                gst::State::Playing
            } else {
                gst::State::Paused
            };
            let _ = deck.playbin.set_state(to);
        }
    }

    pub fn seek(&self, to: f64) {
        let to = to.clamp(0.0, self.starts[self.starts.len() - 1]);
        let index = self.starts[1..]
            .iter()
            .position(|end| to < *end)
            .unwrap_or(self.files.len().saturating_sub(1));
        self.go_to(index, to - self.starts[index]);
    }

    pub fn set_volume(&self, volume: f32) {
        let mut state = lock(&self.state);
        if (state.volume - volume).abs() < 0.002 {
            return;
        }
        state.volume = volume;
        for deck in [&state.deck, &state.next].into_iter().flatten() {
            engine::apply_volume(&deck.playbin, volume, false);
        }
    }

    /// The last piece is through.
    pub fn ended(&self) -> bool {
        lock(&self.state).ended
    }

    /// No sound output was found: the show runs without music.
    pub fn silent(&self) -> bool {
        lock(&self.state).audio == Audio::Silent
    }
}

impl Drop for Music {
    fn drop(&mut self) {
        let mut state = lock(&self.state);
        take_down(state.deck.take());
        take_down(state.next.take());
    }
}

/// In the background: it takes some 50 ms.
fn take_down(deck: Option<Deck>) {
    let Some(deck) = deck else { return };
    let playbin = deck.playbin.clone();
    let spawned = std::thread::Builder::new()
        .name("cerno-music-stop".into())
        .spawn(move || {
            let _ = playbin.set_state(gst::State::Null);
        });
    if spawned.is_err() {
        let _ = deck.playbin.set_state(gst::State::Null);
    }
}
