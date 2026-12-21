//! Copy or move the photos the current filter shows into another folder.
//!
//! The work runs on a background thread. A move prefers `rename` and falls back to copy plus
//! delete when the destination is on another volume. An existing file of the same name is
//! left alone. Each file is held in [`FileLocks`] while it is copied or moved, so a rating
//! written meanwhile never meets a half-copied file. [`Progress`] tells the UI how far it is.
//! The RAW of a RAW + JPG pair rides along with its JPEG (`pairs`): both go, or neither.
//! Renaming (`F2`) runs here too: a list of [`rename::Step`]s in their folder, each photo with
//! its rider and its sidecar.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

use crate::filelock::FileLocks;
use crate::filetimes;
use crate::rename::{self, Step};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Copy,
    Move,
    /// New names in the same folder (`F2`, `Shift+F2`).
    Rename,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub mode: Mode,
    pub done: Vec<(PathBuf, PathBuf)>,
    pub skipped: Vec<PathBuf>,
    pub failed: Vec<(PathBuf, String)>,
    /// The RAWs that went along with a JPEG of `done` – not counted as photos of their own.
    pub riders: Vec<(PathBuf, PathBuf)>,
}

impl Outcome {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            done: Vec::new(),
            skipped: Vec::new(),
            failed: Vec::new(),
            riders: Vec::new(),
        }
    }

    /// Files left their paths: a move or a rename.
    pub fn moves(&self) -> bool {
        matches!(self.mode, Mode::Move | Mode::Rename)
    }
}

/// How far a copy or move is. The worker counts, the UI reads a [`Snapshot`]. Files count
/// when they are done – also skipped and failed ones, so the bar reaches the end.
#[derive(Default)]
pub struct Progress {
    files_total: AtomicUsize,
    files_done: AtomicUsize,
    bytes_total: AtomicU64,
    bytes_done: AtomicU64,
    /// The file being copied or moved right now, and its size.
    current: Mutex<Option<(PathBuf, u64)>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub files_total: usize,
    pub files_done: usize,
    pub bytes_total: u64,
    pub bytes_done: u64,
    pub current: Option<(PathBuf, u64)>,
}

impl Snapshot {
    /// 0..=1: by bytes once their total is known, else by files.
    pub fn fraction(&self) -> f32 {
        let (done, total) = if self.bytes_total > 0 {
            (self.bytes_done as f64, self.bytes_total as f64)
        } else {
            (self.files_done as f64, self.files_total as f64)
        };
        if total > 0.0 {
            (done / total).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }
}

impl Progress {
    fn new(files_total: usize) -> Self {
        let progress = Self::default();
        progress.files_total.store(files_total, Ordering::Relaxed);
        progress
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            files_total: self.files_total.load(Ordering::Relaxed),
            files_done: self.files_done.load(Ordering::Relaxed),
            bytes_total: self.bytes_total.load(Ordering::Relaxed),
            bytes_done: self.bytes_done.load(Ordering::Relaxed),
            current: self
                .current
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
        }
    }

    fn start(&self, files: usize, bytes: u64) {
        self.files_total.store(files, Ordering::Relaxed);
        self.bytes_total.store(bytes, Ordering::Relaxed);
    }

    fn begin(&self, path: &Path, size: u64) {
        *self.current.lock().unwrap_or_else(|e| e.into_inner()) = Some((path.to_owned(), size));
    }

    fn finish(&self, size: u64) {
        self.bytes_done.fetch_add(size, Ordering::Relaxed);
        self.files_done.fetch_add(1, Ordering::Relaxed);
        *self.current.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

struct Job {
    mode: Mode,
    sources: Vec<PathBuf>,
    /// The RAW riding along with a source JPEG.
    riders: HashMap<PathBuf, PathBuf>,
    dest: PathBuf,
    /// A rename's new paths, one per photo of `sources`; the order of the steps is planned
    /// on the worker (`rename::order`), not on the UI thread (CER-92).
    targets: Vec<PathBuf>,
}

impl Job {
    fn run(&self, files: &FileLocks, progress: &Progress) -> Outcome {
        match self.mode {
            Mode::Rename => {
                let renames: Vec<(PathBuf, PathBuf)> = self
                    .sources
                    .iter()
                    .cloned()
                    .zip(self.targets.iter().cloned())
                    .collect();
                let steps = rename::order(&renames);
                run_renames(&self.sources, &steps, &self.riders, files, progress)
            }
            mode => run(
                mode,
                &self.sources,
                &self.riders,
                &self.dest,
                files,
                progress,
            ),
        }
    }
}

pub struct Queue {
    files: Arc<FileLocks>,
    pending: Option<Job>,
    inflight: bool,
    /// When the running job's worker started.
    started: Option<std::time::Instant>,
    /// The photos of the job that is waiting or running, until its outcome is collected.
    involved: Option<(Mode, HashSet<PathBuf>)>,
    /// How far the job that is waiting or running is.
    progress: Arc<Progress>,
    tx: mpsc::Sender<Outcome>,
    rx: mpsc::Receiver<Outcome>,
    workers: Vec<JoinHandle<()>>,
}

impl Queue {
    pub fn new(files: Arc<FileLocks>) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            files,
            pending: None,
            inflight: false,
            started: None,
            involved: None,
            progress: Arc::default(),
            tx,
            rx,
            workers: Vec::new(),
        }
    }

