use super::{DateStyle, Texts};

pub static TEXTS: Texts = Texts {
    date_style: DateStyle::Iso,
    compass: ["N", "S", "E", "W"],
    size_units: ["KB", "MB", "GB"],
    key_ctrl: "Ctrl",
    key_shift: "Shift",
    key_delete: "Del",

    sort: |key| format!("Sort: {key}"),
    filter_stars: |n| {
        if n == 1 {
            "1 star".to_owned()
        } else {
            format!("{n} stars")
        }
    },
    filter_blurry: "Blurry",
    filter_blurry_tooltip: "Clearly soft, or the eyes soft while something else is sharp",
    filter_duplicate: "Duplicates",
    filter_duplicate_tooltip: "Every photo except the first identical path",
    filter_incomplete: "Incomplete",
    filter_incomplete_tooltip: "JPEGs whose file stops before the image ends – cut off while copying or downloading; the missing part shows grey",
    filter_people: "With people",
    filter_no_people: "Without people",
    filter_people_tooltip: "Found by their faces: people seen from behind or very small in the picture don't count.",
    filter_deleted: "Deleted",
    filter_pinned: "Pinned",
    pins_open_all: "Pinned photos of every folder",
    pins_clear_all: "Unpin all",
    pin_filter_hint: "Kept in Cerno only, not in the file",
    pin_set: "Pinned – in Cerno only, not in the file",
    pin_cleared: "Unpinned",
    cloud_only: "Online only – loads when opened",
    cloud_loading: "Loading from the cloud …",
    pins_cleared: "Every photo unpinned",
    pin_fact: "Pinned",
    cmd_pin: "Pin",
    cmd_clear_pins: "Unpin all",
    cmd_open_pins: "Show collection",
    cmd_show: "Photo show",
    show_hint: "Shows photos and videos in full screen, cut to the beat of the music",
    show_photos: "Photos",
    show_from: ["Selection", "Shown", "Pinned"],
    show_from_hints: [
        "The selected photos the filter shows – all of them come",
        "Every photo shown – when the music is too short, Cerno leaves out the weakest",
        "The pinned photos of this folder – all of them come",
    ],
    show_music: "Music",
    show_folder_pick: "Choose music folder …",
    show_folder_change: "Change …",
    show_folder_empty: "No music in this folder",
    show_drop: "Music files can be dropped here too",
    show_style: "Style",
    show_styles: [
        "Still", "Fade", "Clear", "Glide", "Push", "Layers", "Album", "Pulse",
    ],
    show_style_hints: [
        "Long cross-fades, slowly closer to faces",
        "Each photo fades to black, the next one out of it",
        "Clean cuts on the bar, portraits in pairs",
        "The photos pass by as a band",
        "On the bar each photo pushes the last one away",
        "Two or three photos build up together",
        "Prints with a white edge, one laid on the other",
        "Fast cuts on the beats",
    ],
    show_tempo: "Pace",
    show_tempos: ["Calm", "As the music", "Lively"],
    show_name: "Title",
    show_name_hint: "Stands over the first photo; empty: no title",
    show_sound: "Video sound",
    show_sounds: ["Off", "Soft"],
    show_sound_hint: "Soft: the music steps back while a video plays",
    show_no_videos: "There are no videos among them",
    show_start: "Start show",
    show_listening: "Cerno is listening to the music …",
    show_line: |length, photos, of, videos, all| {
        let photos = if photos == of {
            format!("{photos} photos")
        } else {
            format!("{photos} of {of} photos")
        };
        match (videos, all) {
            (_, 0) => format!("{length} · {photos}"),
            (1, 1) => format!("{length} · {photos} · 1 video"),
            _ if videos == all => format!("{length} · {photos} · {videos} videos"),
            _ => format!("{length} · {photos} · {videos} of {all} videos"),
        }
    },
    show_choose: "Choose …",
    show_choose_hint: "What is in the show and what is not",
    show_choose_title: "Pictures for the show",
    show_choose_tabs: ["All", "In", "Out", "Videos"],
    show_choose_auto: "Cerno chooses what fits the length of the music. A click takes a picture out or puts it in.",
    show_choose_hand: "Chosen by you: exactly the bright pictures are in the show.",
    show_auto: "Choose automatically",
    show_auto_hint: "Cerno chooses again, to fit the music",
    show_done: "Done",
    show_choose_keys: "Click or Space: in or out · Shift + click: up to here · Enter done",
    show_reasons: [
        "Rejected",
        "Probably blurry",
        "Incomplete file",
        "Duplicate",
        "Series: another is better",
        "Music too short",
        "By hand",
    ],
    show_suggest: |name, length, all| {
        if all {
            format!("With “{name}” ({length}) all the good ones fit")
        } else {
            format!("With “{name}” ({length}) more of them fit")
        }
    },
    show_add: "Add",
    show_rounds: |n| format!("The music plays {n} times so that all fit"),
    show_online: |n| format!("{n} online only – not in it"),
    show_unplayable: "Not readable",
    show_silent: "No sound output found – the show runs without music",
    show_keys: "Enter starts · Space plays the music · ← → style · Esc closes",
    show_end: "End (Esc)",
    show_hear: "Watch with music",
    show_hear_off: "Sound off",
    show_hear_none: "No music ticked",
    show_search: "Search …",
    show_export: "Export …",
    show_export_hint: "Save as a video (E)",
    export_title: "Photo show as a video",
    export_name: "Name",
    export_folder: "Folder",
    export_size: "Size",
    export_size_hints: [
        "Small, for sending",
        "For televisions and projectors",
        "For 4K televisions, a large file",
    ],
    export_codec: "Format",
    export_codec_hints: [
        "Plays everywhere",
        "A smaller file; older devices and some browsers don’t play it",
    ],
    export_no_codec: "This system has no encoder for it",
    export_no_encoder: "This system has no video encoder",
    export_line: |length, fps, size| format!("{length} · {fps} frames a second · about {size}"),
    export_rights: "To publish it you need the rights to the music. Cerno’s own pieces are free.",
    export_start: "Export",
    export_back: "Back",
    export_reveal: "Show last video",
    export_progress: |percent, left| match left {
        Some(left) => format!("{percent} % · {left} left"),
        None => format!("{percent} %"),
    },
    export_goes_on: "The export goes on in the background. Meanwhile you can look at photos and rate them.",
    export_cancel: "Cancel export",
    export_stopping: "stopping …",
    export_done: |name, size, dir| format!("Photo show saved: {name} ({size}) in {dir}"),
    export_cancelled: "Export cancelled",
    export_failed: |err| format!("The photo show could not be saved: {err}"),
    export_quit_title: "Export still running",
    export_quit_text: "If you quit, Cerno cancels the export of the photo show. The video will not be saved.",
    export_quit_no: "Keep exporting",
    busy_exporting: "Part of a photo show that is being exported",
    pins_title: "Pinned photos",
    pins_hint: "Pinned photos of every folder – opening a folder ends the collection",
    pins_folder_only: "Only in a folder, not in the pinned photos",
    pins_none: "No photo pinned",
    confirm_clear_pins_title: "Unpin every photo?",
    confirm_clear_pins_text: |n| {
        if n == 1 {
            return "One photo is pinned. The pin goes; the photo and its stars stay.".to_owned();
        }
        format!(
            "{n} photos of every folder are pinned. The pins go; the photos and their stars stay."
        )
    },
    btn_clear_pins: "Unpin all",
    filter_deleted_tooltip: "Photos deleted in this folder. They lie in the hidden .originals folder – Ctrl+Z puts one back.",
    filter_deleted_none: "No deleted photos in this folder",
    filter_hide_rejected: "Hide rejected",
    filter_without: "without",
    filter_hide_rejected_tooltip: "The rejected photos go, every other one stays. × shows only the rejected ones instead.",
    menu_name_list: "By file list …",
    name_list_title: "Filter by file list",
    name_list_intro: "Paste the file names or numbers a client chose – one per line, or separated by commas or semicolons. Case and extension don't matter; a number finds the digits a name ends with.",
    name_list_hint: "IMG_0345, IMG_0351 …",
    name_list_missing: "Not found:",
    name_list_ambiguous: "In several folders (all taken):",
    name_list_apply: "Apply",
    name_list_chip_tooltip: "Only the photos of the pasted list – a click shows all again",
    name_list_found: |found, total| format!("{found} of {total} found"),
    name_list_chip: |found, total| format!("List {found}/{total}  ×"),
    menu_keywords: "By keyword …",
    keywords_title: "Filter by keyword",
    keywords_intro: "Only the photos with one of the chosen keywords – or without any. The number says how many photos of the folder have it.",
    keywords_search_hint: "Find a keyword …",
    keywords_none: "Without keywords",
    keywords_empty: "The photos of this folder have no keywords yet.",
    keywords_unread: |n| {
        if n == 1 {
            "1 photo is not read yet; its keywords are missing here.".to_owned()
        } else {
            format!("{n} photos are not read yet; their keywords are missing here.")
        }
    },
    keywords_chip: |label| format!("Keyword: {label}  ×"),
    keywords_chip_tooltip: |names| format!("Only photos with: {names} – a click shows all again"),
    align_camera_hint: "Moves the capture time of every photo from the right camera in this folder, so the right photo was taken at the same moment as the left one. Only in the index – the files keep their time.",
    align_needs_compare: "Compare two photos from different cameras first (C)",
    align_no_time: "One of the two photos has no camera or capture time",
    align_same_camera: "Both photos come from the same camera",
    menu_camera_time: "Camera time …",
    camera_time_title: "Camera time",
    cmd_rename: "Rename …",
    cmd_rename_all: "Rename …",
    rename_title: "Rename",
    rename_all_title: |n| {
        if n == 1 {
            "Rename 1 photo".to_owned()
        } else {
            format!("Rename {n} photos")
        }
    },
    rename_patterns: [
        "Standard",
        "Dropbox / OneDrive",
        "Android / Samsung",
        "Date, text, counter",
    ],
    rename_name: "New name",
    rename_text: "Text",
    rename_no_time: "No capture time – type a name",
    rename_keeps: "keeps its name (no capture time)",
    rename_unchanged: "has this name already",
    rename_apply: "Rename",
    rename_keys: "↑ ↓ or F1 – F4 choose · Enter renames · Esc cancels",
    rename_empty: "The name is empty",
    rename_bad_char: |c| format!("“{c}” can't be in a file name"),
    rename_reserved: "Windows keeps this name for itself",
    rename_ending: "A dot or a space at the end won't do",
    rename_too_long: "The name is too long",
    rename_taken: "Another file has this name",
    rename_nothing: "No photo gets a new name",
    rename_count: |n, total| format!("{n} of {total} photos get a new name"),
    rename_done: |done, skipped, name, err| {
        let mut text = format!("{done} renamed, {skipped} skipped");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    camera_time_intro: "When a camera's clock was off, an offset moves the capture time of all its photos in this folder – for sorting by capture time, the series and the display. Only in the index; the files keep their time.",
    camera_time_reset: "Reset",
    camera_time_invalid: "Offset as +h:mm:ss or −h:mm:ss, e.g. +1:30:00",
    camera_time_apply: "Apply",
    camera_time_none: "No photos with a camera and capture time in this folder yet.",
    camera_time_applied: "Camera time applied",
    camera_aligned: |camera, offset| format!("{camera}: capture time moved by {offset}"),
    camera_time_photos: |n| {
        if n == 1 {
            "1 photo".into()
        } else {
            format!("{n} photos")
        }
    },
    camera_time_tooltip: |taken, offset| format!("Camera time {taken} – adjusted by {offset}"),
    cmd_pairs: "RAW+JPG as one photo",
    pairs_hint: "A RAW and a JPG of the same name appear as one photo – the JPG is shown. Stars, colour and description go into both files, copy, move and delete take both; edits change the JPG only.",
    cmd_update_check: "Check for updates daily",
    update_check_hint: "One request to GitHub a day – nothing about you or your photos. Nothing is downloaded or installed; models and ExifTool are downloaded only when you ask.",
    update_available: |v| format!("Cerno {v} is available – Settings (Ctrl+,)"),
    cmd_update_download: |v| format!("Download Cerno {v} …"),
    update_ask_title: "Check for updates?",
    update_ask_text: "Should Cerno check once a day for a new version? Nothing about you or your photos is sent. You can change this later in Settings.",
    btn_update_yes: "Yes",
    btn_update_no: "No",
    pairs_on: "RAW+JPG appear as one photo",
    pairs_off: "RAW and JPG appear separately",
    pair_badge: "RAW+JPG",
    cmd_live_pairs: "Live Photos as one photo",
    live_pairs_hint: "An iPhone picture and the short MOV of its name are one photo: marks go into the picture, copy, move and delete take both, Space plays the motion",
    live_on: "Live Photos as one photo",
    live_off: "A Live Photo's picture and clip apart",
    cmd_resume: "Continue at the last photo",
    resume_setting_hint: "A folder opens again at the photo shown last; nothing is written into the photos",
    resume_on: "Folders open at the last photo",
    resume_off: "Folders open at the first photo",
    resume_notice: |name, at, total| {
        format!("Continuing at {name} ({at} of {total}) – Home for the start")
    },
    live_badge: "LIVE",
    live_note: "Live Photo – Space plays the motion",
    pair_edit_jpeg_only: "Changes the JPG only – the RAW stays untouched.",
    pair_raw_marks: |marks| format!("RAW: {marks}"),
    filter_clear: "Show all",
    media_all: "Photos and videos",
    media_photos: "Photos only",
    media_videos: "Videos only",
    media_no_videos: "This folder has no videos",
    camera_all: "All cameras",
    camera_tooltip: "Only the photos of one camera – two bodies of the same model apart when the photos state their serial number. Videos usually have no camera data and are left out then. For this folder only.",
    camera_one: "All photos of this folder come from one camera",
    camera_none: "No camera data known yet – the analysis reads it from the photos",
    top_photos: |n| format!("Top {n} photos"),
    top_purposes: [
        "Highlights",
        "Preview",
        "Slideshow",
        "Photo book",
        "Gallery",
    ],
    top_tooltip: "Photos, videos or both – or only the best photos, by your stars (else the prediction), aesthetics and sharpness, the best of each series first. Rejected and blurry photos and duplicates don't count. The choice stays until a filter changes or you choose Refresh order. Nothing in the photos changes.",
    bulk_delete_top: "Not with Top – these are the best photos",
    top_only_deleted: "Not while only Deleted is ticked – deleted photos are never among the best",
    deleted_with_top: "Not with Top – deleted photos are never among the best",
    filter_similar: "≈ Similar",
    filter_mode_hint: "←/→ choose · Space: tick or open · 0–9, X, V, S tick · Backspace: show all · Esc: done",
    folder_mode_hint: "↑/↓ choose · →/← unfold/fold · Enter: open · Alt+↑: parent folder · Esc: done",
    filter_mode_name: "Filters with the keyboard",
    filter_similar_to: |name| format!("≈ like {name}"),
    menu_similar_to: |name| format!("Similar to {name}"),
    similar_tooltip: |percent| {
        format!("Only photos that look like the current one (from {percent:.0} %) – key M")
    },
    similar_fact: |percent| format!("Similar {percent:.0} %"),
    similar_needs_model: "Similar photos need the aesthetics model (CLIP)",
    similar_not_analysed: "This photo has not been analysed yet",
    similar_none: |percent| format!("No similar photos (from {percent:.0} %)"),
    refresh_order: "Refresh order",
    refresh_order_tooltip: "New scores arrived since sorting and filtering",
    analyzing_progress: |done, total| format!("Analyzing {done} / {total}"),
    enable_aesthetics: "Enable aesthetics…",
    enable_aesthetics_tooltip: |size| {
        format!("Downloads the image models for aesthetics once ({size})")
    },
    add_v25: "Load V2.5…",
    add_v25_tooltip: |size| {
        format!(
            "Downloads the second aesthetics model once (SigLIP + V2.5, {size}) – aesthetics is then the mean of both models"
        )
    },
    downloading_model: |percent| format!("Downloading model {percent:.0} %"),
    aesthetics_loading: "Aesthetics: loading model…",
    aesthetics_failed: "Aesthetics: failed",

    sort_name: "Name",
    sort_rating: "Rating",
    sort_aesthetics: "Aesthetics",
    sort_personal: "Prediction",
    sort_sharpness: "Sharpness",
    sort_taken: "Capture time",
    filter_unrated: "Unrated",

    filter_rejected: "Rejected",
    selection_delete: "Delete",
    bulk_copy: "Copy to …",
    bulk_move: "Move to …",
    bulk_delete: "Delete",
    bulk_delete_hint: "Every photo the filter shows now. After 5 seconds they move into the hidden .originals folder beside them – nothing is deleted for good, Esc brings them back.",
    filter_selected: "Selected",
    selection_hint: "Ctrl+click selects a photo or lets it go, Shift+click a range, a frame dragged in the grid or the scenes every photo it touches, S the current photo, Ctrl+A every photo shown. While photos are selected, copy, move, delete (Del too) and renaming every photo shown take only them; F2 still renames the photo on screen. The selection lasts until another folder is opened; it is saved nowhere.",
    selection_none: "No photos selected",
    selection_all_hidden: "The filter hides every selected photo",
    drop_card_open: "Close what is open first (Esc) – then drop the folder onto the window again",
    selection_cleared: "Selection cleared",
    selection_deleted: "A deleted photo can't be selected",
    selection_clear_tooltip: "Click or Esc clears the selection",
    sel_bulk_hint: "The selected photos the filter shows. Selected ones it hides are left alone. Without a selection the row takes every photo shown.",
    cmd_select_all: "Select all shown",
    cmd_clear_selection: "Clear selection",
    cmd_pin_selection: "Pin",
    selected_count: |n, hidden| {
        if hidden == 0 {
            format!("{n} selected")
        } else {
            format!("{n} selected · {hidden} hidden")
        }
    },
    selection_pinned: |n| {
        if n == 1 {
            "1 photo pinned".to_owned()
        } else {
            format!("{n} photos pinned")
        }
    },
    delete_rejected_hint: "Every rejected photo in the folder, also those the filter hides now. After 5 seconds they move into the hidden .originals folder – nothing is deleted for good.",
    bulk_restore: "Put back deleted",
    bulk_restore_hint: "Every deleted photo the filter shows goes back into its folder. When its name is taken there it gets a number – nothing is overwritten.",
    photos_shown: |shown, total| format!("{shown} of {total} photos"),
    photos_count: |n| format!("{n} {}", if n == 1 { "photo" } else { "photos" }),
    photos_badge_tooltip: "How many photos the filter shows now – the menu bar's “Photos shown” works on exactly these.",
    filtered_position: |pos, shown, total| format!("{pos} / {shown} of {total}"),
    filtered_hint: |key| {
        format!(
            "A filter hides photos. Click or press F to show the filter bar, {key} to switch it off for a moment."
        )
    },
    filter_aside_set: |key| format!("Filter off – every photo shows. {key} brings it back."),
    filter_aside_mark: |key| format!("Filter off – {key}"),
    filter_aside_hint: |key| {
        format!(
            "The filter is set aside: every photo shows. Click or press {key} to bring it back."
        )
    },
    filter_aside_none: |key| format!("No filter is on – {key} has nothing to set aside."),
    filter_aside_opened: |name, key| {
        format!("Filter off for now, so {name} shows – {key} brings it back.")
    },
    unsaved_fact: |n| {
        if n == 1 {
            "1 mark not saved".to_owned()
        } else {
            format!("{n} marks not saved")
        }
    },
    unsaved_tooltip: "Cerno could not write them into the files and tries again. Click to see which and why.",
    unsaved_text: "Cerno could not write the marks of these photos into their files. It tries again on its own – or now, for example after closing the program that has a file open.",
    unsaved_exit_text: "If you quit now, they are lost: the files keep what they had before.",
    unsaved_more: |n| format!("… and {n} more"),
    unsaved_retrying: "Trying again…",
    unsaved_all_saved: "All marks saved.",
    label_red: "Red",
    label_yellow: "Yellow",
    label_green: "Green",
    label_blue: "Blue",
    label_purple: "Purple",
    meter_aesthetics_tooltip: "Aesthetics: the mean of LAION and V2.5 on a fixed scale. A photo reads the same in every folder, as with sharpness.\nSingle scores: details panel (Tab)",
    meter_sharpness: "Sharpness",
    eyes_soft: "eyes soft",
    eyes_soft_tooltip: "Eyes soft: the largest face is soft – the focus is elsewhere, or it moved.",
    probably_blurry: "probably blurry",
    incomplete_fact: "File incomplete",
    incomplete_tooltip: "The file ends before the image does – the missing part shows grey. Check the original, for example on the memory card.",
    analyzing: "Analyzing…",
    saving: "Saving…",
    auto_advance_on: "Auto advance",
    series_position: |index, len| format!("Series {index} / {len}"),
    duplicate_of: |name| format!("Duplicate of {name}"),
    rejected: "Rejected",
    filmstrip_video: "Video",
    star_tooltip: |n| format!("{n} ★ – key {n}"),
    personal_hint: |stars| {
        format!(
            "Prediction: {stars:.1} ★ – the stars Cerno thinks you would give. Not your rating yet"
        )
    },
    zoom: |percent| format!("Zoom {percent:.0} %"),
    zoom_preview: |percent| format!("Zoom {percent:.0} % of the preview"),
    small_preview_tooltip: |px| {
        format!("Preview only {px} px – too small to judge sharpness; shoot RAW+JPG")
    },
    digital_zoom: |ratio| format!("{ratio:.1}× digital zoom"),
    button_toolbar: "Filter bar",
    button_details: "Details panel",
    button_filmstrip: "Filmstrip",
    button_help: "Help",
    view_photo: "Photo",
    view_grid: "Grid",
    view_scenes: "Scenes",
    view_faces: "Faces",
    faces_video: "Videos are not searched for faces",
    filmstrip_in_grid: "Not needed in the grid – F5 back to the photo",
    grid_no_date: "no date",
    filmstrip_in_scenes: "Not needed in the scenes – F5 back to the photo",
    sort_in_scenes: "The scene view is always in capture-time order – this sort applies again outside it",
    scene_untimed: "No capture time",
    scene_singles: "Single photos",
    faces_button: |n| {
        if n == 1 {
            "Show 1 face large (F8)".to_owned()
        } else {
            format!("Show {n} faces large (F8)")
        }
    },
    button_side_bar: "Menu bar",
    bar_rotate: "Rotate",
    bar_colour: "Colour",
    bar_stars: "Stars",
    bar_align_camera: "Match cameras",
    bar_overlay_sharpness: "Sharpness",
    bar_overlay_exposure: "Exposure",
    bar_none_rejected: "No photo in the folder is rejected.",
    bar_none_deleted: "No deleted photos shown: the filter bar's bin box shows them.",
    button_language: |name| format!("Language: {name}"),

    cmd_fullscreen: "Full screen",
    cmd_compare: "Compare",
    cmd_quad: "Four-up view",
    cmd_zoom: "100 % view",
    cmd_split: "Split: whole and 100 %",
    menu_overlay: "Check",
    overlay_off: "Off",
    overlay_sharpness: "Sharp edges",
    overlay_exposure: "Clipped highlights and shadows",
    overlay_fact_sharpness: "Check: sharpness",
    overlay_fact_exposure: "Check: exposure",
    overlay_hint_sharpness: "Sharpness: purple marks the photo's sharpest edges",
    overlay_hint_exposure: "Exposure: red = blown out, blue = crushed black",
    overlay_hint_off: "Check off",
    overlay_show_on_photo: "Show on the photo (O)",
    cmd_reject: "Reject",
    cmd_delete_rejected: "Delete rejected",
    cmd_auto_advance: "Move on after a mark",
    cmd_pad_advance: "Gamepad: move on after a mark",
    pad_advance_hint: "Stars and rejecting on the gamepad move on to the next photo, like the key with Shift",
    pad_none: "No gamepad connected",
    pad_found: "Gamepad recognised: the triggers and the left stick browse, the D-pad gives 2 to 5 stars, X rejects, Start shows more",
    cmd_subfolders: "Include subfolders",
    subfolders_on: "Subfolders included",
    subfolders_off: "This folder only, without subfolders",
    menu_view: "View",
    menu_external: "Edit elsewhere",
    external_other: "Other program …",
    external_chooser: "System “Open with” …",
    external_default: "Open with the default program",
    reveal_explorer: "Show in Explorer",
    reveal_file_manager: "Show in file manager",
    external_pick_title: "Choose a program to edit with",
    external_opened: |name| {
        format!(
            "Opened in {name} – once saved there, Cerno shows the new version; the original stays in .originals"
        )
    },
    external_reloaded: |name| format!("{name} was saved elsewhere – reloaded"),
    external_failed: |err| format!("Not opened: {err}"),
    menu_language: "Language",
    menu_models: "AI models",
    settings_general: "General",
    settings_photos: "Photos",
    settings_marking: "Rating",
    settings_data: "Data",
    auto_advance_hint: "After stars, a colour or a rejection the next photo comes at once, without Shift",
    exiftool_explain: "ExifTool writes stars, colours, comments and keywords into the photos.",
    data_folder: "Data folder",
    models_folder: "Models folder",
    menu_visible: "Photos shown",
    menu_selection: "Selection",
    menu_folder: "Whole folder",
    menu_pins: "Pinned · every folder",
    menu_filter: "Filter",
    menu_hidden: |n| format!("{n} hidden"),
    menu_settings: "Settings",
    label_none: "No colour",
    loading: "Loading…",
    cannot_show: "Cannot show this image",
    no_match: "No photos match the filter",
    deleted_only: |n| {
        if n == 1 {
            "No photos here – 1 deleted photo can be put back.".to_owned()
        } else {
            format!("No photos here – {n} deleted photos can be put back.")
        }
    },
    deleted_show: |n| format!("Show deleted photos ({n})"),
    aside_none: "No deleted photos in .originals – the folder's photos show.",
    aside_opened: |n| {
        if n == 1 {
            "1 deleted photo of this folder. Ctrl+Z puts it back; untick Deleted in the filter to see every photo.".to_owned()
        } else {
            format!(
                "{n} deleted photos of this folder. Ctrl+Z puts the one shown back; untick Deleted in the filter to see every photo."
            )
        }
    },
    aside_kept: |name| {
        format!(
            "The kept original of {name} – the edited photo shows, Ctrl+Z turns it back into the original."
        )
    },
    drop_to_open: "Drop to open",
    compare_left: "Left",
    compare_right: "Right",
    compare_left_badge: "L",
    keeps_this: |key| format!("{key} keeps this"),
    compare_needs_two: "Comparing needs at least two photos",
    compare_last: "No more photos – the comparison ends",
    deleting: |n| {
        if n == 1 {
            "Moving 1 photo into the hidden .originals folder   ·   Esc to undo".to_owned()
        } else {
            format!("Moving {n} photos into the hidden .originals folder   ·   Esc to undo")
        }
    },
    delete_failed: |n, name, err| format!("Could not delete {n} photo(s) – {name}: {err}"),
    blurry_tooltip: |missed, percent| {
        if missed {
            format!("Eyes soft: the focus is elsewhere (sharpness {percent:.0} %)")
        } else {
            format!("Probably blurry: sharpness only {percent:.0} %")
        }
    },

    db_unavailable: |err| format!("Scores are not saved this session: {err}"),
    writer_stopped: "Marks are no longer written into the files – an internal error (crash.log in the data folder). Please restart Cerno.",
    internal_error: "Internal error – the command was stopped, Cerno goes on (details in crash.log in the data folder).",
    cannot_open: |path, err| format!("Cannot open {path}: {err}"),
    no_photos_in: |dir| format!("No supported photos or videos in {dir}"),
    rating_not_saved: |name| format!("Mark not saved: {name} – Cerno tries again"),
    open_folder: "Open folder",
    transfer_copy_cmd: "Copy everything the current filter shows to …",
    transfer_move_cmd: "Move everything the current filter shows to …",
    transfer_same_folder: "That is already the open folder",
    transfer_busy: "A copy or move is already running",
    transfer_done: |moved, done, skipped, name, err| {
        let verb = if moved { "moved" } else { "copied" };
        let mut text = format!("{done} {verb}, {skipped} skipped");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    transfer_progress: |moved, at, total, sizes, file| {
        let verb = if moved { "Moving" } else { "Copying" };
        let mut text = format!("{verb} {at} / {total} photos – {sizes}");
        if !file.is_empty() {
            text.push_str(&format!(" – {file}"));
        }
        text
    },
    rename_progress: |at, total| format!("Renaming {at} / {total} photos …"),
    download_title: "Enable aesthetics scoring",
    download_text: |clip, v25, size| {
        let mut text = String::from("Aesthetics scoring is missing:\n");
        if clip {
            text.push_str("\n• CLIP ViT-L/14 – from Hugging Face (Xenova/clip-vit-large-patch14)");
        }
        if v25 {
            text.push_str("\n• SigLIP + Aesthetic Predictor V2.5 – from Cerno's GitHub release models-1 (the V2.5 part is AGPL-3.0)");
        }
        text.push_str(&format!(
            "\n\nDownload now ({size})? The files go into Cerno's data folder and are downloaded only once; an interrupted download continues next time."
        ));
        text
    },
    btn_download: "Download",
    btn_cancel: "Cancel",
    btn_close: "Close (Esc)",
    btn_retry: "Try again",
    btn_quit_anyway: "Quit anyway",
    aesthetics_offer: |size| {
        format!("Aesthetics scoring needs image models ({size}): Settings (Ctrl+,) › AI models.")
    },
    exiftool_offer: |size| {
        format!("Cerno saves stars and colours with ExifTool ({size}): Settings (Ctrl+,) › Data.")
    },
    exiftool_title: "Download ExifTool",
    exiftool_text: |size| {
        format!(
            "Cerno writes stars, colour labels, comments and edits into the photos with ExifTool – Phil Harvey's free tool.\n\nDownload it now from the official source (SourceForge, {size})? It goes into Cerno's data folder; an interrupted download continues next time."
        )
    },

    section_aesthetics: "Aesthetics",
    section_sharpness: "Sharpness",
    section_exposure: "Exposure",
    section_attributes: "CLIP attributes",
    row_aesthetics: "Aesthetics (mean)",
    section_histogram: "Histogram",
    section_file: "File",
    row_size: "Size",
    row_load_time: "Load time",
    row_file_size: "File size",
    row_jpeg_quality: "JPEG quality",
    explain_jpeg_quality: "Estimated from the file's quantisation tables – the quality itself is not stored. 4:2:0 means colour at half resolution (usual for cameras), 4:4:4 at full.",
    row_complete: "Complete",
    incomplete_value: "no – the end is missing",
    explain_raw_preview: "For RAW files Cerno shows the JPEG the camera embedded – no RAW development. Colour and exposure are the camera's, and 100 % is this preview's size, not the sensor's. The histogram and the exposure measure the preview.",
    row_sharpness_check: "Sharpness check",
    small_preview_value: "preview too small",
    row_container: "Container",
    row_duration: "Duration",
    row_video: "Video",
    row_frame_rate: "Frame rate",
    row_video_bitrate: "Video bitrate",
    row_audio: "Audio",
    row_audio_bitrate: "Audio bitrate",
    row_bitrate: "Total bitrate",
    no_audio: "no audio track",
    variable_frame_rate: "variable",
    channels: |n| match n {
        1 => "Mono".to_owned(),
        2 => "Stereo".to_owned(),
        6 => "5.1".to_owned(),
        8 => "7.1".to_owned(),
        n => format!("{n} channels"),
    },
    row_location: "Location",
    row_camera: "Camera",
    camera_only_this: "Show only this camera's photos",
    camera_show_all: "Show all cameras again",
    tab_values: "Values",
    tab_edit: "Edit",
    grid_size_small: "Small thumbnails",
    grid_size_medium: "Medium thumbnails",
    grid_size_large: "Large thumbnails",
    grid_size_wheel: "Ctrl+mouse wheel changes the size too",
    grid_size_none: "There are no photos in this folder",
    tab_description: "Description",
    tab_menu: "Menu",
    tab_folders: "Folders",
    folders_all: "All folders",
    folders_unreadable: "Can't be read",
    folders_up: "One level up",
    folders_more: |n| format!("+{n} more"),
    section_comment: "Comment",
    section_keywords: "Keywords",
    comment_hint: "Write a comment …",
    keyword_hint: "Add a keyword …",
    keyword_remove: "Remove",
    keyword_too_long: "Older programs see only the first 64 characters (accented letters count twice). It is saved in full.",
    comment_too_long: "Older programs see only the first 2000 characters (accented letters count twice). It is saved in full.",
    description_note: "Enter adds a keyword, ↑/↓ pick a suggestion, Esc leaves the field. Comment and keywords are written into the file (IPTC and XMP), where Windows, Lightroom and digiKam read them.",
    description_waiting: "Reading …",
    row_laion: "LAION (CLIP)",
    row_v25: "V2.5 (SigLIP)",
    row_personal: "Prediction",
    row_frame: "Whole frame",
    row_eyes: "Eyes",
    row_highlights: "Blown highlights",
    row_shadows: "Crushed shadows",
    attributes: [
        "Overall quality",
        "Sharp",
        "Good lighting",
        "Well composed",
        "Low noise",
        "Colorful",
    ],
    explain_laion: "How beautiful the photo looks to an AI trained on many human ratings. It likes people, portraits and food most.",
    explain_v25: "A newer AI for the same question, better with everyday photos. It likes landscapes, water and aerial shots most.",
    explain_personal: "The stars Cerno thinks you would give. It learns from your own stars and the photos you reject.",
    explain_aesthetics: "The value under the photo: the mean of the two AIs below, from 0 % (unappealing) to 100 % (very appealing). Most photos land at 40–60 %, from 80 % on it is very good. The scale is fixed – a photo reads the same in every folder.",
    explain_frame: "How sharp the sharpest parts are, on a fixed scale: a photo reads the same in every folder. Below 50 % it counts as probably blurry.",
    explain_eyes: "Sharpness at the eyes of the largest face, however large it is in the picture. When they are soft, the focus was elsewhere or the face moved, and Cerno shows a mark beside the sharpness.",
    explain_highlights: "Parts that are pure white, without any detail left. More than 1 % is worth a look.",
    explain_shadows: "Parts that are pure black, without any detail left. Often intended; more than 5 % is marked.",
    explain_attributes: "The AI compares the photo with two opposite descriptions. 50 % means undecided, near 100 % clearly the first one.",
    explain_attribute: [
        "good photo – bad photo",
        "sharp – blurry",
        "good light – bad light",
        "well composed – badly composed",
        "clean – noisy",
        "colourful – dull",
    ],
    explain_models: "Where each AI runs: DirectML = graphics card, CPU = processor. ± is how far off the prediction typically is.",
    models_intro: "An AI rates how good every photo looks. You can then sort and filter by that value. Cerno also learns from your stars what you like. Everything runs on your computer, no photo leaves it.",
    models_details: "Details",
    note_no_embedding: "no CLIP embedding yet",
    note_learning: |n, of| format!("learning – {n} of {of} photos"),
    note_analysing: "analysing…",
    note_no_face: "no face",
    note_faces_too_small: |n| {
        if n == 1 {
            "1 face, too small".to_owned()
        } else {
            format!("{n} faces, too small")
        }
    },
    note_needs_clip: "needs the CLIP model",
    model_missing: "not installed",
    model_downloading: |percent| format!("downloading {percent:.0} %"),
    model_ready: "ready",
    model_loading: "loading…",
    model_removing: "removing…",
    model_failed: "failed",
    model_faces: "Faces",
    model_personal: "Prediction",
    taste_trained: |n, error| format!("{n} photos, ±{error:.1} ★"),
    taste_photos: |n| format!("{n} photos"),
    taste_untrained: "not trained yet",
    exiftool_found: |version, downloaded| {
        let from = if downloaded {
            "downloaded by Cerno"
        } else {
            "installed"
        };
        if version.is_empty() {
            from.to_owned()
        } else {
            format!("{version} · {from}")
        }
    },
    exiftool_absent: "missing",
    exiftool_bundled: |version| {
        if version.is_empty() {
            "included".to_owned()
        } else {
            format!("{version} · included")
        }
    },
    exiftool_install_with: "Install it with this command in a terminal:",
    exiftool_old_state: |version| format!("{version} – too old (12.24 or newer needed)"),
    exiftool_downloading: |percent| format!("downloading … {percent:.0} %"),
    btn_exiftool: |size| format!("Download ExifTool ({size})"),
    exiftool_outdated: |version, newer| format!("{version} · downloaded by Cerno – {newer} is out"),
    btn_exiftool_update: |newer, size| format!("Download ExifTool {newer} ({size})"),
    exiftool_update_hint: |version, newer| {
        format!("ExifTool {newer} is out (Cerno uses {version}): Settings (Ctrl+,) › Data.")
    },
    taste_sources: |stars, rejected| {
        format!(
            "Learned from {stars} photos with stars and {rejected} rejected ones – rejected photos count as 0 ★, deleted ones not at all."
        )
    },
    btn_reset_taste: "Reset prediction",
    btn_delete_models: "Delete models",
    index_label: "Index",
    btn_check_index: "Check and compact",
    check_index_tooltip: "Checks the index for errors, keeps a copy (cerno-backup.db) and frees unused space. The photos themselves are not touched.",
    index_in_memory: "The index could not be opened – Cerno runs without it.",
    index_checking: "Checking …",
    index_repairing: "Repairing …",
    confirm_repair_index_title: "Index damaged",
    btn_repair_index: "Repair",
    index_repaired: "Index repaired. The damaged file lies beside it in the data folder.",
    index_compacted: |before, after| {
        format!("Index sound · {before} → {after} · copy: cerno-backup.db")
    },
    confirm_repair_index_text: |n| {
        format!(
            "The check found {n} errors in the index; nothing was compacted. Repair first keeps a copy as cerno-backup.db, then builds the index anew from everything still readable. The damaged file stays beside it. Cerno names afterwards what could not be read."
        )
    },
    index_repaired_lost: |tables| {
        format!(
            "Index repaired, but not everything was readable: {tables}. The damaged file lies beside it in the data folder."
        )
    },
    index_failed: |err| format!("Index maintenance failed, the index is unchanged: {err}"),
    models_deleted: "Models deleted",
    models_downloaded: "Models downloaded – aesthetics are being added now",
    download_failed: |err| {
        format!("Download failed: {err} – trying again continues where it stopped")
    },
    exiftool_ready: "ExifTool is ready – stars and colours are saved now",
    exiftool_failed: |err| {
        format!("ExifTool could not be downloaded: {err} – trying again continues there")
    },
    copy_path: "Copy path",
    path_copied: "Path copied",
    confirm_reset_taste_title: "Reset the prediction?",
    confirm_reset_taste_text: "Cerno will forget what it learned from your stars and rejected photos. Star ratings in the photo files stay unchanged.",
    confirm_delete_models_title: "Delete downloaded models?",
    confirm_delete_models_text: |size| {
        format!(
            "Removes the downloaded model files from disk ({size}). Saved scores stay in the database; the models can be downloaded again later."
        )
    },

    cmd_rotate_ccw: "Rotate 90° counter-clockwise",
    cmd_rotate_cw: "Rotate 90° clockwise",
    cmd_crop: "Crop and straighten",
    cmd_undo: "Undo",
    edit_not_jpeg: "Straighten, crop, turns and Ctrl+Z work on JPEG only.",
    video_play_hint: "Play (Space)",
    video_play_pause: "Play / pause (Space)",
    video_mute: "Sound on / off",
    video_volume: "Volume (↑ ↓)",
    video_volume_live: "Volume",
    video_no_zoom: "Videos are not zoomed",
    video_no_compare: "Videos can't be compared",
    video_no_sound: "No sound: Cerno found no audio output – the video plays silently",
    video_play_failed: |err| format!("Cannot play the video: {err}"),
    edit_writing: "Writing the photo…",
    edit_cancelled: "Another photo is shown – the edit was cancelled",
    busy_editing: "The edit is still open – Enter applies, Esc cancels",
    busy_copying: "This photo is being copied – possible again in a moment",
    busy_moving: "This photo is being moved",
    busy_renaming: "Being renamed",
    busy_repairing: "The index is being repaired – possible again in a moment",
    full_unavailable: "Preview – the full resolution could not be read",
    busy_deleted: "Deleted photo – put it back first (Ctrl+Z)",
    edit_needs_index: "Editing needs the index, which could not be opened",
    exiftool_missing: "Stars, colours and editing need ExifTool – Settings (Ctrl+,) › Data",
    exiftool_too_old: "The installed ExifTool is too old (12.24 or newer needed) – Settings (Ctrl+,) › Data",
    exiftool_loading: "ExifTool is downloading – stars and colours work in a moment",
    exiftool_install: |command| {
        match command {
        Some(command) => format!("Stars, colours and editing need ExifTool. Install it with: {command}"),
        None => "Stars, colours and editing need ExifTool. Install it with your package manager (package “exiftool” or “perl-image-exiftool”).".to_owned(),
    }
    },
    edit_reencoded: "JPEG re-encoded – Ctrl+Z brings the original back.",
    undo_done: "Original restored",
    undo_nothing: "No original kept for this photo",
    undo_mark_row: |what, name| format!("Undo {what} – {name}"),
    undo_what_stars: "stars",
    undo_what_reject: "rejection",
    undo_what_colour: "colour",
    undo_what_edit: "edit",
    undo_what_rename: "renaming",
    undo_what_pin: "pin",
    undo_mark_done: |name, value| format!("Undone – {name}: {value}"),
    cmd_restore: "Put back",
    restored: |n, renamed, name| match (n, renamed) {
        (1, 0) => format!("Put back: {name}"),
        (1, _) => format!("Put back as {name} – the name was taken"),
        (n, 0) => format!("{n} photos put back"),
        (n, r) => format!("{n} photos put back, {r} of them under a new name"),
    },
    restore_failed: |n, name, err| format!("Could not put back {n} photo(s) – {name}: {err}"),
    deleted_mark: "Deleted",
    faces_loading: "Looking for faces…",
    faces_unknown: "Not analysed yet – the faces follow.",
    faces_none: "No faces found",
    faces_only_small: "Only small faces – too small to judge",
    faces_zoom_hint: "Click to zoom to this face",
    faces_grid_hint: "A click or its number (1–9) zooms to a face · ← → browses · Esc closes",
    cmd_face_grid: "All faces large",
    raw_preview_fact: "RAW preview",
    preview_word: "preview",
    edit_failed: |detail| format!("Not written: {detail}"),
    edit_hint_crop: "Wheel or , . turns · arrows move · +/− size · A: ratio · X: landscape/portrait · Shift finer · Enter applies, Esc cancels",
    ratio_original: "Original",
    crop_landscape: "Landscape",
    crop_portrait: "Portrait",

    help_title: "Help",
    help_intro: "Cerno shows your photos instantly and helps you sort them out. Stars and colour labels go into the photo file with its date untouched; everything else stays in Cerno's own database.",
    help_drop: "or drop it onto the window · Ctrl+O",
    help_close: "Esc, H or F1 closes this page",
    help_tab_keys: "Shortcuts",
    help_tab_tips: "Tips",
    help_pages_hint: "←/→ switches the page",
    settings_about: "About Cerno",
    help_tab_pad: "Gamepad",
    pad_intro: "Cerno recognises a gamepad on USB or Bluetooth by itself. The names are those of the Xbox gamepad; on others a button counts by its place (PlayStation: ✕ = A, ○ = B, □ = X, △ = Y).",
    pad_labels: [
        ["LT", "Previous photo", "held, it goes on"],
        ["LB", "Compare", "on / off"],
        ["Left stick", "Browse ← →", "in the grid also rows ↑ ↓"],
        ["D-pad", "2 · 3 · 4 · 5 stars", "again: no stars"],
        ["Back", "Undo", "the last action, a deletion too"],
        ["RT", "Next photo", "held, it goes on"],
        ["RB", "Grid", "on / off"],
        ["Y", "Pin", "again: unpin"],
        ["B", "Back", "everywhere, like Esc"],
        ["A", "Go in", "100 %, open the photo, choose"],
        ["X", "Reject", "again: take it back"],
        ["Right stick", "Look around", "while zoomed in"],
        ["Start", "Quick menu", "delete, full screen, buttons"],
    ],
    pad_buttons: "Show the buttons",
    pad_choose: "choose",
    pad_close: "back",
    pad_notes: [
        "Shortly after stars or a rejection the next photo comes; until then the rating can be changed. “Gamepad: move on after a mark” in the settings turns that off. One star is given with the keyboard or mouse only.",
        "After deleting there are 5 seconds to bring the photo back with B, as always.",
        "In the menu and the help the left stick moves the cursor. In a question A chooses and B goes back; what can't be undone is confirmed with the mouse or keyboard only. The gamepad rests while you type or crop, in lists, and while another window is in front.",
    ],
    about_intro: "Cerno shows photos without waiting and helps you sort them out – locally, without an account or a cloud. Free software: the source code is open.",
    about_version: "Version",
    about_license: "Licence",
    about_source: "Source code",
    about_bugs: "Report a problem",
    about_bugs_text: "Something doesn't work? Describe it in a GitHub issue – that needs a free GitHub account. Version and system are filled in already; photos and file names are not needed. If Cerno crashed, attach the files crash.log and cerno.previous.log from the data folder (section Data). The log names the folders opened: look through it first if you like.",
    about_bug_link: "Report it on GitHub",
    about_open_data: "Open data folder",
    about_wishes: "Ideas",
    about_wishes_text: "An idea that makes sorting photos with Cerno simpler or faster? Write it as a feature request – also with a GitHub account.",
    about_wish_link: "Suggest it on GitHub",
    crash_title: "Cerno ended unexpectedly",
    crash_text: "Cerno crashed last time.",
    crash_gpu: "Last time the AI rating was running on the graphics card. This time Cerno runs it on the processor: slower, but safer.",
    crash_gpu_always: "For the second time the AI rating was running on the graphics card. From now on Cerno always runs it on the processor. You can change this under Settings ▸ AI models.",
    crash_where: "What happened is in crash.log and cerno.previous.log in the data folder. If it happens again, please report it under Settings ▸ About Cerno.",
    btn_keep_cpu: "Always use the processor",
    btn_crash_close: "Close",
    cmd_analysis_cpu: "AI rating on the processor",
    analysis_cpu_hint: "Slower, but safe if the graphics driver crashes under the AI rating. Applies from the next start.",
    analysis_cpu_fixed: "On Linux Cerno always runs the AI rating on the processor.",
    crash_last: |message| format!("Last message: {message}"),
    about_third_party: "Third parties",
    about_third_party_text: "Cerno uses free libraries by others, among them libheif and GStreamer with FFmpeg (LGPL), and downloads ExifTool and the aesthetics models when asked (V2.5 under AGPL). Their licence texts come with the program.",
    about_third_party_link: "All third parties and licences",
    update_never: "Not checked yet.",
    update_checking: "Checking …",
    update_current: "Cerno is up to date.",
    update_failed: "GitHub could not be reached – try again later.",
    update_newer: |v| format!("Cerno {v} is available."),
    update_check_now: "Check now",
    help_tips: [
        (
            "Sort out in two passes",
            &[
                "First browse quickly (Space) and reject what failed with X – don't think twice.",
                "Then tick “without ×” in the filter bar: the rejected ones are gone, now rate with 1–5.",
                "Finally Menu bar (F10) › Whole folder › “Delete rejected”.",
            ],
        ),
        (
            "Series and comparing",
            &[
                "Sorted by capture time, series stay together, the sharpest photo first.",
                "C shows two photos side by side; A keeps the left one, D the right one, the other is rejected.",
                "M shows only photos like the current one.",
                "Two cameras whose clocks differ: compare two photos taken at the same moment, then Details panel › Edit › “Match right camera to left”.",
                "Shift+C shows four photos at once: the frame is the current photo, ↑ ↓ move it a row.",
            ],
        ),
        (
            "The best photos",
            &[
                "Choose “Top 50 photos” in the filter bar's first box: Cerno suggests the best, one from each series first.",
                "Aesthetics and sharpness under the photo help you decide – the stars are yours to give.",
                "Menu bar (F10) › Filter › By file list …: paste the names a client chose – only those photos show.",
                "Filter › By keyword …: only the photos with one of the chosen keywords. While you type a keyword, Cerno offers the ones already in use.",
            ],
        ),
        (
            "Colour labels",
            &[
                "Colours have no fixed meaning in Cerno. Two common readings:",
                "Progress: red to check · yellow to edit · green done · blue exported",
                "Use: red client · yellow social media · green portfolio · blue print",
                "6–9 set red to blue; the filter bar shows one colour.",
            ],
        ),
        (
            "Deleted is not gone",
            &[
                "Deleted photos move into the hidden .originals folder beside the photos.",
                "The bin box in the filter bar shows them; Ctrl+Z puts one back.",
                "Before the first straighten, crop or turn Cerno keeps the original – Ctrl+Z brings it back.",
            ],
        ),
        (
            "The prediction",
            &[
                "Cerno learns from your stars and your rejected photos what you like – deleted ones don't count: often one of many alike was just one too many.",
                "On photos without stars it shows its guess as lightly filled stars – the stars are still yours to give.",
                "Sorted by prediction, the photos you will probably like come first.",
            ],
        ),
        (
            "Good to know",
            &[
                "The mouse wheel over the filmstrip steps through the photos; over the photo it zooms.",
                "Drop a folder onto the window to open it. Hold → to run through the photos.",
                "A folder opens again at the photo where you stopped; Home goes to the first. Settings › “Continue at the last photo” switches it off.",
                "Shift with 0–9, X, V, S, A or D marks and moves on; with C, Tab or F it does more: four photos, every bar, all photos.",
                "In the grid (F6) ↑ ↓ move a row, + − change the size, Enter opens the photo.",
                "In the scenes (F7) every scene starts a new row; PgUp PgDn jump from scene to scene.",
                "Crop and straighten (R): the wheel or , and . turn the photo, Shift is finer. Draw a frame or move it with the arrows, +/− change its size, A changes the ratio, X turns it landscape/portrait. Enter saves both at once.",
                "The menu bar (F10 or the button at the bottom right) holds what acts on the photos on screen and the view, and the settings – all with the mouse. What acts on this photo is on the details panel's Edit tab (Tab).",
                "Pins (V) and the selection (S, Ctrl+A) stay in Cerno; neither goes into the file. The selection ends with the folder, pins stay.",
                "In the filter mode (Ctrl+F) 0–9, X, V and S only tick filters on or off – the photos stay as they are.",
                "On the description tab Enter puts the cursor into the keyword field.",
            ],
        ),
    ],
    welcome_intro: "View, rate and cull photos without waiting – stars go into the file, its date stays.",
    welcome_keys: [
        ("←, →", "browse"),
        ("1 – 5", "stars"),
        ("X", "reject"),
        ("Del", "delete"),
        ("F10", "menu"),
        ("H", "all keys"),
    ],
    welcome_recent: "Recently opened",
    welcome_recent_missing: "Not found – the folder or its drive is missing",
    setup_title: "First steps",
    setup_marks: "Save stars and colours in the photos",
    setup_marks_why: "Cerno needs ExifTool for this, a free tool.",
    setup_aesthetics: "Sort photos by how good they look",
    setup_aesthetics_why: |size| {
        format!("Optional. An AI on your computer rates every photo. A one-time {size} download.")
    },
    setup_ready: "Ready",
    setup_loading: |percent| format!("Downloading: {percent:.0} %"),
    setup_too_old: "The installed ExifTool is too old, 12.24 or newer is needed",
    btn_setup_aesthetics: "Download AI rating",
    btn_copy_command: "Copy command",
    command_copied: "Command copied. Paste it into a terminal and run it.",
    help_keys: [
        (
            "Browse",
            &[
                ("→, Space, PgDn", "Next photo"),
                ("←, Backspace, PgUp", "Previous photo"),
                ("Home, End", "First / last photo"),
            ],
        ),
        (
            "Rate and sort out",
            &[
                ("0 – 5", "Stars (0: none)"),
                ("6 – 9", "Red, yellow, green, blue"),
                ("X", "Reject"),
                ("V, S, Ctrl+A", "Pin / select / select all shown"),
                ("Alt+V, Ctrl+Shift+V", "Pinned of every folder / unpin all"),
                ("Shift+…", "Same, then the next photo"),
                ("Del", "Delete, or the selection – Esc undoes"),
            ],
        ),
        (
            "Views",
            &[
                ("F5 – F8", "Photo · grid · scenes · faces"),
                ("Esc", "Back to the photo"),
                ("F11, T", "Full screen / photo show"),
            ],
        ),
        (
            "Compare",
            &[
                ("C, Shift+C", "Compare two / four photos"),
                ("Alt+C", "Whole photo and 100 % side by side"),
                ("A, D", "Keep left / right"),
            ],
        ),
        (
            "Zoom and check",
            &[
                ("Z, Double-click", "Whole photo ↔ 100 %"),
                ("Ctrl+0, Ctrl+1", "Whole photo / 100 %"),
                ("+, −, Mouse wheel, Drag", "Zoom in / out, move"),
                ("O", "Check: sharp edges, clipping"),
            ],
        ),
        (
            "Panels",
            &[
                ("F10, Alt+1", "Menu bar"),
                ("F9", "Folders in the left bar"),
                ("Ctrl+F9", "Folders with the keyboard"),
                ("Tab, Alt+2", "Details panel"),
                ("F, Alt+3", "Filter bar"),
                ("F4, Alt+4", "Filmstrip"),
                ("Shift+Tab, Alt+0", "All four panels"),
                ("Ctrl+Tab", "Next tab of the details"),
            ],
        ),
        (
            "Filter",
            &[
                ("Ctrl+F", "Filters with the keyboard"),
                ("Shift+F", "Filter off for a moment / back"),
                ("M", "Similar photos (“more like this”)"),
            ],
        ),
        (
            "Edit",
            &[
                ("R", "Crop and straighten"),
                ("Enter, Esc", "Apply / cancel"),
                ("Ctrl+←, Ctrl+→", "Rotate 90°"),
                ("Ctrl+Z", "Undo"),
                ("E", "Edit in another program"),
                ("F2, Shift+F2", "Rename this / all shown"),
            ],
        ),
        (
            "Video",
            &[
                ("Space", "Play / pause, Live Photos too"),
                ("Shift+Space", "Don't play, next photo"),
                ("Alt+←, Alt+→", "5 s back / on"),
                (",, .", "One frame back / on"),
                ("↑, ↓", "Volume"),
            ],
        ),
        (
            "More",
            &[
                ("Ctrl+O", "Open a folder"),
                ("Ctrl+U", "Subfolders on / off"),
                ("Ctrl+,", "Settings"),
                ("Ctrl+L", "Language"),
                ("F1, H", "This help"),
                ("I", "About Cerno"),
                ("Esc", "One step back"),
            ],
        ),
    ],
};
