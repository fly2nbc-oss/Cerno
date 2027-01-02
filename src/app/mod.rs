//! The window. `CernoApp` holds the state; each submodule adds the methods for one part of it:
//!
//! - `browse`: opening a folder, the view (sort, filter), moving through it
//! - `marks`: stars, rejection, colour labels
//! - `describe`: comment and keywords (the details panel's description tab)
//! - `files`: copy, move, delete with the countdown
//! - `deleted`: the deleted photos in `.originals` – shown through 🗑, put back with `Ctrl+Z`
//! - `editing`: straighten, crop, quarter turns, `Ctrl+Z`
//! - `gate`: one action at a time on a photo
//! - `exiftool`: ExifTool – found or not, its download, the offer
//! - `keys`: the keyboard
//! - `gamepad`: the gamepad's buttons
//! - `filter_mode`: the filter bar from the keyboard (`Ctrl+F`)
//! - `photos`: the photo area, compare mode, mouse zoom and pan
//! - `frame`: the layout and the bars around the photo
//! - `menu`: menus, help, settings, confirmations
//! - `panels`: which bars show, the language
//! - `notice`: messages over the photo
//! - `unsaved`: marks that could not be written – the info bar, their card, closing
//!
//! Drawing of the widgets themselves lives in `ui/`.

mod browse;
mod camera_filter;
mod camera_time;
mod cloud;
mod command;
mod crash;
mod deleted;
mod describe;
mod editing;
mod exiftool;
mod external;
mod faces;
mod files;
mod filter_aside;
mod filter_mode;
mod folders;
mod frame;
mod gamepad;
mod gate;
mod index_care;
mod keys;
mod keywords;
mod layer;
mod marks;
mod menu;
mod name_list;
mod notice;
mod pad_menu;
mod pairs;
mod panels;
mod photos;
mod pins;
mod pointer;
mod rename;
mod resume;
mod scenes;
mod selection;
mod show;
mod show_clips;
mod show_export;
mod target;
mod undo;
mod unsaved;
mod update;
mod video;

#[cfg(test)]
mod harness;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Key, ViewportCommand};

use crate::analysis::{Analyzer, ScoreBoard};
use crate::db::Db;
use crate::deletion::{self, DeleteQueue};
use crate::filelock::FileLocks;
use crate::i18n::{self, Lang};
use crate::loader::Loader;
use crate::paths;
use crate::rating::RatingWriter;
use crate::theme::tokens;
use crate::thumbs::Thumbs;
use crate::transfer::Queue as TransferQueue;
use crate::ui::overlays;
use crate::ui::{description, viewer};
use crate::view::{Media, PhotoFilter, SortKey, View, ViewOptions};

use notice::Notice;

/// Set once the hint about the aesthetics model has been shown. Before 0.10 the same key
/// meant "the download dialog was declined", which also ends the hint.
const CLIP_OFFER_SHOWN: &str = "clip_download_declined";

/// The smallest window: see `frame::MIN_WINDOW`.
pub(crate) use frame::MIN_WINDOW;

pub struct CernoApp {
    db: Arc<Db>,
    /// Who reads or writes which photo (writer, loader, copy/move, edit render).
    files: Arc<FileLocks>,
    thumbs: Arc<Thumbs>,
    board: Arc<ScoreBoard>,
    /// The folder's online-only photos (`crate::cloud`), shared with loader, thumbnails and
    /// analysis.
    cloud: Arc<crate::cloud::Cloud>,
    /// The hint while one is fetched, and its flag going once it was read.
    cloud_watch: cloud::CloudWatch,
    loader: Loader,
    analyzer: Analyzer,
    writer: RatingWriter,
    /// Deleted photos wait here, already hidden, until the countdown runs out.
    deletions: DeleteQueue,
    /// Copy or move of the photos the filter currently shows.
    transfers: TransferQueue,

