//! The threads behind an export: pictures painted by egui into a texture and read back, the
//! music mixed beside them.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, anyhow, bail};
use eframe::egui::{self, Rect, TextureHandle, TextureOptions, pos2, vec2};
use eframe::egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor, WgpuSetup};
use eframe::wgpu;

use super::{Job, Shared};
use crate::playback::encode::{self, Encoder, Format, Frames, RATE, SoundIn};
use crate::show::paint::{paint_sprites, paint_title};
use crate::show::stage::{Stage, best_part};
use crate::sync::lock;
use crate::{gpu, playback, theme};

/// Pictures on their way back from the graphics card.
const ON_THE_WAY: usize = 3;
/// A video is opened this long before its place.
const OPEN_AHEAD: f64 = 3.0;
/// … and stays this long after it, for the fade.
const AFTER: f64 = 2.0;
/// A block of sound: the volume moves on in these steps.
const BLOCK: usize = 480;
/// The share of the progress that looking at the videos takes.
const LOOKING: f64 = 0.04;
/// A video is looked through for its best part this long at most; one of an hour took minutes.
const LOOK: Duration = Duration::from_secs(30);

/// A video's part in the show.
#[derive(Default)]
struct Part {
    from: f64,
    /// Its sound from there on, when it is heard.
    voice: Vec<[i16; 2]>,
}

/// Unfinished files are gone when this goes.
struct Unfinished(PathBuf);

impl Drop for Unfinished {
    fn drop(&mut self) {
        for path in [self.0.clone(), encode::beside(&self.0)] {
            if path.exists()
                && let Err(err) = std::fs::remove_file(&path)
            {
                log::warn!("photo show: {}: {err}", path.display());
            }
        }
    }
}

pub(super) fn write(job: &Job, shared: &Arc<Shared>, window: &egui::Context) -> Result<u64> {
    let _awake = crate::show::Awake::working();
    let go_on = || !shared.cancel.load(Ordering::Acquire);
    let format = Format {
        codec: job.codec,
        size: job.size.pixels(),
        fps: job.size.fps(),
        video_rate: job.size.rates(job.codec)[0],
        audio_rate: job.size.rates(job.codec)[1],
    };
    let encoder_name = encode::choose_encoder(&format)?;
    let parts = Arc::new(look_at_videos(job, shared)?);
    if !go_on() {
        bail!("broken off");
    }
    // Beside its place: finished it only gets its name.
    let mut unfinished = job.file.clone().into_os_string();
    unfinished.push(".part");
    let unfinished = Unfinished(unfinished.into());
    let mut encoder = Encoder::start(&encoder_name, &format, Some(&unfinished.0))?;
    log::info!(
        "photo show: export {:?} {} with {encoder_name}",
        job.codec,
        job.size.label()
    );
    let sound = {
        let mixer = Mixer {
            plan: Arc::clone(&job.plan),
            music: job.music.clone(),
            parts: Arc::clone(&parts),
            shared: Arc::clone(shared),
            to: encoder.sound(),
            done: 0,
            block: Vec::with_capacity(BLOCK * 2),
        };
        std::thread::Builder::new()
            .name("cerno-export-sound".into())
            .spawn(move || mixer.run())?
    };
    let painted = paint(job, shared, window, &parts, &mut encoder);
    let finished = painted.and_then(|()| encoder.finish(&go_on));
    let wished = !go_on();
    if finished.is_err() {
        // The sound waits for nobody any more.
        shared.cancel.store(true, Ordering::Release);
    }
    let mixed = sound.join().map_err(|_| anyhow!("the sound stopped"))?;
    // Closes the file.
    drop(encoder);
    if wished {
        bail!("broken off");
    }
    // An error is no wish to stop.
    shared.cancel.store(false, Ordering::Release);
    finished?;
    mixed?;
    let bytes = std::fs::metadata(&unfinished.0)?.len();
    std::fs::rename(&unfinished.0, &job.file).context("the finished file")?;
    Ok(bytes)
}

