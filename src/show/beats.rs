//! Beats and bars of a piece of music: "Beat This!" (Foscarin, Schlüter, Widmer, ISMIR 2024;
//! code and weights MIT), its small model, embedded and run by ONNX Runtime on the CPU.
//!
//! The model reads a log-mel spectrogram (50 frames a second, 128 bands) in windows of 30 s
//! and says for each frame how likely a beat and a bar's first beat are. The spectrogram and
//! the picking of the peaks follow the authors' `preprocessing.py`, `inference.py` and
//! `postprocessor.py`; `tools/export_beat_model.py` made the model file.

use std::sync::Arc;

use anyhow::{Context as _, Result, anyhow};
use ort::session::{NoSelectedOutputs, RunOptions, Session};
use ort::value::Tensor;

static MODEL: &[u8] = include_bytes!("beat_this_small0.onnx");

/// What the samples must have: mono at this rate.
pub const SAMPLE_RATE: u32 = 22_050;
const FFT: usize = 1024;
const BINS: usize = FFT / 2 + 1;
/// Samples a frame: 50 frames a second.
const HOP: usize = 441;
pub const FRAMES_PER_SECOND: f64 = 50.0;
const BANDS: usize = 128;
/// The model's window, and what is left out of its answer at both ends.
const WINDOW: usize = 1500;
const BORDER: usize = 6;

/// The beats of a piece, in seconds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Beats {
    pub beats: Vec<f64>,
    /// The first beat of each bar; every one is also in `beats`.
    pub downbeats: Vec<f64>,
}

pub struct Tracker {
    session: Session,
    run: Arc<RunOptions<NoSelectedOutputs>>,
}

/// Breaks off a [`Tracker`]'s run from another thread, for good.
pub struct Brake(Arc<RunOptions<NoSelectedOutputs>>);

impl Brake {
    pub fn pull(&self) {
        if let Err(err) = self.0.terminate() {
            log::warn!("photo show: the beat model can't be stopped: {err}");
        }
    }
}

impl Tracker {
    pub fn load() -> Result<Self> {
        let session = crate::analysis::models::session_builder()?
            .commit_from_memory(MODEL)
            .map_err(|e| anyhow!("{e}"))
            .context("cannot load the beat model")?;
        let run = Arc::new(RunOptions::new().map_err(|e| anyhow!("{e}"))?);
        Ok(Self { session, run })
    }

    pub fn brake(&self) -> Brake {
        Brake(Arc::clone(&self.run))
    }

    /// The beats of `samples` (mono, `SAMPLE_RATE`). `stop` is asked between two windows.
    pub fn track(&mut self, samples: &[f32], stop: impl Fn() -> bool) -> Result<Option<Beats>> {
        let spect = Spectrogram::new().of(samples);
        let frames = spect.len() / BANDS;
        let mut beat = vec![-1000.0f32; frames];
        let mut down = beat.clone();
        // From the last window to the first: where two overlap the earlier one counts.
        for &start in window_starts(frames).iter().rev() {
            if stop() {
                return Ok(None);
            }
            let mut input = vec![0.0f32; WINDOW * BANDS];
            for row in 0..WINDOW {
                let frame = start + row as isize;
                if (0..frames as isize).contains(&frame) {
                    let from = frame as usize * BANDS;
                    input[row * BANDS..(row + 1) * BANDS]
                        .copy_from_slice(&spect[from..from + BANDS]);
                }
            }
            let tensor =
                Tensor::from_array(([1usize, WINDOW, BANDS], input)).map_err(|e| anyhow!("{e}"))?;
            let ran = self
                .session
                .run_with_options(ort::inputs!["spect" => tensor], &*self.run);
            let outputs = match ran {
                Ok(outputs) => outputs,
                // Broken off, not failed.
                Err(_) if stop() => return Ok(None),
                Err(err) => return Err(anyhow!("{err}")),
            };
            for (name, into) in [("beat", &mut beat), ("downbeat", &mut down)] {
                let logits = outputs[name]
                    .try_extract_tensor::<f32>()
                    .map_err(|e| anyhow!("{e}"))?
                    .1;
                for (row, &logit) in logits.iter().enumerate().take(WINDOW - BORDER).skip(BORDER) {
                    let frame = start + row as isize;
                    if (0..frames as isize).contains(&frame) {
                        into[frame as usize] = logit;
                    }
                }
            }
        }
        Ok(Some(pick(&beat, &down)))
    }
}

