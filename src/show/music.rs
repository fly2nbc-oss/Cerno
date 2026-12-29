//! What the show knows about a piece of music: its bars, how loud each is, where its sections
//! begin. Made once per piece, on a thread, from the beats the model found.

use std::path::{Path, PathBuf};

use super::beats::{Beats, SAMPLE_RATE};

/// The file types the player opens (`packaging/windows/build.ps1` ships their plugins).
const EXTENSIONS: [&str; 10] = [
    "mp3", "m4a", "aac", "flac", "wav", "ogg", "oga", "opus", "wma", "mka",
];

pub fn is_music(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            EXTENSIONS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

/// The music files directly in `dir`, by name.
pub fn list(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.path())
        .filter(|path| is_music(path))
        .collect();
    found.sort_by(|a, b| crate::library::natural_cmp(&a.to_string_lossy(), &b.to_string_lossy()));
    Ok(found)
}

/// One bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    /// Seconds from the start of the piece.
    pub start: f64,
    /// The beat in its middle, where a fast cut may fall.
    pub middle: f64,
    /// 0..=1 within the piece.
    pub loud: f32,
    /// A new part of the piece begins here: longer transitions, changes of scene.
    pub section: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Piece {
    pub seconds: f64,
    /// Beats a minute; `None`: no beat was found, the cuts follow the quiet moments.
    pub bpm: Option<f64>,
    pub bars: Vec<Bar>,
}

/// Without a beat a "bar" is about this long.
const FREE_BAR: f64 = 2.4;
/// Loudness is measured this often.
const STEPS_PER_SECOND: usize = 10;

impl Piece {
    pub fn of(samples: &[f32], beats: &Beats) -> Self {
        let seconds = samples.len() as f64 / f64::from(SAMPLE_RATE);
        let loud = loudness(samples);
        let bpm = steady(&beats.beats, seconds);
        let starts = match bpm {
            Some(_) => bar_starts(beats, seconds),
            None => quiet_places(&loud, seconds),
        };
        let mut bars: Vec<Bar> = starts
            .iter()
            .enumerate()
            .map(|(i, &start)| {
                let end = starts.get(i + 1).copied().unwrap_or(seconds);
                let half = (start + end) / 2.0;
                let middle = bpm
                    .and_then(|_| nearest(&beats.beats, half))
                    .filter(|at| (at - half).abs() < (end - start) / 4.0)
                    .unwrap_or(half);
                Bar {
                    start,
                    middle,
                    loud: mean(&loud, start, end),
                    section: false,
                }
            })
            .collect();
        let quietest = bars.iter().map(|b| b.loud).fold(f32::INFINITY, f32::min);
        let loudest = bars.iter().map(|b| b.loud).fold(0.0, f32::max);
        for bar in &mut bars {
            // An even piece is neither loud nor quiet.
            bar.loud = if loudest - quietest < 0.15 * loudest {
                0.5
            } else {
                (bar.loud - quietest) / (loudest - quietest)
            };
        }
        mark_sections(&mut bars);
        Self { seconds, bpm, bars }
    }
}

impl Piece {
    /// No music: even bars, enough of them for `shots` pictures.
    pub fn even(shots: usize) -> Self {
        const BAR: f64 = 2.0;
        let count = shots.max(1) * 4;
        Self {
            seconds: count as f64 * BAR,
            bpm: None,
            bars: (0..count)
                .map(|i| Bar {
                    start: i as f64 * BAR,
                    middle: (i as f64 + 0.5) * BAR,
                    loud: 0.5,
                    section: i == 0,
                })
                .collect(),
        }
    }
}