    /// The open folder: its photos, subfolders, RAW + JPG pairs.
    folder: browse::Folder,
    /// The deleted photos of the folder, lying in `.originals`.
    deleted: deleted::Deleted,
    /// The pasted file-name list (*Filter ▸ By file list …*).
    name_list: name_list::NameList,
    /// The keyword filter's pick and the folder's vocabulary (*By keyword …*, suggestions).
    keywords: keywords::Keywords,
    /// Camera clocks set right in the open folder (*Camera time …*).
    camera_time: camera_time::CameraTime,
    /// The rename waiting or running is recorded for `Ctrl+Z` (not when it is the taking
    /// back).
    renaming_records: bool,
    /// Photos marked in Cerno alone (`V`, CER-74), as the index has them.
    pins: std::collections::HashSet<std::path::PathBuf>,
    /// The photos chosen for the next action on many (`S`, `Ctrl` + click; CER-89): never
    /// saved, ends with the folder.
    selection: selection::Selection,
    /// *Settings ▸ Data ▸ Index*: the check, compaction or repair running on a thread.
    index_care: index_care::IndexCare,
    /// What is shown, after sorting, filtering and hiding pending deletions.
    view: View,
    current: usize,
    options: ViewOptions,
    /// What the view was built from and with: the similar photo, Top N's pick, versions.
    browse: browse::Browse,

    /// The session's marks, what `Ctrl+Z` takes back, auto-advance.
    marks: marks::Marks,
    /// The comment and keyword being typed in the description tab.
    drafts: description::Drafts,
    /// The update check: its switch and what it found.
    updates: update::Updates,
    /// The decode size: the photo area, once it has kept its size.
    target: target::Target,
    /// How the photo area shows: compare, four-up, zoom, the check overlay, the grids.
    viewer: photos::Viewer,
    /// Which bars show, and the details panel's stage and tab.
    bars: panels::Bars,
    /// The filter bar from the keyboard (`Ctrl+F`): its frame, while the mode is on.
    filter_mode: filter_mode::FilterMode,
    /// The left bar's folder tab and its mode (`Ctrl+F9`, CER-88).
    folder_tab: folders::FolderTab,
    /// What lies over the window: the help page, the list beside a menu bar row or a card.
    layer: layer::Layer,
    /// The menu bar's groups, its keyboard and its counts.
    menu_bar: menu::MenuBar,
    /// `Tab` and `Ctrl+Tab` taken out of egui's input (`raw_input_hook`).
    pressed: keys::Pressed,
    /// When the language was last switched (the flag shows for a moment).
    language_flash: Option<Instant>,
    /// Message over the photo; hints fade, errors wait for Esc or a click.
    notice: Option<Notice>,
    /// ExifTool: found or not, its download (Windows).
    exiftool: exiftool::ExifToolSetup,
    /// When the process started and the first frame and photo showed.
    startup: Startup,
    /// The notice that the mark writer stopped was shown (`poll_background`).
    writer_stopped_told: bool,
    /// Marks that could not be written: what the hint told, the card's try, closing.
    unsaved: unsaved::Unsaved,
    /// Edit elsewhere: the remembered program, the system's programs, the watched photos.
    external: external::External,
    /// Straighten, crop and turns: the open session, the encoding thread, the writer's work.
    edits: editing::Edits,
    /// The video playing in the single view, its volume, the details panel's probe.
    videos: video::Videos,
    /// The resting mouse pointer in full screen (CER-90).
    pointer: pointer::Pointer,
    /// The gamepad: its reader, the buttons held, its setting (CER-93).
    gamepad: gamepad::Gamepad,
    /// The photo show (`T`): what it remembers, and the one running.
    show: show::Show,
    /// After a run that ended badly: the card, and the aesthetics models on the CPU.
    crash: crash::Crash,
}

/// The start, for the start-up log lines; ExifTool, the system's programs and the update check
/// wait for the first photo.
struct Startup {
    /// Process start.
    started: Instant,
    logged_first_frame: bool,
    /// When the first photo was drawn; ExifTool starts a little later.
    first_photo: Option<Instant>,
    /// The last step to another photo in the single view (`go_to`): its view index and when.
    /// The `browse:` log line says how long it took until that photo was drawn.
    step: Option<(usize, Instant)>,
}

/// What `assemble` takes from outside: the index and the parts that write or delete files,
/// look for ExifTool or read a gamepad – the tests pass harmless ones (`harness`).
struct Parts {
    db: Arc<Db>,
    /// The index could not be opened (`db` is then in memory).
    notice: Option<Notice>,
    remover: deletion::Remover,
    writer: fn(egui::Context, Arc<Db>, Arc<FileLocks>) -> RatingWriter,
    exiftool: fn() -> exiftool::ExifToolSetup,
    gamepad: gamepad::Start,
}