/// Each video's best part, by its place in the plan, and its sound there.
fn look_at_videos(job: &Job, shared: &Shared) -> Result<HashMap<usize, Part>> {
    let slots = job.plan.slots.iter().enumerate();
    let videos: Vec<(usize, usize, f64)> = slots
        .filter_map(|(index, slot)| match slot.shots[..] {
            [shot] => Some((index, shot, job.shots[shot].video?)),
            _ => None,
        })
        .collect();
    let (next, out) = (AtomicUsize::new(0), Mutex::new(HashMap::new()));
    let go_on = || !shared.cancel.load(Ordering::Acquire);
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                while go_on() {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(index, shot, seconds)) = videos.get(at) else {
                        return;
                    };
                    let slot = &job.plan.slots[index];
                    let path = &job.sources[shot].path;
                    let length = slot.end - slot.start;
                    let started = Instant::now();
                    let looks_on = || go_on() && started.elapsed() < LOOK;
                    let looks = playback::movement(path, &looks_on).unwrap_or_else(|err| {
                        log::info!("photo show: {}: {err}", path.display());
                        Vec::new()
                    });
                    let from = best_part(&looks, seconds, length, slot.loud > 0.5);
                    let voice = if job.speaks {
                        voice(path, from, length, &go_on)
                    } else {
                        Vec::new()
                    };
                    lock(&out).insert(index, Part { from, voice });
                    let share = (at + 1) as f64 / videos.len() as f64 * LOOKING;
                    let done = (share * 1e6) as u32;
                    shared.done.fetch_max(done, Ordering::Relaxed);
                }
            });
        }
    });
    Ok(out
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner))
}

/// A video's sound from `from` on; one without any is silent.
fn voice(path: &Path, from: f64, length: f64, go_on: &dyn Fn() -> bool) -> Vec<[i16; 2]> {
    let at = |seconds: f64| (seconds * f64::from(RATE)) as usize;
    let (first, count) = (at(from), at(length));
    let mut out = vec![[0_i16; 2]; count];
    let read = encode::stereo(path, go_on, &mut |place, samples| {
        for (i, [left, right]) in samples.iter().enumerate() {
            let slot = (place + i).checked_sub(first).and_then(|i| out.get_mut(i));
            if let Some(slot) = slot {
                *slot = [left, right].map(|v| (v.clamp(-1.0, 1.0) * 32767.0) as i16);
            }
        }
        Ok(place + samples.len() < first + count)
    });
    if let Err(err) = read {
        log::info!("photo show: {}: no sound: {err:#}", path.display());
    }
    out
}

/// The music, stepping back where a video speaks.
struct Mixer {
    plan: Arc<crate::show::plan::Plan>,
    music: Vec<(PathBuf, f64)>,
    parts: Arc<HashMap<usize, Part>>,
    shared: Arc<Shared>,
    to: SoundIn,
    /// Samples written.
    done: usize,
    block: Vec<f32>,
}

impl Mixer {
    fn run(mut self) -> Result<()> {
        let shared = Arc::clone(&self.shared);
        let go_on = || !shared.cancel.load(Ordering::Acquire);
        let at = |seconds: f64| (seconds * f64::from(RATE)).round() as usize;
        let all = at(self.plan.seconds);
        let mut end = 0.0;
        for (path, seconds) in std::mem::take(&mut self.music) {
            // Each piece takes exactly the room the plan gave it.
            end += seconds;
            let until = at(end).min(all);
            if self.done >= until {
                continue;
            }
            let read = encode::stereo(&path, &go_on, &mut |_, samples| {
                let left = until - self.done;
                for sample in &samples[..samples.len().min(left)] {
                    if !self.sample(*sample, &go_on)? {
                        return Ok(false);
                    }
                }
                Ok(self.done < until)
            });
            if let Err(err) = read {
                log::warn!("photo show: {}: {err:#}", path.display());
            }
            self.quiet(until, &go_on)?;
        }
        self.quiet(all, &go_on)?;
        self.flush(&go_on)?;
        self.to.end();
        Ok(())
    }

    fn quiet(&mut self, until: usize, go_on: &dyn Fn() -> bool) -> Result<()> {
        while self.done < until && self.sample([0.0; 2], go_on)? {}
        Ok(())
    }

    fn sample(&mut self, sample: [f32; 2], go_on: &dyn Fn() -> bool) -> Result<bool> {
        self.block.extend(sample);
        self.done += 1;
        if self.block.len() < BLOCK * 2 {
            return Ok(true);
        }
        self.flush(go_on)
    }