/// The beats a minute, when the beats found are regular and fill the piece.
fn steady(beats: &[f64], seconds: f64) -> Option<f64> {
    let mut gaps: Vec<f64> = beats.windows(2).map(|w| w[1] - w[0]).collect();
    if gaps.len() < 8 {
        return None;
    }
    gaps.sort_by(f64::total_cmp);
    let gap = gaps[gaps.len() / 2];
    let regular = gaps
        .iter()
        .filter(|g| (**g - gap).abs() < gap * 0.15)
        .count();
    let filled = beats.len() as f64 * gap / seconds.max(1.0);
    (gap > 0.0 && regular * 10 >= gaps.len() * 6 && filled > 0.4).then_some(60.0 / gap)
}

/// The bars' starts from the first beats the model found: gaps where it missed some are
/// divided evenly, one too many is dropped, and the grid goes on to both ends of the piece.
fn bar_starts(beats: &Beats, seconds: f64) -> Vec<f64> {
    let mut gaps: Vec<f64> = beats.downbeats.windows(2).map(|w| w[1] - w[0]).collect();
    gaps.sort_by(f64::total_cmp);
    let beat = beats
        .beats
        .get(1)
        .zip(beats.beats.first())
        .map_or(0.5, |(b, a)| b - a);
    let bar = gaps
        .get(gaps.len() / 2)
        .copied()
        .unwrap_or(4.0 * beat)
        .max(0.8);
    let mut starts: Vec<f64> = Vec::new();
    for &at in &beats.downbeats {
        let Some(&last) = starts.last() else {
            starts.push(at);
            continue;
        };
        let count = ((at - last) / bar).round();
        if count < 1.0 {
            continue;
        }
        for i in 1..=count as usize {
            let even = last + (at - last) * i as f64 / count;
            // On a beat, when there is one.
            let on_beat = nearest(&beats.beats, even).filter(|b| (b - even).abs() < bar / 8.0);
            starts.push(on_beat.unwrap_or(even));
        }
    }
    if starts.is_empty() {
        starts.push(beats.beats.first().copied().unwrap_or(0.0));
    }
    while starts[0] > bar * 0.75 {
        starts.insert(0, starts[0] - bar);
    }
    // What is left before the first bar belongs to it.
    starts[0] = 0.0;
    while seconds - starts[starts.len() - 1] > bar * 1.5 {
        starts.push(starts[starts.len() - 1] + bar);
    }
    starts
}

