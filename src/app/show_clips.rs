//! The videos of the photo show while they play: in the show itself and in the card's
//! preview.

use std::time::Duration;

use eframe::egui;

use crate::playback::{Audio, Player, Release};
use crate::show::plan::{Plan, Shot};
use crate::show::stage::{Stage, best_part};

/// A video whose length is not known yet.
pub(super) const VIDEO_LENGTH: f64 = 5.0;
/// A video starts rolling this long before it shows.
const ROLL: f64 = 1.6;

/// A video of the show, rolled up before its place.
struct Clip {
    slot: usize,
    player: Option<Player>,
    /// Paused at its best part.
    ready: bool,
    playing: bool,
}

/// How the videos play this frame.
pub(super) struct Rolling {
    /// The place in the show.
    pub at: f64,
    pub paused: bool,
    /// The picture's size in pixels.
    pub target: [u32; 2],
    /// They are heard, this loud.
    pub speaks: bool,
    pub volume: f32,
}

#[derive(Default)]
pub(super) struct Clips(Vec<Clip>);

impl Clips {
    /// Lets all of them go; their files are closed by the releases returned.
    #[must_use]
    pub fn stop(&mut self) -> Vec<Release> {
        let players = self.0.drain(..).filter_map(|clip| clip.player);
        players.map(Player::stop).collect()
    }

    /// The plan was made anew, maybe on photos in another order: those still in it play on,
    /// the others go.
    #[must_use]
    pub fn follow(&mut self, plan: &Plan, stage: &Stage) -> Vec<Release> {
        let mut gone = Vec::new();
        for mut clip in std::mem::take(&mut self.0) {
            let Some(player) = &clip.player else { continue };
            let place = plan.slots.iter().position(|slot| match slot.shots[..] {
                [shot] => stage.source(shot).path == player.path(),
                _ => false,
            });
            if let Some(slot) = place {
                clip.slot = slot;
                self.0.push(clip);
            } else {
                gone.extend(clip.player.map(Player::stop));
            }
        }
        gone
    }

    /// Those playing pause, or go on.
    pub fn toggle(&self) {
        for clip in self.0.iter().filter(|clip| clip.playing) {
            if let Some(player) = &clip.player {
                player.toggle();
            }
        }
    }

    /// The frame of a video that plays now.
    pub fn texture(&self, plan: &Plan, shot: usize) -> Option<egui::TextureHandle> {
        let mut playing = self.0.iter().filter(|clip| clip.playing);
        let clip = playing.find(|clip| {
            let slot = plan.slots.get(clip.slot);
            slot.is_some_and(|slot| slot.shots.contains(&shot))
        })?;
        clip.player.as_ref()?.texture()
    }

    /// Videos roll up shortly before their place, wait at their best part, play in it and go
    /// a moment after it. The files of those that went are closed by the releases returned.
    #[must_use]
    pub fn roll(
        &mut self,
        ctx: &egui::Context,
        plan: &Plan,
        stage: &Stage,
        shots: &[Shot],
        how: &Rolling,
    ) -> Vec<Release> {
        let at = how.at;
        let now = plan.at(at).unwrap_or(0);
        let mut gone = Vec::new();
        for i in (0..self.0.len()).rev() {
            let slot = &plan.slots[self.0[i].slot];
            if at > slot.end + 2.0 || at < slot.start - ROLL - 0.5 {
                gone.extend(self.0.swap_remove(i).player.map(Player::stop));
            }
        }
        for (index, slot) in plan.slots.iter().enumerate().skip(now).take(4) {
            let [shot] = slot.shots[..] else { continue };
            if shots[shot].video.is_none()
                || slot.start - at > ROLL
                || self.0.iter().any(|clip| clip.slot == index)
            {
                continue;
            }
            let audio = if how.speaks {
                Audio::Device
            } else {
                Audio::Silent
            };
            let path = &stage.source(shot).path;
            let player = Player::start(ctx, path, how.target, 0.0, !how.speaks, audio)
                .inspect_err(|err| log::warn!("photo show: {}: {err}", path.display()))
                .ok();
            self.0.push(Clip {
                slot: index,
                player,
                ready: false,
                playing: false,
            });
        }
        for clip in &mut self.0 {
            let Some(player) = &clip.player else { continue };
            let slot = &plan.slots[clip.slot];
            if let Some(err) = player.status().error {
                log::warn!("photo show: {}: {err}", player.path().display());
                gone.extend(clip.player.take().map(Player::stop));
                continue;
            }
            if !clip.ready && player.texture().is_some() {
                let shot = slot.shots[0];
                let from = best_part(
                    &stage.movement(shot),
                    shots[shot].video.unwrap_or(VIDEO_LENGTH),
                    slot.end - slot.start,
                    slot.loud > 0.5,
                );
                player.toggle();
                player.seek(Duration::from_secs_f64(from), true);
                clip.ready = true;
            } else if clip.ready && !clip.playing && at >= slot.start && !how.paused {
                player.toggle();
                clip.playing = true;
            }
            if how.speaks {
                let volume = if clip.slot == now { how.volume } else { 0.0 };
                player.set_volume(volume, false);
            }
        }
        gone
    }
}