impl CernoApp {
    /// Runs before the window exists (see `main`): opening the start folder here lets the first
    /// decode overlap with the GPU and window set-up.
    pub fn new(ctx: &egui::Context, start_path: Option<PathBuf>, started: Instant) -> Self {
        let ctx = ctx.clone();
        keys::keep_zoom_keys(&ctx);
        i18n::set(i18n::system_default());
        let mut notice = None;
        let db = paths::database_path()
            .and_then(|path| Db::open(&path))
            .unwrap_or_else(|err| {
                log::error!("index database: {err:#}");
                notice = Some(Notice::error((i18n::t().db_unavailable)(&format!(
                    "{err:#}"
                ))));
                // SQLite in memory needs no file; it fails only without memory.
                #[allow(clippy::expect_used)]
                Db::open_in_memory().expect("in-memory SQLite")
            });
        if let Some(lang) = db.setting("language").and_then(|c| Lang::from_code(&c)) {
            i18n::set(lang);
        }
        let parts = Parts {
            db: Arc::new(db),
            notice,
            remover: deletion::set_aside,
            writer: RatingWriter::new,
            exiftool: exiftool::ExifToolSetup::new,
            gamepad: crate::gamepad::Reader::start,
        };
        let mut app = Self::assemble(&ctx, parts, started);
        if let Some(path) = start_path {
            app.open(&ctx, &path);
        }
        app
    }

    /// Everything after the index is open and the language set; the tests build the app here
    /// with an index in memory and no writer thread (`harness`).
    fn assemble(ctx: &egui::Context, parts: Parts, started: Instant) -> Self {
        let ctx = ctx.clone();
        let Parts {
            db,
            notice,
            remover,
            writer,
            exiftool,
            gamepad,
        } = parts;
        let updates = update::Updates::new(&db);
        let pins = pins::load(&db);
        let viewer = photos::Viewer::restore(&db);
        let files = Arc::new(FileLocks::default());
        let thumbs = Arc::new(Thumbs::new(ctx.clone(), Arc::clone(&db)));
        let cloud = Arc::new(crate::cloud::Cloud::default());
        thumbs.set_cloud(Arc::clone(&cloud));
        let board = Arc::new(ScoreBoard::default());

        let filter = db
            .setting("filter")
            .map(|s| PhotoFilter::from_stored(&s))
            .unwrap_or_default();
        let options = ViewOptions {
            sort: db
                .setting("sort")
                .and_then(|s| SortKey::from_id(&s))
                .unwrap_or(SortKey::Name),
            filter,
            similar: false,
            media: db
                .setting("media")
                .and_then(|m| Media::from_id(&m))
                .unwrap_or_default(),
            top: None,
            hide_rejected: db.setting("hide_rejected").as_deref() == Some("1"),
            name_list: false,
            keywords: false,
            camera: None,
            selected: false,
        };
        let marks = marks::Marks::restore(&db);
        let folder = browse::Folder::restore(&db);
        let bars = panels::Bars::restore(&db);
        let menu_bar = menu::MenuBar::restore(&db);
        let external = external::External::restore(&db);
        let videos = video::Videos::restore(&db);
        let target = target::Target::restore(&db);
        let gamepad = gamepad::Gamepad::restore(&db, gamepad);
        let show = show::Show::restore(&db);
        let crash = crash::Crash::restore(&db, crate::crashlog::last_run());

        Self {
            loader: Loader::new(
                ctx.clone(),
                target.start,
                Arc::clone(&thumbs),
                Arc::clone(&files),
                Arc::clone(&cloud),
            ),
            analyzer: Analyzer::new(
                ctx.clone(),
                Arc::clone(&db),
                Arc::clone(&board),
                Arc::clone(&thumbs),
                Arc::clone(&files),
                Arc::clone(&cloud),
            ),
            writer: writer(ctx.clone(), Arc::clone(&db), Arc::clone(&files)),
            deletions: DeleteQueue::new(remover),
            transfers: TransferQueue::new(Arc::clone(&files)),
            db,
            files,
            thumbs,
            board,
            cloud,
            cloud_watch: cloud::CloudWatch::default(),
            folder,
            deleted: deleted::Deleted::default(),
            name_list: name_list::NameList::default(),
            keywords: keywords::Keywords::default(),
            camera_time: camera_time::CameraTime::default(),
            renaming_records: false,
            pins,
            selection: selection::Selection::default(),
            index_care: index_care::IndexCare::default(),
            view: View::default(),
            current: 0,
            options,
            browse: browse::Browse::default(),
            marks,
            drafts: description::Drafts::default(),
            updates,
            target,
            viewer,
            bars,
            filter_mode: filter_mode::FilterMode::default(),
            folder_tab: folders::FolderTab::default(),
            layer: layer::Layer::None,
            menu_bar,
            pressed: keys::Pressed::default(),
            language_flash: None,
            notice,
            exiftool: exiftool(),
            startup: Startup {
                started,
                logged_first_frame: false,
                first_photo: None,
                step: None,
            },
            writer_stopped_told: false,
            unsaved: unsaved::Unsaved::default(),
            external,
            edits: editing::Edits::default(),
            videos,
            pointer: pointer::Pointer::default(),
            gamepad,
            show,
            crash,
        }
    }

