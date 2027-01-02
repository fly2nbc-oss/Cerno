# AGENTS.md

Guidance for AI coding agents (Claude Code, Codex, Cursor, Copilot …) and for people working on this repository. `CLAUDE.md` only imports this file; personal notes go into the untracked `CLAUDE.local.md`.

Cerno (Latin *cerno* – "I sift, discern, see clearly") is a **pure-Rust desktop photo viewer and culling tool** for Windows and Linux: switch between photos instantly, rate them from the keyboard, zoom to 100 %, sort/filter by automatic sharpness and aesthetics scores. UI is **egui/eframe on wgpu** – no WebView. The parent mono-repo `../CLAUDE.md` covers shared conventions; this file covers Cerno specifics. Details and history of each decision are in `CHANGELOG.md` and the git history of this file.

## Standards

This project follows the latest versions of three documents in the parent folder
(outside this repository): `repo_standard_v*.md` (setup, docs, CI, release),
`ui_design_system_v*.md` (UI, where the project has one) and the quality kit's
`QUALITY.md` (checks and coverage; Cerno has not adopted the kit's scripts yet – its checks
are the CI jobs below). Read them before changing
those areas; where this file says something different, this file wins.

Cerno's deliberate differences from the repo standard: no Dependabot (there is no pull-request flow; actions are bumped by hand, see *Actions pinned by commit*), `cargo audit` instead of `cargo deny`, and the `stable` toolchain instead of a `rust-toolchain.toml`.

## Commands

```bash
cargo run --release --features heic,video -- <folder-or-image>   # deps are opt-level 3 even in debug
cargo fmt --all -- --check
cargo clippy --all-targets --features heic,video -- -D warnings  # also run once without features
cargo test --features heic,video
cargo test natural_order                                   # single test
CERNO_TEST_HEIC=<file.heic> cargo test --features heic -- --ignored --nocapture heic   # HEIC decode + rating round trip
```

