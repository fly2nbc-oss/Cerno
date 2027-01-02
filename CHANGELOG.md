# Changelog

All notable changes to this project are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), versioning follows [Semantic Versioning](https://semver.org/).

---

## [Unreleased]

## [1.25.1] – 2027-01-02

### Fixed

- **Soft eyes are recognised again** – a face that moved in front of a sharp table read as sharp, while sharp faces in the background or in group photos were called soft. Cerno measured a small square around each eye point and counted the sharper one: on a turned or moved face the point often lies beside the face, on the sharp background, and small faces were enlarged before they were measured, which makes any face look soft. Now the whole eye band of the largest face counts, and only a face large enough to judge that is clearly a face turned towards the camera – hair, a wall or the back of a head no longer counts. The warning comes only for clearly soft faces. Every photo with faces is measured again once, in the background.

### Changed

- **Soft eyes are a mark beside the sharpness** – *Sharpness · eyes soft 100 %* with an orange bar said two things at once. The value and its bar now stay the whole picture's, and soft eyes show as an orange face symbol after the bar; its tooltip says what it means.

## [1.25.0] – 2027-01-02

### Added

- **Cerno says when it crashed, and why** – a crash inside a graphics driver or another library used to close Cerno without a word and without a trace. Now every crash is written into `crash.log` in the data folder, on Windows with the DLL it happened in, and each run keeps its log in `cerno.log` (the run before in `cerno.previous.log`). At the next start a card says that Cerno ended unexpectedly, quotes the last message and offers the data folder. A run ended from the Task Manager gets no card.

- **The AI rating moves to the processor when the graphics card crashed under it** – if Cerno crashed while the aesthetics models ran on the graphics card, the next start runs them on the processor: slower, but safe. The card offers to keep it that way; after the second time it stays so on its own. *Settings ▸ AI models ▸ AI rating on the processor* switches it back and forth.

### Fixed

- **ExifTool downloads again** – SourceForge no longer has ExifTool 13.59, so *Settings ▸ Data ▸ ExifTool* failed with 404 on Windows. Cerno now fetches 13.72; an ExifTool 13.59 that Cerno downloaded before is offered the update.

- **No more crashes during the analysis on laptops** – on a laptop with an Intel chip and a GTX 1050 the graphics driver gave up again and again while the aesthetics models ran, and Cerno closed itself. The models now run on the graphics card only when it has 6 GB of memory of its own, and on that card – before, DirectML took the first one, on a laptop the chip in the processor. Otherwise they run on the processor: slower, but steady.

### Changed

- **Sharpness on a fixed scale** – the same photo showed anything from 6 to 100 % for its eyes, depending on the folder: the value was its rank among the other photos, and the old measure read a close-up far lower than the same face small in a group photo. Cerno now measures how much of the detail a slight blur takes away, the eyes on a crop of one size, and shows the value on a fixed scale – a photo reads the same in every folder. The eyes no longer replace the value under a portrait; when they are clearly softer than the rest, it says *Sharpness · eyes soft*. *Probably blurry* follows fixed values too. Every photo is measured again once, in the background.

- **The start screen shows the first steps** – instead of a small grey line, two rows say what is missing and what it is for: saving stars and colours in the photos (ExifTool) and, optionally, rating photos by how good they look (the AI models). Each has its button; on Linux a button copies the install command.

- **The update question waits for the first photo** – it no longer covers the start screen at the very first start, but comes a few seconds after a folder's first photo showed.

- **Clearer settings** – a dot marks the section where something is missing. *AI models* starts with what they are for and a download button that names the size; the technical rows follow under *Details*, and *Reset prediction* and *Delete models* are greyed out while there is nothing to reset or delete. *Data* shows ExifTool in one short line, says *included* for the ExifTool of the Windows package, and on Linux offers the install command with a copy button.

- **The Windows installer and portable zip bring ExifTool along** – stars, labels, comments and keywords work right after installing, without a download. It is the official, unchanged package (13.72) beside `cerno.exe`; `licenses/exiftool.txt` names its licences. An ExifTool downloaded before stays in the data folder, unused. On Linux ExifTool still comes from the distribution.

## [1.24.0] – 2026-12-30

### Added

- **Three more styles for the photo show** – *Fade* lets each photo go into the dark and the next one come out of it, *Push* moves each photo off the screen with the next one on the bar, from changing sides, and *Album* lays prints with a white edge on one another, each a little turned. They show in the preview and in the saved video, too; the card has the eight styles in two rows.

### Changed

- **Opening `.originals` shows what lies in it** – the hidden folder, or a deleted photo in it, opened from a file manager, dropped on Cerno or chosen as a folder used to show the other photos of the folder. Now the filter shows the deleted photos only, starting at the one opened; a saved filter is set aside (`Shift+F` brings it back). The kept original of an edited photo opens that photo, and a hint says so.

## [1.23.0] – 2026-12-30

### Added

- **One window for the settings** – `Ctrl+,` or *Settings …* in the menu bar opens everything that is set once in one place: *General* (language, continue at the last photo, updates), *Photos* (RAW+JPG, Live Photos), *Rating* (move on after a mark, gamepad), *AI models* and *Data* (ExifTool, index, folders). A sentence below each switch says what it does, and every change applies at once. *About Cerno* (`I`) moved there from the help as the last section, its update check to *General*, *Open data folder* to *Data*. The window takes the place of the *Models & data* card and the menu's language list; the menu keeps *Move on after a mark* and *Include subfolders*, which change while sorting photos.

### Changed

- **The photo show's *Still* moves towards faces** – slowly closer to the people in a photo, without cutting a group, and the movement goes on while the next photo fades in. Photos without faces come closer as before. The preview and the saved video show the same.
- **The folder tab's top stands still** – *Open folder*, the folders opened last (five at most) and the title *All folders* stay in sight; only the tree below them scrolls. The start screen still lists eight.
- **No histogram for videos** – it showed the still picture's, whatever was playing.

### Fixed

- **Videos in the photo show** – a video stayed black until all of it had been looked through for its best part: several seconds for half a minute of video, its whole place in the show for a long one, and the photos after it could stay black, too. It now shows from its first moment, the search goes on beside it and takes six seconds at most (30 when the show is saved as a video).
- **The start screen no longer scrolls** when all of it is in sight.

### Security

- **Two libraries of the Linux version updated** – `zbus` 5.19.2 and `zvariant` 5.15.2 close gaps through which another program on the same computer could use up Cerno's memory (RUSTSEC-2026-0740, RUSTSEC-2026-0741). Windows doesn't use them.

## [1.22.0] – 2026-12-29

### Added

- **Photo show** – `T` (or the first row of the menu bar) opens a card with a running preview, silent or – with `Space` – with its music; everything is preset, so `T` and `Enter` start the show in full screen. It takes the selection, the photos shown or the folder's pins, with their videos, in the order they were taken.
  - **Cut to the music** – choose a music folder once and tick pieces (or drop files on the card). Cerno finds the beats and bars on this computer and cuts on them; the pieces set the length. When they are too short for the photos shown, the weakest stay out – rejected and probably blurry photos, duplicates, the lesser ones of a series first – and Cerno names a piece with which all fit; *Choose …* (`L`) shows every picture in one grid, bright when it is in the show, dark with the reason when not, and a click changes it. Videos always get their share and play in the preview, too. A selection and pins always come whole. Without music the show runs at an even pace.
  - **Four pieces come along**, free of rights (CC0): *Vaporware* by The Cynic Project, *Balance* by Komiku, *Apple Cider* by Zane Little Music and *Rhythm Garden* by congusbongus.
  - **Five styles** – Still (long cross-fades), Clear (clean cuts, portraits in pairs), Glide (a band), Layers (two or three photos build up) and Pulse (fast cuts on the beats) – and three paces. Crops keep faces, else the sharpest spot, in sight.
  - **Videos show their best part** – lively where the music is loud, calm where it is quiet; their sound is off or soft, then the music steps back.
  - **Save it as a video** – *Export …* (`E`) writes the show as an MP4 in 720p, 1080p or 4K, as H.264, which plays everywhere, or as smaller HEVC, with the graphics card's encoder or the system's. It looks like the show in the window and goes on in the background while you rate photos; a bar tells the time left and can cancel it.
  - In the show `Space` pauses, `←` / `→` change the picture, `↑` / `↓` the volume, `Esc` ends it; on a gamepad the triggers, A and B. The display stays on (Windows).
- **Cull with a gamepad** – one on USB or Bluetooth is recognised by itself, also when it is plugged in later. The triggers and the left stick go through the photos (the stick also through the grid's rows), the D-pad gives 2 to 5 stars, X rejects and Y pins; the same button again takes the mark away. Shortly after stars or a rejection the next photo comes – until then the mark can be changed. A goes in (100 % at the face or sharpest spot, or the grid's photo) and B back, the right stick moves the enlarged photo, LB compares, RB shows the grid, Back undoes. Start opens a quick menu, large enough for the sofa: delete, with the usual 5 seconds to bring the photo back, and full screen. In a question A chooses and B goes back; what can't be undone only the mouse or keyboard confirm. The help (`F1`) shows the buttons in their colours on a page of its own; hints grow while the gamepad is in use. *Settings ▸ Gamepad: move on after a mark* keeps marks on the photo. The gamepad rests while you type and while another window is in front.
- **The mouse pointer leaves the photo in full screen** – on `F11` it disappears over the photo and comes back at the first move, click or turn of the wheel; after resting for two seconds it goes again. Over a bar, the video controls, a card, the grid and the scenes it stays (CER-90).

### Changed

- **The menu bar is grouped by what its rows act on** – the photos shown (or the selection), the whole folder, the pins of every folder, then the filters, the view and the settings. The groups' titles alone say how many photos they are about, so the rows are short enough to read whole. Compare, the four-up view and full screen are in *View*, *Overlay* is now called *Check*, greyed-out rows are easier to read, and the row under the pointer is neutral grey – blue means "on".
- **Videos always fill the window** – a video smaller than the photo area is enlarged to fit it, playing and as a still picture; photos still stop at 100 %.
- **Cerno starts a little faster on Windows** – the graphics driver, the longest single part of a start, is opened at the very beginning, while the folder, the first photo and the window get ready. The first photo shows about 35 ms earlier (about a tenth).

### Fixed

- **Cards are only as high as their content again** – since 1.21.0 *Models & data*, questions and the other cards (rename, file list, keywords, camera time, unsaved marks) filled the window from top to bottom.
- **Cards in a small window** – the lists on the rename, file list and keyword cards get shorter there, so the buttons stay in sight; long button texts keep their distance from the edges, and the keyword search field is as high as the others.
- **Long lists scroll** – in a low window a list of programs or languages ended at the window's edge, and the rows below it could not be seen.

### Under the hood

- **CI is faster** – Windows' tests with and without video run side by side, GStreamer and libheif come from a cache of what was installed, the packages are packed in parallel, and the install tests stop as soon as Cerno drew the photo. Only a release is built with full optimisation; the packages of other runs are built quickly instead. The checks are the same; a release still installs GStreamer from the installer, checked by SHA-256.

## [1.21.0] – 2026-12-21

### Changed

- **`Delete` takes the selection** – while selected photos are shown, `Delete` sets them aside together, as *Delete selection* in the menu does, and the countdown names how many; `Esc` brings them all back. Without a selection it deletes the photo shown as before; `F2` always renames the photo shown.
- **Narrow windows keep room for the photo** – the window can no longer be made smaller than 640 × 420 points (was 480 × 320, where the menu bar and the details panel left no photo at all). Below 900 points the details panel lies over the photo instead of pushing it aside; what lies under it takes no click, drag or wheel, and the grid, the scenes, two or four photos, the browse arrows, the navigator, the video bar and notices keep to the room it leaves. Where the menu bar and the details panel together would leave less than 300 points, the one switched on last shows and the other waits; its button, `F9`/`F10`, `Tab` or `Ctrl+Tab` bring it back. The info bar keeps the name and the position in any width, shows only the scores that fit whole, and keeps the stars and the reject mark clear of the buttons at its right end, so a click on *Scenes* can no longer set three stars.
- **Top N and *Deleted* alone say that they exclude each other** – with only the bin box ticked, Top N showed an empty view (deleted photos are never among the best). Now Top N is greyed out with the reason while only *Deleted* is ticked, and the bin box while Top N is on.

### Fixed

- **Renaming never overwrites a photo whose name differs in case only** – on Linux (and on a Windows folder with case sensitivity on) a folder can hold `a.jpg` and `A.jpg`; renaming one to the other's name now finds the name taken (a batch gives `_1`) instead of replacing the other photo. On Windows changing only the case of a name works as before.
- **A key held down acts once** – `Del`, `X`, `V`, `S` (also with `Shift`) and `A` / `D` in compare no longer repeat while held, so a key pressed a moment too long can't delete, reject or pin the photos that move up behind it. The arrows still repeat.
- **Cards fit small windows** – a card higher than the window (*Models & data*, the marks not saved, …) scrolls inside itself instead of running over its edge, a click on its lower part no longer closes it, and it no longer keeps the window redrawing all the time.
- **The index check waits for an open card** – when *Check and compact* finds damage while another card is open (a name being typed in *Rename*, …), the repair question waits until that card is closed, and an `Enter` pressed as the question appears no longer starts the repair.
- **Selection counts agree** – after `Ctrl+A` the notice counts the selected photos a filter hides, as the info bar does, and *Pin selection* is greyed out with the reason while the filter hides every selected photo.
- **Texts say what the keys do** – the shortcuts page names `Ctrl+A`, says `Esc` (not `Enter`) goes back to the photo, and uses `Strg` throughout in German; the tips say where this photo's actions are now (the details panel's *Edit* tab), that pins and the selection stay in Cerno, and that in the filter mode `0`–`9`, `X`, `V` and `S` only tick filters. A folder without photos says it has no supported photos or videos (not only "no JPEG or HEIC"), one pinned photo is no longer "1 photos", and a Live Photo's volume no longer offers `↑ ↓`, which browse there.
- **Repairing the index ends** – when the photos' table itself was damaged, the repair went through every number between the lowest and the highest key, which for the photos' fingerprints could take practically forever; it now goes by the keys there are and names what it could not read.
- **Two photos swapping names keep what is theirs** – when a rename swaps two names (`A` → `B`, `B` → `A`), each photo keeps its pin, its stars not yet written, its RAW and its kept original, and `Ctrl+Z` swaps them back; before, one photo could take the other's.
- **A RAW + JPG pair is copied, moved or renamed whole or not at all** – when the RAW or a sidecar could not follow, the JPEG went alone; now the files already through go back, and the notice names the photo. A destination where the RAW's sidecar name (`IMG_1.xmp`) is already taken skips the photo instead of giving it another photo's marks.
- **Another folder opened meanwhile changes nothing of the last one's work** – a folder dropped on the window while a card is open (rename, a question) waits until it is closed, and says so; a comment still being typed is saved with its RAW before the folder changes; a deletion that ends after the switch no longer shows up in the new folder's 🗑 box; photos being put back keep going and their pins follow.
- **Nothing written during an index repair is lost** – a pin, a setting or a score written while the repair copied the index went into the old file only; the repair now notices and copies once more before it swaps the files. While it runs, marks, pins and file actions wait and say why.
- **`Ctrl+Z` takes back stars or a colour that changed only a pair's RAW** – pressing `5` on a JPEG with five stars whose RAW had two set the RAW to five without an undo entry, so `Ctrl+Z` took back an older action instead.
- **A failed first write leaves no empty sidecar** – the first mark on a RAW, BMP or video creates its `.xmp`; when ExifTool failed right after, an empty one stayed and from then on hid the RAW's own stars and keywords. The new sidecar is now filled under a name of its own and only then takes its place.
- **Marks survive a `Ctrl+Z` of an edit whose mark write fails** – putting back a photo's original writes its later stars, colour and comment again; when that failed, they were gone. They now wait among the marks not saved and are tried again.
- **Edit elsewhere notices every save of the other program** – a star given in Cerno while the program was open could make its next save look like Cerno's own, so the photo was not reloaded and dropped marks were not put back. And a save that dropped the comment and keywords after you had browsed on gets them back from when the program was started.
- **Copies with the same pixels keep their own capture time, camera and end** – the index kept these per picture, so two copies with another time or camera (a time zone fixed in one), or a copy cut short beside a whole one, showed each other's: wrong order, series, scenes, renaming dates, and a whole photo marked incomplete. They are now kept per file; after the update each photo's metadata is read once more in the background, without decoding.
- **The Edit tab's *Delete* takes only the photo shown** – also while other photos are selected; `Delete` still takes the selected photos shown.
- ***Unpin all* inside the collection leaves no unpinned photos behind when the folder it was opened from is gone** – the collection empties and the error saying why stays.
- ***Show deleted photos* in a folder with only deleted photos shows them whatever filter was saved** – the other filters go off, the sort stays.
- **Zooming in on several very large photos at once takes less memory** – the four-up view zoomed in decoded up to four photos at full resolution together (a 200 MP photo takes about 600 MB while it is decoded); now at most two decode at a time, the others follow.
- **A photo that could not be read for a moment is read again** – when another program held the file briefly (a virus scan, a sync), the photo stayed an error, and zoomed in to 100 % only the enlarged preview showed, without a word. Cerno now tries again after two seconds, three times in all, and says when the full resolution stays out.
- **The update check asks at most once a day, also without network** – a check that got no answer was tried again at every start of the day. A try now counts whether it was answered or not; *Check now* in About Cerno still asks at once.
- **Renaming thousands of photos no longer freezes the window first** – planning the order took seconds for a few thousand photos (a second for 4 000), with the window standing still. It now takes milliseconds, and a rename that runs longer than half a second shows its progress bar.
- **A photo opened directly is the one that shows** – when the saved filter hid it (only pinned photos, say), Cerno showed the first photo the filter let through, without a word, and a star set at once went to that one. Now the filter is switched off for now, the photo asked for shows, and a hint names it and `Shift+F` to bring the filter back. In German the feature is now called *Filter kurz aus* throughout.
- **A folder whose photos were all deleted keeps the way back** – it showed the start screen, without the filter bar and its bin box, so the deleted photos could only be found in the hidden `.originals` folder. Now the folder stays open with *Show deleted photos (n)* in the middle, and the filter bar and `Ctrl+F` work as usual.
- **Unpin all inside the pinned photos goes back** – the collection kept showing the photos no longer pinned, and copy, move and delete still offered them. Now Cerno goes back to the photo and folder the collection was opened from, as switching it off does.