/// Where the windows start; the last one ends with the piece, so none is mostly empty.
fn window_starts(frames: usize) -> Vec<isize> {
    let step = WINDOW - 2 * BORDER;
    let border = BORDER as isize;
    let mut starts: Vec<isize> = (-border..frames as isize - border).step_by(step).collect();
    if frames > step
        && let Some(last) = starts.last_mut()
    {
        *last = frames as isize - (WINDOW - BORDER) as isize;
    }
    starts
}

/// The peaks above even odds within ± 70 ms; each bar's start is put on the nearest beat.
fn pick(beat: &[f32], down: &[f32]) -> Beats {
    let beats = peaks(beat);
    let mut downbeats: Vec<f64> = peaks(down)
        .into_iter()
        .filter_map(|at| {
            beats
                .iter()
                .copied()
                .min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs()))
        })
        .collect();
    downbeats.dedup();
    Beats { beats, downbeats }
}

fn peaks(logits: &[f32]) -> Vec<f64> {
    const REACH: usize = 3;
    let mut found: Vec<(f64, f64)> = Vec::new();
    for (i, &value) in logits.iter().enumerate() {
        let around = &logits[i.saturating_sub(REACH)..(i + REACH + 1).min(logits.len())];
        if value <= 0.0 || around.iter().any(|&other| other > value) {
            continue;
        }
        // Neighbours of the same height are one peak, in their middle.
        match found.last_mut() {
            Some((at, count)) if i as f64 - *at <= 1.0 => {
                *count += 1.0;
                *at += (i as f64 - *at) / *count;
            }
            _ => found.push((i as f64, 1.0)),
        }
    }
    found.iter().map(|(at, _)| at / FRAMES_PER_SECOND).collect()
}

/// The log-mel spectrogram as torchaudio's `MelSpectrogram` makes it: 1024-point FFT, Hann
/// window, magnitudes over √1024, 128 bands from 30 Hz to 11 kHz on Slaney's scale, then
/// `ln(1 + 1000 x)`.
struct Spectrogram {
    window: Vec<f32>,
    /// `BINS` × `BANDS`.
    filters: Vec<f32>,
    twiddles: Vec<[f32; 2]>,
}

impl Spectrogram {
    fn new() -> Self {
        use std::f64::consts::TAU;
        let window = (0..FFT)
            .map(|i| (0.5 - 0.5 * (TAU * i as f64 / FFT as f64).cos()) as f32)
            .collect();
        let twiddles = (0..FFT / 2)
            .map(|i| {
                let angle = -TAU * i as f64 / FFT as f64;
                [angle.cos() as f32, angle.sin() as f32]
            })
            .collect();
        let (low, high) = (to_mel(30.0), to_mel(11_000.0));
        let edges: Vec<f64> = (0..BANDS + 2)
            .map(|i| to_hz(low + (high - low) * i as f64 / (BANDS + 1) as f64))
            .collect();
        let mut filters = vec![0.0f32; BINS * BANDS];
        for bin in 0..BINS {
            let hz = f64::from(SAMPLE_RATE / 2) * bin as f64 / (BINS - 1) as f64;
            for band in 0..BANDS {
                let up = (hz - edges[band]) / (edges[band + 1] - edges[band]);
                let fall = (edges[band + 2] - hz) / (edges[band + 2] - edges[band + 1]);
                filters[bin * BANDS + band] = up.min(fall).max(0.0) as f32;
            }
        }
        Self {
            window,
            filters,
            twiddles,
        }
    }

