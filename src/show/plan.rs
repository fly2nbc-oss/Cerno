//! Which photo or video shows when: the show's shots laid on the bars of its music. Pure.
//!
//! The ticked music sets the length. Every shot gets a number of half bars within what its
//! style and the tempo allow, fewer where the music is loud. When all of them fit, the pace
//! is stretched until they fill the music; when they don't, a choice made by the filter loses
//! its weakest photos, while a choice made by hand comes whole: faster first, and with the
//! music starting over when even that is not enough.

use super::Style;
use super::music::Piece;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tempo {
    Calm,
    #[default]
    Music,
    Lively,
}

impl Tempo {
    pub const ALL: [Tempo; 3] = [Tempo::Calm, Tempo::Music, Tempo::Lively];
}

/// Why a photo is not in the show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOut {
    Rejected,
    Blurry,
    Incomplete,
    Duplicate,
    /// Another photo of its series is better.
    Series,
    /// The music is too short for all.
    NoRoom,
    /// Taken out by hand.
    ByHand,
}

/// A photo or video that could be in the show, in the order of the show.
#[derive(Debug, Clone, Default)]
pub struct Shot {
    /// A video's length in seconds.
    pub video: Option<f64>,
    pub portrait: bool,
    /// How good it is, 0..=1 (Top N's value).
    pub value: f32,
    /// Photos of one scene; each keeps at least one.
    pub scene: u32,
    pub series: Option<u32>,
    /// A flaw that takes it out of a choice made by the filter.
    pub flaw: Option<LeftOut>,
    /// Put in (`true`) or taken out by hand.
    pub by_hand: Option<bool>,
}

/// One picture of the show: a photo, a video or a few photos together.
#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    pub start: f64,
    pub end: f64,
    /// Indices into the shots.
    pub shots: Vec<usize>,
    /// A new part of the music starts with it: a long transition.
    pub section: bool,
    /// The first beat inside it, where a group's next photo comes in.
    pub beat: f64,
    /// How loud the music is: a lively or a calm piece of a video.
    pub loud: f32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    pub slots: Vec<Slot>,
    /// The show's length.
    pub seconds: f64,
    /// The music is longer: it fades out from here to the end.
    pub fade: Option<f64>,
    pub left_out: Vec<(usize, LeftOut)>,
    /// How often the ticked music plays: more than once only for a choice made by hand.
    pub rounds: usize,
    /// How much longer the music would have to be for all photos.
    pub missing: f64,
}

impl Plan {
    /// The slot showing at `at`.
    pub fn at(&self, at: f64) -> Option<usize> {
        let next = self.slots.partition_point(|slot| slot.start <= at);
        next.checked_sub(1)
    }

    pub fn photos(&self) -> usize {
        self.slots.iter().map(|slot| slot.shots.len()).sum()
    }

    /// How loud the music and the video shown are at `at`, 0..=1 each. The music steps back by
    /// 12 dB while a video with sound shows (`speaks`), softly over a beat, and fades out
    /// at the end.
    pub fn sound(&self, at: f64, speaks: impl Fn(usize) -> bool) -> (f32, f32) {
        const DIP: f32 = 0.25;
        const RAMP: f64 = 0.5;
        const OUT: f64 = 2.0;
        let voice = self
            .at(at)
            .map(|now| &self.slots[now])
            .filter(|slot| slot.shots.iter().any(|shot| speaks(*shot)))
            .map_or(0.0, |slot| {
                let edge = (at - slot.start).min(slot.end - at) / RAMP;
                edge.clamp(0.0, 1.0) as f32
            });
        let from = self.fade.unwrap_or(self.seconds - OUT);
        let left = ((self.seconds - at) / (self.seconds - from).max(0.1)).clamp(0.0, 1.0) as f32;
        ((1.0 - (1.0 - DIP) * voice) * left, voice * left)
    }
}

/// A place a cut may fall on.
#[derive(Debug, Clone, Copy)]
struct Cut {
    at: f64,
    loud: f32,
    section: bool,
    /// A bar's start (else its middle).
    bar: bool,
}