    fn flush(&mut self, go_on: &dyn Fn() -> bool) -> Result<bool> {
        let count = self.block.len() / 2;
        if count == 0 {
            return Ok(true);
        }
        let first = self.done - count;
        let time = |sample: usize| sample as f64 / f64::from(RATE);
        let speaks = |shot: usize| {
            let mut heard = self.parts.iter().filter(|(_, part)| !part.voice.is_empty());
            heard.any(|(slot, _)| self.plan.slots[*slot].shots.contains(&shot))
        };
        let (a, b) = (
            self.plan.sound(time(first), speaks),
            self.plan.sound(time(self.done), speaks),
        );
        let slot = self.plan.at(time(first));
        let voice = slot.and_then(|slot| {
            let start = (self.plan.slots[slot].start * f64::from(RATE)) as usize;
            Some((&self.parts.get(&slot)?.voice, first.checked_sub(start)?))
        });
        for i in 0..count {
            let on = i as f32 / count as f32;
            let (music, speech) = (a.0 + (b.0 - a.0) * on, a.1 + (b.1 - a.1) * on);
            for side in 0..2 {
                let said = voice
                    .and_then(|(voice, from)| voice.get(from + i))
                    .map_or(0.0, |sample| f32::from(sample[side]) / 32768.0);
                let value = &mut self.block[i * 2 + side];
                *value = (*value * music + said * speech).clamp(-1.0, 1.0);
            }
        }
        let block = std::mem::replace(&mut self.block, Vec::with_capacity(BLOCK * 2));
        self.to.push(block, go_on)
    }
}

/// A video while its part comes near and shows.
enum Clip {
    Opening(JoinHandle<Result<Frames>>),
    Open(Frames, Option<TextureHandle>),
    Failed,
}