    pub fn is_busy(&self) -> bool {
        self.pending.is_some() || self.inflight
    }

    /// Whether `path` belongs to the job that is waiting or running, and how.
    pub fn involves(&self, path: &Path) -> Option<Mode> {
        let (mode, paths) = self.involved.as_ref()?;
        paths.contains(path).then_some(*mode)
    }

    /// The mode of the job that is waiting or running.
    pub fn mode(&self) -> Option<Mode> {
        self.involved.as_ref().map(|(mode, _)| *mode)
    }

    /// How long the running job's worker has been at it.
    pub fn running_for(&self) -> Option<std::time::Duration> {
        self.started.map(|started| started.elapsed())
    }

    /// The job that is waiting or running and how far it is.
    pub fn progress(&self) -> Option<(Mode, Snapshot)> {
        self.mode().map(|mode| (mode, self.progress.snapshot()))
    }

    /// Remembers the job until [`Self::kick`] sees that rating writes have finished.
    pub fn push(
        &mut self,
        mode: Mode,
        sources: Vec<PathBuf>,
        riders: HashMap<PathBuf, PathBuf>,
        dest: PathBuf,
    ) -> bool {
        if self.is_busy() {
            return false;
        }
        self.progress = Arc::new(Progress::new(sources.len()));
        let involved = sources.iter().chain(riders.values()).cloned().collect();
        self.involved = Some((mode, involved));
        self.pending = Some(Job {
            mode,
            sources,
            riders,
            dest,
            targets: Vec::new(),
        });
        true
    }

    /// Remembers a rename like [`Self::push`]: each photo of `renames` to its new path, a RAW
    /// riding along under the same new name.
    pub fn push_rename(
        &mut self,
        renames: Vec<(PathBuf, PathBuf)>,
        riders: HashMap<PathBuf, PathBuf>,
    ) -> bool {
        if self.is_busy() {
            return false;
        }
        let (sources, targets): (Vec<PathBuf>, Vec<PathBuf>) = renames.into_iter().unzip();
        self.progress = Arc::new(Progress::new(sources.len()));
        let involved = sources.iter().chain(riders.values()).cloned().collect();
        self.involved = Some((Mode::Rename, involved));
        self.pending = Some(Job {
            mode: Mode::Rename,
            sources,
            riders,
            dest: PathBuf::new(),
            targets,
        });
        true
    }

    /// Starts the worker once `writes_pending` is false. Returns whether it is still waiting
    /// for those writes. `on_done` runs on the worker when the batch finishes.
    pub fn kick(&mut self, writes_pending: bool, on_done: impl FnOnce() + Send + 'static) -> bool {
        if writes_pending || self.pending.is_none() {
            return self.pending.is_some();
        }
        let Some(job) = self.pending.take() else {
            return false;
        };
        self.inflight = true;
        self.started = Some(std::time::Instant::now());
        let (tx, files) = (self.tx.clone(), Arc::clone(&self.files));
        let progress = Arc::clone(&self.progress);
        self.workers.push(
            std::thread::Builder::new()
                .name("cerno-transfer".into())
                .spawn(move || {
                    let outcome = job.run(&files, &progress);
                    let _ = tx.send(outcome);
                    on_done();
                })
                .unwrap_or_else(crate::process::no_thread),
        );
        false
    }

    pub fn poll(&mut self) -> Option<Outcome> {
        match self.rx.try_recv() {
            Ok(outcome) => {
                self.inflight = false;
                self.started = None;
                self.involved = None;
                self.workers.retain(|worker| !worker.is_finished());
                Some(outcome)
            }
            Err(_) => None,
        }
    }

    /// Finishes a job that was still waiting, then waits for a running worker. Used on exit,
    /// after rating writes have been flushed.
    pub fn finish_now(&mut self) -> Vec<Outcome> {
        let mut outcomes = Vec::new();
        if let Some(job) = self.pending.take() {
            outcomes.push(job.run(&self.files, &self.progress));
        }
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
        while let Ok(outcome) = self.rx.try_recv() {
            self.inflight = false;
            outcomes.push(outcome);
        }
        self.involved = None;
        outcomes
    }
}

pub fn run(
    mode: Mode,
    sources: &[PathBuf],
    riders: &HashMap<PathBuf, PathBuf>,
    dest_dir: &Path,
    files: &FileLocks,
    progress: &Progress,
) -> Outcome {
    let mut outcome = Outcome::new(mode);
    let size_of = |path: &Path| fs::metadata(path).map_or(0, |meta| meta.len());
    // A pair counts as one photo with the bytes of both.
    let sizes: Vec<u64> = sources
        .iter()
        .map(|src| size_of(src) + riders.get(src).map_or(0, |raw| size_of(raw)))
        .collect();
    progress.start(sources.len(), sizes.iter().sum());
    for (src, &size) in sources.iter().zip(&sizes) {
        progress.begin(src, size);
        transfer_group(mode, src, riders.get(src), dest_dir, files, &mut outcome);
        progress.finish(size);
    }
    outcome
}