## [1.20.0] – 2026-12-20

A selection for the actions on many, the photo's actions in the details panel, thumbnail sizes per view, and a check for the index.

### Added

- **Thumbnail sizes above the grid and the scenes** – three buttons at the right end of the folder row set small, medium or large thumbnails; `Ctrl` + mouse wheel still works. The grid and the scene view each keep their own size, and both come back at the next start. The folder row now also shows above the scene view (`F7`).
- **Check and compact the index** – *Models & data* shows the index's size and *Check and compact*: Cerno checks the index for errors and, when it is sound, keeps a copy (`cerno-backup.db`) and frees unused space. When it finds damage nothing is changed and a card offers the repair: after a copy Cerno builds the index anew from everything still readable, keeps the damaged file beside it and names what could not be read.
- **Select photos for copy, move, delete and rename** – `Ctrl` + click selects a photo in the grid, the scenes or the filmstrip (again: lets it go), `Shift` + click selects a range, a frame dragged with the mouse in the grid or the scenes adds every photo it touches (a click between the cells clears the selection), `S` the photo shown (`Shift+S` and on to the next), `Ctrl+A` every photo shown. While photos are selected, *Copy*, *Move*, *Delete* and *Rename* in *Visible photos* take only them and say so; selected photos a filter hides are left alone and counted. The info bar shows how many are selected, the filter bar has a *Selected* box, *Pin selection* pins them all. The selection is saved nowhere: `Esc` or a click on its count clears it, and it ends when another folder opens.

### Changed

- **What acts on the photo shown moved to the details panel** – its tabs are *Values | Edit | Description*; *Edit* holds the stars, colour, reject, pin, compare, crop and straighten, turns, undo, edit elsewhere, rename, show in Explorer, camera time and delete that were the menu's *This photo*. `Ctrl+Tab` reaches it like the other tabs.
- **The left bar shows *Folders | Menu*** – folders first, and *Open folder* is the folder tab's first line. The menu keeps *Visible photos*, *View* and *Settings*.

## [1.19.0] – 2026-12-20

Folders at hand: a folder tree in the left bar and the subfolders above the grid, the mouse wheel by whole rows, and `I` for *About*.

### Added

- **Folders in the left bar** – the left bar has a second tab, *Folders*, beside the menu: the folders opened last on top, below them every folder of the computer as a tree, the open folder unfolded and marked. A click opens a folder, the arrow beside it only unfolds it. `F9` shows the tab (again hides it), *View ▸ Show folders* too; `Ctrl+F9` chooses a folder with the keyboard – the arrows move and unfold, `Enter` opens, `Alt+↑` opens the folder above, `Esc` ends.
- **Folders above the grid** – in the grid (`F6`) a row above the photos goes one level up and into each subfolder with a click; subfolders that don't fit are behind *+n more*, which shows the folder tab. The row also shows in a folder without photos and when a filter hides every photo, so the way on is never lost.
- **`I` opens *About Cerno*** – the help's third page (version, licence, reporting a problem) in one key; `I` again closes it.

### Changed