/// Paints every frame of the show and hands it to the encoder.
fn paint(
    job: &Job,
    shared: &Shared,
    window: &egui::Context,
    parts: &HashMap<usize, Part>,
    encoder: &mut Encoder,
) -> Result<()> {
    let go_on = || !shared.cancel.load(Ordering::Acquire);
    let (plan, fps) = (&job.plan, f64::from(job.size.fps()));
    let target = job.size.pixels();
    let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(target[0] as f32, target[1] as f32));
    let mut canvas = Canvas::new(target)?;
    // A context of its own: a point is a pixel, and nothing of the window's.
    let ctx = egui::Context::default();
    theme::apply(&ctx);
    let largest = canvas.largest;
    let input = |at: f64| egui::RawInput {
        screen_rect: Some(room),
        max_texture_side: Some(largest),
        time: Some(at),
        ..Default::default()
    };
    // Before the first picture loads the context has to know how large one may be: without a
    // frame it takes 2048 pixels.
    let mut first = ctx.run_ui(input(0.0), |_| {});
    canvas.draw(&[], &mut first.textures_delta)?;
    canvas.take()?;
    let stage = Stage::new(
        &ctx,
        Arc::clone(&job.files),
        Arc::clone(&job.db),
        job.sources.clone(),
        false,
    );
    let mut clips: HashMap<usize, Clip> = HashMap::new();
    let frames = (plan.seconds * fps).ceil() as u64;
    let mut told = Instant::now();
    for frame in 0..frames {
        if !go_on() {
            return Ok(());
        }
        let at = frame as f64 / fps;
        let now = plan.at(at).unwrap_or(0);
        stage.want(plan, now, target);
        let near = &plan.slots[now.saturating_sub(3)..(now + 4).min(plan.slots.len())];
        let near: Vec<usize> = near.iter().flat_map(|slot| slot.shots.clone()).collect();
        while !stage.settled(&near) {
            if !go_on() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(2));
        }

        clips.retain(|slot, _| at <= plan.slots[*slot].end + AFTER);
        for (index, slot) in plan.slots.iter().enumerate().skip(now) {
            if slot.start - at > OPEN_AHEAD {
                break;
            }
            if let Some(part) = parts.get(&index)
                && !clips.contains_key(&index)
            {
                let path = job.sources[slot.shots[0]].path.clone();
                let from = part.from;
                let open = std::thread::Builder::new()
                    .name("cerno-export-video".into())
                    .spawn(move || Frames::open(&path, from, target))?;
                clips.insert(index, Clip::Opening(open));
            }
        }
        for (index, clip) in &mut clips {
            let slot = &plan.slots[*index];
            if at < slot.start {
                continue;
            }
            let path = &job.sources[slot.shots[0]].path;
            let warn = |err: anyhow::Error| log::warn!("photo show: {}: {err:#}", path.display());
            if matches!(clip, Clip::Opening(_))
                && let Clip::Opening(open) = std::mem::replace(clip, Clip::Failed)
            {
                match open.join() {
                    Ok(Ok(frames)) => *clip = Clip::Open(frames, None),
                    Ok(Err(err)) => warn(err),
                    Err(_) => warn(anyhow!("cannot be read")),
                }
            }
            let Clip::Open(frames, texture) = clip else {
                continue;
            };
            match frames.at(parts[index].from + at - slot.start) {
                Ok(Some(image)) => match texture {
                    Some(texture) => texture.set(image, TextureOptions::LINEAR),
                    None => {
                        *texture = Some(ctx.load_texture("clip", image, TextureOptions::LINEAR));
                    }
                },
                Ok(None) => {}
                // Its last frame stays.
                Err(err) => warn(err),
            }
        }
        let playing = |shot: usize| {
            clips.iter().find_map(|(index, clip)| match clip {
                Clip::Open(_, texture) if plan.slots[*index].shots.contains(&shot) => {
                    texture.clone()
                }
                _ => None,
            })
        };

        let mut output = ctx.run_ui(input(at), |ui| {
            let painter = ui.ctx().layer_painter(egui::LayerId::background());
            paint_sprites(&painter, plan, job.style, at, room, &stage, playing);
            paint_title(&painter, room, job.style, &job.title, at, plan);
        });
        let shapes = ctx.tessellate(output.shapes, output.pixels_per_point);
        canvas.draw(&shapes, &mut output.textures_delta)?;
        if canvas.waiting() >= ON_THE_WAY && !encoder.picture(canvas.take()?, &go_on)? {
            return Ok(());
        }
        if told.elapsed() > Duration::from_millis(200) {
            told = Instant::now();
            let share = LOOKING + (1.0 - LOOKING) * (frame + 1) as f64 / frames as f64;
            shared.done.store((share * 1e6) as u32, Ordering::Relaxed);
            window.request_repaint();
        }
    }
    while canvas.waiting() > 0 {
        if !encoder.picture(canvas.take()?, &go_on)? {
            break;
        }
    }
    Ok(())
}

/// The graphics card drawing into a texture instead of a window. The device is its own, so the
/// window's keeps its queue.
struct Canvas {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
    size: [u32; 2],
    largest: usize,
    texture: wgpu::Texture,
    free: Vec<wgpu::Buffer>,
    /// Drawn, the oldest in front.
    drawn: VecDeque<(wgpu::Buffer, wgpu::SubmissionIndex)>,
}

/// On the desktop these futures are ready at once.
fn now<T>(future: impl Future<Output = T>) -> Result<T> {
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(future).poll(&mut context) {
        std::task::Poll::Ready(value) => Ok(value),
        std::task::Poll::Pending => Err(anyhow!("the graphics card did not answer")),
    }
}