#[cfg(all(test, feature = "video"))]
mod tests {
    use std::sync::Arc;
    use std::time::Instant;

    use super::*;
    use crate::library::{self, Format};
    use crate::show::Style;
    use crate::show::music::Piece;
    use crate::show::plan::{Tempo, Wish, plan};
    use crate::show::stage::Source;

    /// `CERNO_FRAMES_EXE=<cerno.exe> CERNO_VIDEO_DIR=<folder> cargo test --release --features
    /// video -- --ignored --nocapture a_show_of_videos` runs the first pictures of a folder as a
    /// show for up to 50 s, in real time and in the size of a 4K display, and prints for each
    /// video how long it was seen as a still, playing, and how many frames came. Only reads the
    /// files. `CERNO_SHOW` takes `sound` (at volume 0), a style's name and `largest` (the
    /// largest videos only).
    #[test]
    #[ignore = "set CERNO_VIDEO_DIR"]
    fn a_show_of_videos() {
        let _turn = crate::playback::test_lock();
        let _ = env_logger::Builder::from_default_env().try_init();
        let Ok(dir) = std::env::var("CERNO_VIDEO_DIR") else {
            return;
        };
        let wishes = std::env::var("CERNO_SHOW").unwrap_or_default();
        let wants = |what: &str| wishes.split(' ').any(|wish| wish == what);
        crate::playback::ready().expect("GStreamer");
        let is_video = |path: &std::path::PathBuf| library::format_of(path) == Some(Format::Video);
        let mut paths: Vec<_> = std::fs::read_dir(&dir)
            .expect("the folder")
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| library::format_of(path).is_some())
            .collect();
        paths.sort();
        if wants("largest") {
            paths.retain(is_video);
            paths.sort_by_key(|path| {
                std::cmp::Reverse(std::fs::metadata(path).map_or(0, |m| m.len()))
            });
        }
        paths.truncate(12);
        let shots: Vec<Shot> = paths
            .iter()
            .map(|path| Shot {
                video: is_video(path)
                    .then(|| crate::playback::probe(path).ok()?.duration)
                    .flatten()
                    .map(|d| d.as_secs_f64()),
                ..Shot::default()
            })
            .collect();
        let style = Style::ALL
            .into_iter()
            .find(|style| wants(&format!("{style:?}").to_lowercase()))
            .unwrap_or(Style::Clear);
        let wish = Wish {
            style,
            tempo: Tempo::Music,
            whole: true,
        };
        let plan = plan(&shots, &[&Piece::even(shots.len())], &wish);
        let ctx = egui::Context::default();
        let sources = paths
            .iter()
            .map(|path| Source {
                path: path.clone(),
                fingerprint: None,
            })
            .collect();
        let db = Arc::new(crate::db::Db::open_in_memory().expect("an index"));
        let stage = Stage::new(&ctx, Arc::default(), db, sources, true);
        let mut clips = Clips::default();
        // Still there, playing there: seconds of each slot; and the frames that came.
        let mut seen = vec![([0.0_f64; 2], 0_usize); plan.slots.len()];
        let target = [3840, 2160];
        stage.want(&plan, 0, target);
        let opened = Instant::now();
        while !stage.settled(&plan.slots[0].shots) && opened.elapsed() < Duration::from_secs(4) {
            std::thread::sleep(Duration::from_millis(5));
        }
        println!("{style:?}, first picture after {:?}", opened.elapsed());
        let (began, mut before) = (Instant::now(), 0.0);
        let end = plan.seconds.min(50.0);
        loop {
            let at = began.elapsed().as_secs_f64();
            if at >= end {
                break;
            }
            let now = plan.at(at).unwrap_or(0);
            stage.want(&plan, now, target);
            let how = Rolling {
                at,
                paused: false,
                target,
                speaks: wants("sound"),
                volume: 0.0,
            };
            let _ = clips.roll(&ctx, &plan, &stage, &shots, &how);
            let shot = plan.slots[now].shots[0];
            let frame = clips.texture(&plan, shot);
            let new = ctx.tex_manager().write().take_delta();
            let ([still, plays], frames) = &mut seen[now];
            *still += f64::from(u8::from(stage.get(shot).is_some())) * (at - before);
            if let Some(frame) = frame {
                *plays += at - before;
                *frames += new.set.iter().filter(|(id, _)| **id == frame.id()).count();
            }
            before = at;
            std::thread::sleep(Duration::from_millis(8));
        }
        for (slot, ([still, plays], frames)) in plan.slots.iter().zip(&seen) {
            if slot.start >= end {
                break;
            }
            println!(
                "{:>5.1}-{:>5.1} s  video {:>6.1} s: still {still:.1} s, playing {plays:.1} s, {frames} frames  {}",
                slot.start,
                slot.end,
                shots[slot.shots[0]].video.unwrap_or(0.0),
                paths[slot.shots[0]].display()
            );
        }
        for release in clips.stop() {
            let until = Instant::now() + Duration::from_secs(10);
            while !release.done() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}