/// The cuts of all pieces one after another, `rounds` times, and the whole length.
fn cuts(pieces: &[&Piece], rounds: usize) -> (Vec<Cut>, f64) {
    let mut cuts = Vec::new();
    let mut offset = 0.0;
    for piece in (0..rounds).flat_map(|_| pieces) {
        for bar in &piece.bars {
            cuts.push(Cut {
                at: offset + bar.start,
                loud: bar.loud,
                section: bar.section,
                bar: true,
            });
            cuts.push(Cut {
                at: offset + bar.middle,
                loud: bar.loud,
                section: false,
                bar: false,
            });
        }
        offset += piece.seconds;
    }
    (cuts, offset)
}

/// How many half bars a shot may take.
#[derive(Debug, Clone, Copy)]
struct Pace {
    least: usize,
    most: usize,
}

fn pace(style: Style, tempo: Tempo) -> Pace {
    let (least, most) = match style {
        Style::Still | Style::Fade => (4, 8),
        Style::Clear | Style::Glide | Style::Push | Style::Album => (2, 4),
        Style::Layers => (4, 6),
        Style::Pulse => (1, 2),
    };
    match tempo {
        Tempo::Calm => Pace {
            least: most,
            most: most * 2,
        },
        Tempo::Music => Pace { least, most },
        Tempo::Lively => Pace {
            least: (least / 2).max(1),
            most: least,
        },
    }
}

/// The shots that show together.
fn group(style: Style, shots: &[Shot], kept: &[usize]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for &index in kept {
        let shot = &shots[index];
        let joins = out.last().is_some_and(|group| {
            let first = &shots[group[0]];
            let photos = first.video.is_none() && shot.video.is_none();
            match style {
                // Two portraits side by side.
                Style::Clear | Style::Push => {
                    photos && group.len() < 2 && first.portrait && shot.portrait
                }
                Style::Layers => photos && group.len() < 3,
                Style::Still | Style::Fade | Style::Glide | Style::Album | Style::Pulse => false,
            }
        });
        if joins && let Some(group) = out.last_mut() {
            group.push(index);
        } else {
            out.push(vec![index]);
        }
    }
    out
}

/// Lays the groups on the cuts: `quiet` decides which music counts as quiet, there a shot
/// takes the most half bars. Returns where each group starts and the end, as cut indices;
/// the end may lie past the last cut.
fn lay(
    groups: &[Vec<usize>],
    shots: &[Shot],
    cuts: &[Cut],
    pace: Pace,
    quiet: f32,
) -> (Vec<usize>, usize) {
    let mut at = 0;
    let mut starts = Vec::with_capacity(groups.len());
    let last = cuts.len().saturating_sub(1);
    for group in groups {
        starts.push(at);
        let here = cuts[at.min(last)];
        let mut length = if here.loud < quiet {
            pace.most
        } else {
            pace.least
        };
        if let Some(seconds) = shots[group[0]].video {
            // Two or four bars, never longer than the video (but at least half a bar).
            length = if here.loud < quiet { 8 } else { 4 }.max(pace.least);
            while length > 1 && cuts.get(at + length).map_or(0.0, |c| c.at) - here.at > seconds {
                length -= 1;
            }
        }
        // A pace of whole bars keeps to them; a video never gets longer for it.
        if pace.least >= 2 && length >= 2 && !cuts[(at + length).min(last)].bar {
            length = if shots[group[0]].video.is_some() {
                length - 1
            } else {
                length + 1
            };
        }
        at += length;
    }
    (starts, at)
}

pub struct Wish {
    pub style: Style,
    pub tempo: Tempo,
    /// The photos were chosen by hand (selection, pins): all of them come.
    pub whole: bool,
}