    fn of(&self, samples: &[f32]) -> Vec<f32> {
        if samples.is_empty() {
            return Vec::new();
        }
        let frames = 1 + samples.len() / HOP;
        let mut out = vec![0.0f32; frames * BANDS];
        let mut buffer = vec![[0.0f32; 2]; FFT];
        let last = samples.len() as isize - 1;
        for (frame, bands) in out.as_chunks_mut::<BANDS>().0.iter_mut().enumerate() {
            for (i, value) in buffer.iter_mut().enumerate() {
                // Centred frames; the ends are mirrored.
                let mut at = (frame * HOP + i) as isize - (FFT / 2) as isize;
                if at < 0 {
                    at = -at;
                }
                if at > last {
                    at = 2 * last - at;
                }
                let sample = usize::try_from(at)
                    .ok()
                    .and_then(|at| samples.get(at))
                    .copied()
                    .unwrap_or(0.0);
                *value = [sample * self.window[i], 0.0];
            }
            self.fft(&mut buffer);
            for (bin, [re, im]) in buffer.iter().take(BINS).enumerate() {
                let magnitude = re.hypot(*im) / (FFT as f32).sqrt();
                let row = &self.filters[bin * BANDS..(bin + 1) * BANDS];
                for (band, weight) in bands.iter_mut().zip(row) {
                    *band += weight * magnitude;
                }
            }
            for band in bands {
                *band = (*band * 1000.0).ln_1p();
            }
        }
        out
    }

    /// In place, radix 2.
    fn fft(&self, data: &mut [[f32; 2]]) {
        let n = data.len();
        let shift = usize::BITS - n.trailing_zeros();
        for i in 0..n {
            let j = i.reverse_bits() >> shift;
            if i < j {
                data.swap(i, j);
            }
        }
        let mut half = 1;
        while half < n {
            let stride = n / (2 * half);
            for block in data.chunks_exact_mut(2 * half) {
                let (low, high) = block.split_at_mut(half);
                for (i, (a, b)) in low.iter_mut().zip(high).enumerate() {
                    let [wr, wi] = self.twiddles[i * stride];
                    let turned = [b[0] * wr - b[1] * wi, b[0] * wi + b[1] * wr];
                    *b = [a[0] - turned[0], a[1] - turned[1]];
                    *a = [a[0] + turned[0], a[1] + turned[1]];
                }
            }
            half *= 2;
        }
    }
}

/// Slaney's scale: even steps up to 1 kHz, logarithmic above.
const MEL_STEP: f64 = 200.0 / 3.0;

fn to_mel(hz: f64) -> f64 {
    if hz < 1000.0 {
        hz / MEL_STEP
    } else {
        15.0 + (hz / 1000.0).ln() / (6.4f64.ln() / 27.0)
    }
}

fn to_hz(mel: f64) -> f64 {
    if mel < 15.0 {
        mel * MEL_STEP
    } else {
        1000.0 * ((mel - 15.0) * (6.4f64.ln() / 27.0)).exp()
    }
}

/// Music made for tests: drums, bass and chords in 4/4, its first beat at 0.35 s.
#[cfg(test)]
pub(super) mod test_music {
    use std::f32::consts::TAU;

    pub const FIRST: f64 = 0.35;