    /// Runs a key or menu command. A panic in it – where 1.0–1.3.1 ended – becomes a notice
    /// instead of the end of Cerno; the panic hook has written `crash.log` by then. A rebuilt
    /// view makes whole what the command left half done.
    fn guarded(&mut self, ctx: &egui::Context, what: &str, command: impl FnOnce(&mut Self)) {
        let finished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| command(self)));
        if finished.is_err() {
            log::error!("{what} failed; Cerno goes on");
            self.notice = Some(Notice::error(i18n::t().internal_error));
            let current = self.view.get(self.current).cloned();
            self.rebuild_view(ctx, current);
        }
    }

    /// Results from the background: deletions, copy/move, edits, new analysis marks and a
    /// finished "Delete models".
    fn poll_background(&mut self, ctx: &egui::Context) {
        self.process_deletions(ctx);
        self.poll_deleted(ctx);
        self.poll_raw_marks();
        self.poll_faces();
        self.poll_transfer(ctx);
        self.poll_external(ctx);
        self.poll_edits();
        self.poll_exiftool(ctx);
        self.poll_editors(ctx);
        self.ask_about_crash();
        self.poll_updates(ctx);
        self.poll_gamepad(ctx);
        self.poll_export(ctx);
        self.poll_unsaved(ctx);
        self.poll_index_care(ctx);
        self.watch_cloud();
        if !self.writer_stopped_told && self.writer.stopped() {
            self.writer_stopped_told = true;
            self.notice = Some(Notice::error(i18n::t().writer_stopped));
        }
        self.refresh_marks(ctx);
        if let Some(removal) = self.analyzer.take_removal() {
            self.notice = Some(match removal {
                Ok(()) => Notice::hint(i18n::t().models_deleted),
                Err(err) => Notice::error(err),
            });
        }
        if let Some(download) = self.analyzer.take_download() {
            let t = i18n::t();
            self.notice = Some(match download {
                Ok(()) => Notice::hint(t.models_downloaded),
                Err(err) => Notice::error((t.download_failed)(&err)),
            });
        }
    }
}

impl CernoApp {
    /// One frame: background results, keys, the bars, the photo and what lies over it.
    fn run_frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let window = ui.max_rect();
        if !self.startup.logged_first_frame {
            self.startup.logged_first_frame = true;
            // Fill the work area of the monitor the window is on. Maximized stays on one
            // screen; F11 is the separate fullscreen switch.
            ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
            log::info!(
                "start-up: first frame after {} ms",
                self.startup.started.elapsed().as_millis()
            );
        }
        self.poll_background(&ctx);
        if self.show_runs() {
            self.handle_gamepad(&ctx, window, &[]);
            self.guarded(&ctx, "photo show", |app| app.run_show(ui, window));
            return;
        }
        self.sync_scene_order(&ctx);

        let layout = self.take_layout(window);
        // The grid shows no photo, so it keeps the decode size.
        if !self.viewer.grid {
            let areas = self.photo_areas(layout.area);
            self.update_target(&ctx, &areas);
        }
        // The grid shows no photo: zoom keys go to its cell size, not to a hidden photo. A
        // video has no frame here either: it is not zoomed.
        let frames: Vec<viewer::Frame> = if self.viewer.grid {
            Vec::new()
        } else {
            self.slots(layout.area)
                .iter()
                .filter(|slot| slot.zooms() && !self.slot_is_video(slot))
                .filter_map(|slot| self.frame_of(&ctx, slot))
                .collect()
        };
        self.apply_face_zoom(&frames);
        self.aim_gamepad_zoom(&ctx, &frames);
        self.guarded(&ctx, "key", |app| app.handle_keys(&ctx, &frames));
        self.menu_bar.fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        self.handle_gamepad(&ctx, window, &frames);
        self.sync_scene_order(&ctx);
        self.update_video(&ctx);
        // A key may have opened an online-only photo: its hint in this frame.
        self.watch_cloud();
        // Again: a key can empty the view (a mark took the last photo the filter showed), and
        // the bars of the old layout would then draw cells of photos that are gone.
        let layout = self.take_layout(window);