pub fn plan(shots: &[Shot], pieces: &[&Piece], wish: &Wish) -> Plan {
    let mut left_out: Vec<(usize, LeftOut)> = Vec::new();
    let mut kept: Vec<usize> = Vec::new();
    for (index, shot) in shots.iter().enumerate() {
        match (shot.by_hand, shot.flaw) {
            (Some(false), _) => left_out.push((index, LeftOut::ByHand)),
            (None, Some(flaw)) if !wish.whole => left_out.push((index, flaw)),
            _ => kept.push(index),
        }
    }
    let (once, length) = cuts(pieces, 1);
    if kept.is_empty() || once.is_empty() || length <= 0.0 {
        return Plan {
            left_out,
            ..Plan::default()
        };
    }
    let normal = pace(wish.style, wish.tempo);
    let fits = |kept: &[usize], cuts: &[Cut], pace: Pace, quiet: f32| {
        let groups = group(wish.style, shots, kept);
        lay(&groups, shots, cuts, pace, quiet).1 <= cuts.len()
    };
    let (mut cuts_now, mut seconds) = (once, length);
    let mut rounds = 1;
    let mut pace_now = normal;
    let mut missing = 0.0;
    if !fits(&kept, &cuts_now, normal, 0.0) {
        // At a natural pace, as the hint for one more piece says it.
        let need = {
            let groups = group(wish.style, shots, &kept);
            lay(&groups, shots, &cuts_now, normal, NATURAL).1
        };
        missing = length * (need as f64 / cuts_now.len() as f64 - 1.0).max(0.0);
        if !wish.whole {
            let order = weakest_first(shots, &kept);
            let without = |count: usize| -> Vec<usize> {
                let out: std::collections::HashSet<usize> =
                    order.iter().take(count).map(|(index, _)| *index).collect();
                kept.iter().copied().filter(|i| !out.contains(i)).collect()
            };
            // The fewest left out so the rest fits at a natural pace.
            let (mut low, mut high) = (0, order.len());
            while low < high {
                let middle = (low + high) / 2;
                if fits(&without(middle), &cuts_now, normal, NATURAL) {
                    high = middle;
                } else {
                    low = middle + 1;
                }
            }
            left_out.extend(order.iter().take(low).copied());
            kept = without(low);
        }
        // What was chosen by hand comes whole: faster first, then with the music again.
        if !fits(&kept, &cuts_now, normal, 0.0) {
            pace_now.least = 1;
            while !fits(&kept, &cuts_now, pace_now, 0.0) && rounds < 50 {
                rounds += 1;
                (cuts_now, seconds) = cuts(pieces, rounds);
            }
        }
    }
    left_out.sort_by_key(|(index, _)| *index);
    let groups = group(wish.style, shots, &kept);
    // The calmest pace that still fits.
    let (mut low, mut high) = (0.0f32, 1.01f32);
    if lay(&groups, shots, &cuts_now, pace_now, high).1 > cuts_now.len() {
        for _ in 0..12 {
            let middle = (low + high) / 2.0;
            if lay(&groups, shots, &cuts_now, pace_now, middle).1 <= cuts_now.len() {
                low = middle;
            } else {
                high = middle;
            }
        }
    } else {
        low = high;
    }
    let (starts, end) = lay(&groups, shots, &cuts_now, pace_now, low);
    let mut slots: Vec<Slot> = Vec::with_capacity(groups.len());
    // A little music left over is the last picture's; more of it fades out instead.
    let spare = cuts_now.len().saturating_sub(end);
    let fades = spare > pace_now.most.max(4);
    let stop = if fades { cuts_now[end].at } else { seconds };
    for (i, shots) in groups.into_iter().enumerate() {
        let from = starts[i].min(cuts_now.len() - 1);
        let cut = cuts_now[from];
        let next = starts
            .get(i + 1)
            .and_then(|next| cuts_now.get(*next))
            .map_or(stop, |cut| cut.at);
        slots.push(Slot {
            start: cut.at,
            end: next,
            section: (from..=from + 1)
                .filter_map(|at| cuts_now.get(at))
                .any(|c| c.section),
            beat: cuts_now.get(from + 1).map_or(next, |cut| cut.at).min(next),
            loud: cut.loud,
            shots,
        });
    }
    // The last picture never starts with the end.
    slots.retain(|slot| slot.end > slot.start);
    Plan {
        slots,
        seconds: stop,
        fade: fades.then(|| cuts_now[end.saturating_sub(4)].at),
        left_out,
        rounds,
        missing,
    }
}