/// Without a beat: a cut about every `FREE_BAR`, where it is quietest nearby.
fn quiet_places(loud: &[f32], seconds: f64) -> Vec<f64> {
    let mut starts = vec![0.0];
    loop {
        let from = starts[starts.len() - 1] + FREE_BAR;
        if from + FREE_BAR / 2.0 >= seconds {
            return starts;
        }
        let place = |at: f64| (at.max(0.0) * STEPS_PER_SECOND as f64) as usize;
        let window = place(from - 0.6)..=place(from + 0.6);
        let quietest = window
            .filter_map(|i| Some((i, *loud.get(i)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        starts.push(quietest.map_or(from, |(i, _)| i as f64 / STEPS_PER_SECOND as f64));
    }
}

fn nearest(beats: &[f64], to: f64) -> Option<f64> {
    beats
        .iter()
        .copied()
        .min_by(|a, b| (a - to).abs().total_cmp(&(b - to).abs()))
}

fn loudness(samples: &[f32]) -> Vec<f32> {
    samples
        .chunks(SAMPLE_RATE as usize / STEPS_PER_SECOND)
        .map(|part| (part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32).sqrt())
        .collect()
}

fn mean(loud: &[f32], from: f64, to: f64) -> f32 {
    let place = |at: f64| ((at * STEPS_PER_SECOND as f64) as usize).min(loud.len());
    let part = &loud[place(from)..place(to).max(place(from))];
    if part.is_empty() {
        0.0
    } else {
        part.iter().sum::<f32>() / part.len() as f32
    }
}

/// A new part starts where the four bars after it are clearly louder or quieter than the four
/// before, at least eight bars after the last one.
fn mark_sections(bars: &mut [Bar]) {
    const AROUND: usize = 4;
    const APART: usize = 8;
    let level = |part: &[Bar]| part.iter().map(|b| b.loud).sum::<f32>() / part.len() as f32;
    let jumps: Vec<f32> = (0..bars.len())
        .map(|i| {
            if i < AROUND || i + AROUND > bars.len() {
                return 0.0;
            }
            (level(&bars[i..i + AROUND]) - level(&bars[i - AROUND..i])).abs()
        })
        .collect();
    let mut last = 0;
    for i in 0..bars.len() {
        let near = &jumps[i.saturating_sub(AROUND)..(i + AROUND + 1).min(jumps.len())];
        if jumps[i] > 0.25 && near.iter().all(|j| *j <= jumps[i]) && i >= last + APART.min(i) {
            bars[i].section = true;
            last = i;
        }
    }
    if let Some(first) = bars.first_mut() {
        first.section = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(bpm: f64, seconds: f64) -> Beats {
        let step = 60.0 / bpm;
        let beats: Vec<f64> = (0..)
            .map(|i| 0.4 + f64::from(i) * step)
            .take_while(|at| *at < seconds)
            .collect();
        let downbeats = beats.iter().copied().step_by(4).collect();
        Beats { beats, downbeats }
    }

    fn noise(seconds: f64, loud: impl Fn(f64) -> f32) -> Vec<f32> {
        (0..(seconds * f64::from(SAMPLE_RATE)) as usize)
            .map(|i| {
                let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                sign * loud(i as f64 / f64::from(SAMPLE_RATE))
            })
            .collect()
    }

    #[test]
    fn missing_and_surplus_bars_are_mended() {
        let mut beats = grid(120.0, 60.0);
        beats.downbeats.remove(5);
        beats.downbeats.remove(5);
        beats.downbeats.insert(9, beats.downbeats[8] + 0.5);
        let piece = Piece::of(&noise(60.0, |_| 0.3), &beats);
        assert_eq!(piece.bpm.map(f64::round), Some(120.0));
        for pair in piece.bars.windows(2).skip(1) {
            let length = pair[1].start - pair[0].start;
            assert!((length - 2.0).abs() < 0.3, "{length}");
        }
        assert_eq!(piece.bars[0].start, 0.0);
        assert!(piece.bars.iter().all(|b| b.loud == 0.5), "an even piece");
        assert!(piece.bars.iter().all(|b| b.middle > b.start));
    }

    #[test]
    fn a_louder_part_is_a_section() {
        let samples = noise(80.0, |at| if at < 40.4 { 0.1 } else { 0.5 });
        let piece = Piece::of(&samples, &grid(120.0, 80.0));
        let sections: Vec<f64> = piece
            .bars
            .iter()
            .filter(|b| b.section)
            .map(|b| b.start)
            .collect();
        assert_eq!(sections.len(), 2, "{sections:?}");
        assert!((sections[1] - 40.4).abs() < 0.01);
        assert!(piece.bars[3].loud < 0.1 && piece.bars[30].loud > 0.9);
    }

    #[test]
    fn without_a_beat_the_cuts_are_at_quiet_moments() {
        // Quiet for 0.2 s every three seconds.
        let samples = noise(30.0, |at| if at % 3.0 < 0.2 { 0.0 } else { 0.4 });
        let piece = Piece::of(&samples, &Beats::default());
        assert_eq!(piece.bpm, None);
        assert!(piece.bars.len() > 8);
        assert!(
            piece.bars[1..].iter().any(|b| b.start % 3.0 < 0.2),
            "{:?}",
            piece.bars
        );
        // Nothing at all is a piece without bars to speak of, not a crash.
        assert!(Piece::of(&[], &Beats::default()).bars.len() <= 1);
    }

    #[test]
    fn music_files_are_told_by_their_extension() {
        assert!(is_music(Path::new("a/Song.MP3")));
        assert!(!is_music(Path::new("a/IMG_1.jpg")));
        assert!(!is_music(Path::new("mp3")));
    }
}