/// One file of a group and where it goes; `main`: the photo or its RAW (held in `FileLocks`
/// while it moves), not a sidecar.
struct Part {
    from: PathBuf,
    to: PathBuf,
    main: bool,
}

/// The files that go together: the photo, its sidecar, its RAW, the RAW's sidecar – each to
/// its name in `dest_dir`.
fn group(src: &Path, rider: Option<&PathBuf>, dest_dir: &Path) -> Option<Vec<Part>> {
    let mut parts = Vec::new();
    for file in std::iter::once(src).chain(rider.map(PathBuf::as_path)) {
        let to = dest_dir.join(file.file_name()?);
        let sidecar = sidecar_of(file, &to);
        parts.push(Part {
            from: file.to_owned(),
            to,
            main: true,
        });
        if let Some((from, to)) = sidecar {
            parts.push(Part {
                from,
                to,
                main: false,
            });
        }
    }
    Some(parts)
}

/// A photo's sidecar and where it goes when the photo goes to `dest` – under the name the
/// destination's folder asks for, so it never lands on a RAW's of the same name there.
fn sidecar_of(src: &Path, dest: &Path) -> Option<(PathBuf, PathBuf)> {
    if !crate::sidecar::applies(src) {
        return None;
    }
    let from = crate::sidecar::path_of(src);
    from.is_file().then(|| {
        let to = crate::sidecar::moved(src, &from, dest);
        (from, to)
    })
}

/// Copies or moves a photo with its RAW and their sidecars: all of them, or none (CER-92). A
/// name taken at the destination – a sidecar's too, which would lend the photo foreign marks
/// – skips the group; a file that fails takes back the ones already through. Only when that
/// fails as well does the outcome name where each file is now.
fn transfer_group(
    mode: Mode,
    src: &Path,
    rider: Option<&PathBuf>,
    dest_dir: &Path,
    files: &FileLocks,
    outcome: &mut Outcome,
) {
    let Some(parts) = group(src, rider, dest_dir) else {
        outcome
            .failed
            .push((src.to_owned(), "missing file name".to_owned()));
        return;
    };
    if parts.iter().any(|part| part.to.exists()) {
        outcome.skipped.push(src.to_owned());
        return;
    }
    let mut through = 0;
    let mut error = None;
    for part in &parts {
        // A move makes the file disappear, which counts as a write for everyone else.
        let held = part.main.then(|| match mode {
            Mode::Copy => files.hold(&part.from),
            Mode::Move | Mode::Rename => files.hold_write(&part.from),
        });
        let result = apply(mode, &part.from, &part.to);
        drop(held);
        match result {
            Ok(()) => {
                log::info!(
                    "{} {} → {}",
                    verb(mode),
                    part.from.display(),
                    part.to.display()
                );
                through += 1;
            }
            Err(err) => {
                log::warn!("could not {} {}: {err}", verb(mode), part.from.display());
                error = Some(err);
                break;
            }
        }
    }
    let Some(err) = error else {
        outcome.done.push((src.to_owned(), parts[0].to.clone()));
        if let Some(raw) = parts.iter().skip(1).find(|part| part.main) {
            outcome.riders.push((raw.from.clone(), raw.to.clone()));
        }
        return;
    };
    // Back as it was, the last one first.
    let mut stuck = Vec::new();
    for part in parts[..through].iter().rev() {
        let back = match mode {
            Mode::Copy => fs::remove_file(&part.to).map_err(|err| err.to_string()),
            Mode::Move | Mode::Rename => move_file(&part.to, &part.from),
        };
        if let Err(back) = back {
            log::warn!("could not take back {}: {back}", part.to.display());
            stuck.push(part);
        }
    }
    if mode == Mode::Move {
        // What could not go back is where it went: the app follows it there.
        for part in stuck.iter().filter(|part| part.main) {
            if part.from == src {
                outcome.done.push((part.from.clone(), part.to.clone()));
            } else {
                outcome.riders.push((part.from.clone(), part.to.clone()));
            }
        }
    }
    let err = match stuck.first() {
        None => err,
        Some(part) => format!(
            "{err} – {} stayed at {}",
            file_label(&part.from),
            part.to.display()
        ),
    };
    outcome.failed.push((src.to_owned(), err));
}

fn file_label(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A RAW's or video's marks live in its XMP sidecar: it goes along with a rename. Its new name
/// is checked before (`sidecar_of` in `run_renames`).
fn carry_sidecar(mode: Mode, src: &Path, dest: &Path) -> Result<(), String> {
    let Some((from, to)) = sidecar_of(src, dest) else {
        return Ok(());
    };
    apply(mode, &from, &to)
}

fn verb(mode: Mode) -> &'static str {
    match mode {
        Mode::Copy => "copy",
        Mode::Move => "move",
        Mode::Rename => "rename",
    }
}

fn apply(mode: Mode, src: &Path, dest: &Path) -> Result<(), String> {
    match mode {
        Mode::Copy => copy_keeping_times(src, dest),
        Mode::Move | Mode::Rename => move_file(src, dest),
    }
}