/// Music at least this loud (within its piece) is loud, when nothing has to be stretched.
const NATURAL: f32 = 0.5;

/// Videos keep at least this share of the pictures (or their own, when there are more of them).
const VIDEOS: f64 = 0.25;

/// The photos in the order they leave the show: a series' weaker ones first, then by value, a
/// scene's last photo only when nothing else is left, what was put in by hand never. Videos
/// have no value to compare: they leave in step with the photos, evenly over the whole time.
fn weakest_first(shots: &[Shot], kept: &[usize]) -> Vec<(usize, LeftOut)> {
    use std::collections::HashMap;
    let better = |a: usize, b: usize| {
        shots[a]
            .value
            .total_cmp(&shots[b].value)
            .then(b.cmp(&a))
            .is_gt()
    };
    let mut of_series: HashMap<u32, usize> = HashMap::new();
    let mut of_scene: HashMap<u32, usize> = HashMap::new();
    for &index in kept {
        let keep = |best: &mut HashMap<u32, usize>, key: u32| {
            let held = best.entry(key).or_insert(index);
            if better(index, *held) {
                *held = index;
            }
        };
        if let Some(series) = shots[index].series {
            keep(&mut of_series, series);
        }
        keep(&mut of_scene, shots[index].scene);
    }
    let mut order: Vec<(u8, usize, LeftOut)> = kept
        .iter()
        .filter(|index| shots[**index].by_hand != Some(true) && shots[**index].video.is_none())
        .map(|&index| {
            let shot = &shots[index];
            let last_of_scene = of_scene.get(&shot.scene) == Some(&index);
            let of_better_series = shot
                .series
                .is_some_and(|series| of_series.get(&series) != Some(&index));
            if last_of_scene {
                (2, index, LeftOut::NoRoom)
            } else if of_better_series {
                (0, index, LeftOut::Series)
            } else {
                (1, index, LeftOut::NoRoom)
            }
        })
        .collect();
    order.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(shots[a.1].value.total_cmp(&shots[b.1].value))
            // Equal ones (not analysed yet) leave evenly over the whole time.
            .then(b.1.reverse_bits().cmp(&a.1.reverse_bits()))
    });
    let mut videos: Vec<usize> = kept.to_vec();
    videos.retain(|index| shots[*index].video.is_some());
    let mut in_show = videos.len();
    let mut pictures = kept.len();
    let share = (in_show as f64 / pictures.max(1) as f64).max(VIDEOS);
    videos.retain(|index| shots[*index].by_hand != Some(true));
    // Halves, quarters, eighths …: whichever have left, the others lie evenly.
    let bits = usize::BITS - videos.len().leading_zeros();
    let mut spread: Vec<(usize, usize)> = videos
        .into_iter()
        .enumerate()
        .map(|(i, index)| (i.reverse_bits() >> (usize::BITS - bits.max(1)), index))
        .collect();
    spread.sort_unstable();
    let mut photos = order.into_iter().map(|(_, index, why)| (index, why));
    let mut out = Vec::with_capacity(kept.len());
    loop {
        let too_many = in_show as f64 > share * pictures as f64;
        let photo = if too_many { None } else { photos.next() };
        let next = photo.or_else(|| {
            let (_, index) = spread.pop()?;
            in_show -= 1;
            Some((index, LeftOut::NoRoom))
        });
        let Some(next) = next.or_else(|| photos.next()) else {
            return out;
        };
        pictures -= 1;
        out.push(next);
    }
}

#[cfg(test)]
mod tests {
    use super::super::music::Bar;
    use super::*;