- On Windows `cargo` lives in `%USERPROFILE%\.cargo\bin`.
- `--features video` needs GStreamer. Windows: `pwsh packaging/windows/install-gstreamer.ps1` once (pinned MSVC build, per user), then set `PKG_CONFIG`, `PKG_CONFIG_PATH` – and `PATH` for `cargo test` – as its help text shows. Linux (every build needs `libudev-dev`, for gamepads): `apt install libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev gstreamer1.0-plugins-base gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav`.
- The release build puts `DirectML.dll` next to `target\release\cerno.exe`; a `heic` build also `heif.dll`, `libde265.dll` and `licenses/` (`build.rs`). Copy them along with the exe. `build.rs` also embeds `assets/icon.ico` and version info (`winresource`, needs the Windows SDK's `rc.exe`).
- Unit tests live in-module (`#[cfg(test)]`); fixture `tests/fixtures/tiny.jpg`. `rating::tests::writes_stars_and_keeps_file_dates` is a real ExifTool round trip and **silently skips without ExifTool on `PATH`** – make sure it ran before trusting a write-path change.
- `pwsh tools/measure_startup.ps1` / `tools/measure_exit.ps1` time start and exit (never on the live data folder).

**HEIC on Windows** needs libheif from vcpkg in `target/vcpkg`, dynamic triplet `x64-windows`; `.cargo/config.toml` sets `VCPKGRS_DYNAMIC=1` (without it `build.rs` aborts). A tree once built against `x64-windows-static-md` needs `cargo clean -p libheif-sys`. `cargo vcpkg build` fails at bootstrap on current Rust, so finish by hand:

```bash
cargo install cargo-vcpkg && cargo vcpkg build     # clones target/vcpkg, then fails at bootstrap
target\vcpkg\bootstrap-vcpkg.bat -disableMetrics
target\vcpkg\vcpkg.exe install "libheif[core,libde265]:x64-windows"
cargo clean -p libheif-sys
cargo build --release --features heic
```

- The pin is `[package.metadata.vcpkg] rev` in `Cargo.toml` (libheif 1.23.7, libde265 1.1.3). Since libheif 1.23.6 the HEVC decoder is the port feature `libde265`: `libheif[core]` alone opens every HEIC and decodes none, so `build.rs` stops when `libde265.dll` is missing.
- Raising the pin: update its comment and `licenses/heic.txt`; CI's cache key follows the rev. Locally: `git -C target/vcpkg fetch --depth 1 https://github.com/microsoft/vcpkg <rev>`, `git -C target/vcpkg checkout FETCH_HEAD`, bootstrap, `vcpkg.exe remove --outdated --recurse`, install, `cargo clean -p libheif-sys`, build. `heif.dll` has no version resource – the HEIC test prints the loaded version.

**Packages** (what CI's `package-windows` / `package-linux` run after the HEIC release build):

```bash
pwsh packaging/windows/build.ps1   # dist/windows: Cerno\ folder, cerno_<v>_x64-portable.zip, cerno_<v>_x64-setup.exe
packaging/linux/build.sh           # dist/linux: cerno_<v>_amd64.deb, cerno_<v>_x86_64.AppImage (Ubuntu 24.04 only)
```

`build.ps1` needs `cargo install cargo-packager --version 0.11.8 --locked` and Visual Studio C++ tools (Build Tools have no `VC\Redist`: pass `-CrtDir` with `msvcp140*.dll` / `vcruntime140*.dll`). `build.sh` needs `cargo-deb`, `patchelf`, `libheif-plugin-libde265`, `zsync`. `packaging/windows/test-installer.ps1` installs over `%LOCALAPPDATA%\Cerno` – **CI only, never on the author's machine.**

## Product decisions (settled – build on them, don't re-propose alternatives)

### Platform, formats, files
- **Pure Rust + egui/eframe (wgpu)** instead of Tauri: WebViews can't show HEIC, WebKitGTK is slow. Decode once → GPU texture.
- **Formats**: JPEG + HEIC (`libheif-rs`, feature `heic`; vcpkg on Windows, system libheif ≥ 1.17 on Linux); PNG/TIFF/WebP/BMP/GIF (first frame) via `image`; **RAW** shows its largest embedded JPEG preview (`raw::preview`, no development – the UI says *RAW preview*, warns below `raw::SMALL_PREVIEW_PX`, decided by `Format::is_raw`); **video** shows the frame at 1 s from GStreamer helper processes that stay open (`cerno --frames`, `video.rs` → `frames::grab`) and plays inside Cerno with sound (`playback/`, `Space`). No ffmpeg. Videos get no analysis and no index row. **Only JPEG can be edited** (`Blocked::NotJpeg`).
- **Marks of proprietary RAW (not DNG), BMP and video go into an XMP sidecar** (`IMG_1.xmp`, or `IMG_1.MOV.xmp` when a RAW shares the stem – `sidecar::path_of`, `sidecar::moved`), created on first write, never overwritten; once it exists it replaces the file's own marks (`metadata::with_sidecar`), so the first write carries all marks (`write_marks`, `fresh`). Delete/copy/move take the sidecar along.
- **RAW + JPG are one photo** (setting, on by default): exactly one RAW/DNG and one JPEG of the same stem pair (`pairs::pair_up`); the JPEG shows, marks go into both (`app/pairs.rs`), copy/move/delete/`Ctrl+Z` take both, edits change the JPEG only. Differences in the RAW sidecar are shown (`pair_note`), never aligned silently. The analysis never sees the RAW. A Lightroom sidecar keeps its development and foreign namespaces.
- **Live Photos are one photo** (*Settings ▸ Photos ▸ Live Photos as one photo*, on by default, `live_photo_pairs`; CER-73, the user's decisions of 2026-11-22): a HEIC or JPEG and a `.MOV` of the same stem in one folder pair when the clip is a Live Photo's – Apple's content identifier in `moov/meta`, or at most `quicktime::LIVE_MAX` (4 s) – read from box headers only (`quicktime.rs`, no crate); a real video never pairs, and beside a RAW pair the clip stays apart (one companion per photo). `pairs::Pairs` knows the kind (`raw` / `motion`): the clip rides along like a RAW for copy, move, delete, put back, reveal and rename, but **marks go into the picture only** (`rate_companion` and its siblings use `Pairs::raw`). Badge `LIVE`; `Space` in the single view plays the clip once over the picture, as on a video (`current_live`, `play_live`; the picture shows again at its end); `Shift+Space` and the arrows move on – the user's choice of 2026-11-22 (first `Enter`, changed for one rule with videos). No conversion, no merging, no Android motion photos.
- **Only rating, colour label, comment and keywords are written into the photo** (`xmp:Rating` 1–5 or −1 = rejected; `xmp:Label` English names; comment/keywords via ExifTool MWG tags). Scores, thumbnails, embeddings, capture time live in the SQLite index under the app data dir – never in or next to photos, except the hidden `.originals` folder. AI scores never set stars or labels. Unknown label strings are left alone.
- **Pins** (UI: German *Vormerken*, English *Pin* – never "mark", which means stars/labels/reject; `V` toggles, `Shift+V` pins and moves on; CER-74, the user's decisions of 2026-11-22): a pre-selection never written into a file – table `pins` in the index only (`db/pins.rs`), so it survives a restart; `retarget_path`, `record_deletion` and `record_restore` carry it along, and `CernoApp::pins` is reloaded after moves, renames, deletions and putting back (`reload_pins`). Gated by `Change::Pin` (no ExifTool needed; a photo moved, renamed or deleted takes none). Lucide `pin` on the cell (`CellInfo::marked` – `pinned` is compare mode's left photo) and in the info bar; filter box `FilterKind::Pinned`, a group of its own first in the bar (`V` in the filter mode); `Ctrl+Z` (`undo::Entry::Pin`); *Pinned ▸ Unpin all* or `Ctrl+Shift+V` with a confirmation card (with nothing pinned only a notice). **Collection** (*Pinned ▸ Show collection* or `Alt+V`, `open_pins`; CER-81, the user's decision of 2026-12-06: the menu rows stay and show the keys, the pin box's tooltip names them; `Shift+V` stays "pin and move on", `Ctrl+V` alone never arrives – egui-winit makes it a paste): the pinned files still there go through `take_library` like a folder (`Folder::collection`, `dir` = their common folder or `None` across drives, then names show whole); RAWs/clips of the same stem are looked for beside them (`pins::companions`) and paired as usual. Camera time, the 🗑 scan and `Ctrl+U` are greyed out (`pins_folder_only`); unpinning removes the photo at once (`collect_member`), a move gathers the collection again; switching it off goes back to the photo or folder it was opened from (`Folder::before_pins`), and so does *Unpin all* inside it (CER-92), opening a folder ends it too; a move gathers it again (`gather_pins`); nothing is saved.
- **Selection** (UI: German *Auswahl*, English *Selection*; CER-89, the owner's choice A of 2026-12-20 with E1–E6 as recommended in the review): the photos chosen for the next action on many – kept nowhere (`app/selection.rs`, `CernoApp::selection`), it ends when another folder or the collection opens (`take_library`; the same folder opened again keeps what is still there). `S` selects or lets go (never moves on), `Shift+S` selects and moves on, `Ctrl+A` every photo shown, `Ctrl` + click a cell in or out, `Shift` + click the cells from the last one clicked while the current photo stayed, else from the current photo, as in the Explorer (`cell_click`, `Selection::anchor_for`; the current photo never moves – a plain click does what it always did); a drag in the grid or the scenes – between the cells or on one – draws a frame that adds what it touches to the selection, and a click between the cells clears it (the owner's decisions of 2026-12-20; `ui::marquee`, `CernoApp::marquee`; a press that doesn't go past egui's drag threshold stays a click; the view scrolls near its edges); a deleted photo takes none. While a photo of the folder is selected (`has_selection` – one moved away or set aside no longer counts) copy, move, delete and *Rename shown* take the selected photos **the view shows** (`bulk_targets`) – `Del` too while one of them shows (`delete_current` → `delete_selection`, the owner's decision E1 of 2026-12-21, CER-92; the Edit tab's *Delete* is `Command::DeletePhoto`, the photo shown alone), `F2` stays with the photo shown; selected ones a filter hides are left alone and named in the rows (the group's title *Selection · 3 · 1 hidden*); after a copy the selection stays. A tick in the accent's circle and a thin accent line inside the cell (`CellInfo::selected` – the frame outside stays the current photo's), the count in the info bar (a click clears), box *Selected* before the pin group (`ViewOptions::selected`, `Slot::Selected`, `S` in the filter mode; greyed out with nothing selected; never saved), *Select all shown / Clear selection / Pin* in the menu's first group; `Esc` clears it last in its chain. Not in `Ctrl+Z`, never written into a file or the index.
- **Crop and straighten is one tool on `R`** (since 1.16, the user's decision of 2026-11-22; `S` is free): one session (`editing::Tool`) holds the fine angle and the frame; the preview turns the photo scaled to cover its own frame (`edit::cover_scale`), so the frame lies in the turned photo's pixels, and `edit::render_edit` turns, then cuts out, then encodes once. Wheel or `,` / `.` turn (Shift finer), arrows move the frame, `+`/`−` size, `A` ratio, `X` landscape/portrait.
- **Crop and straighten and quarter turns change the file and keep the original**: before the first edit the file is copied into `.originals` beside it (`originals::keep`, table `backups`); no copy → no edit. Only the first original is kept; `Ctrl+Z` writes it back in place, then the current marks. **Deleting moves the photo into `.originals`** (`originals::set_aside`, no trash). Originals follow moves (`originals::follow`). Only files directly in the photo's own `.originals` (or legacy `data/backups`) are touched (`originals::allowed`). Turns change EXIF orientation only; straighten/crop re-encode at q95, 4:4:4, with the ICC profile.
- **ExifTool writes every mark**. The Windows packages carry the pinned official package beside `cerno.exe` (`exiftool.exe` + `exiftool_files`, packed by `build.ps1` from `tools::EXIFTOOL`; the owner's decision of 2027-01-01, after SourceForge dropped the pinned 13.59 and the download answered 404); without it (a dev build, deleted) Windows downloads the same package on request (via `download.rs`, into `data/tools/exiftool`). SourceForge keeps only the last few versions: check the pin before each release, CI caches the zip by version. Linux takes it from the distribution (`system::exiftool_install_command`). **Without ExifTool or older than 12.24, every mark and edit is greyed out with the reason** (`Blocked::NoExifTool` / `ExifToolOld` / `ExifToolLoading`, `app/exiftool.rs`); viewing, delete, copy, move still work.
- **Marks not written are kept, not lost**: a failed write keeps its marks in `rating::unsaved` with the error, retries after 5 s / 30 s / 2 min, then on folder open, the card's *Try again*, before copy/move/delete of that photo (`retry_before`) and at exit. The info bar shows `⚠ n marks not saved` (`ui/unsaved.rs`). A failed write releases its hold with `Held::unchanged()` (no generation bump). Not kept across restarts.
- **File dates must never change**: ExifTool with `-P -overwrite_original_in_place`, and `filetimes.rs` snapshots and restores mtime/creation time around every write.
- **Renaming** (`F2` the current photo, `Shift+F2` every photo shown; the user's decisions of 2026-11-22): a card offers four patterns – *Standard* `2026_08_23__191546` (the author's own, ≈ 54 000 files), *Dropbox / OneDrive* `2026-08-23 19.15.46`, *Android / Samsung* `20260823_191546`, *Date, text, counter* `2026-08-23_Roadtrip_001` (text = folder name to start with, counter in capture order) – chosen with `↑`/`↓` or `F1`–`F4` (function keys type nothing into the name field); one photo's name can be typed over (`rename::check`: Windows' forbidden characters, reserved names, a dot or space at the end), several show *old → new*, the new name in `ACCENT_STRONG`. The time is the corrected capture time (`Facts::taken_ms`, camera offsets added), for a photo the analysis hasn't reached yet read from the file itself (`capture_time_of`: EXIF, a video's QuickTime date) – the file's modification date (local time, `metadata::local_millis`) only when the file states no capture time; no time: the date patterns are greyed out, a batch leaves the photo as it is. A taken name gets `_1`, `_2` … (as in the author's archive), the extension stays, a RAW riding along takes the same new name, sidecars go along. Pure planning in `rename.rs` (`plan`, `rename_one`, `order` – a chain from its free end, a ring through a hidden `.cerno-rename-…` name); the files are renamed by the transfer worker (`transfer::Mode::Rename`, `run_renames`), gated by `Change::Rename` (`Blocked::Renaming` while it runs). `finish_rename` re-keys what knows a photo by path (marks, pairs, `ScoreBoard::rename`, `folder.all` sorted again, pinned, journal) after `retarget_moved`; `Ctrl+Z` gives every photo of the last rename its old name back (`undo::Entry::Rename`, not recorded again).
- **Start screen** (`ui::help::welcome`, CER-76, the user's choice of 2026-12-06 – draft A "folders first", without photo count or date): one sentence, *Open folder* with the way without it beside it, *Recently opened* (≤ `recent::MAX` = 8, newest first, name over path, `1`–`8` or a click – `Command::OpenRecent`; the digits mark nothing there), the starter keys in one line (`welcome_keys`, `H` for all), and while something is missing *First steps* (`help::first_steps`, `CernoApp::setup_steps`; the owner's decision of 2027-01-01 from the UX review): a row for the marks (ExifTool) and one for the aesthetics models, each with its use, its state and a button – ExifTool's and the models' confirmation cards, on Linux *Copy command* – then at most `RECENT_WITH_STEPS` (5) recent folders, so it fits 1280 × 720. The list is one setting in the index (`recent::SETTING`), written by `open` (`Folder::remember`) – a collection is no folder; whether each is there is looked at on a thread (`recent::look`), a gone one is greyed out with its reason, never removed.
- **Folders reopen where the user stopped** (*Settings ▸ General ▸ Continue at the last photo*, on by default, `resume::SETTING`; CER-84): the photo shown is kept per folder in the index (table `folder_positions`: path + corrected capture time, newest `resume::MAX` = 500 folders) only when the folder is left (`take_library` → `leave_folder`) and in `on_exit` (after a rename still running is through) – never per step, never in a photo; kept with the switch off too. `open` passes `Taken::resume`, and `take_library` builds the view once and starts there (`resume::start_index`: the photo, else the next shown by capture time, without times by name, past the end the last), so the first decode is the right photo. A photo opened directly wins; `reopen` (`Ctrl+U`, *RAW+JPG* / *Live Photos* switched, the collection's way back) starts at the top as before; a collection keeps and uses nothing; a deleted photo shown through 🗑 is never kept. A hint names the photo and `Home` unless it is the first.
- **Online-only files** (OneDrive Files On-Demand, Dropbox, iCloud; CER-83): told at scan time by the listing's attributes (`FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS` / `RECALL_ON_OPEN` / `OFFLINE`, `cloud::online_only`; Windows only – no Linux mechanism, no provider API, no provider named) into one shared `cloud::Cloud` set of paths. Read only when opened: the current photo and the others on screen outside the grid/scenes (`loader::may_read`, `Loader::set_opened`); the prefetch, video thumbnails, the analysis (index values still go on the board), sidecar reads for showing (`sidecar::read_local`, `metadata::read_sidecar_local`), Live Photo pairing (the clip stays a video of its own until local) and rename's capture time (index, else file date) pass it over. Cells show a neutral cloud (`CellInfo::cloud`; with an index thumbnail a small badge); the hint *Loading from the cloud …* while the opened photo is fetched; once read its attributes are asked again (`GetFileAttributesW`, no open; every 2 s while still flagged and on screen) and the flag goes, then `Analyzer::revisit` (`app/cloud.rs`); faces and a video's streams wait only until the loader read it (`fetched`). Sidecars for showing cost one attribute call (`cloud::local`), no more than the read they replace. Marks, edits, copy/move fetch as before. `attrib +O` is the test stand-in (`cloud::test_support`).
- **Index check and compaction** (*Settings ▸ Data ▸ Index ▸ Check and compact*, the user's choices of 2026-12-20): on a thread and a connection of its own (`db::maintenance`, `app/index_care.rs`) – `PRAGMA integrity_check` (a file too damaged to check counts as damage), and only when sound a copy `cerno-backup.db` (SQLite's page backup, the last one replaced) then `VACUUM` + `wal_checkpoint(TRUNCATE)`; the notice names the size before and after. Damage changes nothing and opens a card that offers the repair: the copy first, then a new file from every row still readable (the current schema via `Db::open`, table by table by shared columns, never through an index, a damaged table in chunks and row by row) that takes the old one's place (`Db::replace_file`: the app's connection closed, the damaged file kept as `cerno-damaged-<unix secs>.db`, never deleted); tables that lost rows are named. What the app writes while the rebuild reads (a pin, a setting, the analysis) is caught at the swap: `replace_file` compares the connection's `total_changes` with a mark taken before and, when it moved, rebuilds once more under the connection's lock (CER-92); meanwhile every change is greyed out (`Blocked::Repairing`), afterwards pins and camera offsets are read again. `REINDEX` was tried and dropped – on a damaged index page it fails itself. Greyed out for the in-memory index. Measured on a generated 350 MB index: check 0.15 s, copy 1.1 s, compact 1.7 s, rebuild 1.7 s (`cargo test --release -- --ignored maintenance_costs`).
- **Subfolders stay off** until the user turns them on (`Ctrl+U`); hidden dirs skipped, dir symlinks not followed, `.originals` never opened as a folder (opening it ticks 🗑, see *Deleted photos*).
- **No system dialogs** except the folder pickers and Edit elsewhere's program picker / "Open with". Confirmations are in-app cards (`ui/confirm.rs`); bulk rows don't ask, their group's title names the count; deleting uses the 5 s countdown. Hints fade, errors stay until `Esc`/click.
- **Version**: `Cargo.toml` is the only source (help, About, start screen show `CARGO_PKG_VERSION`).
- **Four packages**, all with HEIC and video: NSIS installer (per user, five languages) + portable zip, AppImage + `.deb` (built on Ubuntu 24.04 → glibc 2.39+). CI builds on every push to `main`, drafts a release for a `v*` tag (must equal `Cargo.toml`, notes from the CHANGELOG section, `SHA256SUMS.txt`, attestation). **Not code-signed, no signing planned**; no updater – the update check only names a version; the AppImage carries zsync update info. AppStream metadata in `packaging/linux/io.github.fly2nbc_oss.cerno.metainfo.xml`.

### Analysis and scores
- **GPU inference on all vendors, AMD first**: Windows ONNX Runtime + DirectML, only on the first card in DXGI's high-performance order and only with ≥ 5 GB of its own memory (`gpu::analysis_card`, `ANALYSIS_MEMORY_MIN`; DirectML with `PerformancePreference::HighPerformance`), else the CPU – a laptop's Intel chip + GTX 1050 lost its driver again and again under CLIP + SigLIP (2027-01-01); Linux CPU, experimental `webgpu` feature (kept; CI clippies it). No CUDA/ROCm-only paths; same model everywhere.
- **Only six modules, all local** (the photo show's beat model is none of them: it hears music, not photos): LAION, V2.5, prediction (taste), CLIP attributes, exposure, eye sharpness. A new module needs a DB column + version constant + `is_complete` check.
- **Aesthetics = CLIP ViT-L/14 + LAION head** (collapsed into one linear layer, `src/analysis/aesthetic_head.bin`, embedded) and **SigLIP so400m + Aesthetic Predictor V2.5** (head is **AGPL-3.0 – never embedded or committed**; distributed in release **`models-1`**). Models are downloaded on request, pinned by URL/size/SHA-256 in **`analysis/manifest.rs`, the one place naming every downloaded file**. **Never replace a file under `models-1`**: new bytes need a new tag, new manifest values and, if scores change, a new `MODEL_ID` / `V25_MODEL_ID`. The app never converts models itself.
- **One aesthetics value**: the mean of LAION and V2.5 (`aesthetic::combined`), the only aesthetics sort (`SortKey::Aesthetics`); LAION and V2.5 appear separately only in the details panel. The DB keeps raw 1–10 scores.
- **Two values under the photo, both in percent on fixed scales** (a photo reads the same in every folder): Aesthetics (`aesthetic::as_percent`, 2–8 → 0–100 %) and Sharpness (`sharpness::frame_scale`, the blur measure 0.45–0.85 → 0–100 %; the owner's decision of 2027-01-01 – a folder percentile until then).
- **The prediction** (UI: "Prediction"; code: taste / `personal`) = ridge regression on CLIP embeddings (`analysis/taste.rs`, dual/primal form give the same weights). Labels: stars 1–5, rejected = 0; **deleted photos don't count**. Trains in the background from 15 examples. In the info bar it only lightly fills the empty stars of an unrated photo (`info_bar::hint_stars`); never sets stars.
- **Sharpness = the blur measure** (Crété-Roffet 2007, `sharpness::measure`: how much of the pixel-to-pixel contrast a 9-tap blur takes away, 0..1, best 3 of 8 × 8 tiles; `VERSION` 2 – the variance of the Laplacian until 2027-01-01, whose raw value grew fourfold with a smaller face and made the rank jump between folders). **Eyes via YuNet** (embedded, CPU): with a face ≥ 40 px each eye's square (28 % of the face wide) is brought to `sharpness::EYE_SIDE` (64 px) before it is measured, so a close-up and a group photo compare (`faces::VERSION` 2). The eyes don't replace the value under the photo: they only say whether the focus missed them (`view::Sharpness::focus_missed` – eyes below `BLURRY_EYES_MAX` or below `FOCUS_MISSED` of the frame; info bar *Sharpness · eyes soft*). Values of an older measure read as not measured (`db::image_from_row`) until the analysis measured them again.
- **"Probably blurry"** = the frame below `view::BLURRY_FRAME_MAX` (0.65, 50 %) or the focus beside the eyes – fixed values, no rank in the folder. Calibrated on one sharp portrait and the same blurred on purpose (2027-01-01); check against real photos.
- **Duplicates are exact and only marked**: same fingerprint; the original by `view::pick_original`. Nothing rejected or deleted automatically; CLIP near-duplicates are not duplicates.
- **Incomplete JPEGs are only marked** (`jpeg_info::is_complete`, `images.truncated`, filter `FilterKind::Incomplete`); never repaired, never in Top N.
- **Check overlay** (`O`: sharp edges → clipping → off), computed in the loader from the decode (`overlay.rs`), never saved; thresholds `overlay::PEAK_SHARE` / `PEAK_MIN`, exposure uses `exposure::HIGHLIGHT` / `SHADOW`.

### Views and navigation
- **Keyboard-first, Cerno's own key layout – not a Lightroom clone.** Keys and features are never named after or justified by Lightroom; user-facing texts don't say "Lightroom-style". Lightroom is named only for compatibility. The full key list is the help page (`Texts::help_keys`) and `app/keys.rs`. Notable (reviewed with the user for 1.16): views `F5`–`F8` in switcher order (photo, grid, scenes, faces), bars `F10`/`Alt+1` menu, `Tab`/`Alt+2` details, `F`/`Alt+3` filter, `Ctrl+F` filter mode, `Shift+F` filter aside (every filter key on F), `F4`/`Alt+4` filmstrip (`F9` until CER-88), `F9` the folder tab, `Ctrl+F9` folder mode, `Shift+Tab`/`Alt+0` all; full screen `F11` only; `0`–`5` stars, `6`–`9` labels, `X` reject; `V` pin, `Alt+V` every folder's pins, `Ctrl+Shift+V` unpin all; `S` select, `Ctrl+A` select all shown; **Shift has two meanings**, both kept and named in the help's tips: with a marking key (`0`–`9`, `X`, `V`, `S`, `A`, `D`, `Space`) "and move on", with a view or action key (`C`, `Tab`, `F`) "more / all"; `Del` only ever deletes; `T` photo show; free: `G`, `F3`, `F12`; `C` compare, `Shift+C` four-up, `Alt+C` split view; `M` similar ("more like this"); `R` crop and straighten; help `F1`/`H` (no `?`), `I` the settings' *About Cerno* (again closes it); `Ctrl+L` language. `Alt` digits only with `Alt` alone (`AltGr` = `Ctrl+Alt`). Auto-advance is a menu switch, not Caps Lock.
- **The info bar always shows**; menu bar, filter bar, details panel, filmstrip are optional and saved (`top_bar`, `details_mode`, `filmstrip`, `side_bar`). The filter bar also shows when a filter hides every photo.
- **Narrow windows** (the owner's decision E2 of 2026-12-21, CER-92): the window is at least `frame::MIN_WINDOW` (640 × 420); below `frame::NARROW` (900 points) the details panel lies over the photo instead of taking its room (`Layout::cover`). The panel takes the click, drag and wheel of its gaps (a blocker before its widgets); the single photo keeps the whole area, while the grid, the scenes, compare/four-up/split, browse arrows, navigator, video bar, notices and the faces grid keep to `CernoApp::uncovered`. Where the menu bar and the panel would leave less than `frame::MIN_PHOTO` (300), the one switched on last shows (`Bars::front`, not saved) and the other gives way (`Layout::gave_way`): its button is unlit, and it, `F9`/`F10`, `Ctrl+F9`, `Tab` or `Ctrl+Tab` bring it forward instead of switching it off. The info bar squeezes where its centre does not fit (`info_bar`): stars left of the buttons with room for the reject mark, the left column keeps its leads or position, only whole scores at their widest (`stable_width`), the name ends at the stars, the incomplete note may shrink to its icon (`NAME_MIN`), leads take clicks only where they show. Crop and straighten still place their banner and handles by the whole area.
- **The info bar's block** (right end, `info_bar::block`): view switcher (photo · grid · scenes · faces) │ four bar buttons in window-edge order │ help. A part never vanishes – greyed out with the reason. The faces part shows the faces grid's count (`face_button`, `app::faces::judged`).
- **Menu bar on the left** (`ui/side_bar.rs`; the owner's decisions E6–E13 of 2026-12-29): only what has no other home, in six folding groups by what they reach – *Photos shown* (with a selection *Selection*, its title counting the shown and the hidden ones), *Whole folder*, *Pinned · every folder*, *Filter*, *View*, *Settings* –, fixed width; the first is open at the first start (`side_bar::FIRST_OPEN`). How many photos is in the group's title only, never in a row; `Shift` is `⇧` in the rows (`menu::SHIFT`), a label cut short shows whole in its tooltip, before the reason. The row under the pointer is neutral (`tokens::HOVER`), blue only a list's cursor; greyed-out rows don't answer the pointer. *View* also holds compare, the four-up view and full screen as boxes, and *Check* (`O`). **Mouse only, takes no key**; rows sense `Sense::CLICK`, never egui focus. Rows are greyed out, never missing. `E` without a remembered program opens the program list over the photo; a list longer than the window scrolls with its cursor (`palette::State::top`).
- **Settings window** (`Ctrl+,`, menu bar ▸ *Settings* ▸ *Settings …*; the owner's decision of 2026-12-30): one card (`Layer::Settings(Section)`, `ui/settings.rs`) for what is set once – *General* (language, continue at the last photo, the update check with its state and *Check now*), *Photos* (RAW+JPG, Live Photos), *Rating* (move on after a mark, gamepad), *AI models*, *Data* (ExifTool, index, folders – the only *Open data folder*), *About Cerno*; it replaced the *Models & data* card and the menu's language list. One size for every section, a sentence below each switch instead of a tooltip, everything applies at once: no *Save*, no search (about ten settings – deliberately not the design system's drawer). `↑`/`↓` change the section, `Esc` or `Ctrl+,` close; switches by mouse. The menu keeps the two used while sorting photos: *Move on after a mark* (also in the window) and *Subfolders* (`Ctrl+U`, only there). A question asked from it comes back to its section (`Layer::Confirm::back_to`). A new setting goes here, into `settings_switches`. A section where something is missing (ExifTool in *Data*, an aesthetics model in *AI models*) has a dot in the list (`settings::needs_doing`); *AI models* opens with what they are for and its download button with the size, the technical rows under *Details*; reset and delete are greyed out while there is nothing to reset or delete; *Data* shows a Linux install command with a copy button (the review of 2027-01-01).
- **Edit tab** (CER-89, the user's decisions of 2026-12-20): the details panel's middle tab, *Values | Edit | Description* (`DetailsTab::Edit`, saved as `details_tab` = `edit`; no key of its own, `Ctrl+Tab` reaches it). It holds what acts on the photo shown – the rows that were the menu's *This photo* (`photo_items`, `edit_tab_content`) – drawn by the menu bar's `side_bar::show` (`Side::Right`, its own salt), so the same rules hold: clicks only, greyed out with the reason. A list from one of its rows opens left of it (`Placement::Before`).
- **Cell sizes** of the grid and the scenes (`ui::grid::STEPS`; `viewer.grid_step` / `scene_step`, `Viewer::cell_step` = the view shown): each view keeps its own for the whole program (settings `grid_step` / `scene_step`, the user's decision of 2026-12-20), written only when it changed; `Ctrl` + wheel and the folder bar's three buttons set the one of the view shown.
- **Folder tab** (CER-88, the user's decisions of 2026-12-19): the left bar has two tabs, *Folders | Menu* (`ui::folders::Tab`, saved as `side_bar_tab`; folders first since CER-89). The folder tab's top stands still, only the tree scrolls (the owner's word of 2026-12-29): *Open folder* (`Ctrl+O`, Lucide `folder-open`; drawn above the rows, never a row of the folder mode), then *Recently opened* (the first `RECENT_MOST` = 5 of the start screen's list, fewer in a low window – `recent_room` –, gone ones greyed out) and the title over the full tree of the computer's folders (`folders::Tree`: Windows drives, Linux home + `/`; hidden folders, `.originals` and links left out; subfolders read on a thread when unfolded), the open folder's path unfolded once per folder (`follow_open_folder`) and scrolled to – hidden folders on that path show all the same (`Tree::kept`); a deep tree indents less so every name keeps ~110 px. *Recently opened* holds still while the pointer is over the tab or the mode is on (R1). A click opens a folder, its chevron only unfolds it; while crop and straighten is open it opens nothing and says why. **Grid folder bar** (`F6` and `F7`, the user's choices of 2026-12-19 and 2026-12-20, `ui::folders::grid_bar`, `draw_grid_folders`): one fixed-height row over the grid and the scenes – one level up (`folder-up` icon, the parent's name), then the subfolders (`Tree::children`), those that don't fit behind *+n more* (shows the folder tab), and at the right end, in a fixed room, the three cell sizes (`BarClick::Size`, `Command::SetGridStep`; greyed out without photos); no bar for a collection; it also shows over a folder without photos (any view), over a drive without subfolders and over a grid or scenes the filter emptied; hints and pills stand below it (`bar_bottom`). No photo counts, no file management, no info-bar button (`F9` and *View ▸ Show folders*). `F9` / `F10` show the bar on that tab, again hide it; the info bar's button stays a plain switch. **Folder mode** (`Ctrl+F9`, `app/folders.rs`): like the filter mode – a painted frame on one row (`Spot`, kept by folder while the tree changes), `↑`/`↓`/`Home`/`End`, `→`/`←` unfold/fold or step in/out, `Enter` opens and ends, `Alt+↑` opens the parent and stays, `Esc` (a deletion countdown first) / `Ctrl+F9` end; the photo's keys rest; it and the filter mode end each other; the pill names the folder.
- **Gamepad** (CER-93; the owner's decisions of 2026-12-29): a fixed mapping by the buttons' place, named and drawn after the Xbox 360's – no remapping, no profiles, no pointer by stick, and **no button with two meanings, no second layer**. LT / RT and the left stick browse (held, they repeat; the stick's ↑ ↓ are the grid's rows, the quick menu's cursor and, ← →, the help's pages), the D-pad gives stars: ← 4, ↓ 3, → 2, ↑ 5 (one star only by keyboard and mouse), X rejects, Y pins – the same button again takes it back; A goes in (100 %, the grid's photo, chooses), B is `Esc` everywhere, LB compare, RB grid, Back `Ctrl+Z`, Start the quick menu, the right stick moves the enlarged photo. The stick clicks are free. After stars and rejecting the next photo comes `MOVE_ON_AFTER` (0.6 s) later (`Gamepad::move_on`), so a wrong press can be corrected; any other button, a key, a click, a layer or another photo cancels it; *Settings ▸ Rating ▸ Gamepad: move on after a mark* (`gamepad_advance`, on by default, apart from auto-advance). `crate::gamepad` has the buttons (`Buttons`, `stick_button`, `look`, pure) and the reader's thread, `app/gamepad.rs` which command a button gives where (`Place`): it rests wherever the photo's keys do – lists, crop, a text field, cards with a field, no focus – except B, which ends the filter and folder mode, and the help. Its zoom looks at the face or sharpest spot (`split_eyes`, `focus`), as `Z` has the pointer. **Quick menu** (`Layer::PadMenu`, `app/pad_menu.rs`, `ui/pad_menu.rs`): delete (the only way to it on the gamepad; the 5 s follow, B brings it back), full screen, the help's gamepad page – only what has no button. In a question, the settings and the unsaved marks A is `Enter` (after `CARD_SETTLES`; never for what can't be brought back, `asks_for_danger`), B `Esc`. **Read from the sofa**: the quick menu's text is 3 % of the window's height, and notices, the deletion countdown and the help's gamepad page grow (`Gamepad::scale`) while the gamepad was used last – the one exception to the fixed font sizes. The help draws it (`ui/gamepad.rs`, second tab), names and lines in the buttons' colours.
- **Photo show** (`T`, the owner's decisions of 2026-12-29: F1 b, F2 c, F3 b, F4 a, F5 a, F6 c, F7 c, F8 c, F9 a, F10 a, F11 a): one card with a running preview (`Layer::Show`, `app/show.rs`, `ui/show.rs`), everything preset, `Enter` starts; no storyboard. The card (review of 2026-12-29, K1–K7 as recommended, confirmed by the owner): the styles are little pictures (`LAYOUTS`; words alone where there is no room), the preview opens silent and `Space` or its button plays it from the start with its music, a click on the strip or on the line of the whole show goes there, the proposal stands below the pieces, ticked pieces are on top when the card opens and stay put, a search field from 10 pieces, the pieces in sight are listened to first. *Choose …* (`L`, `ui/show_choose.rs`; the owner's word of 2026-12-29 that a list of the left-out ones was too laborious) shows every picture in one grid, bright with a tick when it is in the show, dark with its reason when not: a click or `Space` changes it, `Shift` takes all from the last one changed, tabs *All / In / Out / Videos* (a picture keeps its cell until the tab is chosen again). From the first change on the choice is the user's and nothing comes or goes on its own (`Card::by_hand`; kept until Cerno ends, for exactly these photos: `Show::chosen`), the music starts over when it is too short; *Choose automatically* gives it back. Videos have no analysis value: they keep a quarter of the pictures, or their own share when it is larger (`plan::VIDEOS`), spread over the whole time, and play in the preview too (`app/show_clips.rs`). A video's best part is searched on a thread of its own, 6 s at most (`stage::LOOK`) – no picture waits for it, and a playing video shows without its still picture; check changes there with `a_show_of_videos` on long videos. In a small window the right column scrolls and the buttons stay in sight. Source: the selection, the photos shown, or the open folder's pins (*every* folder's: `Alt+V` first), always in capture-time order. **The ticked music sets the length** (`show::plan`, pure): all fit → stretched to fill it; else *shown* loses its weakest (`view::top_value`; flaws first, each scene keeps one), while a selection and pins come whole – faster, then the music again. A longer piece is proposed, never added on its own; a photo left out can be ticked in. Half bars are the smallest step. **Eight styles** (`show::draw`, pure: which part of which picture where; five of F7 c, then *Fade*, *Push* and *Album* – the owner's choice of 2026-12-30 from CER-94's list, no colour looks; not chosen: *Wipe*): no flashes, spins or other effects; *Album*'s prints are turned (`Sprite::angle`, `edge`), the pile keeps `draw::PILE` = `stage::BEHIND` below the new one; a photo grows 1.5× at most, a video fills the stage. *Still* moves slowly towards the large faces (up to 1.2×, `draw::closer`; the box around them takes at most 60 % of what shows, else it stays further away; without faces 1.07× to the focus) and goes on while the next photo fades in – the only idea taken from the research of 2026-12-30. Remembered: style, pace, music folder, ticked pieces, video sound (`show_*`); nothing is written into a photo, the title isn't kept. Beats: **Beat This! `small0`** (MIT, embedded, 8.9 MB, CPU; `tools/export_beat_model.py`), a piece's bars live in memory for the session only. Four CC0 pieces come along (`show::builtin`, `assets/music`, 10.8 MB in the binary, written to `data/music` when the card opens, listed after the user's); the owner wished for pieces made with ElevenLabs, whose music terms (9 October 2026) forbid a library for third parties without written permission – none of its output goes into the repository or the packages. At exit the beat model's run is broken off and its thread joined (`Brake`, ≤ ~50 ms) – ONNX Runtime must not go down under it. Its music plays through `playback::Music`; the show's clock follows it (`follow`). Online-only photos are left out. While it runs it has the window to itself (`run_show`), marks rest, the analysis pauses; a layer that needs an answer (closing with unsaved marks) ends it. The display is kept on under Windows only.
- **Photo show as a file** (`E` on its card; F8 c, F9 a, `show::export`, `app/show_export.rs`, `ui/show_export.rs`): MP4 in 720p (30 frames a second), 1080p (60) or 4K (30), H.264 or HEVC, AAC – the values are `export::Size`; size, format and folder (first: the user's videos) are remembered (`show_export_*`), the name comes from the title. The same plan and painting as the window (`show::paint`), frame by frame on threads of its own with an `egui::Context` and a wgpu device of their own (`export/render.rs`), so nothing is left out on a slow computer; before the first picture loads that context needs one empty frame, else it takes 2048 px as the largest texture. Videos come frame-exact through `playback::encode::Frames`, the music is mixed as the show plays it (`Plan::sound`). Encoders are the system's only: Media Foundation on Windows (the graphics card's, else Microsoft's; at a constant rate, its own choice made HEVC larger than H.264), the distribution's plugins on Linux; each is tried with five frames before it is taken, a format without one is greyed out. x264 and x265 are never shipped. It runs in the background while photos are rated: a pill with the time left and a × (`overlays::export_progress`); its photos can't be moved, renamed, edited or deleted meanwhile (`Blocked::Exporting`; marks and pins go in), closing the window asks. Written as `<name>.mp4.part` (and `.part.mux`), named when whole, never over another file (`free_file`); broken off or failed, both are removed. One export at a time.
- **Edit elsewhere** (`E`): programs the system registers (`external.rs`: Windows shell COM, Linux `.desktop`), choice remembered; goes through `allowed(Change::External)`, keeps the first original before starting; the photo is watched and reloaded after the program saves, restoring marks the program dropped (`app/external.rs`).
- **Videos fit the photo area in both directions** (`viewer::Frame::enlarge`, the owner's decision of 2026-12-28): a small one is enlarged, playing and as its still picture; GStreamer and the frame helpers still never enlarge, the GPU does. Photos stop at 100 %.
- **The pointer in full screen** (`F11`, CER-90, `app/pointer.rs`): hidden over the photo on entering and after 2 s of rest, back at a move, click or wheel; it stays over bars, the video bar, layers but the gamepad's quick menu, crop and straighten, the grid and the scenes. No setting.
- **Browse arrows** over the single photo while the pointer moves (`overlays::browse_arrows`), fading; single view only.
- **Navigator** while zoomed in the single view (`ui/navigator.rs`): press/drag centres the view (`Zoom::centre_on`, clamped by `Zoom::reachable`).
- **Split view** (`Alt+C`): the same photo whole (left, never zooms) and at 100 % (right, shared zoom), aimed at the largest face's eyes, else the sharpest spot (`overlay::sharpest_point`), else the middle; the frame on the whole side drags the 100 % side. Not for videos, not saved. Only stage 1 (no second window).
- **Four-up view** (`Shift+C`) and **Grid** (`F6`): the frame/cursor **is** `current`, so marks, delete, turns, `Ctrl+Z` need no code of their own. Grid draws only visible rows; while it shows `frames` is empty and only the cursor photo decodes. Floating date pill only in capture-time order.
- **Scene view** (`F7`): the grid grouped into scenes (`view::scenes`: series/single photos joined within 2 min, span ≤ 10 min, CLIP ≥ 0.85 to the scene's **first** block) with header lines; runs of single photos collected (`view::sections`); always capture-time order while shown (sort box greyed out). **The only place similarity groups photos.**
- **Faces grid** (`F8`, `ui/faces.rs`): all faces large over the photo; boxes between two heads dropped (`faces::bridges`); faces table filled by the analysis, older photos searched again only when shown. Details panel tabs: Values | Edit | Description, `Ctrl+Tab`.
- **Compare mode** (`C`): see *Compare mode and deletion*.
- **Series** are time groups (≤ 2 s apart, same camera model), never collapsed. **Nothing is folded away** anywhere except the scene view.
- **Show in Explorer** (`Command::Reveal`, `external::reveal`); no key.
- **About Cerno** is the settings' last section (`I` opens it, `I` again closes; the help's tab until 2026-12-30, the owner's word); problems go to GitHub issue forms (link fills only `version` and `os`, never paths). No telemetry.
- **Update check**: **off until the user says yes** (one question card, `ASK_AFTER_FIRST_PHOTO` = 3 s after the first photo showed – never over the start screen, the owner's decision of 2027-01-01), then at most once a day – a try without an answer counts too (`update_tried_ms`): one GET to `/releases/latest`, reads only the redirect's `Location`, User-Agent `Cerno`. Nothing downloaded or installed (`update.rs`, `app/update.rs`).

### Filters
- **Filter bar order**: scope box (photos / videos / Top N) → camera box → "without ✕" → chips by group → ≈ similar → file list / keyword chips; right: count with × (*Show all*), sort, *Refresh order*, status. **Groups AND, boxes within a group OR** (`PhotoFilter::accepts`). Stored filter ids keep `FilterKind::ALL`'s order. **Nothing in the filter bar changes width while used.**
- **Photos / videos / both** is a filter (`view::Media`), AND with the boxes.
- **Top N** (10/25/50/100/250, in the scope box, no key): `view::pick_top`; the pick is frozen until a filter changes or *Refresh order*; never saved; bulk delete greyed out while on; never writes a mark. It never picks a deleted photo, so Top N and the 🗑 box alone in the rating group grey each other out with the reason (`ViewOptions::top_excluded` / `deleted_excluded`, `filter_bar::scope_block`; the owner's decision E5, CER-92).
- **Similar photos** (`M`): cosine ≥ `view::SIMILAR_MIN` (0.85) to the current/pinned photo, an AND filter, not a group; never saved.
- **Deleted photos** come back through the 🗑 box (`originals::deleted_in` on a thread, `app/deleted.rs`); opening `.originals` or a file in it ticks the box alone (`show_aside`, the owner's word of 2026-12-30: never other photos instead) – the scan runs before the view is built, the saved filter goes aside, a kept original opens its edited photo with a hint, and without a deleted photo the folder opens as usual; they only look – every change but `Change::Restore` is `Blocked::Deleted`; `Ctrl+Z` or *Put back* restores (`originals::restore`). A folder whose only photos were deleted is no start screen (`folder_open`): the filter bar, the filter mode and the menu stay, and the middle offers *Show deleted photos (n)*, which turns every other filter off (sort kept) and ticks 🗑 (CER-92).
- **Camera filter**: model, or body by serial (`ViewOptions::camera`, `view/cameras.rs`), never saved; fixed-width box.
- **Camera clocks set right**: offset per folder + camera model in table `camera_offsets`, only in the index; added in `CernoApp::facts`, so sort/series/Top N follow.
- **File list** (menu › *Filter*): pasted names → `name_list::match_list`, an AND filter, never saved.
- **Keyword filter and suggestions**: keywords in the index (`files.keywords`); card `ui/keywords.rs`, pick OR within, AND with the rest, never saved; a keyword changed while filtering moves nothing until the next build. Suggestions while typing from the folder's, then the index's vocabulary (`keywords.rs`); one word in any case.
- **A hidden filter shows in the info bar** (accent `3 / 12 of 340`) while the filter bar is off; nothing is reset.
- **Filter aside** (`Shift+F`, `app/filter_aside.rs`; German UI *Filter kurz aus*): sets the whole filter aside and back; never saved; lapses with another folder. A photo opened directly (start, drop, *Open with*) that the saved filter hides sets it aside on its own and says so (`set_filter_aside_for`, CER-92) – never another photo shown in its place. A field added to `ViewOptions` is a filter automatically (`view::tests::the_whole_filter_goes_aside_and_comes_back` won't compile without naming it).
- **Filter mode** (`Ctrl+F`, `app/filter_mode.rs`): the filter bar from the keyboard – a frame Cerno paints on one box (never egui focus), arrows/`Home`/`End` move, `Space`/`Enter` act, marking keys tick their box, Backspace = *Show all*, `Esc`/`Ctrl+F` end. Photo keys rest meanwhile. Top-centre overlays stack by one rule (`overlays::stack_top`).

### Look and language
- **Design system v2.0**, values in `theme.rs`, **dark only**: neutral grey surfaces (`#141414` / `#202020` / `#262626`), accent `#5B8EC4` only for on/selection/progress (hover neutral), status colours and the five label colours carry hue. Font sizes only from `theme::text`, radii only `theme::radius`. Buttons via `theme::primary_button` / `secondary_button` / `danger_button`. `LINE_STRONG` only where the border is the element. **Icons are Lucide** (embedded subset, `assets/lucide`, `tools/make_lucide_subset.py`, `icons::glyph`); stars, flags, labels and the video play button stay painted. `tokens::DISABLED` is `#6E6E6E` (3.2:1), lighter than the system's `#5A5A5A`, so greyed-out rows can be read. Deliberate: `spacing.interact_size` stays 18 (`theme::keep_spacing`).
- **UI in German, English, French, Spanish, Italian**; starts in the system language, `Ctrl+L` cycles, saved. Numbers keep the decimal point in every language.

## Architecture

```
main.rs              eframe bootstrap (wgpu); `--version` first (no window/log/data dir), then `--frames`, `--check-video`
crashlog.rs          `crash.log` (panics, native crashes, fatal signals), `cerno.log`, the session files; logging set-up
gpu.rs               graphics set-up: `open_early` (Windows: the driver opened on a thread), `options`
app/mod.rs           CernoApp: services, `view` / `current` / `options`, one part struct per submodule; `new` → `assemble`, `run_frame`, exit
app/pad_menu.rs      the gamepad's quick menu: its rows, what the buttons do in it
app/pairs.rs         RAW + JPG as one photo
app/camera_time.rs   camera offsets: `facts`, compare row, camera time card
app/browse.rs        opening a folder, building the view (`rebuild_view` / `set_view`, `refresh_marks`), navigation
app/marks.rs         stars, rejection, colour labels (session maps → writer)
app/files.rs         copy / move of the view, deletion countdown
app/deleted.rs       deleted photos in `.originals`: listed, shown via 🗑, put back
app/faces.rs         current photo's faces, face zoom, the switcher's face count, split view eyes
app/editing.rs       crop-and-straighten session (`Tool`), turns, `Ctrl+Z` target, edit overlay
app/undo.rs          session journal for `Ctrl+Z` (≤ 200, not saved)
app/external.rs      Edit elsewhere: start, watch, reload after save
app/gate.rs          one action at a time (`blocked`, `allowed`, `menu_block`)
app/exiftool.rs      ExifTool found / download / its row in the settings / install command
app/keys.rs          `read_keys` (pure), `KeyInput::commands`, `read_filter_keys`, `handle_keys`, the `Esc` chain
app/filter_mode.rs   the filter mode (`Ctrl+F`)
app/gamepad.rs       the gamepad: when its reader starts, a button's command by place, its zoom
app/folders.rs       the left bar's tabs, the folder tab's tree and the folder mode (`Ctrl+F9`)
app/command.rs       `Command` from keys, menu rows, clicks; `execute_all`, guarded `run` / `click`
app/layer.rs         `Layer`: help, a list, or a card – at most one
app/target.rs        decode size (`Target::settle`, `update_target`)
app/harness.rs       tests only: the whole app headless (`frame` / `press` / `settle`)
app/photos.rs        slots, compare, four-up, split view, mouse zoom / pan, drawing photos
app/scenes.rs        scene view: capture-time order, `SceneState`, its navigation
app/frame.rs         `Layout` of bars and photo area
app/menu.rs          menu bar and Edit tab content, lists, bulk counts, help, settings, confirmations
app/panels.rs        which bars show (`Bars`), language switch
app/name_list.rs     file-list filter
app/keywords.rs      keyword filter and vocabulary
app/notice.rs        notices and the deletion countdown
app/filter_aside.rs  `Shift+F`
app/camera_filter.rs camera box entries, Details' camera button
app/unsaved.rs       marks not written: count, card, `retry_before`, `exit_step`
app/pins.rs          marks in Cerno alone (`V`): toggle, undo, reload, clear
app/selection.rs     the selection (`S`, `Ctrl`/`Shift` + click, CER-89): what the actions on many take
app/pointer.rs       the resting mouse pointer in full screen (CER-90)
app/resume.rs        where a folder was left (CER-84): `leave_folder`, `left_at`, `resume_index`, the switch
app/rename.rs        renaming (`F2`, `Shift+F2`): the card's data, the job for the worker, `finish_rename`
app/show.rs          the photo show (`T`): the card's data, the show in full screen
app/show_clips.rs    its videos while they play, in the show and in the preview
app/show_export.rs   the show as a file: its card, the export in the background, how it ends
app/update.rs        update check from the app's side
app/crash.rs         after a run that ended badly: the card, the aesthetics models on the CPU
app/index_care.rs    *Settings ▸ Data ▸ Index*: check and compact, repair – the job on a thread, its outcome
app/cloud.rs         online-only photos: the hint while one is fetched, its flag going once read
app/video.rs         the playing video: start / pause, keys, bar, volume
view/                sorting, filtering, series, duplicates, Top N, scenes, sections, nav, cameras (pure, unit-tested)
ui/viewer.rs         fit / zoom / pan geometry, drawing (display texture or tiles)
ui/filmstrip.rs      thumbnail strip
ui/grid.rs           the grid (pure `Layout`, `row_step`, `top_cell`), floating date
ui/scenes.rs         scene view layout and headers
ui/cells.rs          one thumbnail cell (filmstrip, grid, scenes)
ui/marquee.rs        the selection rectangle of the grid and the scenes
ui/filter_bar.rs     filter bar; filter-mode slots (`Slot`, `step`, `settle`)
ui/info_bar.rs       info bar: stars, meters, the right-end block (`block`, `corner_buttons`)
ui/video_controls.rs bar under a playing video
ui/overlays.rs       browse arrows, compare labels, countdown, notices, filter-mode pill, flags
ui/details.rs        side panel: values, file info, map links; tabs (values | edit | description)
ui/tabs.rs           tab strip
ui/faces.rs          faces grid
ui/description.rs    description tab: comment, keyword chips, suggestions, IIM length warnings
ui/help.rs           help (shortcuts | gamepad | tips) and start screen
ui/about.rs          About Cerno, the settings' last section
ui/gamepad.rs        the help's gamepad page: the drawing and its labels
ui/pad_menu.rs       the gamepad's quick menu drawn: large rows over the photo
ui/palette.rs        list beside a menu row, over the photo or below a filter box; `bar_row`
ui/side_bar.rs       menu bar and the details panel's Edit tab (clicks only)
ui/folders.rs        the left bar's tab strip and the folder tab (recent folders, tree)
ui/modal.rs          card over the dimmed window
ui/navigator.rs      navigator while zoomed
ui/confirm.rs        confirmation card
ui/camera_time.rs    camera time card
ui/rename.rs         rename card: four patterns, the name field or the *old → new* list
ui/name_list.rs      file-list card
ui/keywords.rs       keyword filter card
ui/unsaved.rs        unsaved-marks card
ui/models.rs         the settings' sections *AI models* and *Data*
ui/settings.rs       the settings (`Ctrl+,`): sections left, their switches right
ui/show.rs           the photo show's card
ui/show_choose.rs    the photo show's grid: which pictures are in it
ui/show_export.rs    the photo show's export card
ui/edit.rs           fine grid, crop frame
ui/icons.rs          Lucide glyphs, painted flags / play button
ui/stars.rs          star shapes
i18n/                `Texts` + one full literal per language, date / coordinate formatting
pairs.rs             RAW ↔ JPEG and Live Photo picture ↔ clip pairing (pure)
camera_time.rs       offsets `±h:mm:ss`, compare alignment (pure)
name_list.rs         `match_list` (pure)
rename.rs            rename patterns, name check, `plan`, `rename_one`, `order` (pure)
resume.rs            `Position`, `start_index` – where a reopened folder starts (pure)
folders.rs           the folder tree: roots, subfolders read on threads, lines, `reveal`
recent.rs            the folders opened last: parse, remember, look on a thread (pure but the look)
keywords.rs          fold, `Vocabulary`, `Pick` (pure)
library.rs           folder scan, `Format`, natural order, stamps, online-only flags
cloud.rs             online-only files: attribute test, the shared `Cloud` set, `at` (no open)
loader.rs            prefetch workers + texture cache, full-res tiles, overlay textures, `LoadedImage::focus`
decode.rs            bytes → RGB8: JPEG (zune-jpeg), HEIC, `image` formats, RAW preview; resize, orientation, sRGB
raw.rs               largest JPEG preview in a RAW
quicktime.rs         a QuickTime / MP4 file's duration, Apple's content identifier and creation date, from box headers
sidecar.rs           XMP sidecar paths
video.rs             frame helpers (`cerno --frames`), protocol, timeouts, placeholder
frames.rs            one frame through GStreamer (what a helper runs)
gamepad.rs           the gamepad's buttons held, repeat, the sticks (pure); the `gilrs` thread
show/                the photo show: `beats` (Beat This!), `builtin` (Cerno's own four pieces), `music` (bars, loudness, sections), `library` (pieces listened to on a thread), `plan`, `draw`, `stage` (pictures decoded ahead), `paint`, `export` (into a file)
playback/            playback (`engine.rs` and `sound.rs` – music, samples, a video's movement –, `encode.rs` – encoders, a video frame by frame – with `video`, `stub.rs` without), `probe`, `configure_environment`, `self_test`
metadata/            rating, label, comment, keywords, hierarchy, capture time, orientation, camera; IIM limits
analysis/mod.rs      background analysis + ScoreBoard + taste trainer thread
analysis/manifest.rs every downloaded model file (URL, mirror, size, SHA-256); `Pack`
analysis/models.rs   `ModelState`, lazy model slots, downloads, delete models
analysis/sharpness.rs, aesthetic.rs, attributes.rs, exposure.rs, faces.rs, taste.rs   the modules
thumbs.rs            filmstrip / grid textures, video thumbnails
histogram.rs         RGB histogram
overlay.rs           check overlay, `sharpest_point`
edit.rs              turn / crop geometry, `render_edit` (one re-encode)
jpeg_info.rs         JPEG quality estimate, subsampling, completeness
originals.rs         `.originals`: keep, set aside, list, restore, follow, migrate
update.rs            update check (one GET, version parse, `due`)
transfer.rs          copy / move / rename worker with `Progress`
deletion.rs          delayed deletion queue
dlls.rs              delay-loaded DLLs checked before first call
db/                  SQLite index (files, images, backups, set_aside, faces, camera_offsets, taste, settings, pins, folder_positions); additive `migrate`; `maintenance.rs` check, copy, compact, rebuild
rating/              debounced mark writer, edits, restores, unsaved marks; one stay-open ExifTool
exiftool.rs          stay-open protocol, `locate`, version check
download.rs          HTTPS download with size / SHA-256, resume, stall timeout
tools.rs             ExifTool download and safe unpack (Windows)
process.rs           `spawn_tied`, `hide_window`, `find_in_path`
sync.rs              poison-tolerant `lock`
system.rs            Linux os-release, ExifTool install command
external.rs          registered programs, system chooser, `reveal`
filelock.rs          who reads / writes which photo; write generations
filetimes.rs         file timestamp snapshot / restore
paths.rs             data, model, tool, DB locations (`CERNO_DATA_DIR`)
theme.rs             design tokens, fonts, buttons, `test_context`
tools/*.py           one-off model prep, `i18n_edit.py`, `make_icon.py`, `make_lucide_subset.py`, `benchmark_excire.py`, `screenshot_photos.py` (the README screenshot's CC0 photos)
assets/              icon source → `icon.png` / `icon.ico` (via `tools/make_icon.py`), `lucide/`
packaging/windows/   build.ps1, test-installer.ps1, installer texts
packaging/linux/     build.sh, AppRun, cerno.desktop, metainfo, draw-photo.sh (CI's install tests)
```

### Loader (speed-critical)
- Workers (2..=4) pick the most urgent missing index at pick time: `0, full-res of 0 (if zoomed), +1, -1, +2, +3, -2, -3`. Nothing is queued ahead.
- Display images are decoded at the photo area's physical size with **Lanczos3** (`decode::decode_for_screen`) and drawn **pixel for pixel** – egui-wgpu builds no mipmaps, so never let the GPU shrink a texture. Analysis and thumbnails keep `decode_for_display` (CatmullRom): the 256 px thumbnail feeds the fingerprint.
- A new area is taken after `TARGET_SETTLE` (200 ms); stale decodes stay on screen meanwhile (`loader::stale`).
- Full resolution only for the current photo when zoomed beyond the display image (`viewer::needs_full`, no tolerance), in tiles ≤ 4096 px; at most `loader::FULL_AT_ONCE` (2) such decodes run together (CER-92).
- Full-resolution tiles magnify with **Nearest** (`loader::PIXELS`, CER-85): beyond 100 % pixels are hard squares. Display textures stay linear (a stand-in while tiles load; crop and straighten draw them turned), so a photo smaller than the area loads its tiles beyond 100 % too (`viewer::needs_full`).
- A failed decode or full resolution is tried again after `loader::RETRY_AFTER` (2 s), `TRIES` (3) in all – workers wake for it on their own; when the full resolution stays out, the viewer says once that the enlarged picture is the preview (`Loader::full_unavailable`, CER-92).
- Workers upload textures themselves and make filmstrip thumbnails. `set_library` carries cached images over by path; a generation counter discards stale results.

### Analysis
- Two workers, nearest-first over the whole folder, paused 0.9 s after each navigation.
- Fast path: `stat` + one query; if `is_complete` holds, nothing is decoded. A model that failed to load is never waited for (`Capabilities`).
- Otherwise decode at 2048 px once and compute only what is missing: thumbnail → **fingerprint (FNV-1a over thumbnail pixels + full size)** → sharpness → exposure → faces → CLIP → SigLIP. Bumping one module's `VERSION` re-runs just that module.
- Metadata fast path: when only `metadata_version` is stale (or `files.keywords` is NULL), read metadata without decoding.
- **DB migration is additive only** (`PRAGMA table_info` + `ADD COLUMN`). Never drop or recreate tables – the index holds the user's rating history.
- Records are keyed by fingerprint (renames keep scores). Capture time, camera, body serial and a JPEG's end belong to the file: `files` columns with their own `metadata_version` (CER-92), read over the `images` ones, which stand in for a row whose file wasn't read again yet. The writer updates the file size in `files` after each write so our own writes don't trigger re-fingerprinting.
- `Analyzer::preload` fills the ScoreBoard when a folder opens (only when `depends_on_scores`). With score-dependent sort/filter the bar offers *Refresh order*; in name order marks refresh themselves (`refresh_marks`).

### Start-up and exit

**Reference values** (release, warm, measured 2026-10/11 – re-measure after touching these paths and compare):

| What | Value | How |
|---|---|---|
| Start to first photo on screen, since process creation (2026-12) | ~300 ms, ~340–360 ms with FXC shaders (users' case) | `pwsh tools/measure_startup.ps1` |
| … the first start of a new exe (a virus scanner reads it before `main`) | ~510–710 ms, 210–280 of them before `main` | a fresh copy of the folder, see the script's help |
| Next photo (neighbour prefetched) / a jump (`End`, fresh decode) | 0 ms / median ~45–50 ms | `browse: photo drawn N ms after the step` |
| Opening a folder, subfolders on, score sort: 1246 / 96 245 files | 20 ms / 0.63 s | `open:` log line |
| Exit (window frozen meanwhile) | ~50 ms, 0.3–0.4 s while the analysis runs | `exit:` log lines, `pwsh tools/measure_exit.ps1` |
| Video to its first frame | ≤ ~0.8 s on D3D12, ~1 s on the CPU | `cargo test --features video -- --ignored first_frame_times` (`CERNO_VIDEO_CPU=1`) |
| Full resolution when zoomed to 100 % (generated 20 MP JPEG) | ~165 ms | `cargo test --release -- --ignored split_view_costs` |
| Video thumbnail (256 px) from a frame helper | median ~140 ms | – |
| Photo show into a file, 52 s with 7 photos and 3 videos (RX 6700 XT; test build) | 720p 15 s, 1080p 22 s, 4K 26 s | `cargo test --release --features video -- --ignored export_costs` |
| Training the prediction after a rating | ~30 ms | – |

- `main` builds the `egui::Context` and the whole `CernoApp` **before** `run_native_ext`, so the first photo decodes while wgpu sets up. Before the first frame only the current photo decodes (`START_TARGET` 4K); prefetch starts after the first area-based `set_target`. wgpu uses one backend (DX12 / Vulkan+GL; `WGPU_BACKEND` overrides). On Windows `gpu::open_early` opens the graphics driver on a thread from the start of `main` and holds its adapters until eframe has its device: D3D12 has one device per adapter and process, so eframe's own, unchanged set-up finds it open. `start-up:`, `open:`, `browse:` and `exit:` log lines (info) measure – re-measure after touching these paths.
- eframe calls `on_exit`, then drops `CernoApp`, then the window: everything slow there is a visible hang. The taste trainer and analysis check a stop flag; `Analyzer::drop` leaks the ORT sessions to the process end.
- **Crashes leave a trace** (`crashlog.rs`, the owner's word of 2027-01-02): `crash.log` takes every panic, on Windows every unhandled exception in native code (`SetUnhandledExceptionFilter`: code, meaning, DLL + offset) and on Linux the fatal signals (written into a buffer on the stack, no allocation; the default follows). Each run logs into `cerno.log` (the last as `cerno.previous.log`, ≤ 20 MB a run); Windows' release build without standard error points it at the file. `sessions/<pid>.run` is held locked while Cerno runs and deleted last in `on_exit` (`clean_exit`); one that can be locked at the next start belonged to a run that ended badly – what it noted (`gpu` when the aesthetics models ran on the card, the last panic or crash) makes the card at the start (`app/crash.rs`, `ConfirmAction::Crashed`). Nothing noted (killed from the Task Manager): no card. With `gpu` noted the run after keeps the models on the CPU (`gpu::ANALYSIS_ON_CPU`), the card offers to keep it, the second time in a row it stays (`analysis_cpu`, *Settings ▸ AI models*); a clean exit after the card was used resets the count. Helpers (`--frames`, `--check-video`) log to standard error only.
- **A close with marks pending or failed is held** (`CancelClose`, retry, then `Close`; else the exit card after `EXIT_WAIT`).
- `on_exit` flushes and joins the writer, **then** carries out a pending deletion – keep that order.

### Compare mode and deletion
- `pinned` is the left photo, `current` the right; both share one `Zoom`; the loader keeps the pinned photo cached.
- `A` rejects the right photo, `D` the left, then compare ends (`photos::choose`); `Shift+A` / `Shift+D` keep comparing with the next photo (`next_contender`, path taken before the mark; already rejected passed over; forward only). Nothing is deleted in compare mode.
- `metadata::Rating` (`Unrated` / `Rejected` / `Stars`) is the one rating type everywhere; index stores NULL / −1 / 1–5.
- `DeleteQueue`: hidden immediately, 5 s countdown restarted per deletion, `Esc` / `Ctrl+Z` cancel all. Then a worker sets photos aside into `.originals`; `Db::record_deletion` moves their `files` rows. `Esc` priority: edit session → deletions → split view → zoom → four-up → compare → grid/scenes → fullscreen → selection → notice.

### One action at a time
- `app::gate::blocked(change, activity)` is pure and tested. **Every action that changes a photo asks `allowed()` first**; menu rows use `menu_block()` and are greyed out with the reason.
- A photo being moved takes nothing; while the index is repaired nothing takes anything (`Blocked::Repairing`); one being copied, or part of a photo show being exported, still takes marks; an edit in the writer blocks everything but marks; an open crop-and-straighten session blocks turns, `Ctrl+Z`, Edit elsewhere, copy/move.
- `filelock::FileLocks` is shared by writer, loader, analysis, edit render, copy/move: hold a path only around the I/O itself, never two at once; the UI thread never waits there. The analysis retries a photo (`Outcome::Retry`) when a mark is queued or its write generation changed.

### Languages
- Every user-visible text lives in `i18n::Texts`; each language file is one full struct literal (a missing text is a compile error). Texts with values are non-capturing closures as `fn` pointers. Add a text: field in `mod.rs` → all five files → `texts_show_their_values` if it takes values; `tools/i18n_edit.py spec.json` does all files at once.
- The language is a global atomic (`i18n::t()`), **English until `CernoApp::new`** applies the saved/system one. **Tests must never call `i18n::set`**; test formatting through the `format_*` helpers that take `&Texts`.
- `metadata` stays language-free; the UI localises. Model/backend names and file names are not translated. Wrapped text goes through `i18n::keep_together`.

### Info bar, view
- Info bar centre: stars (with the prediction hint), Aesthetics and Sharpness meters; the centre is as wide as its widest variant (`widest_centre`) so nothing moves while browsing. Left and right parts drop whole parts when they don't fit (`fit_parts`), never clip mid-word.
- `view::build` returns visible paths, `SeriesPlace`s, duplicate originals and `grouped` (capture-time sort only). Capture time ascending, no-time last; inside a series sharpest first, rejected last.
- Session maps (`Marks::ratings`, `labels`, `descriptions`) override the index until the writer flushed. A mark remembers the next path before the rebuild.

### Keyboard details
- `Tab` never reaches egui: `raw_input_hook` removes it (else `Space` would click a focused widget). A click gives a `Sense::click()` widget no focus in egui 0.37 (`info_bar::tests::a_clicked_star_keeps_no_focus`, CER-92 E7), so `Sense::click()` and `Sense::CLICK` behave alike here – check that test again after an egui update.
- Key tests run `read_keys` headless (`app::keys::tests::read`); send `Event::ModifiersChanged` along with the key.
- Digits (plain, Shift, Alt) are read by **physical** key (`keys::digit_key`, `alt_digit`) – layouts differ (AZERTY, German `Shift+0` = `=`). Key repeats don't rate.
- While a text field has the cursor, `handle_keys` does nothing.

### Mark writes
- UI updates at once; the writer debounces per file and merges rating, label and description into **one** ExifTool call, leaving out values that already match (nothing changed → dates untouched).
- `XMP-xmp:Label` English name or deleted. Stars: `XMP-xmp:Rating`, plus Microsoft rating tags **only if the file already has them**; `0` deletes; rejected = −1 and clears the Microsoft tags.
- Comment/keywords: read from XMP, else IPTC IIM; written with `-use MWG` (`MWG:Keywords`, `MWG:Description`) plus `-charset iptc=UTF8 -IPTC:CodedCharacterSet=UTF8` – which deliberately **creates IIM** where there was none.
- Lightroom's `lr:hierarchicalSubject` is only kept in step: a removed keyword takes paths that **end** in it along (`rating::args::kept_hierarchy`); a parent inside a longer path stays.
- IIM length limits (keyword 64 B, comment 2000 B) are **shown, never enforced** (`metadata::exceeds_iim`). No rights fields (creator, copyright, location …) are written.
- `Ctrl+Z` restores with `write_in_place` + file-time snapshot, then writes the marks the file had just before.

## Roadmap

Done: viewer, HEIC, index, analysis modules, culling features, model downloads, packages in CI. Open:
- Verify face detection / eye sharpness on real portraits.
- Linux verification (build, libheif, WebGPU on AMD/Vulkan).
- Before each release: `cargo audit`, check that SourceForge still has the pinned ExifTool (`CERNO_TEST_DOWNLOAD=exiftool cargo test -- --ignored exiftool`), check the vcpkg pin for libheif/libde265 fixes, record which ONNX Runtime binary `ort`'s `download-binaries` fetched (`ort-sys`'s `build/download/dist.tsv`).

## Release

1. Raise the version in `Cargo.toml` (the only source).
2. In the same commit: `CHANGELOG.md`'s `[Unreleased]` becomes `## [X.Y.Z] – YYYY-MM-DD` under a new empty `[Unreleased]`, and the AppStream metainfo gets `<release version="X.Y.Z" date="…">` (with its release page as `details` URL) at the top of `<releases>` – the `scripts` job checks both. On a `release/X.Y.Z` branch the metainfo line may come with the bump with a placeholder date (accepted only off `main` and off tags) and the heading later. A visible UI change also renews `screenshots/cerno-main.jpg` – on the photos `python tools/screenshot_photos.py <new folder>` downloads (CC0 from Wikimedia Commons, pinned by SHA-1; never the author's own photos), opened with `CERNO_DATA_DIR` set to a temporary folder.
3. Push `main`, wait for a green CI.
4. Only when the owner says so: `git tag -a vX.Y.Z -m "Cerno X.Y.Z"`, `git push origin vX.Y.Z`.
5. CI builds, attests and drafts the release (stops when the tag differs from `Cargo.toml` or the CHANGELOG lacks the section). Check notes, files, `SHA256SUMS.txt`. Before re-running a release job that got that far: `gh release delete vX.Y.Z --yes` (the tag stays).
6. Publish: `gh release edit vX.Y.Z --draft=false --latest` (the AppImage's update info follows *latest*).

## Gotchas

### Data safety and tests
- **The index at `%LOCALAPPDATA%\Cerno\data\cerno.db` is the user's live data.** Never delete it; DB tests use in-memory databases. **Smoke tests always set `CERNO_DATA_DIR`** to a temp folder (`directories` ignores `%LOCALAPPDATA%`; without it marks land in the live index and train the prediction), and run on generated photos, never real ones.
- Deletion tests pass a recorder as `DeleteQueue`'s `Remover`; `originals` tests use their own temp folders.
- Scripted smoke tests: post keys with `PostMessage(WM_KEYDOWN/UP)` to Cerno's window, capture with `PrintWindow(PW_RENDERFULLCONTENT)`. Modifiers: `AttachThreadInput` + `SetKeyboardState`. Arrows/Home/End/PgUp/PgDn/Ins/Del need the extended-key bit, or they arrive as numpad digits (→ marks!). **Never `SendKeys`.** Posted mouse messages don't work – test pointer behaviour headless (`Context::run_ui`, call `textures_delta.clear()`). Wait for a window titled "Cerno".
- **UI tests build their context with `theme::test_context()`** (the Semibold family must be bound). Its widths aren't Segoe UI's: check fixed-room labels on screen in all five languages.
- An `egui::Area` is invisible in its first frame: run two frames before looking at shapes. Tooltips need the pointer to rest.
- **Tests that build GStreamer pipelines take `playback::test_lock()`.**
- Don't click map links in scripted tests (they send coordinates out); `ui::details::tests` clicks headless.

### Files, metadata, ExifTool
- **EXIF orientation applies to everything but HEIC** (libheif applies `irot`/`imir`); video frames are turned by GStreamer.
- **Never `fs::read` a video** – it goes by path to a frame helper and by URI to GStreamer. Sidecar-format metadata through `metadata::read_for` / `read_sidecar`.
- `exiftool::locate` returns an absolute path and `spawn` starts exactly that file (only absolute `PATH` entries – an empty entry means the working directory).
- ExifTool needs `-charset filename=UTF8` (umlaut paths). `-P` shifts times by microseconds – `filetimes::Snapshot::restore` stays.
- **In-place writes are deliberately not atomic** (`-overwrite_original_in_place` keeps file identity and dates); a crash mid-copy can corrupt that one file.
- No torn reads: every read and write holds the file in `FileLocks`. Another program can still rewrite a file – don't cache decode failures forever.
- A downloaded ExifTool older than the pin is offered the pinned one (`tools::EXIFTOOL_VERSION` must match `EXIFTOOL.name`); the swap pauses the writer (`rating::Pauser`). Bumping needs version, size, SHA-256 and `EXIFTOOL_VERSION`.
- **Fingerprints depend on decoder and resizer** (zune-jpeg, libheif, fast_image_resize, sRGB conversion): a change only means re-analysis. Never use `DefaultHasher` for them.
- JPEG decode converts to sRGB once (`decode::to_srgb`); crop and straighten decode without it (`decode_for_edit`) and copy `-ICC_Profile` explicitly.
- **`decode::check_size` (≤ `MAX_PIXELS`, 200 MP) must stay in front of every decode path** – decoders allocate the whole frame from the header first.
- zune-jpeg decodes truncated JPEGs leniently (intended).
- Kept originals look deleted to an index without their `backups` rows (fresh `CERNO_DATA_DIR`).
- Linux always updates `ctime`; size-and-date sync tools (`rsync` without `-c`) may miss rating changes.
- When the index can't be opened Cerno runs on an in-memory DB and blocks edits (`Blocked::NoIndex`).
- `Library::open` makes the path absolute first; the index keys files by full path.

### Models and downloads
- Downloads (`download.rs`): HTTPS only on every hop, 60 s stall timeout (`download::STALL`), byte cap, `.part` resume via `Range` (`resume_plan`), system certificate store (`platform-verifier` – antivirus HTTPS scanning). Only bytes with the right size and SHA-256 are renamed into place. URLs name a commit or `models-1`, never `main` (`manifest::tests`). `CERNO_TEST_DOWNLOAD=1|full|exiftool|update cargo test -- --ignored …` checks the hosts.
- "Delete models" runs in the background and is refused while a download runs; `run_model` never loads a `Missing` / `Removing` model.
- DirectML is registered with `error_on_failure()` and falls back to CPU explicitly; needs `with_memory_pattern(false)`. **All sessions share one ORT environment** (`analysis::models::session_builder`) – a second `ort::init().build()` fails.
- ONNX outputs are picked by shape, not name. SigLIP: squash to 384, `v/127.5 − 1`, embeds already normalised. CLIP: short side 224 + centre crop + mean/std. YuNet: 640², BGR 0–255, letterboxed, CPU.
- Exposure counts a pixel as blown only when **all** channels ≥ 250.

### UI and egui
- **`run_frame` lays out twice** (before and after `handle_keys`): a key can empty the view, so nothing may index `view.paths` unchecked.
- **Panics**: `decode::catch_panic` around decode jobs and `CernoApp::guarded` around keys and commands rely on `panic = "unwind"` – never set `abort`. `main.rs` denies `unwrap_used`, `expect_used`, `panic` outside tests.
- **Nothing in the filter bar or menu bar changes width or appears/disappears while used** – greyed out instead (fixed combo widths, count slot, `Bars::toolbar_held`).
- A label in a `left_to_right` layout never wraps – wrapped text goes into a `top_down` block with `Label::wrap()`. Selectable labels eat tooltips: details rows use `.selectable(false)`.
- **egui ≥ 0.37 needs `monochrome_emoji_fonts`** for ★ (`Cargo.toml` names `egui` for that).
- The crop gesture senses drags only (`ui::edit::pointer_area`), so the drag starts at the press.
- Modal help/list/cards: `handle_keys` returns early; they are `Order::Foreground` areas; card height is remembered from the last frame. A card's button row goes through `modal::buttons` – a bare `with_layout` takes all the room and makes the card as high as the window (`cards_are_as_high_as_their_content`) – and its list through `modal::list_height`, so the buttons stay in sight.
- `with_maximized(true)` is unreliable on scaled Windows displays; only the command is used.
- German layout: `Shift` with `+` / `−` reports `CloseBracket` / `Slash` (crop's `size_keys`).
- **The gamepad's thread** starts 2 s after the first photo and is never joined. It wakes the window only for a button or a stick pushed out of its middle, never for one that trembles. On Windows `gilrs` polls every controller 125 times a second while it lives (and gets input only for the focused window), so the thread looks every 2 s whether there is one before it starts `gilrs`, and ends it with the last one. Tests feed events through `Reader::channel` (`Harness::plug_in_gamepad`); they never start `gilrs`.
- The only `rfd` dialogs are the folder pickers and the program picker.
- Icon: change `assets/icon-source.jpg` and regenerate with `tools/make_icon.py` – never edit `icon.png` / `icon.ico` by hand.

### Build, packaging, video
- **A git worktree builds `--features heic` only with `target/vcpkg` linked** (junction to the main checkout's).
- **HEIC on Windows is dynamically linked** (LGPL libheif/libde265 DLLs + licences beside the exe); never switch back to `x64-windows-static-md`; x265 (GPL) stays out. Linux links the system libheif. ExifTool ships only in the Windows packages, unchanged (`licenses/exiftool.txt`); the V2.5 head stays out of the binary.
- **The Windows install directory is the data root** (`%LOCALAPPDATA%\Cerno`, data in `data\`); the uninstaller deletes data only with the opt-in box – `test-installer.ps1` asserts it.
- **The VC++ runtime is not part of Windows**: `build.ps1` copies it app-locally and fails on imports found only in System32. `crt-static` is no option.
- **The Windows package carries its own GStreamer** (pinned in `install-gstreamer.ps1`, CI caches the installer – bump the key with the version – and the installed tree without static libraries and headers, `-Slim`, whose key follows the script); licence-checked plugins only (`mpegpsdemux` left out). `playback::configure_environment` (first in `main`) sets the plugin path, registry in the data folder, `GST_REGISTRY_FORK=no`. A dev exe uses the per-user GStreamer (`engine::use_installed`). FFmpeg in GStreamer's MSVC build must stay LGPL – check with every new GStreamer version.
- **Delay-loaded DLLs** (GStreamer, GLib, DirectML, libheif, OpenGL, dbghelp): a missing one kills Cerno at its first call (0xC06D007E, no crash log), so `dlls::load` checks first. A new delay-loaded DLL needs the same.
- **Linux**: HEVC decoding is a dlopen'd libheif plugin – the `.deb` depends on `libheif-plugin-libde265`, the AppImage bundles it (`LIBHEIF_PLUGIN_PATH` in our own `AppRun`, patchelf rpath). The AppImage bundles no GStreamer/GLib/FFmpeg (`build.sh` fails if one slips in). winit/wgpu/xkbcommon are dlopen'd, so the `.deb` lists them by hand. The desktop file stays `cerno.desktop` (= app id) and lists no video types. CI install tests: `.deb` on Ubuntu 24.04 + Debian 13, AppImage also on Fedora 44 and Arch.
- The `.zsync` lands in appimagetool's working directory – `build.sh` runs it inside `dist/linux`; keep the file name pattern.
- `cerno --version` on Windows prints only through a redirect (GUI subsystem); `build.ps1`'s PE check refuses a non-release `cerno.exe`.
- cargo-packager config is camelCase with `deny_unknown_fields` (`installer-mode`, `custom-language-file`); `packaging/windows/*.nsh` stay **UTF-8 with BOM**.
- **Video playback**: Windows refuses to move a playing file – copy/move/delete/exit wait for `Player::stop`'s `Release`. Take the stride from the mapped frame (D3D12 pads rows). No sound device is no error (restart with `fakesink`). `Player::status` reads the bus only after the start thread is through (`start_done`); never `timed_pop_filtered` on that bus. A pipeline may stall before its first frame: `FIRST_FRAME` timeout, D3D12 → CPU, CPU retries once; nothing is remembered. Videos show only Details › File (`playback::probe`), no histogram.

### CI
- **Actions pinned by commit**: every `uses:` in `ci.yml` names a 40-hex commit with its version as a comment; `grep -n '@v[0-9]' .github/workflows/ci.yml` must find nothing. To bump: `gh api repos/<owner>/<repo>/commits/<tag> --jq .sha`, check the exact tag with `gh api "repos/<owner>/<repo>/tags?per_page=100" --jq '.[] | select(.commit.sha=="<sha>") | .name'`, replace every line of that action, run the workflow by hand. `dtolnay/rust-toolchain` is a `master` commit with `toolchain: stable` – never the `stable` branch's commit. zizmor fails the run on any finding; its ignore comment goes after the version comment (`# v6.1.0 # zizmor: ignore[cache-poisoning]`).
- **Speed**: the longest chain counts – `package-windows`, then `package-linux` with its install tests; on both the release build is most of it. **Only a tag builds with `Cargo.toml`'s release profile** (`lto = "thin"`, one codegen unit); every other run overrides it with `lto = "off"` and 16 units (`CARGO_PROFILE_RELEASE_*` in the package jobs), so the packages of `main` are no measure of speed or size, and a tag's run takes several minutes longer: rust-cache keys its cache by these variables, so a tag starts without one. What keeps the rest short: Windows' tests are two jobs side by side (`windows` without features, `windows-video`), cached trees stand in for installers (GStreamer; `target/vcpkg/installed`, keyed by revision and runner image), the zip is packed beside the installer and the `.deb` beside the AppImage, and `packaging/linux/draw-photo.sh` stops Cerno once it logged the first photo. **A tag never uses the cached GStreamer tree**: it installs from the installer, checked by SHA-256. (libheif's cached tree it does use, trusted like vcpkg's binary cache before.) The caches behind the trees – the installer in `windows-video`, vcpkg's binary cache – are restored every time although unused, or GitHub drops them after 7 days unread. A job added that must pass before a release belongs in `release`'s `needs`.
- **The `scripts` job** lints what isn't Rust: actionlint (+ shellcheck on bash `run:` blocks), zizmor, shellcheck over `*.sh` and `AppRun`, PSScriptAnalyzer over `*.ps1`, `desktop-file-validate`, `appstreamcli validate --no-net --strict`, and the CHANGELOG/metainfo/version check. Silence a finding where it occurs with its reason, never in a settings file.
- In a bash `run:` block a negated command (`! grep …`) never fails the step – write `if grep …; then exit 1; fi`.