    pub fn song(bpm: f64, seconds: f64) -> Vec<f32> {
        let rate = super::SAMPLE_RATE as f32;
        let mut out = vec![0.0f32; (seconds * f64::from(rate)) as usize];
        let mut seed = 0x2545_F491u32;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32 * 2.0 - 1.0
        };
        let chords = [
            [220.0f32, 277.0, 330.0],
            [196.0, 247.0, 294.0],
            [174.0, 220.0, 262.0],
            [165.0, 208.0, 247.0],
        ];
        let step = 60.0 / bpm;
        let mut beat = 0usize;
        while FIRST + beat as f64 * step < seconds - 0.5 {
            let start = ((FIRST + beat as f64 * step) * f64::from(rate)) as usize;
            let chord = chords[beat / 4 % 4];
            let bar = (step * 4.0 * f64::from(rate)) as usize;
            let mut add = |from: usize, len: usize, f: &mut dyn FnMut(f32) -> f32| {
                for i in 0..len {
                    if let Some(sample) = out.get_mut(from + i) {
                        *sample += f(i as f32 / rate);
                    }
                }
            };
            if beat.is_multiple_of(4) {
                add(start, bar, &mut |t| {
                    chord.iter().map(|f| (TAU * f * t).sin()).sum::<f32>() * 0.08 * (-t * 0.7).exp()
                        + 0.3 * (TAU * chord[0] / 4.0 * t).sin() * (-t * 1.5).exp()
                });
            }
            if beat.is_multiple_of(2) {
                add(start, 7000, &mut |t| {
                    0.6 * (TAU * (50.0 * t + 4.0 * (1.0 - (-t * 30.0).exp()))).sin()
                        * (-t * 14.0).exp()
                });
            } else {
                add(start, 7000, &mut |t| 0.2 * noise() * (-t * 22.0).exp());
            }
            beat += 1;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values of the authors' own `LogMelSpect` for the same samples (torchaudio 2.11).
    #[test]
    fn the_spectrogram_is_the_authors() {
        let samples: Vec<f32> = (0..SAMPLE_RATE as usize)
            .map(|i| {
                let t = i as f64 / f64::from(SAMPLE_RATE);
                (0.5 * (std::f64::consts::TAU * 440.0 * t).sin()
                    + 0.2 * (std::f64::consts::TAU * 5000.0 * t).sin()) as f32
            })
            .collect();
        let spect = Spectrogram::new().of(&samples);
        assert_eq!(spect.len() / BANDS, 51);
        for (frame, band, want) in REFERENCE {
            let got = spect[frame * BANDS + band];
            assert!((got - want).abs() < 0.01, "{frame}/{band}: {got} ≠ {want}");
        }
    }

    const REFERENCE: [(usize, usize, f32); 28] = [
        (0, 0, 5.7122),
        (0, 3, 5.8257),
        (0, 14, 7.8694),
        (0, 15, 7.5667),
        (0, 40, 3.9836),
        (0, 97, 7.1252),
        (0, 127, 4.4414),
        (1, 0, 2.693),
        (1, 3, 2.7961),
        (1, 14, 7.5035),
        (1, 15, 8.2814),
        (1, 40, 1.248),
        (1, 97, 4.842),
        (1, 127, 1.5927),
        (25, 0, 0.1267),
        (25, 3, 0.3671),
        (25, 14, 7.5001),
        (25, 15, 8.2822),
        (25, 40, 0.0611),
        (25, 97, 4.5663),
        (25, 127, 0.0003),
        (50, 0, 5.6804),
        (50, 3, 5.7957),
        (50, 14, 7.9425),
        (50, 15, 7.615),
        (50, 40, 4.1185),
        (50, 97, 5.457),
        (50, 127, 3.1827),
    ];

    #[test]
    fn beats_and_bars_of_a_known_tempo_are_found() {
        let mut tracker = Tracker::load().unwrap();
        // Longer than one window, so two answers are joined.
        for (bpm, seconds) in [(120.0, 40.0), (96.0, 25.0)] {
            let samples = test_music::song(bpm, seconds);
            let found = tracker.track(&samples, || false).unwrap().unwrap();
            let hits = |list: &[f64], step: f64| {
                let want: Vec<f64> = (0..)
                    .map(|i| test_music::FIRST + f64::from(i) * step)
                    .take_while(|at| *at < seconds - 1.0)
                    .collect();
                let hit = want
                    .iter()
                    .filter(|at| list.iter().any(|b| (b - **at).abs() < 0.07))
                    .count();
                hit as f64 / want.len() as f64
            };
            let (beats, bars) = (
                hits(&found.beats, 60.0 / bpm),
                hits(&found.downbeats, 240.0 / bpm),
            );
            assert!(
                beats > 0.95 && bars > 0.9,
                "{bpm}: {beats} {bars} {found:?}"
            );
        }
        assert!(tracker.track(&[0.0; 9000], || true).unwrap().is_none());
        // Broken off within a window: no beats, and no error either.
        let mut braked = Tracker::load().unwrap();
        braked.brake().pull();
        let asked = std::cell::Cell::new(0);
        let later = || asked.replace(asked.get() + 1) > 0;
        assert!(braked.track(&[0.0; 9000], later).unwrap().is_none());
        assert_eq!(
            tracker.track(&[], || false).unwrap(),
            Some(Beats::default())
        );
    }

    #[test]
    fn windows_cover_the_whole_piece() {
        for frames in [1, 700, 1488, 1489, 1500, 3501, 9000] {
            let starts = window_starts(frames);
            let mut covered = vec![false; frames];
            for start in &starts {
                for row in BORDER..WINDOW - BORDER {
                    if let Ok(frame) = usize::try_from(start + row as isize)
                        && frame < frames
                    {
                        covered[frame] = true;
                    }
                }
            }
            assert!(covered.iter().all(|c| *c), "{frames}: {starts:?}");
        }
    }
}
