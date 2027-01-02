use super::{DateStyle, Texts};

pub static TEXTS: Texts = Texts {
    date_style: DateStyle::DayMonthYear('.'),
    compass: ["N", "S", "O", "W"],
    size_units: ["KB", "MB", "GB"],
    key_ctrl: "Strg",
    key_shift: "Umschalt",
    key_delete: "Entf",

    sort: |key| format!("Sortierung: {key}"),
    filter_stars: |n| {
        if n == 1 {
            "1 Stern".to_owned()
        } else {
            format!("{n} Sterne")
        }
    },
    filter_blurry: "Unscharfe",
    filter_blurry_tooltip: "Deutlich weich, oder die Augen unscharf, während anderes scharf ist",
    filter_duplicate: "Dubletten",
    filter_duplicate_tooltip: "Jedes Foto außer dem ersten gleichen Pfad",
    filter_incomplete: "Unvollständige",
    filter_incomplete_tooltip: "JPEGs, deren Datei vor dem Bildende aufhört – beim Kopieren oder Laden abgeschnitten; der fehlende Teil ist grau",
    filter_people: "Mit Personen",
    filter_no_people: "Ohne Personen",
    filter_people_tooltip: "Erkannt an Gesichtern: Personen von hinten oder sehr klein im Bild zählen nicht.",
    filter_deleted: "Gelöschte",
    filter_pinned: "Vorgemerkt",
    pins_open_all: "Vorgemerkte Fotos aller Ordner",
    pins_clear_all: "Alle Vormerkungen aufheben",
    pin_filter_hint: "Nur in Cerno gespeichert, nicht in der Datei",
    pin_set: "Vorgemerkt – nur in Cerno, nicht in der Datei",
    pin_cleared: "Vormerkung aufgehoben",
    cloud_only: "Nur online – wird beim Öffnen geladen",
    cloud_loading: "Wird aus der Cloud geladen …",
    pins_cleared: "Alle Vormerkungen aufgehoben",
    pin_fact: "Vorgemerkt",
    cmd_pin: "Vormerken",
    cmd_clear_pins: "Alle aufheben",
    cmd_open_pins: "Sammlung zeigen",
    cmd_show: "Fotoshow",
    show_hint: "Zeigt Fotos und Videos im Vollbild, geschnitten auf den Takt der Musik",
    show_photos: "Fotos",
    show_from: ["Auswahl", "Gezeigte", "Vorgemerkte"],
    show_from_hints: [
        "Die ausgewählten Fotos, die der Filter zeigt – alle kommen vor",
        "Alle gezeigten Fotos – reicht die Musik nicht, lässt Cerno die schwächsten weg",
        "Die vorgemerkten Fotos dieses Ordners – alle kommen vor",
    ],
    show_music: "Musik",
    show_folder_pick: "Musikordner wählen …",
    show_folder_change: "Ändern …",
    show_folder_empty: "In diesem Ordner ist keine Musik",
    show_drop: "Musikdateien lassen sich auch hierher ziehen",
    show_style: "Stil",
    show_styles: [
        "Still", "Abblende", "Klar", "Gleiten", "Schieben", "Ebenen", "Album", "Puls",
    ],
    show_style_hints: [
        "Lange Überblendungen, langsam näher an Gesichter",
        "Jedes Foto blendet ins Schwarz aus, das nächste daraus ein",
        "Klare Schnitte auf dem Takt, Hochformate zu zweit",
        "Die Fotos ziehen als Band vorbei",
        "Auf dem Takt schiebt jedes Foto das vorige weg",
        "Zwei oder drei Fotos bauen sich zusammen auf",
        "Abzüge mit weißem Rand, einer legt sich auf den anderen",
        "Schnelle Schnitte auf den Schlägen",
    ],
    show_tempo: "Tempo",
    show_tempos: ["Ruhig", "Nach Musik", "Lebhaft"],
    show_name: "Titel",
    show_name_hint: "Steht über dem ersten Foto; leer: kein Titel",
    show_sound: "Videoton",
    show_sounds: ["Aus", "Leise"],
    show_sound_hint: "Leise: die Musik wird leiser, solange ein Video spricht",
    show_no_videos: "Es sind keine Videos dabei",
    show_start: "Vorführen",
    show_listening: "Cerno hört die Musik an …",
    show_line: |length, photos, of, videos, all| {
        let photos = if photos == of {
            format!("{photos} Fotos")
        } else {
            format!("{photos} von {of} Fotos")
        };
        match (videos, all) {
            (_, 0) => format!("{length} · {photos}"),
            (1, 1) => format!("{length} · {photos} · 1 Video"),
            _ if videos == all => format!("{length} · {photos} · {videos} Videos"),
            _ => format!("{length} · {photos} · {videos} von {all} Videos"),
        }
    },
    show_choose: "Auswählen …",
    show_choose_hint: "Was in die Show kommt und was nicht",
    show_choose_title: "Bilder für die Show",
    show_choose_tabs: ["Alle", "Drin", "Draußen", "Videos"],
    show_choose_auto: "Cerno wählt passend zur Länge der Musik. Ein Klick nimmt ein Bild heraus oder herein.",
    show_choose_hand: "Von dir gewählt: Genau die hellen Bilder kommen in die Show.",
    show_auto: "Automatisch wählen",
    show_auto_hint: "Cerno wählt wieder selbst, passend zur Musik",
    show_done: "Fertig",
    show_choose_keys: "Klick oder Leertaste: rein oder raus · Umschalt + Klick: bis hierher · Enter fertig",
    show_reasons: [
        "Abgelehnt",
        "Vermutlich unscharf",
        "Unvollständige Datei",
        "Duplikat",
        "Serie: ein anderes ist besser",
        "Musik zu kurz",
        "Von Hand",
    ],
    show_suggest: |name, length, all| {
        if all {
            format!("Mit „{name}“ ({length}) passen alle guten")
        } else {
            format!("Mit „{name}“ ({length}) passen mehr")
        }
    },
    show_add: "Hinzufügen",
    show_rounds: |n| format!("Die Musik läuft {n}-mal, damit alle passen"),
    show_online: |n| format!("{n} nur online – nicht dabei"),
    show_unplayable: "Nicht lesbar",
    show_silent: "Keine Tonausgabe gefunden – die Show läuft ohne Musik",
    show_keys: "Enter führt vor · Leertaste hört hinein · ← → Stil · Esc schließt",
    show_end: "Beenden (Esc)",
    show_hear: "Mit Musik ansehen",
    show_hear_off: "Ton aus",
    show_hear_none: "Keine Musik angehakt",
    show_search: "Suchen …",
    show_export: "Exportieren …",
    show_export_hint: "Als Video speichern (E)",
    export_title: "Fotoshow als Video",
    export_name: "Name",
    export_folder: "Ordner",
    export_size: "Größe",
    export_size_hints: [
        "Klein, zum Verschicken",
        "Für Fernseher und Beamer",
        "Für 4K-Fernseher, große Datei",
    ],
    export_codec: "Format",
    export_codec_hints: [
        "Läuft überall",
        "Kleinere Datei; ältere Geräte und manche Browser spielen sie nicht ab",
    ],
    export_no_codec: "Dieses System hat dafür keinen Encoder",
    export_no_encoder: "Dieses System hat keinen Encoder für Videos",
    export_line: |length, fps, size| format!("{length} · {fps} Bilder pro Sekunde · etwa {size}"),
    export_rights: "Zum Veröffentlichen brauchst du die Rechte an der Musik. Die Stücke von Cerno sind frei.",
    export_start: "Exportieren",
    export_back: "Zurück",
    export_reveal: "Letztes Video zeigen",
    export_progress: |percent, left| match left {
        Some(left) => format!("{percent} % · noch {left}"),
        None => format!("{percent} %"),
    },
    export_goes_on: "Der Export läuft im Hintergrund weiter. Du kannst währenddessen Fotos ansehen und bewerten.",
    export_cancel: "Export abbrechen",
    export_stopping: "wird abgebrochen …",
    export_done: |name, size, dir| format!("Fotoshow gespeichert: {name} ({size}) in {dir}"),
    export_cancelled: "Export abgebrochen",
    export_failed: |err| format!("Die Fotoshow ließ sich nicht speichern: {err}"),
    export_quit_title: "Export läuft noch",
    export_quit_text: "Beim Beenden bricht Cerno den Export der Fotoshow ab. Das Video ist dann nicht gespeichert.",
    export_quit_no: "Weiter exportieren",
    busy_exporting: "Gehört zu einer Fotoshow, die gerade exportiert wird",
    pins_title: "Vorgemerkte Fotos",
    pins_hint: "Vorgemerkte Fotos aller Ordner – wenn du einen Ordner öffnest, endet die Sammlung",
    pins_folder_only: "Geht nur in einem Ordner, nicht in den vorgemerkten Fotos",
    pins_none: "Kein Foto vorgemerkt",
    confirm_clear_pins_title: "Alle Vormerkungen aufheben?",
    confirm_clear_pins_text: |n| {
        if n == 1 {
            return "Ein Foto ist vorgemerkt. Die Vormerkung geht, das Foto und seine Sterne bleiben.".to_owned();
        }
        format!(
            "{n} Fotos aller Ordner sind vorgemerkt. Die Vormerkungen gehen, die Fotos und ihre Sterne bleiben."
        )
    },
    btn_clear_pins: "Aufheben",
    filter_deleted_tooltip: "Gelöschte Fotos dieses Ordners. Sie liegen im versteckten Ordner .originals – Strg+Z legt eins zurück.",
    filter_deleted_none: "Keine gelöschten Fotos in diesem Ordner",
    filter_hide_rejected: "Abgelehnte ausblenden",
    filter_without: "ohne",
    filter_hide_rejected_tooltip: "Die abgelehnten Fotos verschwinden, alle anderen bleiben. × zeigt dagegen nur die Abgelehnten.",
    menu_name_list: "Nach Dateiliste …",
    name_list_title: "Nach Dateiliste filtern",
    name_list_intro: "Dateinamen oder Nummern einfügen, die ein Kunde ausgewählt hat – je Zeile oder mit Komma oder Semikolon getrennt. Groß-/Kleinschreibung und Endung sind egal, eine Nummer findet die letzte Ziffernfolge eines Namens.",
    name_list_hint: "IMG_0345, IMG_0351 …",
    name_list_missing: "Nicht gefunden:",
    name_list_ambiguous: "In mehreren Ordnern (alle genommen):",
    name_list_apply: "Anwenden",
    name_list_chip_tooltip: "Nur die Fotos der eingefügten Liste – Klick zeigt wieder alle",
    name_list_found: |found, total| format!("{found} von {total} gefunden"),
    name_list_chip: |found, total| format!("Liste {found}/{total}  ×"),
    menu_keywords: "Nach Stichwort …",
    keywords_title: "Nach Stichwort filtern",
    keywords_intro: "Nur die Fotos mit einem der gewählten Stichwörter – oder ohne Stichwort. Die Zahl sagt, wie viele Fotos des Ordners es haben.",
    keywords_search_hint: "Stichwort suchen …",
    keywords_none: "Ohne Stichwort",
    keywords_empty: "Die Fotos dieses Ordners haben noch keine Stichwörter.",
    keywords_unread: |n| {
        if n == 1 {
            "1 Foto ist noch nicht gelesen; seine Stichwörter fehlen hier.".to_owned()
        } else {
            format!("{n} Fotos sind noch nicht gelesen; ihre Stichwörter fehlen hier.")
        }
    },
    keywords_chip: |label| format!("Stichwort: {label}  ×"),
    keywords_chip_tooltip: |names| format!("Nur Fotos mit: {names} – Klick zeigt wieder alle"),
    align_camera_hint: "Verschiebt die Aufnahmezeit aller Fotos der rechten Kamera in diesem Ordner, sodass das rechte Foto zur selben Zeit entstand wie das linke. Nur im Index – die Dateien behalten ihre Zeit.",
    align_needs_compare: "Erst zwei Fotos verschiedener Kameras vergleichen (C)",
    align_no_time: "Einem der beiden Fotos fehlt die Kamera oder die Aufnahmezeit",
    align_same_camera: "Beide Fotos stammen von derselben Kamera",
    menu_camera_time: "Kamerazeit angleichen …",
    camera_time_title: "Kamerazeit angleichen",
    cmd_rename: "Umbenennen …",
    cmd_rename_all: "Umbenennen …",
    rename_title: "Umbenennen",
    rename_all_title: |n| {
        if n == 1 {
            "1 Foto umbenennen".to_owned()
        } else {
            format!("{n} Fotos umbenennen")
        }
    },
    rename_patterns: [
        "Standard",
        "Dropbox / OneDrive",
        "Android / Samsung",
        "Datum, Text, Zähler",
    ],
    rename_name: "Neuer Name",
    rename_text: "Text",
    rename_no_time: "Keine Aufnahmezeit – Namen selbst eingeben",
    rename_keeps: "bleibt (keine Aufnahmezeit)",
    rename_unchanged: "heißt schon so",
    rename_apply: "Umbenennen",
    rename_keys: "↑ ↓ oder F1 – F4 wählen · Enter benennt um · Esc bricht ab",
    rename_empty: "Der Name ist leer",
    rename_bad_char: |c| format!("„{c}“ geht nicht in einem Dateinamen"),
    rename_reserved: "Diesen Namen reserviert Windows",
    rename_ending: "Punkt oder Leerzeichen am Ende geht nicht",
    rename_too_long: "Der Name ist zu lang",
    rename_taken: "Eine andere Datei heißt schon so",
    rename_nothing: "Kein Foto bekommt einen neuen Namen",
    rename_count: |n, total| format!("{n} von {total} Fotos bekommen einen neuen Namen"),
    rename_done: |done, skipped, name, err| {
        let mut text = format!("{done} umbenannt, {skipped} übersprungen");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    camera_time_intro: "Ging die Uhr einer Kamera falsch, verschiebt ein Versatz die Aufnahmezeit all ihrer Fotos in diesem Ordner – für die Sortierung nach Aufnahmezeit, die Serien und die Anzeige. Nur im Index, die Dateien behalten ihre Zeit.",
    camera_time_reset: "Zurücksetzen",
    camera_time_invalid: "Versatz als +h:mm:ss oder −h:mm:ss, z. B. +1:30:00",
    camera_time_apply: "Übernehmen",
    camera_time_none: "Noch keine Fotos mit Kamera und Aufnahmezeit in diesem Ordner.",
    camera_time_applied: "Kamerazeit übernommen",
    camera_aligned: |camera, offset| format!("{camera}: Aufnahmezeit um {offset} verschoben"),
    camera_time_photos: |n| {
        if n == 1 {
            "1 Foto".into()
        } else {
            format!("{n} Fotos")
        }
    },
    camera_time_tooltip: |taken, offset| format!("Kamerazeit {taken} – angeglichen um {offset}"),
    cmd_pairs: "RAW+JPG als ein Foto",
    pairs_hint: "Ein RAW und ein JPG gleichen Namens erscheinen als ein Foto – gezeigt wird das JPG. Sterne, Farbe und Beschreibung gehen in beide Dateien, Kopieren, Verschieben und Löschen nehmen beide mit; Bearbeitungen ändern nur das JPG.",
    cmd_update_check: "Täglich nach Updates suchen",
    update_check_hint: "Einmal am Tag eine Anfrage an GitHub – nichts über dich oder deine Fotos. Geladen oder installiert wird dabei nichts; Modelle und ExifTool lädt Cerno nur, wenn du es willst.",
    update_available: |v| format!("Cerno {v} ist verfügbar – Einstellungen (Strg+,)"),
    cmd_update_download: |v| format!("Cerno {v} herunterladen …"),
    update_ask_title: "Nach Updates suchen?",
    update_ask_text: "Soll Cerno einmal am Tag nachsehen, ob es eine neue Version gibt? Über dich und deine Fotos wird nichts gesendet. Du kannst das später in den Einstellungen ändern.",
    btn_update_yes: "Ja",
    btn_update_no: "Nein",
    pairs_on: "RAW+JPG erscheinen als ein Foto",
    pairs_off: "RAW und JPG erscheinen getrennt",
    pair_badge: "RAW+JPG",
    cmd_live_pairs: "Live Photos als ein Foto",
    live_pairs_hint: "Bild und kurzes MOV gleichen Namens vom iPhone sind ein Foto: Markierungen ins Bild, Kopieren, Verschieben und Löschen nehmen beide, Leertaste spielt die Bewegung",
    live_on: "Live Photos als ein Foto",
    live_off: "Bild und Clip eines Live Photos getrennt",
    cmd_resume: "Beim letzten Foto weitermachen",
    resume_setting_hint: "Ein Ordner öffnet sich wieder beim Foto, das zuletzt zu sehen war; nichts wird in die Fotos geschrieben",
    resume_on: "Ordner öffnen sich beim letzten Foto",
    resume_off: "Ordner öffnen sich beim ersten Foto",
    resume_notice: |name, at, total| {
        format!("Weiter bei {name} ({at} von {total}) – Pos1 zum Anfang")
    },
    live_badge: "LIVE",
    live_note: "Live Photo – Leertaste spielt die Bewegung",
    pair_edit_jpeg_only: "Ändert nur das JPG – das RAW bleibt unberührt.",
    pair_raw_marks: |marks| format!("RAW: {marks}"),
    filter_clear: "Alle anzeigen",
    media_all: "Fotos und Videos",
    media_photos: "Nur Fotos",
    media_videos: "Nur Videos",
    media_no_videos: "Dieser Ordner enthält keine Videos",
    camera_all: "Alle Kameras",
    camera_tooltip: "Nur die Fotos einer Kamera – zwei Gehäuse desselben Modells getrennt, wenn die Fotos ihre Seriennummer nennen. Videos haben meist keine Kameradaten und fallen dann heraus. Gilt nur für diesen Ordner.",
    camera_one: "Alle Fotos dieses Ordners stammen von einer Kamera",
    camera_none: "Noch keine Kameradaten bekannt – die Analyse liest sie aus den Fotos",
    top_photos: |n| format!("Top {n} Fotos"),
    top_purposes: ["Highlights", "Vorschau", "Diashow", "Fotobuch", "Galerie"],
    top_tooltip: "Fotos, Videos oder beides – oder nur die besten Fotos, nach deinen Sternen (sonst die Vorhersage), Ästhetik und Schärfe, aus jeder Serie zuerst das beste. Abgelehnte und unscharfe Fotos und Dubletten zählen nicht. Die Auswahl bleibt, bis sich ein Filter ändert oder du „Reihenfolge aktualisieren“ wählst. An den Fotos wird nichts geändert.",
    bulk_delete_top: "Nicht bei „Top“ – das wären die besten Fotos",
    top_only_deleted: "Nicht, solange nur „Gelöschte“ angehakt ist – gelöschte Fotos zählen nie zu den besten",
    deleted_with_top: "Nicht bei „Top“ – gelöschte Fotos zählen nie zu den besten",
    filter_similar: "≈ Ähnliche",
    filter_mode_hint: "←/→ wählen · Leertaste: an/aus oder öffnen · 0–9, X, V, S anhaken · Rücktaste: alle zeigen · Esc: fertig",
    folder_mode_hint: "↑/↓ wählen · →/← auf-/zuklappen · Enter: öffnen · Alt+↑: übergeordneter Ordner · Esc: fertig",
    filter_mode_name: "Filter per Tastatur",
    filter_similar_to: |name| format!("≈ wie {name}"),
    menu_similar_to: |name| format!("Ähnlich zu {name}"),
    similar_tooltip: |percent| {
        format!("Nur Fotos, die dem aktuellen ähneln (ab {percent:.0} %) – Taste M")
    },
    similar_fact: |percent| format!("Ähnlich {percent:.0} %"),
    similar_needs_model: "Ähnliche Fotos brauchen das Ästhetik-Modell (CLIP)",
    similar_not_analysed: "Dieses Foto ist noch nicht analysiert",
    similar_none: |percent| format!("Keine ähnlichen Fotos (ab {percent:.0} %)"),
    refresh_order: "Reihenfolge aktualisieren",
    refresh_order_tooltip: "Seit dem Sortieren und Filtern sind neue Bewertungen dazugekommen",
    analyzing_progress: |done, total| format!("Analyse {done} / {total}"),
    enable_aesthetics: "Ästhetik aktivieren…",
    enable_aesthetics_tooltip: |size| {
        format!("Lädt einmalig die Bildmodelle für die Ästhetik herunter ({size})")
    },
    add_v25: "V2.5 laden…",
    add_v25_tooltip: |size| {
        format!(
            "Lädt einmalig das zweite Ästhetik-Modell herunter (SigLIP + V2.5, {size}) – die Ästhetik ist dann der Mittelwert beider Modelle"
        )
    },
    downloading_model: |percent| format!("Modell wird geladen: {percent:.0} %"),
    aesthetics_loading: "Ästhetik: Modell wird geladen…",
    aesthetics_failed: "Ästhetik: Fehler",

    sort_name: "Name",
    sort_rating: "Sterne",
    sort_aesthetics: "Ästhetik",
    sort_personal: "Vorhersage",
    sort_sharpness: "Schärfe",
    sort_taken: "Aufnahmezeit",
    filter_unrated: "Ohne Sterne",

    filter_rejected: "Abgelehnte",
    selection_delete: "Löschen",
    bulk_copy: "Kopieren nach …",
    bulk_move: "Verschieben nach …",
    bulk_delete: "Löschen",
    bulk_delete_hint: "Alle Fotos, die der Filter gerade zeigt. Sie kommen nach 5 Sekunden in den versteckten Ordner .originals neben den Fotos – nichts wird endgültig gelöscht, Esc holt sie zurück.",
    filter_selected: "Ausgewählt",
    selection_hint: "Strg+Klick wählt ein Foto aus oder ab, Umschalt+Klick einen Bereich, ein mit der Maus aufgezogener Rahmen im Raster oder in den Szenen alle Fotos darin, S das aktuelle Foto, Strg+A alle gezeigten. Solange Fotos ausgewählt sind, nehmen Kopieren, Verschieben, Löschen (auch Entf) und Umbenennen aller gezeigten nur sie; F2 benennt weiter das Foto auf dem Schirm um. Die Auswahl gilt, bis ein anderer Ordner geöffnet wird; sie wird nirgends gespeichert.",
    selection_none: "Keine Fotos ausgewählt",
    selection_all_hidden: "Der Filter blendet alle ausgewählten Fotos aus",
    drop_card_open: "Erst schließen, was offen ist (Esc) – dann den Ordner noch einmal aufs Fenster ziehen",
    selection_cleared: "Auswahl aufgehoben",
    selection_deleted: "Ein gelöschtes Foto lässt sich nicht auswählen",
    selection_clear_tooltip: "Klick oder Esc hebt die Auswahl auf",
    sel_bulk_hint: "Die ausgewählten Fotos, die der Filter zeigt. Ausgewählte, die er ausblendet, bleiben unberührt. Ohne Auswahl nimmt die Zeile alle gezeigten Fotos.",
    cmd_select_all: "Alle gezeigten auswählen",
    cmd_clear_selection: "Auswahl aufheben",
    cmd_pin_selection: "Vormerken",
    selected_count: |n, hidden| {
        if hidden == 0 {
            format!("{n} ausgewählt")
        } else {
            format!("{n} ausgewählt · {hidden} ausgeblendet")
        }
    },
    selection_pinned: |n| {
        if n == 1 {
            "1 Foto vorgemerkt".to_owned()
        } else {
            format!("{n} Fotos vorgemerkt")
        }
    },
    delete_rejected_hint: "Alle abgelehnten Fotos des Ordners, auch die, die der Filter gerade ausblendet. Sie kommen nach 5 Sekunden in den versteckten Ordner .originals – nichts wird endgültig gelöscht.",
    bulk_restore: "Gelöschte zurücklegen",
    bulk_restore_hint: "Alle gelöschten Fotos, die der Filter gerade zeigt, kommen zurück in ihren Ordner. Ist ein Name dort vergeben, bekommt das Foto eine Nummer – nichts wird überschrieben.",
    photos_shown: |shown, total| format!("{shown} von {total} Fotos"),
    photos_count: |n| format!("{n} {}", if n == 1 { "Foto" } else { "Fotos" }),
    photos_badge_tooltip: "So viele Fotos zeigt der Filter gerade – auf genau diese wirkt „Gezeigte Fotos“ in der Menüleiste.",
    filtered_position: |pos, shown, total| format!("{pos} / {shown} von {total}"),
    filtered_hint: |key| {
        format!(
            "Ein Filter blendet Fotos aus. Ein Klick oder F zeigt die Filterleiste, {key} schaltet ihn kurz aus."
        )
    },
    filter_aside_set: |key| format!("Filter kurz aus – alle Fotos. {key} schaltet ihn wieder an."),
    filter_aside_mark: |key| format!("Filter kurz aus – {key}"),
    filter_aside_hint: |key| {
        format!(
            "Der Filter ist kurz aus: alle Fotos sind zu sehen. Ein Klick oder {key} schaltet ihn wieder an."
        )
    },
    filter_aside_none: |key| format!("Kein Filter aktiv – {key} hat nichts auszuschalten."),
    filter_aside_opened: |name, key| {
        format!("Filter kurz aus, damit {name} zu sehen ist – {key} schaltet ihn wieder an.")
    },
    unsaved_fact: |n| {
        if n == 1 {
            "1 Markierung nicht gespeichert".to_owned()
        } else {
            format!("{n} Markierungen nicht gespeichert")
        }
    },
    unsaved_tooltip: "Cerno konnte sie nicht in die Dateien schreiben und versucht es erneut. Ein Klick zeigt, welche und warum.",
    unsaved_text: "Cerno konnte die Markierungen dieser Fotos nicht in ihre Dateien schreiben. Es versucht es von selbst erneut – oder jetzt, etwa nachdem das Programm geschlossen ist, das eine Datei offen hält.",
    unsaved_exit_text: "Beim Beenden gehen sie verloren: Die Dateien behalten, was sie vorher hatten.",
    unsaved_more: |n| format!("… und {n} weitere"),
    unsaved_retrying: "Erneuter Versuch…",
    unsaved_all_saved: "Alle Markierungen gespeichert.",
    label_red: "Rot",
    label_yellow: "Gelb",
    label_green: "Grün",
    label_blue: "Blau",
    label_purple: "Lila",
    meter_aesthetics_tooltip: "Ästhetik: Mittel aus LAION und V2.5 auf einer festen Skala. Ein Foto hat in jedem Ordner denselben Wert, wie bei der Schärfe.\nEinzelwerte: Detailfenster (Tab)",
    meter_sharpness: "Schärfe",
    eyes_soft: "Augen unscharf",
    eyes_soft_tooltip: "Augen unscharf: Das größte Gesicht ist weich – der Fokus liegt woanders, oder es hat sich bewegt.",
    probably_blurry: "wohl unscharf",
    incomplete_fact: "Datei unvollständig",
    incomplete_tooltip: "Die Datei endet vor dem Bildende – der fehlende Teil ist grau. Das Original prüfen, etwa auf der Speicherkarte.",
    analyzing: "Wird analysiert…",
    saving: "Speichert…",
    auto_advance_on: "Automatisch weiter",
    series_position: |index, len| format!("Serie {index} / {len}"),
    duplicate_of: |name| format!("Dublette von {name}"),
    rejected: "Abgelehnt",
    filmstrip_video: "Video",
    star_tooltip: |n| format!("{n} ★ – Taste {n}"),
    personal_hint: |stars| {
        format!(
            "Vorhersage: {stars:.1} ★ – so viele Sterne würdest du laut Cerno geben. Noch nicht deine Bewertung"
        )
    },
    zoom: |percent| format!("Zoom {percent:.0} %"),
    zoom_preview: |percent| format!("Zoom {percent:.0} % der Vorschau"),
    small_preview_tooltip: |px| {
        format!("Vorschau nur {px} px – für die Schärfe zu klein; RAW+JPG fotografieren")
    },
    digital_zoom: |ratio| format!("{ratio:.1}× Digitalzoom"),
    button_toolbar: "Filterleiste",
    button_details: "Detailansicht",
    button_filmstrip: "Filmstreifen",
    button_help: "Hilfe",
    view_photo: "Foto",
    view_grid: "Raster",
    view_scenes: "Szenen",
    view_faces: "Gesichter",
    faces_video: "Videos werden nicht nach Gesichtern durchsucht",
    filmstrip_in_grid: "Im Raster nicht nötig – F5 zurück zum Foto",
    grid_no_date: "ohne Datum",
    filmstrip_in_scenes: "In den Szenen nicht nötig – F5 zurück zum Foto",
    sort_in_scenes: "Die Szenenansicht ordnet immer nach Aufnahmezeit – außerhalb gilt wieder diese Sortierung",
    scene_untimed: "Ohne Aufnahmezeit",
    scene_singles: "Einzelne Fotos",
    faces_button: |n| {
        if n == 1 {
            "1 Gesicht groß zeigen (F8)".to_owned()
        } else {
            format!("{n} Gesichter groß zeigen (F8)")
        }
    },
    button_side_bar: "Menüleiste",
    bar_rotate: "Drehen",
    bar_colour: "Farbe",
    bar_stars: "Sterne",
    bar_align_camera: "Kameras angleichen",
    bar_overlay_sharpness: "Schärfe",
    bar_overlay_exposure: "Belichtung",
    bar_none_rejected: "Im Ordner ist kein Foto abgelehnt.",
    bar_none_deleted: "Keine gelöschten Fotos angezeigt: Das Papierkorb-Kästchen der Filterleiste zeigt sie.",
    button_language: |name| format!("Sprache: {name}"),

    cmd_fullscreen: "Vollbild",
    cmd_compare: "Vergleichen",
    cmd_quad: "Viereransicht",
    cmd_zoom: "100 %-Ansicht",
    cmd_split: "Geteilt: ganz und 100 %",
    menu_overlay: "Prüfen",
    overlay_off: "Aus",
    overlay_sharpness: "Scharfe Kanten",
    overlay_exposure: "Über- und Unterbelichtung",
    overlay_fact_sharpness: "Prüfen: Schärfe",
    overlay_fact_exposure: "Prüfen: Belichtung",
    overlay_hint_sharpness: "Schärfe: Lila markiert die schärfsten Kanten des Fotos",
    overlay_hint_exposure: "Belichtung: Rot = ausgebrannte Lichter, Blau = verlorene Tiefen",
    overlay_hint_off: "Prüfen aus",
    overlay_show_on_photo: "Auf dem Foto zeigen (O)",
    cmd_reject: "Ablehnen",
    cmd_delete_rejected: "Abgelehnte löschen",
    cmd_auto_advance: "Nach dem Markieren weiter",
    cmd_pad_advance: "Gamepad: nach dem Markieren weiter",
    pad_advance_hint: "Sterne und Ablehnen auf dem Gamepad gehen zum nächsten Foto, wie Umschalt mit der Taste",
    pad_none: "Kein Gamepad verbunden",
    pad_found: "Gamepad erkannt: Trigger und linker Stick blättern, das Steuerkreuz gibt 2 bis 5 Sterne, X lehnt ab, Start zeigt mehr",
    cmd_subfolders: "Unterordner einlesen",
    subfolders_on: "Unterordner werden mit eingelesen",
    subfolders_off: "Nur dieser Ordner, ohne Unterordner",
    menu_view: "Ansicht",
    menu_external: "Extern bearbeiten",
    external_other: "Anderes Programm …",
    external_chooser: "Systemauswahl „Öffnen mit“ …",
    external_default: "Mit dem Standardprogramm öffnen",
    reveal_explorer: "Im Explorer zeigen",
    reveal_file_manager: "Im Dateimanager zeigen",
    external_pick_title: "Programm zum Bearbeiten wählen",
    external_opened: |name| {
        format!(
            "In {name} geöffnet – nach dem Speichern zeigt Cerno die neue Fassung, das Original bleibt in .originals"
        )
    },
    external_reloaded: |name| format!("{name} wurde extern gespeichert – neu geladen"),
    external_failed: |err| format!("Nicht geöffnet: {err}"),
    menu_language: "Sprache",
    menu_models: "KI-Modelle",
    settings_general: "Allgemein",
    settings_photos: "Fotos",
    settings_marking: "Bewerten",
    settings_data: "Daten",
    auto_advance_hint: "Nach Sternen, Farbe oder Ablehnen kommt gleich das nächste Foto, auch ohne Umschalt",
    exiftool_explain: "ExifTool schreibt Sterne, Farben, Kommentar und Stichwörter in die Fotos.",
    data_folder: "Datenordner",
    models_folder: "Modellordner",
    menu_visible: "Gezeigte Fotos",
    menu_selection: "Auswahl",
    menu_folder: "Ganzer Ordner",
    menu_pins: "Vorgemerkt · alle Ordner",
    menu_filter: "Filtern",
    menu_hidden: |n| format!("{n} ausgeblendet"),
    menu_settings: "Einstellungen",
    label_none: "Ohne Farbe",
    loading: "Wird geladen…",
    cannot_show: "Dieses Bild kann nicht angezeigt werden",
    no_match: "Kein Foto passt zum Filter",
    deleted_only: |n| {
        if n == 1 {
            "Keine Fotos hier – 1 gelöschtes Foto lässt sich zurücklegen.".to_owned()
        } else {
            format!("Keine Fotos hier – {n} gelöschte Fotos lassen sich zurücklegen.")
        }
    },
    deleted_show: |n| format!("Gelöschte Fotos zeigen ({n})"),
    aside_none: "Keine gelöschten Fotos in .originals – zu sehen sind die Fotos des Ordners.",
    aside_opened: |n| {
        if n == 1 {
            "1 gelöschtes Foto dieses Ordners. Strg+Z legt es zurück; ohne das Häkchen bei „Gelöschte“ zeigt der Filter wieder alle Fotos.".to_owned()
        } else {
            format!(
                "{n} gelöschte Fotos dieses Ordners. Strg+Z legt das gezeigte zurück; ohne das Häkchen bei „Gelöschte“ zeigt der Filter wieder alle Fotos."
            )
        }
    },
    aside_kept: |name| {
        format!(
            "Das aufgehobene Original von {name} – zu sehen ist das bearbeitete Foto, Strg+Z macht es wieder zum Original."
        )
    },
    drop_to_open: "Loslassen zum Öffnen",
    compare_left: "Links",
    compare_right: "Rechts",
    compare_left_badge: "L",
    keeps_this: |key| format!("{key} behält dieses"),
    compare_needs_two: "Zum Vergleichen braucht es mindestens zwei Fotos",
    compare_last: "Keine weiteren Fotos – der Vergleich endet",
    deleting: |n| {
        if n == 1 {
            "1 Foto wird in den versteckten Ordner .originals verschoben   ·   Esc macht es rückgängig".to_owned()
        } else {
            format!(
                "{n} Fotos werden in den versteckten Ordner .originals verschoben   ·   Esc macht es rückgängig"
            )
        }
    },
    delete_failed: |n, name, err| {
        format!("{n} Foto(s) konnten nicht gelöscht werden – {name}: {err}")
    },
    blurry_tooltip: |missed, percent| {
        if missed {
            format!("Augen unscharf: der Fokus liegt woanders (Schärfe {percent:.0} %)")
        } else {
            format!("Wohl unscharf: Schärfe nur {percent:.0} %")
        }
    },

    db_unavailable: |err| format!("Bewertungen werden in dieser Sitzung nicht gespeichert: {err}"),
    writer_stopped: "Markierungen werden nicht mehr in die Dateien geschrieben – ein interner Fehler (crash.log im Datenordner). Bitte Cerno neu starten.",
    internal_error: "Interner Fehler – der Befehl wurde abgebrochen, Cerno läuft weiter (Details in crash.log im Datenordner).",
    cannot_open: |path, err| format!("{path} lässt sich nicht öffnen: {err}"),
    no_photos_in: |dir| format!("Keine unterstützten Fotos oder Videos in {dir}"),
    rating_not_saved: |name| {
        format!("Markierung nicht gespeichert: {name} – Cerno versucht es erneut")
    },
    open_folder: "Ordner öffnen",
    transfer_copy_cmd: "Kopiere alles, was der aktuelle Filter zeigt, nach …",
    transfer_move_cmd: "Verschiebe alles, was der aktuelle Filter zeigt, nach …",
    transfer_same_folder: "Das ist schon der geöffnete Ordner",
    transfer_busy: "Kopieren oder Verschieben läuft schon",
    transfer_done: |moved, done, skipped, name, err| {
        let verb = if moved { "verschoben" } else { "kopiert" };
        let mut text = format!("{done} {verb}, {skipped} übersprungen");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    transfer_progress: |moved, at, total, sizes, file| {
        let verb = if moved { "Verschiebe" } else { "Kopiere" };
        let mut text = format!("{verb} {at} / {total} Fotos – {sizes}");
        if !file.is_empty() {
            text.push_str(&format!(" – {file}"));
        }
        text
    },
    rename_progress: |at, total| format!("Benenne {at} / {total} Fotos um …"),
    download_title: "Ästhetik-Bewertung aktivieren",
    download_text: |clip, v25, size| {
        let mut text = String::from("Für die Ästhetik-Bewertung fehlt:\n");
        if clip {
            text.push_str("\n• CLIP ViT-L/14 – von Hugging Face (Xenova/clip-vit-large-patch14)");
        }
        if v25 {
            text.push_str("\n• SigLIP + Aesthetic Predictor V2.5 – aus Cernos GitHub-Release models-1 (der V2.5-Teil steht unter AGPL-3.0)");
        }
        text.push_str(&format!(
            "\n\nJetzt herunterladen ({size})? Die Dateien kommen in Cernos Datenordner und werden nur einmal geladen; ein unterbrochener Download macht beim nächsten Mal weiter."
        ));
        text
    },
    btn_download: "Herunterladen",
    btn_cancel: "Abbrechen",
    btn_close: "Schließen (Esc)",
    btn_retry: "Erneut versuchen",
    btn_quit_anyway: "Trotzdem beenden",
    aesthetics_offer: |size| {
        format!(
            "Die Ästhetik-Bewertung braucht Bildmodelle ({size}): Einstellungen (Strg+,) › KI-Modelle."
        )
    },
    exiftool_offer: |size| {
        format!(
            "Sterne und Farben speichert Cerno mit ExifTool ({size}): Einstellungen (Strg+,) › Daten."
        )
    },
    exiftool_title: "ExifTool laden",
    exiftool_text: |size| {
        format!(
            "Sterne, Farbmarken, Kommentare und Bearbeitungen schreibt Cerno mit ExifTool in die Fotos – dem freien Werkzeug von Phil Harvey.\n\nJetzt von der offiziellen Quelle (SourceForge) laden ({size})? Es kommt in Cernos Datenordner; ein unterbrochener Download macht beim nächsten Mal weiter."
        )
    },

    section_aesthetics: "Ästhetik",
    section_sharpness: "Schärfe",
    section_exposure: "Belichtung",
    section_attributes: "CLIP-Merkmale",
    row_aesthetics: "Ästhetik (Mittel)",
    section_histogram: "Histogramm",
    section_file: "Datei",
    row_size: "Größe",
    row_load_time: "Ladezeit",
    row_file_size: "Dateigröße",
    row_jpeg_quality: "JPEG-Qualität",
    explain_jpeg_quality: "Geschätzt aus den Quantisierungstabellen der Datei – die Qualität selbst steht nicht darin. 4:2:0 heißt: Farbe in halber Auflösung (üblich bei Kameras), 4:4:4: Farbe in voller.",
    row_complete: "Vollständig",
    incomplete_value: "nein – das Ende fehlt",
    explain_raw_preview: "Bei RAW-Dateien zeigt Cerno das JPEG, das die Kamera eingebettet hat – keine RAW-Entwicklung. Farbe und Belichtung sind die der Kamera, 100 % ist die Größe dieser Vorschau, nicht die des Sensors. Histogramm und Belichtung messen die Vorschau.",
    row_sharpness_check: "Schärfeprüfung",
    small_preview_value: "Vorschau zu klein",
    row_container: "Container",
    row_duration: "Dauer",
    row_video: "Video",
    row_frame_rate: "Bildrate",
    row_video_bitrate: "Video-Bitrate",
    row_audio: "Ton",
    row_audio_bitrate: "Ton-Bitrate",
    row_bitrate: "Gesamt-Bitrate",
    no_audio: "keine Tonspur",
    variable_frame_rate: "variabel",
    channels: |n| match n {
        1 => "Mono".to_owned(),
        2 => "Stereo".to_owned(),
        6 => "5.1".to_owned(),
        8 => "7.1".to_owned(),
        n => format!("{n} Kanäle"),
    },
    row_location: "Ort",
    row_camera: "Kamera",
    camera_only_this: "Nur Fotos dieser Kamera zeigen",
    camera_show_all: "Wieder alle Kameras zeigen",
    tab_values: "Werte",
    tab_edit: "Bearbeiten",
    grid_size_small: "Kleine Vorschaubilder",
    grid_size_medium: "Mittlere Vorschaubilder",
    grid_size_large: "Große Vorschaubilder",
    grid_size_wheel: "Strg+Mausrad ändert die Größe ebenfalls",
    grid_size_none: "In diesem Ordner gibt es keine Fotos",
    tab_description: "Beschreibung",
    tab_menu: "Menü",
    tab_folders: "Ordner",
    folders_all: "Alle Ordner",
    folders_unreadable: "Kann nicht gelesen werden",
    folders_up: "Eine Ebene höher",
    folders_more: |n| format!("+{n} weitere"),
    section_comment: "Kommentar",
    section_keywords: "Stichwörter",
    comment_hint: "Kommentar schreiben …",
    keyword_hint: "Stichwort hinzufügen …",
    keyword_remove: "Entfernen",
    keyword_too_long: "Ältere Programme sehen nur die ersten 64 Zeichen (Umlaute zählen doppelt). Gespeichert wird es ganz.",
    comment_too_long: "Ältere Programme sehen nur die ersten 2000 Zeichen (Umlaute zählen doppelt). Gespeichert wird er ganz.",
    description_note: "Enter fügt ein Stichwort hinzu, ↑/↓ wählen einen Vorschlag, Esc verlässt das Feld. Kommentar und Stichwörter stehen in der Datei (IPTC und XMP), wie Windows, Lightroom und digiKam sie lesen.",
    description_waiting: "Wird gelesen …",
    row_laion: "LAION (CLIP)",
    row_v25: "V2.5 (SigLIP)",
    row_personal: "Vorhersage",
    row_frame: "Ganzes Bild",
    row_eyes: "Augen",
    row_highlights: "Ausgebrannte Lichter",
    row_shadows: "Verlorene Tiefen",
    attributes: [
        "Gesamtqualität",
        "Scharf",
        "Gutes Licht",
        "Guter Bildaufbau",
        "Rauscharm",
        "Farbenfroh",
    ],
    explain_laion: "Wie schön eine KI das Foto findet – sie hat dafür viele Bewertungen von Menschen gelernt. Sie mag vor allem Menschen, Porträts und Essen.",
    explain_v25: "Eine neuere KI für dieselbe Frage, besser bei Alltagsfotos. Sie mag vor allem Landschaft, Wasser und Luftaufnahmen.",
    explain_personal: "So viele Sterne würdest du laut Cerno vergeben. Sie lernt aus deinen Sternen und den Fotos, die du ablehnst.",
    explain_aesthetics: "Der Wert unter dem Foto: das Mittel aus den beiden KIs darunter, von 0 % (wenig ansprechend) bis 100 % (sehr ansprechend). Die meisten Fotos liegen bei 40–60 %, ab 80 % ist sehr gut. Die Skala ist fest – ein Foto hat in jedem Ordner denselben Wert.",
    explain_frame: "Wie scharf die schärfsten Stellen sind, auf einer festen Skala: Ein Foto hat in jedem Ordner denselben Wert. Unter 50 % gilt es als wohl unscharf.",
    explain_eyes: "Schärfe an den Augen des größten Gesichts, gleich wie groß es im Bild ist. Sind sie weich, lag der Fokus woanders oder das Gesicht hat sich bewegt: Cerno zeigt dann ein Zeichen neben der Schärfe.",
    explain_highlights: "Stellen, die rein weiß sind und keine Zeichnung mehr haben. Ab 1 % lohnt ein Blick.",
    explain_shadows: "Stellen, die rein schwarz sind und keine Zeichnung mehr haben. Oft gewollt; ab 5 % wird es markiert.",
    explain_attributes: "Die KI vergleicht das Foto mit zwei gegensätzlichen Beschreibungen. 50 % heißt unentschieden, nahe 100 % klar die erste.",
    explain_attribute: [
        "gutes Foto – schlechtes Foto",
        "scharf – verschwommen",
        "gutes Licht – schlechtes Licht",
        "guter – schlechter Bildaufbau",
        "sauber – verrauscht",
        "farbenfroh – blass",
    ],
    explain_models: "Wo die KIs laufen: DirectML = Grafikkarte, CPU = Prozessor. ± zeigt, wie weit die Vorhersage typischerweise danebenliegt.",
    models_intro: "Eine KI bewertet jedes Foto nach Schönheit. Danach kannst du nach diesem Wert sortieren und filtern. Aus deinen Sternen lernt Cerno außerdem, was dir gefällt. Alles läuft auf deinem Rechner, kein Foto verlässt ihn.",
    models_details: "Details",
    note_no_embedding: "noch keine CLIP-Daten",
    note_learning: |n, of| format!("lernt – {n} von {of} Fotos"),
    note_analysing: "wird analysiert…",
    note_no_face: "kein Gesicht",
    note_faces_too_small: |n| {
        if n == 1 {
            "1 Gesicht, zu klein".to_owned()
        } else {
            format!("{n} Gesichter, zu klein")
        }
    },
    note_needs_clip: "braucht das CLIP-Modell",
    model_missing: "nicht installiert",
    model_downloading: |percent| format!("lädt {percent:.0} %"),
    model_ready: "bereit",
    model_loading: "lädt…",
    model_removing: "wird entfernt…",
    model_failed: "Fehler",
    model_faces: "Gesichter",
    model_personal: "Vorhersage",
    taste_trained: |n, error| format!("{n} Fotos, ±{error:.1} ★"),
    taste_photos: |n| format!("{n} Fotos"),
    taste_untrained: "noch nicht trainiert",
    exiftool_found: |version, downloaded| {
        let from = if downloaded {
            "von Cerno geladen"
        } else {
            "installiert"
        };
        if version.is_empty() {
            from.to_owned()
        } else {
            format!("{version} · {from}")
        }
    },
    exiftool_absent: "fehlt",
    exiftool_bundled: |version| {
        if version.is_empty() {
            "mitgeliefert".to_owned()
        } else {
            format!("{version} · mitgeliefert")
        }
    },
    exiftool_install_with: "Installieren mit diesem Befehl im Terminal:",
    exiftool_old_state: |version| format!("{version} – zu alt (12.24 oder neuer nötig)"),
    exiftool_downloading: |percent| format!("wird geladen … {percent:.0} %"),
    btn_exiftool: |size| format!("ExifTool laden ({size})"),
    exiftool_outdated: |version, newer| format!("{version} · von Cerno geladen – {newer} ist da"),
    btn_exiftool_update: |newer, size| format!("ExifTool {newer} laden ({size})"),
    exiftool_update_hint: |version, newer| {
        format!("ExifTool {newer} ist da (Cerno nutzt {version}): Einstellungen (Strg+,) › Daten.")
    },
    taste_sources: |stars, rejected| {
        format!(
            "Gelernt aus {stars} Fotos mit Sternen und {rejected} abgelehnten – Abgelehnte zählen als 0 ★, Gelöschte gar nicht."
        )
    },
    btn_reset_taste: "Vorhersage zurücksetzen",
    btn_delete_models: "Modelle löschen",
    index_label: "Index",
    btn_check_index: "Prüfen und verkleinern",
    check_index_tooltip: "Prüft den Index auf Fehler, legt eine Sicherung an (cerno-backup.db) und gibt ungenutzten Platz frei. Die Fotos selbst berührt das nicht.",
    index_in_memory: "Der Index konnte nicht geöffnet werden – Cerno läuft ohne ihn.",
    index_checking: "Wird geprüft …",
    index_repairing: "Wird repariert …",
    confirm_repair_index_title: "Index beschädigt",
    btn_repair_index: "Reparieren",
    index_repaired: "Index repariert. Die beschädigte Datei liegt daneben im Datenordner.",
    index_compacted: |before, after| {
        format!("Index in Ordnung · {before} → {after} · Sicherung: cerno-backup.db")
    },
    confirm_repair_index_text: |n| {
        format!(
            "Die Prüfung hat {n} Fehler im Index gefunden; verkleinert wurde nichts. Reparieren sichert den Index zuerst als cerno-backup.db und baut ihn dann aus allem Lesbaren neu auf. Die beschädigte Datei bleibt daneben erhalten. Was nicht mehr lesbar war, nennt Cerno danach."
        )
    },
    index_repaired_lost: |tables| {
        format!(
            "Index repariert, aber nicht alles war lesbar: {tables}. Die beschädigte Datei liegt daneben im Datenordner."
        )
    },
    index_failed: |err| format!("Index-Wartung fehlgeschlagen, der Index ist unverändert: {err}"),
    models_deleted: "Modelle gelöscht",
    models_downloaded: "Modelle geladen – die Ästhetik wird jetzt nachgerechnet",
    download_failed: |err| {
        format!(
            "Download fehlgeschlagen: {err} – ein neuer Versuch macht dort weiter, wo er aufgehört hat"
        )
    },
    exiftool_ready: "ExifTool ist da – Sterne und Farben werden jetzt gespeichert",
    exiftool_failed: |err| {
        format!("ExifTool ließ sich nicht laden: {err} – ein neuer Versuch macht dort weiter")
    },
    copy_path: "Pfad kopieren",
    path_copied: "Pfad kopiert",
    confirm_reset_taste_title: "Vorhersage zurücksetzen?",
    confirm_reset_taste_text: "Cerno vergisst, was es aus deinen Sternen und abgelehnten Fotos gelernt hat. Sterne in den Fotodateien bleiben unverändert.",
    confirm_delete_models_title: "Heruntergeladene Modelle löschen?",
    confirm_delete_models_text: |size| {
        format!(
            "Entfernt die heruntergeladenen Modelldateien von der Festplatte ({size}). Gespeicherte Werte bleiben in der Datenbank; die Modelle lassen sich später wieder laden."
        )
    },

    cmd_rotate_ccw: "90° gegen den Uhrzeigersinn",
    cmd_rotate_cw: "90° im Uhrzeigersinn",
    cmd_crop: "Zuschneiden und ausrichten",
    cmd_undo: "Rückgängig",
    edit_not_jpeg: "Ausrichten, Ausschnitt, Drehen und Strg+Z gibt es nur für JPEG.",
    video_play_hint: "Abspielen (Leertaste)",
    video_play_pause: "Abspielen / Pause (Leertaste)",
    video_mute: "Ton an / aus",
    video_volume: "Lautstärke (↑ ↓)",
    video_volume_live: "Lautstärke",
    video_no_zoom: "Videos werden nicht gezoomt",
    video_no_compare: "Videos lassen sich nicht vergleichen",
    video_no_sound: "Kein Ton: Cerno hat kein Audioausgabegerät gefunden – das Video läuft stumm",
    video_play_failed: |err| format!("Kann das Video nicht abspielen: {err}"),
    edit_writing: "Foto wird geschrieben…",
    edit_cancelled: "Anderes Foto – Bearbeitung verworfen",
    busy_editing: "Die Bearbeitung ist noch offen – Enter übernimmt, Esc verwirft",
    busy_copying: "Das Foto wird gerade kopiert – gleich wieder möglich",
    busy_moving: "Das Foto wird gerade verschoben",
    busy_renaming: "Wird gerade umbenannt",
    busy_repairing: "Der Index wird gerade repariert – gleich wieder möglich",
    full_unavailable: "Vorschau – die volle Auflösung ließ sich nicht lesen",
    busy_deleted: "Gelöschtes Foto – erst zurücklegen (Strg+Z)",
    edit_needs_index: "Bearbeiten braucht den Index, und der ließ sich nicht öffnen",
    exiftool_missing: "Sterne, Farben und Bearbeiten brauchen ExifTool – Einstellungen (Strg+,) › Daten",
    exiftool_too_old: "Das installierte ExifTool ist zu alt (12.24 oder neuer nötig) – Einstellungen (Strg+,) › Daten",
    exiftool_loading: "ExifTool wird geladen – gleich lassen sich Sterne und Farben setzen",
    exiftool_install: |command| {
        match command {
        Some(command) => format!("Sterne, Farben und Bearbeiten brauchen ExifTool. Installieren mit: {command}"),
        None => "Sterne, Farben und Bearbeiten brauchen ExifTool. Installieren über die Paketverwaltung (Paket „exiftool“ oder „perl-image-exiftool“).".to_owned(),
    }
    },
    edit_reencoded: "JPEG neu kodiert – Strg+Z holt das Original zurück.",
    undo_done: "Original zurückgeholt",
    undo_nothing: "Für dieses Foto ist kein Original aufbewahrt",
    undo_mark_row: |what, name| format!("{what} rückgängig – {name}"),
    undo_what_stars: "Sterne",
    undo_what_reject: "Ablehnung",
    undo_what_colour: "Farbe",
    undo_what_edit: "Bearbeitung",
    undo_what_rename: "Umbenennung",
    undo_what_pin: "Vormerkung",
    undo_mark_done: |name, value| format!("Rückgängig – {name}: {value}"),
    cmd_restore: "Zurücklegen",
    restored: |n, renamed, name| match (n, renamed) {
        (1, 0) => format!("Zurückgelegt: {name}"),
        (1, _) => format!("Zurückgelegt als {name} – der Name war vergeben"),
        (n, 0) => format!("{n} Fotos zurückgelegt"),
        (n, r) => format!("{n} Fotos zurückgelegt, {r} davon unter neuem Namen"),
    },
    restore_failed: |n, name, err| {
        format!("{n} Foto(s) konnten nicht zurückgelegt werden – {name}: {err}")
    },
    deleted_mark: "Gelöscht",
    faces_loading: "Gesichter werden gesucht…",
    faces_unknown: "Noch nicht analysiert – die Gesichter folgen.",
    faces_none: "Keine Gesichter erkannt",
    faces_only_small: "Nur kleine Gesichter – zu klein zum Beurteilen",
    faces_zoom_hint: "Klick zoomt auf dieses Gesicht",
    faces_grid_hint: "Klick oder Nummer (1–9) zoomt auf ein Gesicht · ← → blättert · Esc schließt",
    cmd_face_grid: "Alle Gesichter groß",
    raw_preview_fact: "RAW-Vorschau",
    preview_word: "Vorschau",
    edit_failed: |detail| format!("Nicht geschrieben: {detail}"),
    edit_hint_crop: "Mausrad oder , . dreht · Pfeile verschieben · +/− Größe · A: Format · X: Quer/Hoch · Umschalt feiner · Enter übernimmt, Esc verwirft",
    ratio_original: "Original",
    crop_landscape: "Querformat",
    crop_portrait: "Hochformat",

    help_title: "Hilfe",
    help_intro: "Cerno zeigt deine Fotos ohne Wartezeit und hilft beim Aussortieren. Sterne und Farbmarken landen in der Fotodatei, das Dateidatum bleibt; alles andere speichert Cerno in seiner eigenen Datenbank.",
    help_drop: "oder aufs Fenster ziehen · Strg+O",
    help_close: "Esc, H oder F1 schließt diese Seite",
    help_tab_keys: "Tastenkürzel",
    help_tab_tips: "Tipps",
    help_pages_hint: "←/→ wechselt die Seite",
    settings_about: "Über Cerno",
    help_tab_pad: "Gamepad",
    pad_intro: "Cerno erkennt ein Gamepad an USB oder Bluetooth von selbst. Die Namen sind die des Xbox-Gamepads; auf anderen zählt der Platz der Taste (PlayStation: ✕ = A, ○ = B, □ = X, △ = Y).",
    pad_labels: [
        ["LT", "Voriges Foto", "gehalten läuft es weiter"],
        ["LB", "Vergleichen", "an / aus"],
        [
            "Linker Stick",
            "Blättern ← →",
            "im Raster auch die Reihe ↑ ↓",
        ],
        [
            "Steuerkreuz",
            "2 · 3 · 4 · 5 Sterne",
            "nochmal: keine Sterne",
        ],
        ["Back", "Rückgängig", "letzte Aktion, auch ein Löschen"],
        ["RT", "Nächstes Foto", "gehalten läuft es weiter"],
        ["RB", "Raster", "an / aus"],
        ["Y", "Vormerken", "nochmal: aufheben"],
        ["B", "Zurück", "überall, wie Esc"],
        ["A", "Hinein", "100 %, Foto öffnen, wählen"],
        ["X", "Ablehnen", "nochmal: aufheben"],
        [
            "Rechter Stick",
            "Ausschnitt",
            "verschieben, wenn gezoomt ist",
        ],
        ["Start", "Kurzmenü", "Löschen, Vollbild, Belegung"],
    ],
    pad_buttons: "Belegung zeigen",
    pad_choose: "wählen",
    pad_close: "zurück",
    pad_notes: [
        "Nach Sternen und Ablehnen kommt kurz darauf das nächste Foto; bis dahin lässt sich die Bewertung ändern. „Gamepad: nach dem Markieren weiter“ in den Einstellungen schaltet das ab. Einen Stern geben nur Tastatur und Maus.",
        "Nach dem Löschen bleiben wie immer 5 Sekunden, um das Foto mit B zurückzuholen.",
        "In Menü und Hilfe bewegt der linke Stick die Markierung. In einer Rückfrage wählt A, B geht zurück; was sich nicht zurückholen lässt, bestätigen nur Maus oder Tastatur. Beim Tippen, beim Zuschneiden, in Listen und wenn ein anderes Fenster vorn ist, ruht das Gamepad.",
    ],
    about_intro: "Cerno zeigt Fotos ohne Wartezeit und hilft beim Aussortieren – lokal, ohne Konto und ohne Cloud. Freie Software: Der Quellcode ist offen.",
    about_version: "Version",
    about_license: "Lizenz",
    about_source: "Quellcode",
    about_bugs: "Fehler melden",
    about_bugs_text: "Etwas funktioniert nicht? Beschreib es in einem GitHub-Issue – dafür braucht es ein kostenloses GitHub-Konto. Version und System sind schon eingetragen; Fotos und Dateinamen braucht es nicht. Ist Cerno abgestürzt, häng die Dateien crash.log und cerno.previous.log aus dem Datenordner an (Bereich Daten). Das Protokoll nennt die geöffneten Ordner: Schau es vorher durch, wenn du magst.",
    about_bug_link: "Fehler auf GitHub melden",
    about_open_data: "Datenordner öffnen",
    about_wishes: "Wünsche",
    about_wishes_text: "Eine Idee, die das Aussortieren mit Cerno einfacher oder schneller macht? Schreib sie als Wunsch – ebenfalls mit GitHub-Konto.",
    about_wish_link: "Wunsch auf GitHub schreiben",
    crash_title: "Cerno wurde unerwartet beendet",
    crash_text: "Beim letzten Mal ist Cerno abgestürzt.",
    crash_gpu: "Beim letzten Mal lief gerade die KI-Bewertung auf der Grafikkarte. Dieses Mal rechnet Cerno sie auf dem Prozessor: langsamer, aber sicherer.",
    crash_gpu_always: "Schon zum zweiten Mal lief dabei die KI-Bewertung auf der Grafikkarte. Cerno rechnet sie ab jetzt immer auf dem Prozessor. Ändern lässt sich das unter Einstellungen ▸ KI-Modelle.",
    crash_where: "Was passiert ist, steht in crash.log und cerno.previous.log im Datenordner. Kommt es wieder vor, melde es gern unter Einstellungen ▸ Über Cerno.",
    btn_keep_cpu: "Immer den Prozessor nehmen",
    btn_crash_close: "Schließen",
    cmd_analysis_cpu: "KI-Bewertung auf dem Prozessor",
    analysis_cpu_hint: "Langsamer, aber sicher, falls der Grafiktreiber unter der KI-Bewertung abstürzt. Gilt ab dem nächsten Start.",
    analysis_cpu_fixed: "Unter Linux rechnet Cerno die KI-Bewertung immer auf dem Prozessor.",
    crash_last: |message| format!("Letzte Meldung: {message}"),
    about_third_party: "Drittanbieter",
    about_third_party_text: "Cerno nutzt freie Bibliotheken anderer, darunter libheif und GStreamer mit FFmpeg (LGPL), und lädt auf Wunsch ExifTool und die Ästhetik-Modelle (V2.5 unter AGPL). Ihre Lizenztexte liegen dem Programm bei.",
    about_third_party_link: "Alle Drittanbieter und Lizenzen",
    update_never: "Noch nicht geprüft.",
    update_checking: "Wird geprüft …",
    update_current: "Cerno ist aktuell.",
    update_failed: "GitHub war nicht erreichbar – später noch einmal.",
    update_newer: |v| format!("Cerno {v} ist verfügbar."),
    update_check_now: "Jetzt prüfen",
    help_tips: [
        (
            "Aussortieren in zwei Durchgängen",
            &[
                "Erst zügig blättern (Leertaste) und Misslungenes mit X ablehnen – ohne lange zu überlegen.",
                "Dann „ohne ×“ in der Filterleiste: Die Abgelehnten sind weg, jetzt mit 1–5 bewerten.",
                "Zum Schluss Menüleiste (F10) › Ganzer Ordner › „Abgelehnte löschen“.",
            ],
        ),
        (
            "Serien und Vergleich",
            &[
                "Nach Aufnahmezeit sortiert stehen Serien zusammen, das schärfste Foto zuerst.",
                "C zeigt zwei Fotos nebeneinander; A behält das linke, D das rechte, das andere wird abgelehnt.",
                "M zeigt nur Fotos, die dem aktuellen ähneln.",
                "Zwei Kameras mit verschiedener Uhrzeit: zwei gleichzeitige Fotos vergleichen, dann Detailansicht › Bearbeiten › „Rechte Kamera an linke angleichen“.",
                "Umschalt+C zeigt vier Fotos auf einmal: der Rahmen ist das aktuelle Foto, ↑ ↓ rücken ihn eine Reihe.",
            ],
        ),
        (
            "Die besten Fotos",
            &[
                "Im ersten Feld der Filterleiste „Top 50 Fotos“ wählen: Cerno schlägt die besten vor, aus jeder Serie zuerst eines.",
                "Ästhetik und Schärfe unter dem Foto helfen beim Entscheiden – die Sterne vergibst du.",
                "Menüleiste (F10) › Filtern › Nach Dateiliste …: die Namen einfügen, die ein Kunde gewählt hat – nur diese Fotos bleiben.",
                "Filtern › Nach Stichwort …: nur die Fotos mit einem der gewählten Stichwörter. Beim Tippen eines Stichworts schlägt Cerno die vor, die es schon gibt.",
            ],
        ),
        (
            "Farbmarken",
            &[
                "Farben haben in Cerno keine feste Bedeutung. Zwei übliche Lesarten:",
                "Arbeitsstand: Rot prüfen · Gelb bearbeiten · Grün fertig · Blau exportiert",
                "Verwendung: Rot Kunde · Gelb Social Media · Grün Portfolio · Blau Druck",
                "6–9 setzen Rot bis Blau, die Filterleiste zeigt eine Farbe.",
            ],
        ),
        (
            "Gelöscht ist nicht weg",
            &[
                "Gelöschte Fotos kommen in den versteckten Ordner .originals neben den Fotos.",
                "Das Papierkorb-Kästchen in der Filterleiste zeigt sie, Strg+Z legt eins zurück.",
                "Vor dem ersten Ausrichten, Zuschneiden oder Drehen behält Cerno das Original – Strg+Z holt es zurück.",
            ],
        ),
        (
            "Die Vorhersage",
            &[
                "Cerno lernt aus deinen Sternen und abgelehnten Fotos, was dir gefällt – gelöschte zählen nicht: Oft war nur eines von vielen ähnlichen zu viel.",
                "Bei Fotos ohne Sterne zeigt es seine Vermutung als leicht gefüllte Sterne – vergeben musst du sie selbst.",
                "Nach Vorhersage sortiert stehen die Fotos vorn, die dir wahrscheinlich gefallen.",
            ],
        ),
        (
            "Gut zu wissen",
            &[
                "Das Mausrad über dem Filmstreifen blättert durch die Fotos, über dem Foto zoomt es.",
                "Einen Ordner aufs Fenster ziehen öffnet ihn. → gedrückt halten läuft durch die Fotos.",
                "Ein Ordner öffnet sich wieder beim Foto, bei dem du aufgehört hast; Pos1 springt zum ersten. Einstellungen › „Beim letzten Foto weitermachen“ schaltet das ab.",
                "Umschalt mit 0–9, X, V, S, A oder D markiert und geht weiter; mit C, Tab oder F macht es mehr: vier Fotos, alle Leisten, alle Fotos.",
                "Im Raster (F6) rücken ↑ ↓ eine Reihe, + − ändern die Größe, Enter öffnet das Foto.",
                "In den Szenen (F7) beginnt jede Szene eine neue Reihe; Bild↑ Bild↓ springen von Szene zu Szene.",
                "Zuschneiden und ausrichten (R): Mausrad oder , und . drehen das Foto, Umschalt feiner. Rahmen aufziehen oder mit den Pfeilen schieben, +/− ändern die Größe, A wechselt das Format, X dreht Quer/Hoch. Enter speichert beides auf einmal.",
                "Die Menüleiste (F10 oder der Knopf unten rechts) hält, was auf die sichtbaren Fotos und die Ansicht wirkt, dazu die Einstellungen – alles mit der Maus. Was auf dieses Foto wirkt, steht in den Details (Tab) im Reiter Bearbeiten.",
                "Vormerken (V) und Auswählen (S, Strg+A) bleiben in Cerno, nichts davon kommt in die Datei. Die Auswahl endet mit dem Ordner, Vormerkungen bleiben.",
                "Im Filtermodus (Strg+F) schalten 0–9, X, V und S nur Filter ein oder aus – die Fotos bleiben, wie sie sind.",
                "In der Beschreibung setzt Enter den Cursor ins Stichwortfeld.",
            ],
        ),
    ],
    welcome_intro: "Fotos ohne Wartezeit ansehen, bewerten und aussortieren – Sterne landen in der Datei, das Dateidatum bleibt.",
    welcome_keys: [
        ("←, →", "blättern"),
        ("1 – 5", "Sterne"),
        ("X", "ablehnen"),
        ("Entf", "löschen"),
        ("F10", "Menü"),
        ("H", "alle Tasten"),
    ],
    welcome_recent: "Zuletzt geöffnet",
    welcome_recent_missing: "Nicht gefunden – Ordner oder Laufwerk fehlt",
    setup_title: "Erste Schritte",
    setup_marks: "Sterne und Farben in den Fotos speichern",
    setup_marks_why: "Dafür braucht Cerno ExifTool, ein freies Werkzeug.",
    setup_aesthetics: "Fotos nach Schönheit sortieren",
    setup_aesthetics_why: |size| {
        format!("Optional. Eine KI auf deinem Rechner bewertet jedes Foto. Einmal {size} laden.")
    },
    setup_ready: "Bereit",
    setup_loading: |percent| format!("Wird geladen: {percent:.0} %"),
    setup_too_old: "Das installierte ExifTool ist zu alt, 12.24 oder neuer nötig",
    btn_setup_aesthetics: "KI-Bewertung laden",
    btn_copy_command: "Befehl kopieren",
    command_copied: "Befehl kopiert. Im Terminal einfügen und ausführen.",
    help_keys: [
        (
            "Blättern",
            &[
                ("→, Leertaste, Bild↓", "Nächstes Foto"),
                ("←, Rücktaste, Bild↑", "Vorheriges Foto"),
                ("Pos1, Ende", "Erstes / letztes Foto"),
            ],
        ),
        (
            "Bewerten und aussortieren",
            &[
                ("0 – 5", "Sterne (0: keine)"),
                ("6 – 9", "Rot, Gelb, Grün, Blau"),
                ("X", "Ablehnen"),
                ("V, S, Strg+A", "Vormerken / auswählen / alle gezeigten"),
                (
                    "Alt+V, Strg+Umschalt+V",
                    "Vorgemerkte aller Ordner / alle aufheben",
                ),
                ("Umschalt+…", "Dasselbe, dann nächstes Foto"),
                ("Entf", "Löschen, auch Auswahl – Esc zurück"),
            ],
        ),
        (
            "Ansichten",
            &[
                ("F5 – F8", "Foto · Raster · Szenen · Gesichter"),
                ("Esc", "Zurück zum Foto"),
                ("F11, T", "Vollbild / Fotoshow"),
            ],
        ),
        (
            "Vergleichen",
            &[
                ("C, Umschalt+C", "Zwei / vier Fotos vergleichen"),
                ("Alt+C", "Ganz und 100 % nebeneinander"),
                ("A, D", "Links / rechts behalten"),
            ],
        ),
        (
            "Zoom und Prüfen",
            &[
                ("Z, Doppelklick", "Ganzes Foto ↔ 100 %"),
                ("Strg+0, Strg+1", "Ganzes Foto / 100 %"),
                ("+, −, Mausrad, Ziehen", "Zoomen, gezoomtes Foto schieben"),
                ("O", "Prüfen: Kanten, Belichtung"),
            ],
        ),
        (
            "Leisten",
            &[
                ("F10, Alt+1", "Menüleiste"),
                ("F9", "Ordner in der linken Leiste"),
                ("Strg+F9", "Ordner mit der Tastatur"),
                ("Tab, Alt+2", "Detailansicht"),
                ("F, Alt+3", "Filterleiste"),
                ("F4, Alt+4", "Filmstreifen"),
                ("Umschalt+Tab, Alt+0", "Alle vier Leisten"),
                ("Strg+Tab", "Nächster Reiter der Details"),
            ],
        ),
        (
            "Filter",
            &[
                ("Strg+F", "Filter per Tastatur"),
                ("Umschalt+F", "Filter kurz aus / wieder an"),
                ("M", "Ähnliche Fotos („mehr davon“)"),
            ],
        ),
        (
            "Bearbeiten",
            &[
                ("R", "Zuschneiden und ausrichten"),
                ("Enter, Esc", "Übernehmen / verwerfen"),
                ("Strg+←, Strg+→", "90° drehen"),
                ("Strg+Z", "Rückgängig"),
                ("E", "In anderem Programm bearbeiten"),
                ("F2, Umschalt+F2", "Dieses / alle gezeigten umbenennen"),
            ],
        ),
        (
            "Video",
            &[
                ("Leertaste", "Abspielen / anhalten, auch Live Photo"),
                ("Umschalt+Leertaste", "Nicht abspielen, nächstes Foto"),
                ("Alt+←, Alt+→", "5 s zurück / vor"),
                (",, .", "Ein Bild zurück / vor"),
                ("↑, ↓", "Lautstärke"),
            ],
        ),
        (
            "Weiteres",
            &[
                ("Strg+O", "Ordner öffnen"),
                ("Strg+U", "Unterordner an / aus"),
                ("Strg+,", "Einstellungen"),
                ("Strg+L", "Sprache"),
                ("F1, H", "Diese Hilfe"),
                ("I", "Über Cerno"),
                ("Esc", "Einen Schritt zurück"),
            ],
        ),
    ],
};