/// Renames in the folder, step by step (`rename::order`): each photo with its rider and its
/// sidecar. A name taken meanwhile skips the photo – a rider's or a sidecar's name too (no
/// half pairs, no foreign marks); a rider that fails takes its photo back; a photo already
/// stepped aside under a temporary name goes back to its old one. Only what could not go back
/// is reported where it is (CER-92).
fn run_renames(
    sources: &[PathBuf],
    steps: &[Step],
    riders: &HashMap<PathBuf, PathBuf>,
    files: &FileLocks,
    progress: &Progress,
) -> Outcome {
    let mut outcome = Outcome::new(Mode::Rename);
    progress.start(sources.len(), 0);
    // Where each photo and its rider are now, and how many steps are still to come for it.
    let mut at: Vec<PathBuf> = sources.to_vec();
    let mut rider_at: Vec<Option<PathBuf>> =
        sources.iter().map(|src| riders.get(src).cloned()).collect();
    let mut left = vec![0usize; sources.len()];
    for step in steps {
        left[step.origin] += 1;
    }
    let mut given_up = vec![false; sources.len()];
    let taken = |to: &Path, from: &Path| {
        let file = to.exists() && !same_file(from, to);
        let sidecar = sidecar_of(from, to)
            .is_some_and(|(xmp, xmp_to)| xmp_to.exists() && !same_file(&xmp, &xmp_to));
        file || sidecar
    };
    for step in steps {
        let origin = step.origin;
        if given_up[origin] {
            continue;
        }
        progress.begin(&step.from, 0);
        let rider_dest = rider_at[origin]
            .as_deref()
            .map(|rider| rename::rider_to(rider, &step.to));
        let blocked = taken(&step.to, &step.from)
            || rider_at[origin]
                .as_deref()
                .zip(rider_dest.as_deref())
                .is_some_and(|(from, to)| taken(to, from));
        let mut result = if blocked {
            Err(None)
        } else {
            rename_with_sidecar(&step.from, &step.to, files).map_err(Some)
        };
        if result.is_ok()
            && let (Some(from), Some(to)) = (rider_at[origin].clone(), rider_dest)
        {
            match rename_with_sidecar(&from, &to, files) {
                Ok(()) => rider_at[origin] = Some(to),
                Err(err) => {
                    // No half pair: the photo back to where it was before this step.
                    if rename_with_sidecar(&step.to, &step.from, files).is_err() {
                        at[origin] = step.to.clone();
                    }
                    result = Err(Some(err));
                }
            }
        }
        if let Err(err) = result {
            given_up[origin] = true;
            // Stepped aside already: back to the old name.
            let source = &sources[origin];
            if at[origin] != *source && rename_with_sidecar(&at[origin], source, files).is_ok() {
                at[origin] = source.clone();
            }
            let old_rider = riders.get(source);
            if let (Some(now), Some(old)) = (rider_at[origin].clone(), old_rider)
                && now != *old
                && rename_with_sidecar(&now, old, files).is_ok()
            {
                rider_at[origin] = Some(old.clone());
            }
            match err {
                None => outcome.skipped.push(source.clone()),
                Some(err) => outcome.failed.push((source.clone(), err)),
            }
            // What could not go back is where it is: the app follows it there.
            if at[origin] != *source {
                outcome.done.push((source.clone(), at[origin].clone()));
            }
            if let (Some(now), Some(old)) = (&rider_at[origin], old_rider)
                && now != old
            {
                outcome.riders.push((old.clone(), now.clone()));
            }
            progress.finish(0);
            continue;
        }
        at[origin] = step.to.clone();
        left[origin] -= 1;
        if left[origin] == 0 {
            outcome
                .done
                .push((sources[origin].clone(), at[origin].clone()));
            if let (Some(from), Some(to)) = (riders.get(&sources[origin]), &rider_at[origin]) {
                outcome.riders.push((from.clone(), to.clone()));
            }
            progress.finish(0);
        }
    }
    outcome
}

/// One file to its new name in the same folder, its sidecar along; a sidecar that can't go
/// takes the file back.
fn rename_with_sidecar(from: &Path, to: &Path, files: &FileLocks) -> Result<(), String> {
    let held = files.hold_write(from);
    let result = fs::rename(from, to).map_err(|err| err.to_string());
    drop(held);
    if let Err(err) = &result {
        log::warn!("could not rename {}: {err}", from.display());
        return result;
    }
    log::info!("rename {} → {}", from.display(), to.display());
    if let Err(err) = carry_sidecar(Mode::Rename, from, to) {
        log::warn!("could not rename the sidecar of {}: {err}", from.display());
        let held = files.hold_write(to);
        if let Err(back) = fs::rename(to, from) {
            log::warn!("could not take back {}: {back}", to.display());
            return Ok(());
        }
        drop(held);
        return Err(err);
    }
    Ok(())
}

/// The same file under another case (`IMG.jpg` → `img.jpg` on Windows), which `exists`
/// reports as taken. Asked of the file system, not of the names: on a folder that tells case
/// apart `A.jpg` beside `a.jpg` is another photo. When it can't be told, the name is taken.
fn same_file(a: &Path, b: &Path) -> bool {
    same_file::is_same_file(a, b).unwrap_or(false)
}

