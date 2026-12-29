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
                let looks = stage.get(shot);
                let from = best_part(
                    looks.as_ref().map_or(&[], |loaded| &loaded.movement[..]),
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