impl Canvas {
    fn new(size: [u32; 2]) -> Result<Self> {
        let WgpuSetup::CreateNew(setup) = gpu::options().wgpu_setup else {
            bail!("no graphics set-up");
        };
        let instance = wgpu::Instance::new(setup.instance_descriptor);
        let adapter = now(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))?
        .context("no graphics card")?;
        let (device, queue) = now(adapter.request_device(&(setup.device_descriptor)(&adapter)))??;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let renderer = Renderer::new(&device, format, RendererOptions::default());
        let extent = wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("photo show"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let bytes = u64::from(Self::row(size)) * u64::from(size[1]);
        let free = (0..=ON_THE_WAY)
            .map(|_| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("photo show"),
                    size: bytes,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                })
            })
            .collect();
        Ok(Self {
            largest: device.limits().max_texture_dimension_2d as usize,
            device,
            queue,
            renderer,
            size,
            texture,
            free,
            drawn: VecDeque::new(),
        })
    }

    /// Bytes from row to row in the buffer.
    fn row(size: [u32; 2]) -> u32 {
        (size[0] * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
    }

    fn waiting(&self) -> usize {
        self.drawn.len()
    }

    fn draw(
        &mut self,
        shapes: &[egui::ClippedPrimitive],
        textures: &mut egui::TexturesDelta,
    ) -> Result<()> {
        let buffer = self.free.pop().context("no buffer")?;
        for (id, deltas) in &textures.set {
            for delta in deltas {
                self.renderer
                    .update_texture(&self.device, &self.queue, *id, delta);
            }
        }
        let screen = ScreenDescriptor {
            size_in_pixels: self.size,
            pixels_per_point: 1.0,
        };
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let mut commands =
            self.renderer
                .update_buffers(&self.device, &self.queue, &mut encoder, shapes, &screen);
        let view = self
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("photo show"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.renderer
                .render(&mut pass.forget_lifetime(), shapes, &screen);
        }
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(Self::row(self.size)),
                    rows_per_image: None,
                },
            },
            self.texture.size(),
        );
        commands.push(encoder.finish());
        let submitted = self.queue.submit(commands);
        for id in &textures.free {
            self.renderer.free_texture(id);
        }
        textures.clear();
        self.drawn.push_back((buffer, submitted));
        Ok(())
    }

    /// The oldest picture drawn, RGBA without gaps.
    fn take(&mut self) -> Result<Vec<u8>> {
        let (buffer, submitted) = self.drawn.pop_front().context("nothing drawn")?;
        buffer.map_async(wgpu::MapMode::Read, .., |_| {});
        self.device.poll(wgpu::PollType::Wait {
            submission_index: Some(submitted),
            timeout: Some(Duration::from_secs(20)),
        })?;
        let (row, wide) = (Self::row(self.size) as usize, self.size[0] as usize * 4);
        let picture = {
            let mapped = buffer.get_mapped_range(..)?;
            if row == wide {
                mapped.to_vec()
            } else {
                let rows = mapped.chunks(row);
                rows.flat_map(|line| &line[..wide]).copied().collect()
            }
        };
        buffer.unmap();
        self.free.push(buffer);
        Ok(picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playback::Codec;
    use crate::show::Style;
    use crate::show::export::{Export, Size};
    use crate::show::music::Piece;
    use crate::show::plan::{Shot, Tempo, Wish, plan};
    use crate::show::stage::Source;

    /// A job on `sources`, silent, into `file`.
    fn job(sources: Vec<PathBuf>, file: &Path, size: Size, codec: Codec, style: Style) -> Job {
        let shots: Vec<Shot> = sources
            .iter()
            .map(|path| Shot {
                video: (crate::library::format_of(path) == Some(crate::library::Format::Video))
                    .then(|| playback::probe(path).ok()?.duration)
                    .flatten()
                    .map(|d| d.as_secs_f64()),
                ..Shot::default()
            })
            .collect();
        let wish = Wish {
            style,
            tempo: Tempo::Music,
            whole: true,
        };
        Job {
            plan: Arc::new(plan(&shots, &[&Piece::even(shots.len())], &wish)),
            style,
            title: "Test".to_owned(),
            sources: sources
                .into_iter()
                .map(|path| Source {
                    path,
                    fingerprint: None,
                })
                .collect(),
            shots,
            music: Vec::new(),
            speaks: true,
            size,
            codec,
            file: file.to_owned(),
            files: Arc::default(),
            db: Arc::new(crate::db::Db::open_in_memory().unwrap()),
        }
    }

    fn wait(export: &Export) -> Result<Option<u64>, String> {
        loop {
            if let Some(outcome) = export.outcome() {
                return outcome;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Two photos, a bright and a dark one: the file has both, its length and sound. Broken off
    /// nothing is left. Without an encoder or a graphics card (some CI machines) it only says so.
    #[test]
    fn a_show_becomes_a_file() {
        let _turn = playback::test_lock();
        if encode::choose_encoder(&Format {
            codec: Codec::H264,
            size: Size::Small.pixels(),
            fps: 30,
            video_rate: 4000,
            audio_rate: 128,
        })
        .is_err()
            || Canvas::new([64, 64]).is_err()
        {
            eprintln!("skipped: no encoder or no graphics card");
            return;
        }
        let dir = std::env::temp_dir().join(format!("cerno-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let photos: Vec<PathBuf> = [220_u8, 40]
            .iter()
            .map(|grey| {
                let path = dir.join(format!("{grey}.png"));
                let image = image::RgbImage::from_pixel(1600, 900, image::Rgb([*grey; 3]));
                image.save(&path).unwrap();
                path
            })
            .collect();
        let file = dir.join("show.mp4");
        let ctx = egui::Context::default();
        let small = || {
            let mut job = job(
                photos.clone(),
                &file,
                Size::Small,
                Codec::H264,
                Style::Clear,
            );
            job.title.clear();
            job
        };
        let work = small();
        let (seconds, second) = (work.plan.seconds, work.plan.slots[1].start);
        let export = Export::start(&ctx, work).unwrap();
        assert!(wait(&export).unwrap().is_some_and(|bytes| bytes > 1000));
        drop(export);
        let info = playback::probe(&file).unwrap();
        let video = info.video.unwrap();
        assert_eq!((video.width, video.height), (1280, 720));
        assert_eq!(video.fps, Some(30.0));
        assert!(info.audio.is_some());
        let length = info.duration.unwrap().as_secs_f64();
        assert!((length - seconds).abs() < 0.15, "{length} for {seconds}");
        let bright = encode::brightness(&file, second - 1.1).unwrap();
        let dark = encode::brightness(&file, second + 0.2).unwrap();
        assert!((bright - 220.0 / 255.0).abs() < 0.03, "{bright}");
        assert!((dark - 40.0 / 255.0).abs() < 0.03, "{dark}");

        std::fs::remove_file(&file).unwrap();
        let export = Export::start(&ctx, small()).unwrap();
        while export.done() == 0.0 {
            std::thread::sleep(Duration::from_millis(1));
        }
        export.cancel();
        assert_eq!(wait(&export), Ok(None));
        drop(export);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `CERNO_TEST_EXPORT=<folder> [CERNO_TEST_OUT=<folder>] [CERNO_TEST_SIZE=1080p]
    /// [CERNO_TEST_STYLE=album] cargo test --release -- --ignored export_costs --nocapture`: ten pictures and videos of the folder in every size.
    #[test]
    #[ignore = "needs photos and videos; measures"]
    fn export_costs() {
        let _turn = playback::test_lock();
        let from = PathBuf::from(std::env::var_os("CERNO_TEST_EXPORT").unwrap());
        let mut all: Vec<PathBuf> = std::fs::read_dir(from)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| crate::library::format_of(path).is_some())
            .collect();
        all.sort();
        let is_video =
            |path: &PathBuf| crate::library::format_of(path) == Some(crate::library::Format::Video);
        let videos: Vec<PathBuf> = all
            .iter()
            .filter(|p| is_video(p))
            .take(3)
            .cloned()
            .collect();
        let photos = all.iter().filter(|p| !is_video(p)).take(7).cloned();
        let sources: Vec<PathBuf> = photos.chain(videos).collect();
        let out = std::env::var_os("CERNO_TEST_OUT").map_or_else(std::env::temp_dir, PathBuf::from);
        let only = std::env::var("CERNO_TEST_SIZE").ok();
        let style = std::env::var("CERNO_TEST_STYLE").ok();
        let style = style.map_or(Style::Clear, |id| Style::from_id(&id).unwrap());
        for size in Size::ALL {
            if only.as_ref().is_some_and(|only| only != size.label()) {
                continue;
            }
            for codec in [Codec::H264, Codec::Hevc] {
                let file = out.join(format!("cerno-export-{}-{codec:?}.mp4", size.label()));
                let _ = std::fs::remove_file(&file);
                let mut job = job(sources.clone(), &file, size, codec, style);
                job.music = vec![(
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/music/vaporware.opus"),
                    job.plan.seconds,
                )];
                let seconds = job.plan.seconds;
                let started = Instant::now();
                let export = Export::start(&egui::Context::default(), job).unwrap();
                let bytes = wait(&export);
                println!(
                    "{} {codec:?}: {seconds:.0} s of show in {:.1} s, {:?} bytes",
                    size.label(),
                    started.elapsed().as_secs_f32(),
                    bytes
                );
            }
        }
    }
}