- **The filmstrip moved from `F9` to `F4`** (`Alt+4` stays), so `F9` can show the folders.
- **The mouse wheel moves the grid and the scene view by whole rows** – one notch is one row of thumbnails (in the scene view a scene's first row comes with its header), so a long folder goes by much faster and every stop shows whole rows. A touchpad still scrolls smoothly; `Ctrl` + wheel still changes the size.

## [1.18.0] – 2026-12-15

Folders reopen where you stopped, folders kept online only by OneDrive or Dropbox are culled without downloading everything, and real pixels beyond 100 %.

### Added

- **Folders reopen where you stopped** – a big folder culled over several sessions opens again at the photo shown when you left it (for another folder, the pinned photos or at exit), not at the first. If that photo is gone or the filter hides it, Cerno starts at the next one by capture time. A short hint names the photo and its place; `Home` goes to the first. A photo opened directly still wins. The place is kept in Cerno's index, never in the photos; *Settings ▸ Continue at the last photo* switches it off.
- **Cull folders kept online only** – in a folder that OneDrive, Dropbox or iCloud keeps in the cloud (Windows), Cerno no longer downloads every photo on opening. A photo kept online only shows a cloud instead of its thumbnail (or its thumbnail from the index, with a small cloud) and is skipped by the analysis; it is loaded only when you open it – the photo in the single view, beside it in compare mode, or zoomed – with a short "Loading from the cloud …". Once it is on the disk, the analysis takes it up. Browsing never fetches the neighbours ahead, and a Live Photo clip kept online only stays a video of its own until it is on the disk. Stars and labels are written as before (which downloads that photo).

### Changed

- **Real pixels beyond 100 %** – zoomed in further than 100 %, every pixel of the photo shows as a hard square instead of a soft blend, so you judge sharpness on what the file holds. Up to 100 % nothing changes.
- `serde` 1.0.230 and `owned_ttf_parser` 0.25.3 replace yanked versions.

### Fixed

- **The right key for the filter bar** – while a filter hides photos and the filter bar is off, the tooltip on the photo count named `T`, which does nothing since 1.16; it now names `F`.

## [1.17.0] – 2026-12-06

A start screen that opens the folders you used last, and keys for the pins of every folder.

### Added

- **The folders opened last on the start screen** – up to eight, newest first, each with its name over its path; a click or `1`–`8` opens one. A folder that is gone – an unplugged drive, a renamed folder – stays in the list greyed out and says why. Cerno looks at them in the background, so a missing network drive never holds up the start.
- **Keys for the pins of every folder** – `Alt+V` shows the pinned photos of every folder (and goes back), `Ctrl+Shift+V` unpins them all after a question. The menu rows show the keys; the pin box's tooltip names them.

### Changed

- **A calmer start screen** – "Open folder" with the way without it beside it, the folders opened last, and the keys to begin with in one line (`H` shows them all). What is still to set up shows as a warning line.
- **Pin moves up in *This photo*** – right behind Reject, with the other marks.
- `pin-project-lite` 0.2.19 replaces the yanked 0.2.17.

## [1.16.0] – 2026-11-22

Rename photos with `F2`, iPhone Live Photos as one photo, pins kept in Cerno with a collection across folders, crop and straighten in one tool – and a reviewed key layout: views on `F5`–`F8`, every filter key on `F`.

### Added

- **Rename photos** – `F2` renames the photo shown, `Shift+F2` every photo the filter shows. The card offers four patterns from the capture time: `2026_08_23__191546`, `2026-08-23 19.15.46` (Dropbox / OneDrive), `20260823_191546` (Android) and `2026-08-23_Roadtrip_001` (day, a text – the folder's name to start with – and a counter in capture order); `↑`/`↓` or `F1`–`F4` choose one. A single photo's name can be typed over; several photos show each old and new name before anything happens. The list shows each new name in colour. The time is the photo's EXIF capture time; only a file without one is named by its file date. A name already taken gets `_1`, `_2` …, the extension stays, the RAW of a RAW+JPG pair and sidecars take the new name too, and stars, labels, scores and the kept original follow. `Ctrl+Z` gives the old names back. Also in the menu bar (*This photo*, *Visible photos*).
- **iPhone Live Photos as one photo** – a HEIC or JPEG and the short `.MOV` of the same name show as one photo with a `LIVE` badge, so a phone folder no longer shows every second item as a clip. Marks go into the picture; copy, move, delete, put back and rename take both. `Space` plays the motion once, as on a video – `Shift+Space` and the arrows move on. Only clips Apple marked as a Live Photo's, or at most 4 s long, are taken in; real videos stay on their own. *Settings ▸ Live Photos as one photo* switches it off.
- **Pin photos in Cerno** – `V` pins the photo shown, `Shift+V` pins it and moves on: a pre-selection while culling that is never written into the file, beside the stars and colours that are. A pin on the thumbnail and in the info bar shows it; the new pin box at the start of the filter bar shows only the pinned photos (`V` ticks it in the filter mode). Pins are kept in Cerno's index, survive a restart and follow a photo that is moved, renamed, deleted or put back. `Ctrl+Z` takes the newest back; *Visible photos ▸ Unpin all* takes them all away after a question.
- **The pinned photos of every folder as one collection** – *Visible photos ▸ Pinned photos of every folder* shows them together, named below their common folder, to browse, rate, compare, copy or move like a folder's photos; their RAWs and Live Photo clips ride along. Camera time, deleted photos and subfolders belong to a folder and are greyed out meanwhile; switching it off goes back to the folder it was opened from.
- **Crop and straighten in one tool** – `R` opens one session for both, as most photo programs do: the frame lies over the photo, the mouse wheel or `,` and `.` turn the photo under it (Shift finer), a fine grid shows while it is turned, and `Enter` writes both at once – one new JPEG instead of two. `S` is free.
- **Videos take their capture time from their header for renaming** – iPhone videos carry it, so the date patterns work for them too.

### Changed

- **Keys reviewed** – the views move to `F5` photo, `F6` grid, `F7` scenes and `F8` faces, still in the order of the view switcher; the filmstrip moves to `F9` (`Alt+4` stays). Full screen is `F11` alone and the faces grid `F8` alone. Every filter key is on F now: `F` shows the filter bar (was `T`), `Shift+F` sets the filter aside (was `Shift+T`), `Ctrl+F` stays the filter mode. Help is `F1` or `H`; `?` is gone. `T`, `G`, `F3` and `F4` are free. In the filter mode (`Ctrl+F`) Backspace shows all photos – `Del` now only ever means deleting. The help's tips say what Shift does: with `0`–`9`, `X`, `A` or `D` it marks and moves on, with `C`, `Tab` or `T` it does more.

### Security

- `url` 2.5.9 fixes a stack overflow on nested `blob:` URLs (RUSTSEC-2026-0592).

## [1.15.2] – 2026-11-20

No code signing for the Windows packages: the prepared signing and its policy are gone.

### Removed

- The code signing policy and the prepared SignPath signing: the SignPath Foundation declined Cerno, and no other signing is planned. The Windows packages stay unsigned (SmartScreen asks once).

## [1.15.1] – 2026-11-10

Large folders open faster with a sort or filter, and the Windows packages bring GStreamer 1.28.8.

### Changed

- **Large folders open faster with a sort or filter** – with a sort by aesthetics, sharpness, stars or time, or any filter, opening a folder read every photo's file date once more and asked the index photo by photo; the window stood still meanwhile. Now the folder listing brings the dates along (on Windows) and the index is read once per folder: a year folder with 1 246 photos opens in 20 ms instead of 140 ms, a folder with 50 000 photos and subfolders on in 0.25 s instead of 6 s.
- **GStreamer 1.28.8** – the Windows packages bring the newer bug-fix release of GStreamer for video playback (until now 1.28.7). Its FFmpeg is still built without GPL and non-free parts.

## [1.15.0] – 2026-11-09

A scene view, the filter bar from the keyboard, the photo whole and at 100 % side by side, bursts compared pair by pair, keyword filters and suggestions, view keys in the switcher's order (`F2`–`F5`) – and libheif 1.23.7 for HEIC.

### Added

- **Scene view (`F4`)** – a view like the grid in which photos taken close together that look alike are grouped into scenes. Every scene starts a new row under a slim line with its time, its number of photos and the camera(s); every photo keeps its cell, nothing is hidden. Single photos that follow each other share rows under one *Single photos* line, so the view stays compact. Series and single photos join one scene when they follow within 2 minutes, the scene stays within 10 minutes, and they look like the scene's first photos (the same measure as *similar photos*); without the aesthetics models only series group. Photos without a capture time come last. The scene view always shows capture-time order – the filter bar's sort box is greyed out there and says so –, the filters still apply. `Page Up`/`Page Down` jump to the previous / next scene (collected single photos are one stop), `↑`/`↓` go a row, `+`/`−` change the size, and marks, deleting and `Ctrl+Z` work on the framed photo as in the grid. `Enter`, a double click, `Esc`, `F2` or `F4` open the photo, `F3` switches to the grid. It is the fourth part of the info bar's view switcher. The single view, the filmstrip, the grid and Top N stay as they are.
- **The photo whole and at 100 % side by side (`Alt+C`)** – the left half shows the whole photo, the right half the same photo at 100 %: between the eyes of the largest face, else where the photo is sharpest (where the check overlay `O` marks the most sharp edges), with that part framed on the left. Both sides follow `←`/`→`; stars, ✕ and colours act on the one photo. Drag the right side to look elsewhere – or click or drag the frame on the whole photo on the left, and the right side follows; the next photo is looked at where it is sharpest again. `Alt+C` again or `Esc` ends it; also in the menu bar's *View*. Not for videos.
- **Compare a burst pair by pair (`Shift+A` / `Shift+D`)** – in compare mode `A` and `D` keep one photo, reject the other and end the comparison. With `Shift` the comparison goes on: the photo you keep stays (or moves) on the left, the next photo comes in on the right, at the same zoom – so the best photo of a burst is what is left. Photos already rejected are passed over. At the end of the photos shown the comparison ends with a hint and the winner shows alone. `Ctrl+Z` takes the last rejection back.
- **The date while the grid scrolls** – in capture-time order, scrolling the grid (`F3`) shows the day of the top row in a small pill at the top, so you see where you are in a long folder; it fades about 1.5 s after scrolling stops. It follows a camera clock set right, says *no date* for the photos without a capture time at the end, and stays away in every other order and in the scene view, whose lines carry the time. A hint at the top pushes it down instead of hiding it. The grid keeps its regular rows – no day headings – so `↑`/`↓` still move exactly one row.
- **Filters with the keyboard (`Ctrl+F`)** – the filter bar shows, even when it is switched off, and a blue frame stands on one of its boxes. `←`/`→` and `Home`/`End` move the frame, `Space` or `Enter` tick or untick the box – on photos / videos / Top N, the camera box and the sort they open its list below the box (arrows, `Enter`, `Esc`). The keys you mark with tick their own box: `0` no stars, `1`–`5` the stars, `6`–`9` the colours, `X` the rejected ones. While keywords filter, their chip is a box too: `Space` opens the keyword card to change the choice. `Del` shows all again (the sort stays), `Esc` or `Ctrl+F` end the mode – `Esc` first brings back a photo whose deletion is still counting down, as everywhere –, and a filter bar that was off goes again. While the mode is on, the keys don't rate or browse; a pill at the top, right under the filter bar, names the box and the keys – hints show below it, and it steps aside while a list is open below a box. The mode starts on the box it last ended on.
- **`Alt+1` to `Alt+4` and `Alt+0` for the bars** – the menu bar, the details panel, the filter bar, the filmstrip and every bar at once, besides `F10`, `Tab`, `T`, `F6` and `Shift+Tab`. The digits count by their place on the keyboard, so they work on AZERTY too. The bar buttons' tooltips and the help name them.
- **Filter by keyword** – *Visible photos ▸ By keyword …* in the menu bar lists the folder's keywords with how many photos have each, the most used first, and *Without keywords*. Tick one or more (type to narrow the list; `↑`/`↓` and `Enter` tick, `Ctrl+Enter` applies): only the photos with one of them show, together with the other filters. A chip in the filter bar names the choice; a click on it or *Show all* ends it, `Shift+T` sets it aside with the rest. A keyword changed while it filters moves no photo at once – *Refresh order* shows the new choice. It is not saved and ends when another folder opens.
- **Keyword suggestions** – while you type a keyword in the description tab, the keywords this folder already has show below the field (the most used first, then those of your other folders); `↓`/`↑` and `Enter` or a click take one. "bodensee" and "Bodensee" are one keyword: a word Cerno knows keeps the spelling the folder uses, and a photo never gets it twice.
- **Long keywords and comments are marked** – a keyword over 64 bytes or a comment over 2000 bytes (an umlaut counts twice) shows a warning: older programs that read only IPTC IIM see it cut short. Cerno still saves it whole.
- **The AppImage updates with AppImageUpdate** – it now carries update information, and every release has its `.zsync` beside it: [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) (or AppImageLauncher) fetches only the parts that changed. Cerno itself still downloads nothing; its update check only names a newer version.
- **A description in software centres** – the `.deb` and the AppImage carry AppStream metadata, so GNOME Software and KDE Discover show what Cerno does, a screenshot and its releases.
- **`cerno --version`** prints the version and ends, without a window and without creating Cerno's data folder. On Windows the line shows only when the output is redirected (`cerno --version > version.txt`): the program has no console.

### Changed

- **The grid moved from `F7` to `F3`** – the view keys now follow the order of the view switcher at the right of the info bar: `F2` the photo, `F3` the grid, `F4` the scenes, `F5` all faces large (`G` still works too). `F3` and `F4` again go back to the photo, as do `Esc` and `Enter`. `F7` and `F8` do nothing any more.
- **A clearer shortcuts page** – the help's shortcuts are grouped by task (browse, rate and sort out, views, compare, zoom and check, panels, filter, edit, video, more), and keys of one family share a row, such as `0`–`5`, `F2`–`F5` or `T` and `Alt+3`. The page fits a 1280 × 800 window at 100 % display scaling (1600 × 1000 at 125 %) without scrolling; the short introduction moved to the tips.

### Fixed

- **Lightroom's keyword hierarchy follows a removed keyword** – Lightroom keeps keyword hierarchies (`Places|Lake Constance`) in a field of its own. Removing a keyword in Cerno now also removes the hierarchy entries that end in it, in the photo and in a RAW's `.xmp` file, so Lightroom's *Read Metadata from File* no longer brings it back. A keyword that is a parent inside a longer entry (`Places|Lake Constance|Beach` when *Lake Constance* goes) is left there, because removing it would move the child to another place – Lightroom may bring such a parent back. Keywords added in Cerno stay plain; a photo without a hierarchy gets none.

### Security

- On Windows, HEIC photos are decoded with libheif 1.23.7 instead of 1.23.5 (libde265 stays 1.1.3). It fixes flaws a crafted HEIC file could trigger, among them a deadlock while a grid photo decodes – the way phones store their photos – and files of a few kilobytes that kept the processor busy for more than a minute; such a file is now refused with an error. Every step of the colour conversion is checked as well. The Linux packages use the distribution's libheif.

### Under the hood

- **The build scripts are checked** – CI lints the workflow (actionlint), the shell scripts (shellcheck) and the PowerShell scripts (PSScriptAnalyzer) and validates the desktop file and the AppStream metadata, on every run. The Windows package checks that every program file is 64-bit and `cerno.exe` a windowed program, and the Windows folder, the AppImage and the `.deb` must answer `--version` before they ship.
- **Keywords are in the index** – every photo is read once more after the update (without decoding it) to learn its keywords.
- **Repository standard** – `SECURITY.md` says how to report a vulnerability privately and lists every network connection and what Cerno writes or moves; the README is shorter. Releases stop without their CHANGELOG section, carry a build provenance attestation (`gh attestation verify <file> --repo fly2nbc-oss/Cerno`) and are drafted with `gh release create`; zizmor checks the workflow, and every build is `--locked`. The AppImage is install-tested on Fedora 44 and Arch Linux as well – the notes no longer name Fedora 40, which was never tested.

## [1.14.0] – 2026-11-09

Only one camera's photos, the filter off for a moment with `Shift+T`, a warning when a RAW preview is too small to judge sharpness – and marks that could not be written are no longer lost.

### Added

- **Only one camera's photos** – with a second shooter or two bodies in one folder, the filter bar's new camera box shows only one camera's photos, together with the other filters; the list names each camera with its number of photos. Two bodies of the same model are listed apart by the last digits of their serial number when the photos state it. In Details › File a button beside the camera does the same for the photo shown, and a second click shows every camera again. The choice is not saved and ends when another folder opens. Every photo is read once more after the update (without decoding it) to learn its serial number.
- **Filter off for a moment (`Shift+T`)** – every photo of the folder shows; `Shift+T` again, or a click on the grey *Filter off – Shift+T* at the start of the info bar's second row, brings back exactly the same filter: the boxes, *without ✕*, photos / videos, similar photos, the file list, the camera and Top N with the photos it had picked. The photo on screen stays where the filter shows it. Setting a filter meanwhile, or opening another folder, drops the one set aside. The blue filter hint's tooltip now names `Shift+T`.
- **A RAW preview too small to judge sharpness says so** – some cameras put only a small JPEG into their RAW files (Sony ARW about 1616 px, early CR3). When the preview is below 3000 px on its long side, the info bar's *Zoom 100 % of the preview* turns orange while you zoom and names the preview's size on hover, with the tip to shoot RAW+JPG; Details › File adds *Sharpness check: preview too small* under the size. Cerno still doesn't develop RAW files.

### Fixed

- **Marks that could not be written are no longer lost** – a star, ✕, colour, comment or keywords that couldn't go into the file (locked by another program, read-only, a network drive or card briefly gone) used to show in Cerno while the file never got it, and the error vanished with the next star. Cerno now keeps them and tries again after 5 s, 30 s and 2 min, when a folder opens, before copying, moving or deleting the photo, and before closing. The info bar says *2 marks not saved* in orange; a click names the files and the reason, with *Try again* (Enter). Closing Cerno with marks still not written asks first (*Try again* / *Quit anyway*).

### Under the hood

- **All dependencies on their latest versions** – among them egui / eframe 0.37, ONNX Runtime 1.31 (ort 2.0.0-rc.15), rusqlite 0.41 (SQLite 3.54), rfd 0.18 and moxcms 0.9. The aesthetics scores stay the same. Characters that none of Cerno's fonts has, such as Japanese file names, now come from the system's fonts. Photos with an unusual colour profile (not sRGB, Adobe RGB or Display P3) are analysed once more; ratings and marks stay.
- **rustls-webpki, webpki-roots and zip 9** updated for six advisories (RUSTSEC-2026-0367/68/69/81/82/83).

## [1.13.0] – 2026-10-15

A calmer, clearer look across the whole window, a navigator while zoomed, a hint when a filter hides photos, and *Show in Explorer*.

### Added

- **A navigator while you zoom in** – while the photo is larger than the window, the whole photo shows small in the bottom right corner with the part on screen framed. Click or drag there to move the view.
- **You see when a filter hides photos** – the filter bar is off by default and its boxes are saved, so yesterday's filter could hide photos without anyone noticing. While the filter bar is hidden, the info bar now reads `3 / 12 of 340` in blue with a filter sign; a click shows the filter bar. Nothing is reset.
- **Show in Explorer** – *This photo ▸ Show in Explorer* and the folder button in Details › File open the photo's folder with the file selected – with its RAW, when it rides along. On Linux the folder opens in the file manager.

### Changed

- **A new look, the same Cerno** – Cerno follows the new version 2.0 of the author's design system: cards, lists and messages lie on a lighter grey with a soft shadow; titles and values are set in Segoe UI Semibold; buttons are all the same height; corners and lines follow one scale; blue means "on" and no longer "under the pointer"; the rows of stars, colours and turns in the menu bar are one quiet group each. Everything stays where it was, and the keys don't change.
- **New icons** – the painted icons give way to [Lucide](https://lucide.dev)'s, drawn as text, so they are equally sharp at every size. The bars' buttons show which bar is on by their blue fill. Stars, colour marks, flags and the play button over a video stay painted.

### Fixed

- **Dragging a zoomed photo past its edge** no longer runs on unseen – before, the photo only moved again once the pointer had come all the way back.

### Under the hood

- The licence texts of the Lucide icons and of the fonts egui brings along ship with every package (`licenses/`), and `tools/make_lucide_subset.py` rebuilds the icon font from the npm package.
- **rustls 0.23.46** for the downloads (models, ExifTool, the update check) – it fixes four advisories of 0.23.45 (RUSTSEC-2026-0346 to 0349, low to medium).

## [1.12.3] – 2026-10-14

A safer build: nothing changes in Cerno itself.

### Under the hood

- **Every GitHub Action the build uses is pinned to a fixed commit** instead of a version tag that its owner could move. Code that was not checked can't slip into the build that way, least of all into the step that signs the packages.

## [1.12.2] – 2026-10-13

Cerno closes at once, and the prediction learns in a blink.

### Changed

- **The prediction learns in a blink** – after the start and after every rating it trained for almost three seconds on one core; now it takes 30 ms with the author's 223 rated photos. The result is the same: it solves the same equations by a shorter path while there are fewer rated photos than the 768 values CLIP gives each photo.

### Fixed

- **Cerno closes at once** – closing it could leave the window frozen for one to two seconds. Cerno waited for the prediction, which trained for almost three seconds after the start and after every rating, for the photo the analysis was working on, and for the analysis models to be released. Now the training and the analysis stop between their steps, and the models are left to the end of the process. Measured on the author's machine: 50 ms instead of 1–2.2 s, and 0.3–0.4 s instead of 1.1 s while the analysis runs. What the analysis had already stored stays; the next start computes only what is missing.

## [1.12.1] – 2026-10-11

Videos start more reliably: without a sound device, and after a rare stall before the first picture.

### Fixed

- **A video no longer stays black** – rarely, the player stopped before the first picture without an error, and the video stayed black with its bar under it. Seen only on build machines (on the graphics card under Windows, on the CPU under Linux), never on the author's 162 phone videos, whose first picture came after 0.06–0.99 s. Now the player waits 10 seconds for it and then starts again – after the graphics card on the CPU.
- **A video without a sound device plays again** – when the sound output failed at the start (no device, a remote session), the video could fail instead of playing on without sound: the controls, which ask the player for its state every frame, took the start's error message away from it, or another part of the player reported the error instead of the sound output. Both are fixed; the video plays on without sound and a hint says so.

### Under the hood

- The tests that play videos take turns, and a manual CI run can repeat the tests to measure a flaky one. `cerno --check-video` names the pipeline that played.

## [1.12.0] – 2026-10-11

`F10` for the menu bar, which is now for the mouse; stars in the menu bar; an update for an ExifTool Cerno downloaded; and a tidier inside.

### Added

- **`F10` shows and hides the menu bar** – like `T`, `Tab` and `F6` the other bars. It stays while you browse and is remembered.
- **Stars in the menu bar** – *This photo* starts with a row of stars: none, then 1★ to 5★, like the filter bar's boxes. A click rates the photo without moving on, like the stars in the info bar.
- **An update for ExifTool** – when Cerno downloaded ExifTool and a newer Cerno brings a newer version, *Models & data* offers it, and a hint says so once. The old one keeps writing until the new one is in place.

### Changed

- **The menu bar is for the mouse** – `Ctrl+K` and `Ctrl+M` are gone, and the bar takes no key: `X`, the digits and `Space` always reach the photo. Its rows still name the keys that do the same.
- **`E` without a remembered program** opens the list of programs over the photo (`↑`/`↓`, `Enter`, `Esc`) instead of the menu bar.
- The help, the start screen and the setup line name `F10`; `Shift+Tab` says "all four panels" (there are four since 1.11).
- **A little lighter browsing** – the details panel's histogram is counted from every fourth pixel: the same curve, a quarter of the work for every photo loaded.

### Fixed

- **Browsing with all faces shown** – while `G` shows every face large, `←`/`→`, `Space`/`Backspace` and `Home`/`End` move to another photo, and the faces of that photo show. Until now every key but `G`, `Esc` and the digits paused there.
- **The bar under a playing video fades again** – since 1.5 it stayed as long as the video played.
- *Straighten* and *Crop* from the menu bar end the four-up view first, like `S` and `R`; before, the session opened unseen behind the four photos.
- The first-start question about updates waits until a straighten or crop session ends, so `Enter` can't answer it by accident.
- A panic in a click or a menu row becomes the *internal error* message instead of ending Cerno, as it already did for keys.

### Under the hood

- The large modules are split into folders, the app's state into parts; what lies over the window is one layer, keys, menu rows and clicks are one set of commands. A test harness drives the whole app without a window.
- CI checks the experimental `webgpu` feature on Linux. The README and the release notes carry the code signing policy SignPath asks for.

## [1.11.0] – 2026-10-10

A menu bar on the left instead of the menu popup, and one block of buttons in the info bar for the views and the bars.

### Changed

- **A menu bar on the left instead of the menu popup** – the button at the bottom right shows or hides it (off at first, remembered), and `Shift+Tab` takes it along with the other panels. It holds only what has no other place: this photo (colour, reject, compare, the edits, undo, edit elsewhere, delete), the photos on screen (file list, camera time, copy, move, delete, delete rejected, put back), the view and the settings – stars, sorting, filters and the panels stay in the info bar and the filter bar. Its groups fold and stay as you left them. `Ctrl+K` gives it the keyboard – shown for the moment if it is off –: `↑`/`↓`, `Enter`, `→` unfolds, `←` folds, a letter jumps, `Esc` gives the keyboard back to the photo. Without the keyboard it takes no key, so `X`, the digits and `Space` always reach the photo.
- **"Action" moved into the menu bar** – the filter bar has no *Action* button any more; `Ctrl+M` opens the menu bar at *Photos on screen*. Rows that can't do anything now (*Delete rejected* without rejected photos) are greyed out instead of missing.
- **Buttons for the bars and the views, bottom right** – one block in the info bar: photo · grid · faces, then a button for each bar in the order of the window's edges (menu bar, filter bar, details, filmstrip), then help. The faces button shows how many faces the photo has that are large enough to judge, and is greyed out without any. In the grid the filmstrip's button rests, since the grid shows every photo. Grid and faces moved out of the menu bar.
- **`E` without a remembered program** opens the list of programs beside *Edit elsewhere* in the menu bar.
- Filters, sorting and *Top N* are now in the filter bar only, no longer in a keyboard menu; `M` (similar photos) and `Ctrl+U` (subfolders) stay keys.

### Fixed

- **A missing video, HEIC or GPU library no longer ends Cerno.** Since 1.10 they load only when first needed; when one was missing – a development build started without GStreamer, a damaged installation – Cerno ended at that moment without a word. Now that part is switched off with a message: videos show their placeholder and say why they don't play, HEIC photos an error, the aesthetics models run on the CPU. A development build without GStreamer beside it uses the one `install-gstreamer.ps1` installed for the user, also when started from Explorer.

## [1.10.0] – 2026-10-10

A faster start, `Ctrl+Z` for marks, a warning for cut-off JPEGs, a shorter help, arrows to browse with the mouse and an update check.

### Added

- **`Ctrl+Z` takes back marks** – stars, rejections and colours of this session, newest first, on whichever photo they were: Cerno shows that photo, gives it back what it had and says so (`Undone – IMG_0012: 3 stars`). Straighten, crop and turns of the session take their turn in the same order. In a RAW + JPG pair both files go back. The menu's *Undo* row names what it would take back. A deletion that is still counting down and a deleted photo on screen come first, as before; an original kept in an earlier session comes last.
- **Incomplete JPEGs are marked** – a JPEG cut off while it was copied or downloaded shows its missing part grey. Cerno now says so: *File incomplete* beside the stars, a torn page on its cell and a row in Details › File, and the filter bar has a box for them next to *Blurry* and *Duplicates*. Such a photo is never among the *Top N*. Nothing is repaired or rejected. Data after the image's end (a motion photo's video) is fine. Photos analysed before are checked once more in the background, without decoding them again.
- **Cerno can say when there is a new version** – only if you agree: at the first start it asks whether it may check, and until you say yes it doesn't. Then it asks GitHub once a day which release is the latest (one request, nothing about you or your photos is sent) and names a newer one once, with a link in the menu and on *About Cerno*. Nothing is downloaded or installed. *Settings ▸ Check for updates* turns it on or off; *About Cerno* shows where it stands and checks on request. See *Privacy* in the README.
- **Arrows to browse with the mouse** – while the pointer moves over the photo, a round, see-through arrow at each side steps to the previous or next photo; they fade a moment after the pointer rests. Only in the single view, not while straightening or cropping.
- **The start screen says what is still to set up** – while ExifTool or the aesthetics models are missing, one line names them and where to get them (*Ctrl+K › Settings › Models & data*).

### Changed

- **Faster start** – the first photo appears at once in the size of the last session's photo area, instead of being decoded twice. The aesthetics models, the video and HEIC libraries and ExifTool load only when they are needed, and the analysis and the prediction start a moment after the first photo, so they never compete with it. The screen redraws less often while the analysis runs.
- **A shorter, clearer help** – every shortcut is still there, each with a few words; one *Shift+…* row replaces the Shift row of every key. What the rows used to explain in detail – the grid, straighten and crop, the mouse wheel, the four-up view, the file list – is in the tips, under *Good to know* and where it belongs.
- **No faces tab in the details panel any more** – `G` still shows all faces of a photo large; `Ctrl+Tab` steps between the values and the description.
- **Signed Windows packages, prepared** – once the SignPath Foundation has accepted Cerno, `cerno.exe` and the installer of each release are signed (free code signing by SignPath.io), and Windows stops calling the publisher unknown. Until then they stay unsigned. The README has the code signing policy.

### Fixed

- **A video and a RAW of the same name no longer share their marks.** Both kept them in `IMG_1.xmp`, so a star on `IMG_1.MOV` landed on `IMG_1.CR3` too. The RAW keeps `IMG_1.xmp`; the video (or a BMP) now uses `IMG_1.MOV.xmp` whenever another file of the folder would want the short name, also after copying, moving, deleting and putting back. A sidecar the two shared until now belongs to the RAW, so the video's marks may seem to have moved to it.
- ExifTool and the video helpers end with Cerno, also when Cerno is ended by force – each start used to leave an ExifTool behind.
- When the background writer for marks stops, Cerno says so instead of losing the following marks without a word.
- An unexpected error in a key or menu command no longer ends Cerno: it is written to `crash.log`, a message says so, and Cerno goes on.
- A deleted photo's colour label no longer lingered for the session.
- Files over 2 GB are no longer read as photos; a cross-drive move writes the copy to disk before the original goes; a photo put back goes only into the folder above its `.originals`.

## [1.9.1] – 2026-10-06

Group photos without doubled faces, and a photo's path with one click.

### Added

- **Copy a photo's path** – a small button in the details panel's *File* title puts the photo's full path on the clipboard; its tooltip shows the path.

### Fixed

- In a group photo, the faces (`G` and the Faces tab) no longer show two people twice: the face detection sometimes found a "face" between two heads, with an eye of each. Such boxes are now left out – also for photos analysed before, without analysing them again.

## [1.9.0] – 2026-10-05

No more ffmpeg, ExifTool with one click, an About page, and the details panel's tabs on `Ctrl+Tab`.

### Added

- **About Cerno** – the help (`H`) has a third tab with the version, the licence and the source code, and links to report a problem or suggest an idea on GitHub (version and system filled in) and to open the data folder with `crash.log`.
- **ExifTool with one click (Windows)** – Cerno writes stars, colours, comments and keywords with ExifTool. When it is missing, Cerno now offers to download it (11 MB, from the official source, checked before it is used): once when a folder opens, at the first star, and in *Models & data*. Nothing to install by hand, no `winget`.

### Changed

- **`Ctrl+Tab` steps through the details panel's tabs** – values, description, faces (`Ctrl+Shift+Tab` back) – instead of `B` and `G` for two of them. `G` now shows all faces large over the photo (it was `Shift+G`); on the description tab `Enter` puts the cursor into the keyword field.
- **The prediction no longer learns from deleted photos** – a good photo is often deleted only because there are too many alike. Only your stars and rejected photos teach it now; what it had learned from deletions is forgotten.
- **Another photo starts whole** – zooming in on one photo no longer carries over to the next. Compare mode and the four-up view keep their shared zoom.
- **Faces at full width** – the details panel's Faces tab shows each face as wide as the panel, without a label.
- **No ffmpeg needed any more** – a video's still frame and filmstrip picture now come from GStreamer, which Cerno already uses to play videos – faster than before (a filmstrip picture in about 140 instead of 230 ms). Cerno takes them in separate helper processes, so a broken video can't take Cerno down.
- **Without ExifTool, stars and colours are greyed out** with the reason, instead of showing and then being lost. On Linux the hint names the command that installs it. An ExifTool older than 12.24 is not used: it can run code hidden in a photo.

### Fixed

- `Ctrl+Z` right after deleting brings the photo back, like `Esc`. It used to act on the next photo – and could put that photo's original over its edit.
- Rating a RAW without ExifTool no longer leaves an empty XMP file behind that hid the camera's own stars.

## [1.8.0] – 2026-10-05

Four photos at once, and a RAW with its JPG as one photo.

### Added

- **Four photos at once** – `Shift+C` shows four photos of the view side by side, from the current one. A frame marks the current photo: stars, labels, `X` and `Delete` act on it, `←`/`→` move the frame a photo, `↑`/`↓` a row, a click puts it on a photo. Zooming and `Ctrl+1` show all four at the same place. `Shift+C` again or `Esc` shows the single photo; comparing two with `C`, `A` and `D` stays as it is.
- **RAW + JPG as one photo** – a RAW (or DNG) and a JPG of the same name appear once, as the JPG, with a `RAW+JPG` mark. Stars, colour, comment and keywords go into both files; copy, move and delete take both, and a deleted pair comes back together. Straightening, cropping and turning change the JPG only. Where the RAW's XMP file holds other marks, the info bar says so (`RAW+JPG – RAW: 5 stars, Red`) – nothing is changed until you set a mark yourself. *Settings ▸ RAW+JPG as one photo* turns it off.

## [1.7.0] – 2026-10-05

Faces at a glance, the photos a client chose, and cameras whose clocks differ.

### Added

- **Faces at a glance** – `G` opens a *Faces* tab in the details panel with every face of the photo, left to right, and a note where the eyes are probably blurry; `Shift+G` shows them all large over the photo, for group photos. A click (or the face's number in the grid) zooms to it.
- **The photos a client chose** – *Filter ▸ By file list …* takes a pasted list of file names or numbers (one per line, or separated by commas or semicolons; case and extension don't matter, `345` finds `IMG_0345`) and shows just those photos. While you type it says how many it finds and which names it can't; the filter bar then shows `List 23/25 ×`, and a click shows every photo again.
- **Cameras whose clocks differ** – when two cameras were off by a few minutes or hours, their photos stood apart in capture-time order and formed no series together. Compare two photos taken at the same moment and choose *This photo ▸ Match right camera to left*: every photo of the right camera in this folder moves by that offset. *Visible photos ▸ Camera time …* shows each camera with its offset to adjust or reset. The info bar shows the corrected time with the offset, its tooltip the file's own; the files are not changed.

## [1.6.0] – 2026-10-05

Deleted photos come back, the keyboard crops, and the help explains how to work with Cerno.

### Added

- **Deleted photos can come back** – a bin box beside ✕ in the filter bar (and *Filter ▸ Deleted*) shows the photos deleted in this folder; they still lie in the hidden `.originals` folder. `Ctrl+Z` puts the photo shown back into its folder, *Put back (n photos)* in the action menu every one the filter shows. When its name is taken, a photo comes back as `name (2).jpg` – nothing is overwritten. Deleted photos only look: no stars, labels or edits until they are back. With ✕ the box shows everything sorted out; it is greyed out in a folder without deleted photos and never saved.
- **"without ✕"** in the filter bar (and *Filter ▸ Hide rejected*) hides the rejected photos and keeps every other one – the other way round from ✕, which shows only them.
- **Crop with the keyboard** – the arrows slide the frame, `+` and `−` make it larger or smaller about its centre; Shift makes each step one pixel, as in straighten.
- **Tips in the help** – the help page has two tabs, the shortcuts and tips on working with Cerno (two passes, series, the best photos, colour labels, deleted photos, the prediction); `←`/`→` or a click switches.
- **Details › File shows the file size**, for photos and videos, and for a JPEG its quality and colour subsampling (≈ 92 · 4:2:0) – estimated from the file, which does not store the quality itself.

### Changed

- **A RAW file says that its preview shows** – what Cerno shows of a RAW is the JPEG the camera embedded: the info bar says *RAW preview* (and *Zoom 100 % of the preview*), Details › File marks the size as the preview's and explains it, the histogram and exposure say *(preview)*.
- **The menus show what a row sets** – stars before the star ratings, a dot before the colours, ✕ and the bin before rejected and deleted, as in the filter bar. "No colour" sits on top like "No stars" (German: „Ohne Farbe“).

## [1.5.2] – 2026-10-03

A people filter, tidier video details, a few common keys and a help page that fits on one screen.

### Added

- **People filter** – two small icons in the filter bar (and *Filter ▸*) keep the photos with or without people. Cerno finds them by their faces, which it already looks for, so nothing is analysed again; people seen from behind or very small don't count.
- **`Ctrl+U` turns subfolders on and off** (as *Settings ▸ Include subfolders*); a hint says which.
- **`Ctrl+0` shows the whole photo, `Ctrl+1` 100 %**, and `Ctrl+Plus` / `Ctrl+Minus` zoom like `+` / `−` (they used to change the size of the whole window's text).
- **The models card says what the prediction learns from** – how many photos have stars, how many were rejected and how many deleted (those two count as 0 stars), so the number no longer looks like the count of rated photos.
- `CERNO_DATA_DIR` puts the index, settings and crash log into another folder (the models stay shared) – for tests that must not touch your index.

### Changed

- **The help page is sorted anew** – eight short sections (browse, rate, sort out, video, view, panels, edit, more) in columns of about the same length – three on a wide window, so nothing scrolls – with the new keys.
- **"For you" is now called "Prediction"** („Vorhersage“, « Prédiction », «Predicción», «Previsione»).

### Fixed

- **A video's details show only what applies to it** – the aesthetics, prediction, sharpness and exposure rows waited forever ("analysing…"), since videos are never analysed. A video recorded at a variable frame rate (as phones do) shows "variable" instead of no frame rate at all.
- **A video paused or moved right after it started no longer stops** with "Cannot play the video" (since 1.5.1, rare).

## [1.5.1] – 2026-10-03

Videos play without a sound device, and their details show what is inside.

### Added

- **Details › File of a video** – container, duration, the video's codec (and HDR, if it is), size, frame rate and bitrate, the sound's codec, channels, sample rate and bitrate, and the total bitrate. Most MP4 files state no video bitrate; Cerno then takes the total minus the sound and marks it with ≈.

### Changed

- **Jump 5 seconds with `Alt+←` / `Alt+→`** (was `J` / `L`); plain `←` / `→` still go to the previous and next photo.
- **Only `Space` plays a video** – `Enter` no longer does.
- **The play button is a round button with a larger play sign**, without text (its tooltip names the key).

### Fixed

- **Videos play without a sound device** – on a remote desktop or with nothing to play sound on, a video did not start at all ("Cannot play the video"). It now plays without sound, and a hint says so once.

## [1.5.0] – 2026-10-03

Videos play inside Cerno with sound, the second aesthetics model downloads with one click, and copying shows how far it is.

### Added

- **Videos play inside Cerno, with sound** – `Space` or `Enter` plays and pauses the video on screen (`Shift+Space` moves on), `J` / `L` jump 5 seconds back or on, `,` / `.` step one frame, `↑` / `↓` set the volume. A bar under the video shows the time, seeks with a click or a drag and has a speaker and a volume slider; it fades while the video plays. Phone videos stand the right way up, and 4K HEVC from a phone plays smoothly – on Windows the graphics card converts the frames. Another photo, the grid, compare mode, *Edit elsewhere*, copying, moving and deleting stop the video first. The Windows downloads bring their own GStreamer (about 45 MB); on Linux the `.deb` installs it and the AppImage uses the system's. Videos are no longer handed to the system's player.
- **V2.5 by download** – *Menu → Models & data* now downloads every missing aesthetics model with one button: CLIP (1.2 GB, from Hugging Face) and SigLIP + V2.5 (1.7 GB, from this project's release `models-1`). If only V2.5 is missing, the button says *Load V2.5…*. Before, V2.5 had to be put into the models folder by hand, and *Delete models* removed it for good. Each file is checked by size and SHA-256 before it is used. An interrupted download keeps what arrived and continues next time. A folder opened while V2.5 is missing shows a one-time hint, and a finished or failed download says so.
- **Progress while copying or moving** – copying or moving what the filter shows puts a bar at the bottom of the photo area: which photo of how many, how much of the size is done, and the name of a large file (a video) while it takes its time. It sits above the deletion countdown and a video's play button.

### Changed

- `Space` on a video plays and pauses it; `Shift+Space` or `→` move on, as `Space` does on photos.
- Videos are no longer zoomed or compared – the zoom showed a still frame that ffmpeg had to make a second time.
- *Delete models* is greyed out while a model downloads, and it also removes unfinished downloads.

### Fixed

- **Model downloads behind HTTPS scanning** – an antivirus that inspects HTTPS (seen with Kaspersky) or a company proxy made the CLIP download fail with "invalid peer certificate". Cerno now checks certificates against the system's store, like a browser; the SHA-256 check still decides whether a file is used.

## [1.4.0] – 2026-10-02

The best photos at a click, a tidier filter bar, and two fixes: no more crash when a mark empties the filter, and a crop frame that moves.

### Added

- **Top 10 … Top 250** – the first box of the filter bar (and *Filter ▸ Best photos ▸*) shows only the best photos of what the other filters leave: 10 highlights, 25 for a preview, 50 for a slideshow, 100 for a photo book, 250 for a gallery. A photo counts with the mean of its stars (or the *For you* guess while it has none), its aesthetics and its sharpness; the best of each burst comes first, then the second best, so a burst can't fill the list. Rejected and blurry photos, duplicates and videos never count. The choice stays while you rate and delete – nothing slips into a rejected photo's place – until a filter changes or *Refresh order* is chosen. It is not saved, never changes a photo, and *Delete* in the action menu is greyed out while it is on.
- **`crash.log`** – a crash is written to `crash.log` in the data folder (thread, place, version; at most 50 KB), since the installed program has no console where the message would show.

### Changed

- **The filter bar reads left to right**: what is shown (photos, videos, Top N), the filters by group, then the sort, the count and *Action*. The filters are compact chips with a line between groups; rejected (✕) and no stars (☆) look like the keys that set them. *Show all* is the × in the count.
- **Filters of different kinds work together** – *4★* and *Blurry* now show the blurry 4-star photos, *5★* and red the red 5-star ones. Boxes of the same kind still add up (*4★* and *5★*). Before, every ticked box added photos.
- The README screenshot shows the current build with the filter bar and the details panel.

### Fixed

- **No more crash when a mark empties the filter** – rating, rejecting, labelling or deleting the last photo a filter showed (for example `0` on the last 2-star photo with *2★* ticked, or `Delete` on the only photo of a folder) ended Cerno. The bars were laid out for the photo that had just left the view. Grid view and stars clicked in the info bar were not affected.
- **The crop frame can be moved and resized** – the first frame is the whole photo, so it had nowhere to move; a drag inside it now draws a new frame. A quick pull from a corner was taken for a move (the drag was decided only after 6 pt of movement); it is now decided where the button goes down, and the corners take the pointer from 16 pt away.
- *For you* could stop updating for the rest of the session when the retraining delay ran out at an unlucky moment.

## [1.3.1] – 2026-10-01

Sharper photos: what you see in the window and at 100 % is now exactly the photo, pixel for pixel.

### Fixed

- **Sharper fitted photos** – a photo that fits the window is decoded for the photo area itself and drawn pixel for pixel, scaled with Lanczos3. Before, it was decoded for the monitor and shrunk a second time by the graphics card, which cost about a quarter of the finest detail. When a panel opens or the window changes size, the photos are decoded again; until then the previous picture stays.
- **100 % really is 100 %** – the photo opened at start and its nearest neighbours were decoded for a 4K screen, and on 4000 px photos `Z` then stretched that picture by 4 % instead of loading the full resolution, which halved the finest detail. Full resolution now loads as soon as a photo is shown larger than its picture, and the neighbours are decoded only once the window's photo area is known.

## [1.3.0] – 2026-10-01

Simpler to read: one aesthetics value, two numbers under the photo, explanations on hover, an action menu that says how many photos it takes. Videos play in a player again, and a filter shows photos or videos only.

### Added

- **Photos, videos or both** – a box after the sort in the filter bar (*Photos and videos*, *Photos only*, *Videos only*) and the same choices at the top of *Filter ▸*. It works together with the other filters, is saved like them, and *Show all* resets it. In a folder without videos it is greyed out.
- **The filter bar counts** – left of *Action* it shows how many photos the filter leaves (*12 of 340 photos*, on a light accent while a filter is on; *340 photos* otherwise). That is what *Action* works on.
- A click on *Play (Enter)* over a video plays it, like `Enter`.

### Changed

- **One aesthetics value** – the mean of LAION and V2.5 (LAION alone without V2.5) is *Aesthetics*. In a benchmark against a commercial culling tool's ratings (1934 photos in two folders, 2026-09-30) the mean agreed better than either model alone (Spearman 0.64 / 0.66 against 0.55–0.60). It is the only aesthetics sort now; a saved V2.5 sort becomes it.
- **Two numbers under the photo** – the info bar shows *Aesthetics* and *Sharpness*, both in percent with a bar. Aesthetics is a fixed scale (the 2–8 range the star scale used), so a photo reads the same in every folder; sharpness still compares with the folder. Compare mode shows the same two.
- **For you in the stars** – instead of a third number, For you lightly fills the empty stars of an unrated photo (its prediction rounded; none below half a star). The tooltip names the exact value; your own stars stay the bright ones.
- **Details panel** – the explanations no longer fold open under each value: resting the pointer on a row shows it. The aesthetics section lists the mean, then LAION and V2.5 in percent, with what each model likes. The CLIP attributes fold open under their own row. `I` (all explanations) is gone.
- **Action menu** – each row says how many photos it takes (*Copy to … (12 photos)*, *Move to …*, *Delete …*, *Delete rejected …*), and its tooltip says which ones and where deleted photos go. The menu grows with its longest row. The countdown names the hidden `.originals` folder.
- German: *Abgesoffene Schatten* is now *Verlorene Tiefen*, and the exposure overlay's hint uses the same words.
- The README is short and written for users; building and packaging moved to `CONTRIBUTING.md`.

### Fixed

- `Enter` on a video could start a second Cerno instead of a player: when *Open with › Cerno* had once been used for `.mp4`, Windows could hand videos back to Cerno. Cerno now asks Windows which program opens the type; if that is Cerno, the next program Windows offers plays the video (or the *Open with* dialog opens), and a hint says how to change the default.

## [1.2.0] – 2026-09-30

Checking and overview: an overlay for sharp edges and clipping, a filter for similar photos and a grid of the whole view. The filter bar holds still, and videos get thumbnails of their own.

### Added

- **Check overlay** – `O` marks on the photo what the details panel measures:
  - First the sharpest edges in purple (the photo's strongest 2 %, none on a blurred photo). Then blown highlights in red and crushed shadows in blue. Then it is off again.
  - It works at 100 % and in compare mode.
  - It is also in *View ▸ Overlay* and behind the eye next to *Sharpness* and *Exposure* in the details panel.
- **Similar photos** – `M` shows only the photos that look like the current one: the cosine of their CLIP embeddings at 85 % or more. The threshold was measured on real folders: it keeps 90 % of the pairs within a two-second series and 0.4 % of photos taken an hour apart.
  - It combines with the other filters, and in compare mode it is about the pinned photo.
  - `M` again, *Show all* or the filter bar's last box brings every photo back; the info bar shows how alike the current photo is.
  - It needs the aesthetics model (CLIP), and nothing is marked or hidden for good.
- **Grid** – `F7` shows every photo of the view as a thumbnail.
  - The cursor is the current photo, so stars, rejecting, colours, deleting and *move on* work as usual. `↑`/`↓` go a row, Page Up/Down a screen, `+`/`−` or Ctrl + wheel change the size.
  - `Enter`, a double click, `F7` or `Esc` open the photo. Straighten, crop, compare, zoom and the check overlay open it first.
  - In capture-time order a line separates the series and the current one is underlined; nothing is folded away.
  - Only the rows on screen are drawn. While the grid shows, only its cursor photo is decoded and the analysis doesn't pause for it.

### Changed

- The `.deb` recommends ffmpeg, so videos show a frame after a plain `apt install`.
- Videos carry a see-through play button in the filmstrip, so they stand apart from photos at a glance – also before their frame has arrived.

### Fixed

- Videos further than three places from the current photo stayed blank in the filmstrip: their thumbnail only came from the photo view. They now get a small frame of their own as soon as the strip shows them (nearest first; without ffmpeg a dark frame with the play button).
- The filter bar holds still:
  - *Show all* has a fixed place, greyed out while nothing is filtered, so ticking the first filter no longer pushes every box away from the pointer.
  - The sort box is as wide as its longest entry.
  - *Action* stays at the right edge while the analysis count ticks up.
  - In the menu, *Show all* is always the first filter row, so the highlighted row stays on the filter just ticked.
  - A filter bar that appeared because a filter hid every photo stays while the pointer is on it.
- Linux: the last row of *Edit elsewhere* promised the system's *Open with* dialog, but Linux opens the default program without asking; it now says *Open with the default program*.

## [1.1.0] – 2026-09-29

More than JPEG and HEIC: PNG, TIFF, WebP, BMP, GIF, RAW and videos. Comments and keywords, editing in another program, and originals that are never deleted.

### Added

- **More formats**, kept simple: PNG, TIFF, WebP, BMP and GIF (first frame); **RAW** files (CR2, CR3, NEF, ARW, RAF, ORF, RW2, PEF, SRW, DNG, …) by the full-size preview they carry, with the camera's orientation; **videos** (MP4, MOV, M4V, AVI, MKV, MTS, …) by one frame when [ffmpeg](https://ffmpeg.org) is installed – `Enter` plays them in the default player. Straighten, crop, turns and `Ctrl+Z` stay JPEG-only and are greyed out in the menu for everything else.
- Stars and colour labels of proprietary RAW, BMP and video are written into an **XMP sidecar** beside the file (`IMG_1.xmp`, as Lightroom names it) – a RAW is never rewritten, a video of several gigabytes not copied for a star. The first write into a new sidecar takes the RAW's own stars, colour and keywords along, so none of them is lost. Delete, copy and move take the sidecar along.
- **Comment and keywords**: the details panel has a second tab, *Description* (`B`, also This photo › Comment and keywords). Keywords are added with `Enter` (several separated by commas) and removed with their ×; the comment is taken when its field is left. Cerno reads XMP and IPTC and writes both (IPTC as UTF-8), in the same background write as stars, with the file dates unchanged. While a field has the cursor, Cerno's keys stay out of it.
- **Edit elsewhere** (`E`, or *This photo › Edit elsewhere* in the menu): opens the current photo in a program the system registers for its type, in one picked by hand, or through the system's *Open with* dialog. The choice is remembered, and the same submenu switches to another program. The first original goes to `.originals` before; when the program saves, Cerno reloads the photo, analyses it again and writes back the stars, colour label, comment and keywords the save dropped.

### Changed

- The menu (`Ctrl+K`) is grouped by what a command acts on: **This photo** (stars, reject, colour label, compare, straighten, crop, turns, undo, delete), **Photos on screen** (sort, filter, refresh order, copy, move, delete, delete rejected), **View** (panels, zoom, full screen), **Settings** (auto advance, subfolders, language, models & data) and Help. Stars and deleting the current photo are in the menu now; colours appear once for marking and once, clearly apart, as a filter; no row appears or disappears at the top level. Submenus can hold submenus. The action menu (`Ctrl+M`) offers "Delete rejected photos" too.
- A series only holds photos of one camera model: two phones or a phone and a drone firing at the same moment make two series instead of one. Photos without camera data only form series with each other. After the update Cerno reads every photo's metadata once more (no new analysis).
- **Originals are never deleted.** Deleting a photo (`Delete`, the action menu, "Delete rejected photos") moves it into a hidden `.originals` folder beside it instead of the trash. Before a photo's first straighten, crop or quarter turn, its original is copied there under the same name, and only that first original is kept – `Ctrl+Z` brings it back in one step and the copy stays. When Cerno moves a photo to another folder, its original moves along. Cerno never shows `.originals`, not even when that folder is opened.
- The originals Cerno 1.0 kept in its data folder move into the `.originals` folder beside their photos at the first start.

### Removed

- The 30-day clean-up of kept originals, and deleting their copies together with the photo.
- "Best of each series" and its `+n` count: a series always shows all its photos. Hiding them let the next frame of a burst slip into a rejected photo's place unnoticed, so after "Delete rejected photos" the look-alike frames seemed to be rejected photos that had come back. Series stay marked in the filmstrip and the info bar, and capture-time order still puts the sharpest first.

## [1.0.0] – 2026-09-29

The first release with packages. It also contains the changes of 0.9.0 (capture-time sort, colour labels, series, subfolders, duplicate marks, auto-advance), which had no release of its own.

### Added

- **Packages**, built by CI with HEIC support: a Windows installer (per user, no admin rights, in the five UI languages; uninstalling keeps Cerno's data unless asked), a Windows portable zip (VC++ runtime included), a Linux AppImage (HEIC libraries included, glibc 2.39+) and a `.deb` for Ubuntu 24.04+ / Debian 13+. A `v*` tag drafts a GitHub release with all four and `SHA256SUMS.txt`.
- Straighten (`S`, fine grid, wheel or arrows, `Shift` finer) and crop (`R`: Original, 3:2, 4:3, 16:9, 1:1; `A` changes the ratio, `X` flips) for JPEGs, `Ctrl+←` / `Ctrl+→` for lossless quarter turns via the EXIF orientation. `Enter` applies, `Esc` cancels.
- **Originals are kept**: before any of these edits the file is copied into Cerno's data folder (`backups`), and `Ctrl+Z` (also Edit › Undo) writes the newest copy of the current photo back – same file, same dates, with the rating and colour label given since. Copies are deleted after 30 days, or with the photo when it is deleted in Cerno.
- Action menu (`Ctrl+M`, "Action" in the filter bar): copy or move every photo the filter shows to another folder, or delete them with the usual countdown.
- "Models & data" in the menu: where each model runs, the models folder, download, reset For you and delete the models – no longer part of the details panel.
- Colour labels are part of the filter (small squares in the filter bar, rows with a colour dot in the menu); "Show all" resets them too.
- The details panel shows the photo's size and load time.
- Details › File shows the GPS position with a link to OpenStreetMap next to Google Maps.
- JPEGs are converted to sRGB on decode (Adobe RGB, Display P3 by a fixed matrix, other profiles through a colour engine).

### Changed

- The burger menu is grouped (view, sort, filter, edit, photo, colour labels, models & data, language, help) and fully keyboard-operated: arrows, `Enter`, `→`/`←` for submenus, a letter jumps, `Esc` closes the submenu first. Switches show a box, choices a tick; long rows end in "…".
- Keys: `F` and `F11` full screen, `T` the filter bar. "Sort and filter" is called "Filter bar" everywhere.
- Info bar: `L / V / ☆` without the "Aesthetics" label – For you has an outline star, filled stars are only your rating. Size and load time left for the details panel; parts that don't fit are left out whole, and the side columns no longer move while browsing. Buttons are 32 px. The map pin is gone – the position and its map links are in Details › File.
- Compare mode: after `A` or `D` the comparison ends and the kept photo is shown alone. Before, the winner stayed pinned and the next photo moved in.
- Filter bar: one line; the status only shows while something needs attention (analysis running, model missing, loading or failed); hidden boxes fade at the edge.
- "Probably blurry" needs the folder's blurriest 20 % **and** an absolute ceiling, so a folder of sharp photos gets no warnings. The filmstrip mark is a painted icon; every mark of a cell is named in its tooltip.
- Duplicates: the original is the file whose name the others extend ("IMG_1.jpg" for "IMG_1 - Kopie.jpg"), else the only marked one, else the first in folder order. Before, the copy often counted as the original.
- No system dialogs apart from the folder picker: an in-app card confirms the model download, resetting For you and deleting the models; copy, move and delete of the selection ask nothing (the folder choice or the countdown is the confirmation). No download dialog at start – a one-time hint once a folder is open.
- Hints fade after about 5 s; errors stay until `Esc` or a click.
- The start screen is a small card with the five keys to begin with; `H` shows the full help (with its own "Edit" section), also over the start screen.
- Six font sizes instead of fifteen; section titles and the series line are muted, the accent marks the current photo and interaction only; label blue is clearly different from the accent.

### Fixed

- One action at a time on a photo: a photo being moved takes no stars, labels, edits or deletion, one being copied no edit or deletion; while a straighten or crop is open, quarter turns, `Ctrl+Z` and copy/move wait for `Enter` or `Esc`. A short hint says why, and the menu greys those rows out. Before, stars given during a move could be lost and an edit could land on the neighbouring photo.
- Straighten and crop keep the photo's colour profile: an Adobe RGB or Display P3 JPEG was written back as untagged sRGB, with its strong colours clipped for good.
- Digits rate and set colours on French and Belgian keyboards (AZERTY) too: the keys count by their place, not by the character they type. On AZERTY the 6 key no longer also zooms out. A held digit rates once instead of on every key repeat.
- Deletions carried out when the window closes count for For you, like the ones during the session.
- If the index can't be opened, its error stays on screen instead of being replaced by the next hint, and editing is off (its kept originals would be lost track of).
- `cerno IMG_0042.jpg` started inside the folder opens that photo instead of the first one; paths are stored absolute.
- "Delete models" no longer freezes the window while an analysis runs and no longer fails because the file is in use; the models card says "removing…" meanwhile.
- A model download that stalls gives up after a minute with an error instead of hanging at the same percentage until a restart; a failed download leaves no partial file behind.
- If the face detector can't be loaded, photos are no longer decoded again on every visit.
- A straighten or crop is cancelled (with a hint) when another photo becomes current underneath it, e.g. because a copy finished.
- No torn reads or copies: reading, copying and writing a photo take turns, so the analysis, the viewer and a copy never see a file halfway through a rating write.
- A tiny defective file whose header claims a gigantic size no longer crashes or freezes Cerno each time its folder opens: photos over 200 megapixels are refused with "photo too large" before anything is allocated for them.
- A file that crashes a decoder shows an error instead of "Loading…" forever, and the viewer, the analysis and straighten/crop keep working. Before, a few such files stopped all loading until a restart.
- A photo rated while it was being analysed is analysed again shortly afterwards instead of staying without values until the folder is reopened, and the index no longer keeps the rating it had before.
- The explanations in the details panel (`I`) wrap inside the panel; before, they ran out of it and pushed every value out of view.
- The window fills the screen at start (it stayed at its restored size while flagged as maximized on scaled displays).
- `Ctrl+←` / `Ctrl+→` no longer also step to the neighbouring photo.
- In name order without filters, duplicate marks and series appear as the analysis finds them, not only after sorting or filtering.
- Compare mode (`C`, `A`, `D`) no longer restarts the decoding of the photos on screen when the list itself stays the same; both photos appear clearly sooner.
- That refresh no longer restarts decoding every 2 s: a 100 % zoom on a large photo finishes again, and the analysis no longer pauses each time.
- The menu no longer crashes when it gets shorter while it is open (e.g. a deletion runs out) and a key is pressed.
- Filmstrip thumbnails stay at 400 textures while the analysis runs through a large folder; before, every analysed photo kept one in graphics memory.

### Security

- On Windows, HEIC photos are decoded with libheif 1.23.5 and libde265 1.1.3 instead of 1.23.1 and 1.1.1. They fix flaws a crafted HEIC file could trigger, among them heap overflows that allow running code (CVE-2026-84383). The Linux packages use the distribution's libheif.
- The CLIP model is downloaded from a fixed commit of its Hugging Face repository instead of the moving `main` branch, and checked by SHA-256 as well as by size before it is used. A changed or swapped file is rejected and removed.
- ExifTool is only looked up in absolute `PATH` entries, and Cerno starts exactly the file it found – an empty entry no longer points into the working folder.
- The temporary JPEG that straighten and crop write is always a new file; a file or link already there under its name is never written through.
- `Ctrl+Z` and the 30-day clean-up only read, restore or delete kept originals in Cerno's own backup folder; an index entry pointing at any other file is ignored and dropped.

## [0.9.0] – 2026-09-28

### Added

- Sort by capture time (ascending). The time comes from `DateTimeOriginal` plus sub-seconds, or `DateTimeDigitized` when the original is missing. Photos without a time stay at the end.
- Colour labels Red, Yellow, Green, Blue and Purple, written as the English `xmp:Label` (`6`–`9`, purple from the command palette; the same key again clears the label, `Shift+6`–`9` sets it and moves on). Names that a German, French, Spanish or Italian Lightroom wrote are recognised. A dot in the info bar and a stripe on the filmstrip show the colour; the top bar can filter by it.
- Series: photos at most two seconds apart belong together. Capture-time order puts the sharpest non-rejected photo first. The filmstrip separates series, and the info bar shows the position inside the current one. "Best of each series" (command palette) keeps only that photo, with a `+n` count of the rest.
- Optional subfolders (command palette, off by default). Hidden folders are skipped, directory shortcuts are not followed. A photo in a subfolder is shown as `100CANON/IMG_0001.JPG`.
- Exact duplicates (same pixels and size) are marked: a badge on the filmstrip, "Duplicate of …" in the info bar, and a "Only duplicates" filter. Nothing is rejected or deleted on its own.
- Auto-advance (command palette, off by default): `0`–`9` and `X` then move to the next photo, the same way their `Shift` variants already did. A short hint in the info bar shows while it is on.

### Changed

- An existing index picks up capture times by re-reading the file only – photos that were already analysed are not decoded again.

## [0.8.1] – 2026-09-27

### Changed

- Aesthetics scores (LAION, V2.5) are shown on the star scale 0–5 (2 → 0, 8 → 5), so they compare directly with your stars and the personal taste value. Stored scores and sort order are unchanged.

## [0.8.0] – 2026-09-27

### Added

- Command palette (`Ctrl+K`): type a few letters to find and run any command – sorting, filters, panels, compare, zoom, language, help – with arrows and Enter.
- `Shift+1`–`5` / `Shift+0`: rate and go to the next photo (like Lightroom). `?` opens the help.
- "Rejected" as a rating (`X`, `Shift+X` rejects and moves on): written into the file as `xmp:Rating = -1` (the XMP standard's value), shown as a red cross, dimmed in the filmstrip, filter "Rejected", sorted last. Rejects count as 0 stars for the taste model. The palette offers "Delete rejected photos (n)" with the usual countdown.
- Details panel in three stages: `I` steps through values → values with explanations → off.

### Changed

- Neutral grey surfaces instead of blue-grey, so no tint around the photo influences colour judgement (deliberate deviation from the shared design system).
- Compare mode rejects the losing photo instead of deleting it (`A` / `D`).
- Lightroom key layout: `Tab` details panel, `Shift+Tab` all panels, `T` top bar, `F6` filmstrip, `Ctrl+L` language (was `P`, `I`, `B`, `T`, `L`).
- By default only the photo, the filmstrip and the info bar are shown; top bar and details panel are one key away.
- Info bar: the three aesthetics values carry small labels (`L 6.1 / V 6.5 / ★ 2.4`); the language flag only appears while switching, and the panel buttons' tooltips name their keys.

## [0.7.0] – 2026-09-27

First numbered version.

### Added

- Five UI languages: German, English, French, Spanish, Italian. Starts in the system language, `L` switches (a flag fades in), the choice is remembered.
- Help page (`H` / `F1`) with all shortcuts and a short introduction; the start screen shows the same page with an "Open folder" button. Version number on both.
- Plain-language explanation under every value in the details panel.
- Info bar: the three aesthetics scores side by side (`LAION / V2.5 / personal ★`), the current zoom level while zoomed, EXIF digital zoom, and a map pin for photos with GPS coordinates that opens Google Maps.
- Buttons in the info bar show or hide the top bar, details panel and filmstrip (also `B`, `P`, `T`; `I` for all three). The info bar always stays; all states are remembered.
- Mouse wheel over the filmstrip steps through the photos.
- Native viewer (egui + wgpu) for JPEG, HEIC behind the `heic` cargo feature (verified with a real HEIC sample, incl. rating round trip).
- Background prefetch of the neighbouring photos, decoded at monitor resolution and kept as GPU textures.
- EXIF orientation is applied to JPEGs.
- 1–5 star rating with the number keys (`0` clears). Stars are written to `xmp:Rating` via ExifTool in the background (debounced), file modification and creation dates are preserved.
- Zoom: `Z` / double-click toggles 100 %, mouse wheel and `+`/`-` zoom around the cursor, drag pans. Full resolution is loaded on demand as GPU tiles; zoom and position persist across photos.
- Filmstrip with thumbnails, star counts and a "probably blurry" marker (`T` toggles it).
- SQLite index in the local app data folder: thumbnails, scores and CLIP embeddings, keyed by an image-content fingerprint so renamed or re-rated photos keep their data.
- Background analysis (nearest first, paused while browsing): tile-based sharpness (shown as percentile within the folder) and aesthetics (CLIP ViT-L/14 + LAION predictor) on the GPU via DirectML, CPU fallback. The 1.2 GB model is downloaded on request from the toolbar.
- Toolbar: sort by name, rating, aesthetics or sharpness; filter by stars; hide the blurriest 20 %; analysis progress and aesthetics backend. Settings are remembered.
- Two-row info bar with capture date, size, scores, exposure (focal length, aperture, shutter speed, ISO), camera and lens.

- Compare mode: `C` pins a photo on the left, `A`/`D` keep left/right and delete the other; the winner stays on the left, the next photo moves in on the right; zoom is shared.
- Deleting without confirmation: `Delete` hides the photo, a 5-second countdown (restarted by every further deletion) then moves the queue to the trash in the background; `Esc` restores everything waiting.
- Larger score display in the info bar: values with bars.
- Start-up log lines (`start-up: … ms`).
- Second aesthetics score: SigLIP so400m + Aesthetic Predictor V2.5 (DirectML), used in the info bar when installed; sortable. Model files go into the models folder (no download yet; the AGPL head is not bundled).
- Personal taste model: ridge regression on the stored CLIP embeddings, trained in the background on your star ratings plus deleted photos as 0 stars (from 15 examples); predicted stars in the info bar, details panel and as a sort option.
- Eye sharpness: built-in YuNet face detector, sharpness measured around the eyes; for photos with a face it decides "probably blurry", Hide blurry and the sharpness sort.
- Exposure check: share of blown highlights and crushed shadows, with warning colours.
- CLIP attributes (zero-shot, CLIP-IQA style): quality, sharpness, lighting, composition, noise, colourfulness.
- Details panel (`P`) with all values and the model states; scrolls when the window is low.
- The index database migrates in place; existing ratings and scores are kept and only the new modules are computed.

### Changed

- `I` no longer hides the info bar.
- Capture dates follow the language (e.g. 12.09.2026 in German).
- Info bar text that doesn't fit leaves out whole parts (focal length, lens) instead of being cut off; the centre adapts to the width of the scores.
- Faster start: one graphics backend (DX12 on Windows, Vulkan + GL fallback elsewhere; `WGPU_BACKEND` overrides), and the first photo decodes while the window and GPU start up. Photo on screen after ~330 ms instead of ~470 ms (24 MP JPEG, measured on an RX 6700 XT system).

### Fixed

- Arrow glyphs showed as boxes: the design system's UI font (Segoe UI; DejaVu/Noto on Linux) is now loaded from the system.