    #[test]
    fn the_music_steps_back_for_a_video_and_fades_out() {
        let slot = |start: f64, shot| Slot {
            start,
            end: start + 4.0,
            shots: vec![shot],
            section: false,
            beat: start + 1.0,
            loud: 0.5,
        };
        let plan = Plan {
            slots: vec![slot(0.0, 0), slot(4.0, 1), slot(8.0, 2)],
            seconds: 12.0,
            ..Plan::default()
        };
        let video = |shot| shot == 1;
        assert_eq!(plan.sound(2.0, video), (1.0, 0.0));
        assert_eq!(plan.sound(6.0, video), (0.25, 1.0));
        assert_eq!(plan.sound(6.0, |_| false), (1.0, 0.0));
        assert_eq!(plan.sound(4.25, video).1, 0.5);
        assert_eq!(plan.sound(11.0, video), (0.5, 0.0));
        assert_eq!(plan.sound(12.0, video), (0.0, 0.0));
    }

    /// `bars` bars of two seconds, the second half loud.
    fn piece(bars: usize) -> Piece {
        Piece {
            seconds: bars as f64 * 2.0,
            bpm: Some(120.0),
            bars: (0..bars)
                .map(|i| Bar {
                    start: i as f64 * 2.0,
                    middle: i as f64 * 2.0 + 1.0,
                    loud: if i < bars / 2 { 0.1 } else { 0.9 },
                    section: i == 0 || i == bars / 2,
                })
                .collect(),
        }
    }

    fn shots(count: usize) -> Vec<Shot> {
        (0..count)
            .map(|i| Shot {
                value: (i * 37 % 100) as f32 / 100.0,
                scene: i as u32 / 6,
                ..Shot::default()
            })
            .collect()
    }

    fn wish(style: Style, whole: bool) -> Wish {
        Wish {
            style,
            tempo: Tempo::Music,
            whole,
        }
    }

    /// Slots without a gap, each on a cut, from the start to the end.
    fn check(plan: &Plan) {
        assert_eq!(plan.slots[0].start, 0.0);
        for pair in plan.slots.windows(2) {
            assert_eq!(pair[0].end, pair[1].start);
        }
        for slot in &plan.slots {
            assert!(slot.end > slot.start && slot.start % 1.0 == 0.0, "{slot:?}");
            assert!(slot.beat <= slot.end);
        }
        assert_eq!(plan.slots.last().unwrap().end, plan.seconds);
    }

    #[test]
    fn all_photos_fit_and_fill_the_music() {
        for style in Style::ALL {
            let music = piece(60);
            let shots = shots(40);
            let plan = plan(&shots, &[&music], &wish(style, false));
            check(&plan);
            if !matches!(style, Style::Still | Style::Fade) {
                assert!(plan.left_out.is_empty(), "{style:?}");
                assert_eq!(plan.photos(), 40, "{style:?}");
            }
        }
    }

    #[test]
    fn loud_music_cuts_faster() {
        let music = piece(60);
        let shots = shots(40);
        let plan = plan(&shots, &[&music], &wish(Style::Clear, false));
        let count = |loud: bool| plan.slots.iter().filter(|s| (s.loud > 0.5) == loud).count();
        assert!(count(true) > count(false), "{:?}", plan.slots);
        assert!(plan.slots.iter().any(|s| s.section && s.start == 60.0));
    }

    #[test]
    fn too_many_shown_photos_lose_the_weakest() {
        let music = piece(20);
        let mut shots = shots(60);
        shots[3].flaw = Some(LeftOut::Rejected);
        shots[4].flaw = Some(LeftOut::Blurry);
        shots[4].by_hand = Some(true);
        shots[10].by_hand = Some(false);
        for shot in &mut shots[20..24] {
            shot.series = Some(1);
        }
        let plan = plan(&shots, &[&music], &wish(Style::Clear, false));
        check(&plan);
        let why = |i: usize| plan.left_out.iter().find(|(at, _)| *at == i).map(|p| p.1);
        assert_eq!(why(3), Some(LeftOut::Rejected));
        assert_eq!(why(4), None, "put in by hand");
        assert_eq!(why(10), Some(LeftOut::ByHand));
        assert_eq!(
            (20..24)
                .filter(|i| why(*i) == Some(LeftOut::Series))
                .count(),
            3
        );
        assert_eq!(plan.photos() + plan.left_out.len(), 60);
        assert!(plan.missing > 10.0);
        // Every scene keeps one.
        for scene in 0..10 {
            assert!(
                (0..60).any(|i| shots[i].scene == scene && why(i).is_none()),
                "{scene}"
            );
        }
    }