fn copy_keeping_times(src: &Path, dest: &Path) -> Result<(), String> {
    let times = filetimes::Snapshot::capture(src).map_err(|err| err.to_string())?;
    fs::copy(src, dest).map_err(|err| err.to_string())?;
    times.restore(dest).map_err(|err| err.to_string())?;
    Ok(())
}

fn move_file(src: &Path, dest: &Path) -> Result<(), String> {
    match fs::rename(src, dest) {
        Ok(()) => Ok(()),
        Err(err) if different_volume(&err) => {
            copy_keeping_times(src, dest)?;
            // On the disk before the only other copy goes (a pulled card, a power cut). Write
            // access, not a write: Windows flushes only a handle that may write, and the dates
            // stay.
            fs::OpenOptions::new()
                .write(true)
                .open(dest)
                .and_then(|file| file.sync_all())
                .map_err(|err| err.to_string())?;
            fs::remove_file(src).map_err(|err| err.to_string())
        }
        Err(err) => Err(err.to_string()),
    }
}

/// Unix `EXDEV` is 18, Windows `ERROR_NOT_SAME_DEVICE` is 17.
fn different_volume(err: &io::Error) -> bool {
    matches!(err.raw_os_error(), Some(17) | Some(18))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::time::{Duration, SystemTime};

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cerno-transfer-{name}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_old(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        let old = SystemTime::now() - Duration::from_secs(86_400 * 30);
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(old))
            .unwrap();
        path
    }

    #[test]
    fn copy_keeps_the_original_and_its_modified_time() {
        let src_dir = temp_dir("copy-src");
        let dest_dir = temp_dir("copy-dest");
        let src = write_old(&src_dir, "a.jpg", b"photo");
        let modified = fs::metadata(&src).unwrap().modified().unwrap();

        let outcome = run(
            Mode::Copy,
            std::slice::from_ref(&src),
            &HashMap::new(),
            &dest_dir,
            &FileLocks::default(),
            &Progress::default(),
        );
        assert_eq!(outcome.done.len(), 1);
        assert!(outcome.skipped.is_empty() && outcome.failed.is_empty());
        assert_eq!(fs::read(&src).unwrap(), b"photo");
        let dest = &outcome.done[0].1;
        assert_eq!(fs::read(dest).unwrap(), b"photo");
        assert_eq!(fs::metadata(dest).unwrap().modified().unwrap(), modified);

        fs::remove_dir_all(&src_dir).unwrap();
        fs::remove_dir_all(&dest_dir).unwrap();
    }

    #[test]
    fn move_removes_the_source() {
        let src_dir = temp_dir("move-src");
        let dest_dir = temp_dir("move-dest");
        let src = write_old(&src_dir, "b.jpg", b"moved");

        let outcome = run(
            Mode::Move,
            std::slice::from_ref(&src),
            &HashMap::new(),
            &dest_dir,
            &FileLocks::default(),
            &Progress::default(),
        );
        assert_eq!(outcome.done.len(), 1);
        assert!(!src.exists());
        assert_eq!(fs::read(&outcome.done[0].1).unwrap(), b"moved");

        fs::remove_dir_all(&src_dir).unwrap();
        fs::remove_dir_all(&dest_dir).unwrap();
    }

    /// A RAW + JPG pair moves as one photo, the RAW's sidecar with it; when the RAW's name is
    /// taken at the destination, neither moves.
    #[test]
    fn a_pair_moves_whole_or_not_at_all() {
        let src_dir = temp_dir("pair-src");
        let dest_dir = temp_dir("pair-dest");
        let jpeg = write_old(&src_dir, "IMG_1.JPG", b"jpeg");
        let raw = write_old(&src_dir, "IMG_1.CR3", b"raw");
        write_old(&src_dir, "IMG_1.xmp", b"marks");
        let blocked_jpeg = write_old(&src_dir, "IMG_2.JPG", b"jpeg");
        let blocked_raw = write_old(&src_dir, "IMG_2.CR3", b"raw");
        write_old(&dest_dir, "IMG_2.CR3", b"someone else's");
        let riders = HashMap::from([
            (jpeg.clone(), raw.clone()),
            (blocked_jpeg.clone(), blocked_raw.clone()),
        ]);

        let outcome = run(
            Mode::Move,
            &[jpeg, blocked_jpeg.clone()],
            &riders,
            &dest_dir,
            &FileLocks::default(),
            &Progress::default(),
        );
        assert_eq!(outcome.done.len(), 1, "a pair is one photo");
        assert_eq!(outcome.riders.len(), 1);
        assert!(dest_dir.join("IMG_1.CR3").exists() && dest_dir.join("IMG_1.xmp").exists());
        assert!(!raw.exists());
        assert_eq!(outcome.skipped, std::slice::from_ref(&blocked_jpeg));
        assert!(
            blocked_jpeg.exists() && blocked_raw.exists(),
            "neither moved"
        );

        fs::remove_dir_all(&src_dir).unwrap();
        fs::remove_dir_all(&dest_dir).unwrap();
    }

    /// A pair whose RAW fails on the way takes its JPEG back, for a copy and a move; a RAW
    /// whose sidecar name is taken there stays with its JPEG – the marks lying there are
    /// another photo's (CER-92).
    #[test]
    fn a_pair_that_fails_halfway_goes_back() {
        for mode in [Mode::Copy, Mode::Move] {
            let src_dir = temp_dir("half-src");
            let dest_dir = temp_dir("half-dest");
            let jpeg = write_old(&src_dir, "IMG_1.JPG", b"jpeg");
            let gone = src_dir.join("IMG_1.CR3");
            let marked = write_old(&src_dir, "IMG_2.JPG", b"jpeg 2");
            let raw = write_old(&src_dir, "IMG_2.CR3", b"raw 2");
            write_old(&src_dir, "IMG_2.xmp", b"raw 2's");
            write_old(&dest_dir, "IMG_2.xmp", b"someone else's");
            let riders = HashMap::from([(jpeg.clone(), gone), (marked.clone(), raw.clone())]);

            let outcome = run(
                mode,
                &[jpeg.clone(), marked.clone()],
                &riders,
                &dest_dir,
                &FileLocks::default(),
                &Progress::default(),
            );
            assert!(
                outcome.done.is_empty() && outcome.riders.is_empty(),
                "{mode:?}"
            );
            assert_eq!(outcome.failed.len(), 1);
            assert_eq!(outcome.failed[0].0, jpeg);
            assert_eq!(outcome.skipped, std::slice::from_ref(&marked));
            assert!(jpeg.exists() && marked.exists() && raw.exists());
            assert_eq!(fs::read(src_dir.join("IMG_2.xmp")).unwrap(), b"raw 2's");
            assert_eq!(
                fs::read(dest_dir.join("IMG_2.xmp")).unwrap(),
                b"someone else's"
            );
            assert_eq!(fs::read_dir(&dest_dir).unwrap().count(), 1, "{mode:?}");

            fs::remove_dir_all(&src_dir).unwrap();
            fs::remove_dir_all(&dest_dir).unwrap();
        }
    }

    /// The same for a rename: a RAW that can't take its new name keeps the JPEG's old one,
    /// and a sidecar name already taken skips the photo.
    #[test]
    fn a_renamed_pair_that_fails_halfway_goes_back() {
        let dir = temp_dir("rename-half");
        let jpeg = write_old(&dir, "IMG_1.JPG", b"jpeg");
        let gone = dir.join("IMG_1.CR3");
        let raw = write_old(&dir, "IMG_2.CR3", b"raw 2");
        write_old(&dir, "IMG_2.xmp", b"raw 2's");
        write_old(&dir, "B.xmp", b"someone else's");
        let renames = vec![
            (jpeg.clone(), dir.join("A.JPG")),
            (raw.clone(), dir.join("B.CR3")),
        ];
        let riders = HashMap::from([(jpeg.clone(), gone)]);
        let sources: Vec<PathBuf> = renames.iter().map(|(from, _)| from.clone()).collect();
        let outcome = run_renames(
            &sources,
            &rename::order(&renames),
            &riders,
            &FileLocks::default(),
            &Progress::default(),
        );
        assert!(outcome.done.is_empty() && outcome.riders.is_empty());
        assert_eq!(outcome.failed.len(), 1);
        assert_eq!(outcome.skipped, std::slice::from_ref(&raw));
        assert!(jpeg.exists() && !dir.join("A.JPG").exists());
        assert!(raw.exists() && !dir.join("B.CR3").exists());
        assert_eq!(fs::read(dir.join("IMG_2.xmp")).unwrap(), b"raw 2's");
        assert_eq!(fs::read(dir.join("B.xmp")).unwrap(), b"someone else's");

        fs::remove_dir_all(&dir).unwrap();
    }

    /// A RAW's marks are in its sidecar: moving it takes `IMG_7.xmp` along; a JPEG's name twin
    /// is not its sidecar and stays.
    #[test]
    fn a_raw_takes_its_sidecar_along() {
        let src_dir = temp_dir("side-src");
        let dest_dir = temp_dir("side-dest");
        let raw = write_old(&src_dir, "IMG_7.CR2", b"raw");
        write_old(&src_dir, "IMG_7.xmp", b"<x:xmpmeta xmp:Rating='4'/>");
        let jpeg = write_old(&src_dir, "IMG_8.JPG", b"jpeg");
        write_old(&src_dir, "IMG_8.xmp", b"someone else's");

        let outcome = run(
            Mode::Move,
            &[raw, jpeg],
            &HashMap::new(),
            &dest_dir,
            &FileLocks::default(),
            &Progress::default(),
        );
        assert_eq!(outcome.done.len(), 2);
        assert_eq!(
            fs::read(dest_dir.join("IMG_7.xmp")).unwrap(),
            b"<x:xmpmeta xmp:Rating='4'/>"
        );
        assert!(!src_dir.join("IMG_7.xmp").exists());
        assert!(src_dir.join("IMG_8.xmp").exists(), "not the JPEG's");
        assert!(!dest_dir.join("IMG_8.xmp").exists());

        fs::remove_dir_all(&src_dir).unwrap();
        fs::remove_dir_all(&dest_dir).unwrap();
    }

    /// A video alone has `IMG_1.xmp`; where it lands beside a RAW of its name, that name is the
    /// RAW's – the video's marks become `IMG_1.MOV.xmp` and the RAW's stay as they were. A long
    /// name moves as one, in either order.
    #[test]
    fn a_video_never_lands_on_a_raw_sidecar() {
        let src_dir = temp_dir("video-src");
        let dest_dir = temp_dir("video-dest");
        let video = write_old(&src_dir, "IMG_1.MOV", b"video");
        write_old(&src_dir, "IMG_1.xmp", b"video's");
        write_old(&dest_dir, "IMG_1.CR3", b"raw");
        write_old(&dest_dir, "IMG_1.xmp", b"raw's");
        let both = [
            write_old(&src_dir, "IMG_2.MOV", b"video"),
            write_old(&src_dir, "IMG_2.CR3", b"raw"),
        ];
        write_old(&src_dir, "IMG_2.MOV.xmp", b"video 2's");
        write_old(&src_dir, "IMG_2.xmp", b"raw 2's");

        let outcome = run(
            Mode::Move,
            &[video, both[0].clone(), both[1].clone()],
            &HashMap::new(),
            &dest_dir,
            &FileLocks::default(),
            &Progress::default(),
        );
        assert_eq!(outcome.done.len(), 3);
        let read = |name: &str| fs::read(dest_dir.join(name)).unwrap();
        assert_eq!(read("IMG_1.xmp"), b"raw's", "untouched");
        assert_eq!(read("IMG_1.MOV.xmp"), b"video's");
        assert_eq!(read("IMG_2.MOV.xmp"), b"video 2's");
        assert_eq!(read("IMG_2.xmp"), b"raw 2's");
        assert_eq!(fs::read_dir(&src_dir).unwrap().count(), 0, "all moved");

        fs::remove_dir_all(&src_dir).unwrap();
        fs::remove_dir_all(&dest_dir).unwrap();
    }

    #[test]
    fn the_queue_knows_its_photos_until_the_outcome_is_collected() {
        let src_dir = temp_dir("involved-src");
        let dest_dir = temp_dir("involved-dest");
        let src = write_old(&src_dir, "d.jpg", b"photo");
        let mut queue = Queue::new(Arc::new(FileLocks::default()));
        assert!(queue.push(
            Mode::Move,
            vec![src.clone()],
            HashMap::new(),
            dest_dir.clone()
        ));
        assert_eq!(queue.involves(&src), Some(Mode::Move));
        let (mode, waiting) = queue.progress().unwrap();
        assert_eq!(
            (mode, waiting.files_total, waiting.files_done),
            (Mode::Move, 1, 0)
        );
        assert_eq!(queue.involves(&src_dir.join("other.jpg")), None);
        // Still waiting for rating writes: nothing runs, the photo stays involved.
        assert!(queue.kick(true, || {}));
        assert_eq!(queue.mode(), Some(Mode::Move));
        assert!(!queue.kick(false, || {}));
        let outcome = loop {
            if let Some(outcome) = queue.poll() {
                break outcome;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(outcome.done.len(), 1);
        assert_eq!(queue.involves(&src), None);
        assert_eq!(queue.progress(), None);
        assert!(!queue.is_busy());

        fs::remove_dir_all(&src_dir).unwrap();
        fs::remove_dir_all(&dest_dir).unwrap();
    }

    /// Every file counts once it is done – a skipped one too – so the bar reaches the end.
    #[test]
    fn progress_counts_files_and_bytes() {
        let src_dir = temp_dir("progress-src");
        let dest_dir = temp_dir("progress-dest");
        let a = write_old(&src_dir, "a.jpg", b"12345");
        let b = write_old(&src_dir, "b.jpg", b"123");
        fs::write(dest_dir.join("b.jpg"), b"taken").unwrap();
        let progress = Progress::new(2);
        assert_eq!(progress.snapshot().files_total, 2);
        assert_eq!(progress.snapshot().fraction(), 0.0);

        let outcome = run(
            Mode::Copy,
            &[a, b],
            &HashMap::new(),
            &dest_dir,
            &FileLocks::default(),
            &progress,
        );
        assert_eq!((outcome.done.len(), outcome.skipped.len()), (1, 1));
        let done = progress.snapshot();
        assert_eq!((done.files_done, done.files_total), (2, 2));
        assert_eq!((done.bytes_done, done.bytes_total), (8, 8));
        assert_eq!(done.current, None);
        assert_eq!(done.fraction(), 1.0);

        fs::remove_dir_all(&src_dir).unwrap();
        fs::remove_dir_all(&dest_dir).unwrap();
    }

    #[test]
    fn the_fraction_falls_back_to_files_without_bytes() {
        let snapshot = Snapshot {
            files_total: 4,
            files_done: 1,
            ..Snapshot::default()
        };
        assert_eq!(snapshot.fraction(), 0.25);
        assert_eq!(Snapshot::default().fraction(), 0.0);
    }

    /// Renames run in the folder: a pair takes one new name, the RAW's sidecar along; two
    /// photos swapping names go through a temporary name; a name taken by another file skips
    /// the photo and leaves it as it was.
    #[test]
    fn renames_keep_pairs_and_swap_names() {
        let dir = temp_dir("rename");
        let jpeg = write_old(&dir, "IMG_1.JPG", b"jpeg");
        let raw = write_old(&dir, "IMG_1.CR3", b"raw");
        write_old(&dir, "IMG_1.xmp", b"marks");
        let a = write_old(&dir, "a.jpg", b"a");
        let b = write_old(&dir, "b.jpg", b"b");
        let c = write_old(&dir, "c.jpg", b"c");
        write_old(&dir, "taken.jpg", b"someone else's");
        let renames = vec![
            (jpeg.clone(), dir.join("2026_08_23__191546.JPG")),
            (a.clone(), dir.join("b.jpg")),
            (b.clone(), dir.join("a.jpg")),
            (c.clone(), dir.join("taken.jpg")),
        ];
        let steps = rename::order(&renames);
        let sources: Vec<PathBuf> = renames.iter().map(|(from, _)| from.clone()).collect();
        let riders = HashMap::from([(jpeg.clone(), raw.clone())]);
        let outcome = run_renames(
            &sources,
            &steps,
            &riders,
            &FileLocks::default(),
            &Progress::default(),
        );
        assert_eq!(outcome.done.len(), 3);
        assert_eq!(outcome.skipped, vec![c.clone()]);
        assert_eq!(
            outcome.riders,
            vec![(raw.clone(), dir.join("2026_08_23__191546.CR3"))]
        );
        let read = |name: &str| fs::read(dir.join(name)).unwrap();
        assert_eq!(read("2026_08_23__191546.JPG"), b"jpeg");
        assert_eq!(read("2026_08_23__191546.CR3"), b"raw");
        assert_eq!(read("2026_08_23__191546.xmp"), b"marks");
        assert_eq!(read("a.jpg"), b"b", "swapped");
        assert_eq!(read("b.jpg"), b"a");
        assert_eq!(read("c.jpg"), b"c", "left as it was");
        assert_eq!(read("taken.jpg"), b"someone else's");
        assert!(!jpeg.exists() && !raw.exists());
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            names.iter().all(|name| !name.starts_with(".cerno-rename")),
            "no temporary name left: {names:?}"
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    /// A rename that changes case only: on a folder that tells case apart (Linux, or a Windows
    /// folder with case sensitivity on) `A.jpg` beside `a.jpg` is another photo, and `a.jpg` →
    /// `A.jpg` must leave both as they are; elsewhere it is the same file, which takes the new
    /// case. `CERNO_TEST_CASE_DIR` names an empty case-sensitive folder to run the first half
    /// on Windows (`fsutil file setCaseSensitiveInfo <dir> enable`).
    #[test]
    fn a_change_of_case_never_overwrites_another_file() {
        let dir = match std::env::var_os("CERNO_TEST_CASE_DIR") {
            Some(dir) => PathBuf::from(dir).join(format!("case-{}", std::process::id())),
            None => temp_dir("case"),
        };
        fs::create_dir_all(&dir).unwrap();
        let lower = write_old(&dir, "a.jpg", b"lower");
        let upper = dir.join("A.jpg");
        fs::write(&upper, b"upper").unwrap();
        let apart = fs::read(&lower).unwrap() == b"lower";
        let rename_to_upper = |from: &Path| {
            let renames = vec![(from.to_path_buf(), upper.clone())];
            run_renames(
                &[from.to_path_buf()],
                &rename::order(&renames),
                &HashMap::new(),
                &FileLocks::default(),
                &Progress::default(),
            )
        };
        if apart {
            println!("case-sensitive folder: two files stay two");
            let outcome = rename_to_upper(&lower);
            assert!(outcome.done.is_empty());
            assert_eq!(outcome.skipped, vec![lower.clone()]);
            assert_eq!(fs::read(&lower).unwrap(), b"lower");
            assert_eq!(fs::read(&upper).unwrap(), b"upper");
        } else {
            println!("case-insensitive folder: the case changes");
            let outcome = rename_to_upper(&lower);
            assert_eq!(outcome.done, vec![(lower.clone(), upper.clone())]);
            let names: Vec<String> = fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert_eq!(names, ["A.jpg"]);
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_existing_name_is_skipped() {
        let src_dir = temp_dir("skip-src");
        let dest_dir = temp_dir("skip-dest");
        let src = write_old(&src_dir, "c.jpg", b"new");
        let dest = dest_dir.join("c.jpg");
        fs::File::create(&dest).unwrap().write_all(b"old").unwrap();

        let outcome = run(
            Mode::Copy,
            std::slice::from_ref(&src),
            &HashMap::new(),
            &dest_dir,
            &FileLocks::default(),
            &Progress::default(),
        );
        assert!(outcome.done.is_empty());
        assert_eq!(outcome.skipped, vec![src]);
        assert_eq!(fs::read(&dest).unwrap(), b"old");

        fs::remove_dir_all(&src_dir).unwrap();
        fs::remove_dir_all(&dest_dir).unwrap();
    }
}