        ui.painter().rect_filled(window, 0.0, tokens::CANVAS);
        self.draw_centre(ui, layout.area);
        if let Some(rect) = layout.filmstrip {
            self.draw_filmstrip(ui, rect);
        }
        if let Some(rect) = layout.info {
            self.draw_info_bar(ui, rect, layout.details, layout.toolbar.is_some(), &frames);
        } else {
            self.draw_corner_buttons(ui, window);
        }
        if let Some(rect) = layout.toolbar {
            self.draw_toolbar(ui, rect);
        }
        if let Some(rect) = layout.side_bar {
            self.draw_left_bar(ui, rect, &frames);
        }
        // Hints, countdown and progress stay clear of the details panel over the photo.
        self.draw_messages(ui, self.uncovered(layout.area));
        self.draw_overlays(&ctx, window, &frames);
        let flash = if !self.folder_open() {
            window
        } else {
            self.uncovered(layout.area)
        };
        self.draw_language_flash(&ctx, flash);
        overlays::drop_hint(ui, window);
        self.hide_resting_pointer(&ctx, self.uncovered(layout.area));
    }
}

impl eframe::App for CernoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.run_frame(ui);
    }

    /// `Tab` toggles the details panel, `Ctrl+Tab` steps through its tabs. egui would move
    /// keyboard focus to the next widget with `Tab` – and `Space` would then click that widget
    /// – so it never reaches egui.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        // `Ctrl+Tab` always: it also leaves a field of the description tab.
        raw_input.events.retain(|event| match event {
            egui::Event::Key {
                key: Key::Tab,
                pressed,
                repeat,
                modifiers,
                ..
            } if modifiers.command && !modifiers.alt => {
                if *pressed && !*repeat {
                    self.pressed.details_cycles.push(modifiers.shift);
                }
                false
            }
            _ => true,
        });
        // While a comment or keyword is being typed, `Tab` belongs to the field.
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        raw_input.events.retain(|event| match event {
            egui::Event::Key {
                key: Key::Tab,
                pressed,
                repeat,
                modifiers,
                ..
            } => {
                if *pressed && !*repeat && !modifiers.command && !modifiers.alt {
                    self.pressed.tabs.push(modifiers.shift);
                }
                false
            }
            _ => true,
        });
    }

    /// eframe drops the app right after this, and only then the window: until every service has
    /// stopped (`Drop` of the analysis, the loader …), the window stays on screen, frozen.
    /// Marks that could not be written were tried once more before (`poll_unsaved`, while the
    /// window still answered); those still not written are only logged now.
    fn on_exit(&mut self) {
        let started = Instant::now();
        // Where the folder was left (CER-84), kept below once a rename still running is through.
        let mut left = self.left_here();
        // A running ExifTool download stops; its `.part` waits for the next attempt.
        self.exiftool.cancel();
        // A rating given right before closing must still reach the file, and a deletion that
        // wasn't undone is carried out. A confirmed edit encodes first, then the writer
        // applies it.
        if let Some(thread) = self.edits.thread.take() {
            let _ = thread.join();
        }
        // A comment still in its field is written with the rest.
        self.commit_comment();
        // A playing video keeps its file open: closed before anything moves it.
        self.stop_video();
        self.stop_show_for_exit();
        self.wait_for_videos(Duration::from_secs(2));
        self.writer.shutdown();
        for outcome in self.transfers.finish_now() {
            self.retarget_moved(&outcome);
            // The current photo renamed right before closing is kept by its new name.
            if outcome.mode == crate::transfer::Mode::Rename
                && let Some((_, at)) = &mut left
                && let Some((_, dest)) = outcome.done.iter().find(|(src, _)| *src == at.path)
            {
                at.path = dest.clone();
            }
        }
        // One row (CER-84); the flush above and the deletion below keep their order.
        if let Some((dir, at)) = &left {
            self.keep_position(dir, at);
        }
        // Photos that were really set aside teach For you, as during the session.
        for (path, aside) in self.deletions.finish_now().deleted {
            self.forget_deleted(&path, &aside);
        }
        self.finish_restores();
        log::info!(
            "exit: marks, copies and deletions done after {} ms",
            started.elapsed().as_millis()
        );
        // Last: a run that got here ended as it should (`crashlog`).
        self.crash_clean_exit();
        crate::crashlog::clean_exit();
    }
}