    #[test]
    fn a_choice_by_hand_comes_whole() {
        let mut shots = shots(60);
        shots[3].flaw = Some(LeftOut::Blurry);
        for (bars, rounds) in [(40, 1), (10, 3)] {
            let music = piece(bars);
            let plan = plan(&shots, &[&music], &wish(Style::Clear, true));
            check(&plan);
            assert_eq!((plan.photos(), plan.left_out.len()), (60, 0));
            assert_eq!(plan.rounds, rounds, "{bars}");
        }
    }

    #[test]
    fn a_few_photos_end_the_music_early() {
        let plan = plan(&shots(5), &[&piece(100)], &wish(Style::Clear, false));
        check(&plan);
        assert_eq!(plan.photos(), 5);
        assert!(plan.seconds < 30.0, "{}", plan.seconds);
        assert!(plan.fade.is_some_and(|from| from < plan.seconds));
    }

    /// A short piece for many photos and some videos: videos have no value, but keep their
    /// share, from the first to the last.
    #[test]
    fn videos_keep_their_share() {
        let mut shots: Vec<Shot> = (0..400)
            .map(|i| Shot {
                value: 0.9,
                scene: i,
                ..Shot::default()
            })
            .collect();
        for shot in shots.iter_mut().step_by(10) {
            shot.video = Some(8.0);
            shot.value = 0.1;
        }
        let piece = Piece::even(60);
        let wish = Wish {
            style: Style::Clear,
            tempo: Tempo::Music,
            whole: false,
        };
        let plan = plan(&shots, &[&piece], &wish);
        let videos: Vec<usize> = plan
            .slots
            .iter()
            .map(|slot| slot.shots[0])
            .filter(|shot| shots[*shot].video.is_some())
            .collect();
        let all = plan.photos();
        assert!(
            videos.len() * 5 >= all && videos.len() * 3 <= all,
            "{videos:?} of {all}"
        );
        assert!(
            videos[0] < 100 && videos[videos.len() - 1] > 300,
            "{videos:?}"
        );
    }

    /// Chosen by hand it all comes, however short the music is.
    #[test]
    fn what_was_put_in_by_hand_always_comes() {
        let shot = |i| Shot {
            by_hand: Some(i % 2 == 0),
            scene: i,
            ..Shot::default()
        };
        let shots: Vec<Shot> = (0..200).map(shot).collect();
        let piece = Piece::even(10);
        let wish = Wish {
            style: Style::Clear,
            tempo: Tempo::Music,
            whole: false,
        };
        let plan = plan(&shots, &[&piece], &wish);
        assert_eq!(plan.photos(), 100);
        assert!(plan.rounds > 1);
        assert_eq!(plan.left_out.len(), 100);
    }

    #[test]
    fn portraits_pair_up_and_videos_stay_alone() {
        let mut shots = shots(8);
        for i in [1, 2, 3, 5] {
            shots[i].portrait = true;
        }
        shots[4].video = Some(5.0);
        let clear = plan(&shots, &[&piece(30)], &wish(Style::Clear, false));
        let together: Vec<&[usize]> = clear.slots.iter().map(|s| s.shots.as_slice()).collect();
        assert_eq!(together, [&[0][..], &[1, 2], &[3], &[4], &[5], &[6], &[7]]);
        let video = &clear.slots[3];
        assert!(video.end - video.start <= 5.0, "{video:?}");
        let layers = plan(&shots, &[&piece(30)], &wish(Style::Layers, false));
        assert!(layers.slots.iter().any(|s| s.shots.len() == 3));
        assert!(layers.slots.iter().any(|s| s.shots == [4]));
    }

    #[test]
    fn nothing_to_show_is_an_empty_plan() {
        let nothing = plan(&[], &[&piece(4)], &wish(Style::Still, true));
        assert_eq!((nothing.slots.len(), nothing.at(1.0)), (0, None));
        let silent = plan(&shots(3), &[], &wish(Style::Still, true));
        assert!(silent.slots.is_empty());
    }
}
