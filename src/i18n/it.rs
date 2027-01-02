use super::{DateStyle, Texts};

pub static TEXTS: Texts = Texts {
    date_style: DateStyle::DayMonthYear('/'),
    compass: ["N", "S", "E", "O"],
    size_units: ["KB", "MB", "GB"],
    key_ctrl: "Ctrl",
    key_shift: "Maiusc",
    key_delete: "Canc",

    sort: |key| format!("Ordina: {key}"),
    filter_stars: |n| {
        if n == 1 {
            "1 stella".to_owned()
        } else {
            format!("{n} stelle")
        }
    },
    filter_blurry: "Sfocate",
    filter_blurry_tooltip: "Chiaramente morbide, oppure occhi sfocati mentre altro è nitido",
    filter_duplicate: "Duplicati",
    filter_duplicate_tooltip: "Ogni foto tranne il primo percorso identico",
    filter_incomplete: "Incomplete",
    filter_incomplete_tooltip: "JPEG il cui file finisce prima dell'immagine – troncato durante una copia o un download; la parte mancante è grigia",
    filter_people: "Con persone",
    filter_no_people: "Senza persone",
    filter_people_tooltip: "Riconosciute dal volto: le persone di spalle o molto piccole nell'immagine non contano.",
    filter_deleted: "Eliminate",
    filter_pinned: "Fissate",
    pins_open_all: "Foto fissate di tutte le cartelle",
    pins_clear_all: "Sblocca tutte",
    pin_filter_hint: "Salvato solo in Cerno, non nel file",
    pin_set: "Fissata – solo in Cerno, non nel file",
    pin_cleared: "Non più fissata",
    cloud_only: "Solo online – si carica all'apertura",
    cloud_loading: "Caricamento dal cloud …",
    pins_cleared: "Nessuna foto più fissata",
    pin_fact: "Fissata",
    cmd_pin: "Fissa",
    cmd_clear_pins: "Sblocca tutte",
    cmd_open_pins: "Mostra raccolta",
    cmd_show: "Presentazione",
    show_hint: "Mostra foto e video a schermo intero, a tempo di musica",
    show_photos: "Foto",
    show_from: ["Selezione", "Visibili", "Fissate"],
    show_from_hints: [
        "Le foto selezionate che il filtro mostra: ci sono tutte",
        "Tutte le foto visibili: se la musica è corta, Cerno lascia fuori le più deboli",
        "Le foto fissate di questa cartella: ci sono tutte",
    ],
    show_music: "Musica",
    show_folder_pick: "Scegli cartella musicale …",
    show_folder_change: "Cambia …",
    show_folder_empty: "Nessuna musica in questa cartella",
    show_drop: "Si possono anche trascinare qui file musicali",
    show_style: "Stile",
    show_styles: [
        "Quieto", "Al nero", "Chiaro", "Scorri", "Spingi", "Livelli", "Album", "Pulsa",
    ],
    show_style_hints: [
        "Dissolvenze lunghe, lentamente verso i volti",
        "Ogni foto sfuma al nero, la successiva ne esce",
        "Tagli netti sulla battuta, verticali a coppie",
        "Le foto scorrono come un nastro",
        "Sulla battuta ogni foto spinge via la precedente",
        "Due o tre foto si compongono insieme",
        "Stampe con il bordo bianco, una sopra l'altra",
        "Tagli rapidi sui tempi",
    ],
    show_tempo: "Ritmo",
    show_tempos: ["Calmo", "Come la musica", "Vivace"],
    show_name: "Titolo",
    show_name_hint: "Sopra la prima foto; vuoto: nessun titolo",
    show_sound: "Audio dei video",
    show_sounds: ["Spento", "Lieve"],
    show_sound_hint: "Lieve: la musica si abbassa durante un video",
    show_no_videos: "Non ci sono video tra queste",
    show_start: "Avvia",
    show_listening: "Cerno ascolta la musica …",
    show_line: |length, photos, of, videos, all| {
        let photos = if photos == of {
            format!("{photos} foto")
        } else {
            format!("{photos} foto su {of}")
        };
        match (videos, all) {
            (_, 0) => format!("{length} · {photos}"),
            (1, 1) => format!("{length} · {photos} · 1 video"),
            _ if videos == all => format!("{length} · {photos} · {videos} video"),
            _ => format!("{length} · {photos} · {videos} video su {all}"),
        }
    },
    show_choose: "Scegli …",
    show_choose_hint: "Che cosa entra nella presentazione e che cosa no",
    show_choose_title: "Immagini della presentazione",
    show_choose_tabs: ["Tutte", "Dentro", "Fuori", "Video"],
    show_choose_auto: "Cerno sceglie in base alla durata della musica. Un clic toglie un’immagine o la aggiunge.",
    show_choose_hand: "Scelte da te: ci sono esattamente le immagini chiare.",
    show_auto: "Scelta automatica",
    show_auto_hint: "Cerno sceglie di nuovo, in base alla musica",
    show_done: "Fatto",
    show_choose_keys: "Clic o Spazio: dentro o fuori · Maiusc + clic: fin qui · Invio termina",
    show_reasons: [
        "Scartata",
        "Probabilmente mossa",
        "File incompleto",
        "Duplicato",
        "Serie: un'altra è migliore",
        "Musica corta",
        "A mano",
    ],
    show_suggest: |name, length, all| {
        if all {
            format!("Con «{name}» ({length}) ci stanno tutte le buone")
        } else {
            format!("Con «{name}» ({length}) ce ne stanno di più")
        }
    },
    show_add: "Aggiungi",
    show_rounds: |n| format!("La musica si ripete {n} volte perché ci stiano tutte"),
    show_online: |n| format!("{n} solo online: non ci sono"),
    show_unplayable: "Non leggibile",
    show_silent: "Nessuna uscita audio: la presentazione va senza musica",
    show_keys: "Invio avvia · Spazio fa ascoltare · ← → stile · Esc chiude",
    show_end: "Termina (Esc)",
    show_hear: "Guarda con la musica",
    show_hear_off: "Audio spento",
    show_hear_none: "Nessuna musica spuntata",
    show_search: "Cerca …",
    show_export: "Esporta …",
    show_export_hint: "Salva come video (E)",
    export_title: "Presentazione in video",
    export_name: "Nome",
    export_folder: "Cartella",
    export_size: "Dimensione",
    export_size_hints: [
        "Piccolo, da inviare",
        "Per televisori e proiettori",
        "Per televisori 4K, file grande",
    ],
    export_codec: "Formato",
    export_codec_hints: [
        "Si riproduce ovunque",
        "File più piccolo; alcuni apparecchi vecchi e browser non lo riproducono",
    ],
    export_no_codec: "Questo sistema non ha un encoder per questo formato",
    export_no_encoder: "Questo sistema non ha un encoder video",
    export_line: |length, fps, size| {
        format!("{length} · {fps} fotogrammi al secondo · circa {size}")
    },
    export_rights: "Per pubblicarla servono i diritti sulla musica. I brani di Cerno sono liberi.",
    export_start: "Esporta",
    export_back: "Indietro",
    export_reveal: "Mostra ultimo video",
    export_progress: |percent, left| match left {
        Some(left) => format!("{percent} % · ancora {left}"),
        None => format!("{percent} %"),
    },
    export_goes_on: "L’esportazione continua in background. Intanto puoi guardare e valutare le foto.",
    export_cancel: "Annulla esportazione",
    export_stopping: "annullamento …",
    export_done: |name, size, dir| format!("Presentazione salvata: {name} ({size}) in {dir}"),
    export_cancelled: "Esportazione annullata",
    export_failed: |err| format!("Impossibile salvare la presentazione: {err}"),
    export_quit_title: "Esportazione in corso",
    export_quit_text: "Se esci, Cerno annulla l’esportazione della presentazione. Il video non verrà salvato.",
    export_quit_no: "Continua a esportare",
    busy_exporting: "Fa parte di una presentazione in esportazione",
    pins_title: "Foto fissate",
    pins_hint: "Foto fissate di tutte le cartelle – aprire una cartella termina la raccolta",
    pins_folder_only: "Solo in una cartella, non nelle foto fissate",
    pins_none: "Nessuna foto fissata",
    confirm_clear_pins_title: "Sbloccare tutte le foto?",
    confirm_clear_pins_text: |n| {
        if n == 1 {
            return "Una foto è fissata. Non lo sarà più; la foto e le sue stelle restano."
                .to_owned();
        }
        format!(
            "{n} foto di tutte le cartelle sono fissate. Non lo saranno più; le foto e le loro stelle restano."
        )
    },
    btn_clear_pins: "Sblocca tutte",
    filter_deleted_tooltip: "Foto eliminate in questa cartella. Si trovano nella cartella nascosta .originals: Ctrl+Z ne rimette a posto una.",
    filter_deleted_none: "Nessuna foto eliminata in questa cartella",
    filter_hide_rejected: "Nascondi rifiutate",
    filter_without: "senza",
    filter_hide_rejected_tooltip: "Le foto rifiutate spariscono, tutte le altre restano. × invece mostra solo le rifiutate.",
    menu_name_list: "Per elenco di file …",
    name_list_title: "Filtra per elenco di file",
    name_list_intro: "Incolla i nomi di file o i numeri scelti da un cliente, uno per riga o separati da virgole o punti e virgola. Maiuscole ed estensione non contano; un numero trova le cifre con cui finisce un nome.",
    name_list_hint: "IMG_0345, IMG_0351 …",
    name_list_missing: "Non trovati:",
    name_list_ambiguous: "In più cartelle (prese tutte):",
    name_list_apply: "Applica",
    name_list_chip_tooltip: "Solo le foto dell'elenco incollato: un clic le mostra di nuovo tutte",
    name_list_found: |found, total| format!("{found} di {total} trovati"),
    name_list_chip: |found, total| format!("Elenco {found}/{total}  ×"),
    menu_keywords: "Per parola chiave …",
    keywords_title: "Filtra per parola chiave",
    keywords_intro: "Solo le foto con una delle parole chiave scelte, o senza nessuna. Il numero indica quante foto della cartella la hanno.",
    keywords_search_hint: "Cerca una parola chiave …",
    keywords_none: "Senza parole chiave",
    keywords_empty: "Le foto di questa cartella non hanno ancora parole chiave.",
    keywords_unread: |n| {
        if n == 1 {
            "1 foto non è ancora stata letta; le sue parole chiave mancano qui.".to_owned()
        } else {
            format!("{n} foto non sono ancora state lette; le loro parole chiave mancano qui.")
        }
    },
    keywords_chip: |label| format!("Parola chiave: {label}  ×"),
    keywords_chip_tooltip: |names| format!("Solo foto con: {names} – un clic le mostra tutte"),
    align_camera_hint: "Sposta l'ora di scatto di tutte le foto della fotocamera destra in questa cartella, così che la foto a destra risulti scattata nello stesso momento di quella a sinistra. Solo nell'indice: i file mantengono la loro ora.",
    align_needs_compare: "Prima confronta due foto di fotocamere diverse (C)",
    align_no_time: "A una delle due foto manca la fotocamera o l'ora di scatto",
    align_same_camera: "Le due foto vengono dalla stessa fotocamera",
    menu_camera_time: "Ora della fotocamera …",
    camera_time_title: "Ora della fotocamera",
    cmd_rename: "Rinomina …",
    cmd_rename_all: "Rinomina …",
    rename_title: "Rinomina",
    rename_all_title: |n| format!("Rinomina {n} foto"),
    rename_patterns: [
        "Standard",
        "Dropbox / OneDrive",
        "Android / Samsung",
        "Data, testo, contatore",
    ],
    rename_name: "Nuovo nome",
    rename_text: "Testo",
    rename_no_time: "Nessuna ora di scatto – scrivi un nome",
    rename_keeps: "mantiene il nome (nessuna ora di scatto)",
    rename_unchanged: "ha già questo nome",
    rename_apply: "Rinomina",
    rename_keys: "↑ ↓ o F1 – F4 scelgono · Invio rinomina · Esc annulla",
    rename_empty: "Il nome è vuoto",
    rename_bad_char: |c| format!("«{c}» non può stare in un nome di file"),
    rename_reserved: "Windows riserva questo nome",
    rename_ending: "Niente punto o spazio alla fine",
    rename_too_long: "Il nome è troppo lungo",
    rename_taken: "Un altro file ha già questo nome",
    rename_nothing: "Nessuna foto cambia nome",
    rename_count: |n, total| format!("{n} foto su {total} cambiano nome"),
    rename_done: |done, skipped, name, err| {
        let mut text = format!("{done} rinominate, {skipped} saltate");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    camera_time_intro: "Se l'orologio di una fotocamera era sbagliato, uno scarto sposta l'ora di scatto di tutte le sue foto in questa cartella, per l'ordinamento per ora di scatto, le serie e la visualizzazione. Solo nell'indice; i file mantengono la loro ora.",
    camera_time_reset: "Reimposta",
    camera_time_invalid: "Scarto come +h:mm:ss o −h:mm:ss, ad es. +1:30:00",
    camera_time_apply: "Applica",
    camera_time_none: "Ancora nessuna foto con fotocamera e ora di scatto in questa cartella.",
    camera_time_applied: "Ora della fotocamera applicata",
    camera_aligned: |camera, offset| format!("{camera}: ora di scatto spostata di {offset}"),
    camera_time_photos: |n| format!("{n} foto"),
    camera_time_tooltip: |taken, offset| {
        format!("Ora della fotocamera {taken}, corretta di {offset}")
    },
    cmd_pairs: "RAW+JPG come una sola foto",
    pairs_hint: "Un RAW e un JPG con lo stesso nome appaiono come una sola foto: si vede il JPG. Stelle, colore e descrizione vanno in entrambi i file, copia, sposta ed elimina li prendono entrambi; le modifiche cambiano solo il JPG.",
    cmd_update_check: "Cerca aggiornamenti ogni giorno",
    update_check_hint: "Una richiesta al giorno a GitHub – niente su di te o sulle tue foto. Nulla viene scaricato o installato; modelli ed ExifTool solo se lo chiedi.",
    update_available: |v| format!("Cerno {v} è disponibile – Impostazioni (Ctrl+,)"),
    cmd_update_download: |v| format!("Scarica Cerno {v} …"),
    update_ask_title: "Cercare aggiornamenti?",
    update_ask_text: "Cerno deve controllare una volta al giorno se c'è una nuova versione? Non viene inviato nulla su di te o sulle tue foto. Puoi cambiarlo più tardi nelle Impostazioni.",
    btn_update_yes: "Sì",
    btn_update_no: "No",
    pairs_on: "RAW+JPG appaiono come una sola foto",
    pairs_off: "RAW e JPG appaiono separati",
    pair_badge: "RAW+JPG",
    cmd_live_pairs: "Live Photo come una foto",
    live_pairs_hint: "Un'immagine dell'iPhone e il breve MOV con lo stesso nome sono una foto: i segni vanno nell'immagine, copia, sposta ed elimina prendono entrambi, Spazio riproduce il movimento",
    live_on: "Live Photo come una foto",
    live_off: "Immagine e clip di una Live Photo separate",
    cmd_resume: "Riprendere dall'ultima foto",
    resume_setting_hint: "Una cartella si riapre sull'ultima foto mostrata; nelle foto non viene scritto nulla",
    resume_on: "Le cartelle si aprono sull'ultima foto",
    resume_off: "Le cartelle si aprono sulla prima foto",
    resume_notice: |name, at, total| {
        format!("Si riprende da {name} ({at} di {total}) – Home per tornare all'inizio")
    },
    live_badge: "LIVE",
    live_note: "Live Photo – Spazio riproduce il movimento",
    pair_edit_jpeg_only: "Modifica solo il JPG: il RAW resta intatto.",
    pair_raw_marks: |marks| format!("RAW: {marks}"),
    filter_clear: "Mostra tutte",
    media_all: "Foto e video",
    media_photos: "Solo foto",
    media_videos: "Solo video",
    media_no_videos: "Questa cartella non contiene video",
    camera_all: "Tutte le fotocamere",
    camera_tooltip: "Solo le foto di una fotocamera – due corpi dello stesso modello separati se le foto indicano il numero di serie. I video di solito non hanno dati della fotocamera e restano fuori. Solo per questa cartella.",
    camera_one: "Tutte le foto di questa cartella vengono da una sola fotocamera",
    camera_none: "Ancora nessun dato della fotocamera – l’analisi li legge dalle foto",
    top_photos: |n| format!("Top {n} foto"),
    top_purposes: [
        "In evidenza",
        "Anteprima",
        "Presentazione",
        "Fotolibro",
        "Galleria",
    ],
    top_tooltip: "Foto, video o entrambi – oppure solo le foto migliori, secondo le tue stelle (altrimenti la previsione), l'estetica e la nitidezza, prima la migliore di ogni serie. Le foto scartate o sfocate e i duplicati non contano. La scelta resta finché cambia un filtro o scegli «Aggiorna ordine». Nelle foto non cambia nulla.",
    bulk_delete_top: "Non con Top – sono le foto migliori",
    top_only_deleted: "Non finché è spuntato solo «Eliminate» – le foto eliminate non sono mai tra le migliori",
    deleted_with_top: "Non con Top – le foto eliminate non sono mai tra le migliori",
    filter_similar: "≈ Simili",
    filter_mode_hint: "←/→ scegli · Spazio: spunta o apri · 0–9, X, V, S spunta · Backspace: mostra tutto · Esc: fine",
    folder_mode_hint: "↑/↓ scegli · →/← espandi/comprimi · Invio: apri · Alt+↑: cartella superiore · Esc: fine",
    filter_mode_name: "Filtri da tastiera",
    filter_similar_to: |name| format!("≈ come {name}"),
    menu_similar_to: |name| format!("Simili a {name}"),
    similar_tooltip: |percent| {
        format!("Solo le foto che somigliano a quella attuale (da {percent:.0} %) – tasto M")
    },
    similar_fact: |percent| format!("Somiglianza {percent:.0} %"),
    similar_needs_model: "Le foto simili richiedono il modello di estetica (CLIP)",
    similar_not_analysed: "Questa foto non è ancora stata analizzata",
    similar_none: |percent| format!("Nessuna foto simile (da {percent:.0} %)"),
    refresh_order: "Aggiorna ordine",
    refresh_order_tooltip: "Dopo l'ordinamento e il filtro sono arrivati nuovi punteggi",
    analyzing_progress: |done, total| format!("Analisi {done} / {total}"),
    enable_aesthetics: "Attiva estetica…",
    enable_aesthetics_tooltip: |size| {
        format!("Scarica una sola volta i modelli di immagini per l'estetica ({size})")
    },
    add_v25: "Carica V2.5…",
    add_v25_tooltip: |size| {
        format!(
            "Scarica una sola volta il secondo modello di estetica (SigLIP + V2.5, {size}): l'estetica diventa la media dei due modelli"
        )
    },
    downloading_model: |percent| format!("Download del modello {percent:.0} %"),
    aesthetics_loading: "Estetica: caricamento modello…",
    aesthetics_failed: "Estetica: errore",

    sort_name: "Nome",
    sort_rating: "Stelle",
    sort_aesthetics: "Estetica",
    sort_personal: "Previsione",
    sort_sharpness: "Nitidezza",
    sort_taken: "Ora di scatto",
    filter_unrated: "Senza stelle",

    filter_rejected: "Rifiutate",
    selection_delete: "Elimina",
    bulk_copy: "Copia in …",
    bulk_move: "Sposta in …",
    bulk_delete: "Elimina",
    bulk_delete_hint: "Tutte le foto che il filtro mostra. Dopo 5 secondi finiscono nella cartella nascosta .originals accanto a loro – niente viene eliminato per sempre, Esc le riporta indietro.",
    filter_selected: "Selezionate",
    selection_hint: "Ctrl+clic seleziona una foto o la toglie, Maiusc+clic un intervallo, un riquadro trascinato nella griglia o nelle scene tutte le foto che tocca, S la foto attuale, Ctrl+A tutte le foto mostrate. Finché ci sono foto selezionate, copia, sposta, elimina (anche Canc) e rinomina tutte le mostrate prendono solo quelle; F2 rinomina sempre la foto sullo schermo. La selezione dura finché non si apre un'altra cartella; non viene salvata da nessuna parte.",
    selection_none: "Nessuna foto selezionata",
    selection_all_hidden: "Il filtro nasconde tutte le foto selezionate",
    drop_card_open: "Chiudi prima ciò che è aperto (Esc), poi trascina di nuovo la cartella sulla finestra",
    selection_cleared: "Selezione annullata",
    selection_deleted: "Una foto eliminata non si può selezionare",
    selection_clear_tooltip: "Un clic o Esc annulla la selezione",
    sel_bulk_hint: "Le foto selezionate che il filtro mostra. Quelle che nasconde restano intatte. Senza selezione la riga prende tutte le foto mostrate.",
    cmd_select_all: "Seleziona tutte le mostrate",
    cmd_clear_selection: "Annulla selezione",
    cmd_pin_selection: "Fissa",
    selected_count: |n, hidden| {
        let e = if n == 1 { "a" } else { "e" };
        if hidden == 0 {
            format!("{n} selezionat{e}")
        } else {
            format!(
                "{n} selezionat{e} · {hidden} nascost{}",
                if hidden == 1 { "a" } else { "e" }
            )
        }
    },
    selection_pinned: |n| {
        if n == 1 {
            "1 foto fissata".to_owned()
        } else {
            format!("{n} foto fissate")
        }
    },
    delete_rejected_hint: "Tutte le foto rifiutate della cartella, anche quelle che il filtro nasconde. Dopo 5 secondi finiscono nella cartella nascosta .originals – niente viene eliminato per sempre.",
    bulk_restore: "Ripristina le eliminate",
    bulk_restore_hint: "Tutte le foto eliminate mostrate dal filtro tornano nella loro cartella. Se il nome è già usato, la foto riceve un numero: niente viene sovrascritto.",
    photos_shown: |shown, total| format!("{shown} di {total} foto"),
    photos_count: |n| format!("{n} foto"),
    photos_badge_tooltip: "Quante foto mostra ora il filtro – «Foto mostrate» nella barra dei menu agisce proprio su queste.",
    filtered_position: |pos, shown, total| format!("{pos} / {shown} di {total}"),
    filtered_hint: |key| {
        format!(
            "Un filtro nasconde delle foto. Fai clic o premi F per mostrare la barra dei filtri, {key} per disattivarlo un momento."
        )
    },
    filter_aside_set: |key| {
        format!("Filtro disattivato – si vedono tutte le foto. {key} lo ripristina.")
    },
    filter_aside_mark: |key| format!("Filtro disattivato – {key}"),
    filter_aside_hint: |key| {
        format!(
            "Il filtro è messo da parte: si vedono tutte le foto. Fai clic o premi {key} per ripristinarlo."
        )
    },
    filter_aside_none: |key| format!("Nessun filtro attivo – {key} non ha niente da disattivare."),
    filter_aside_opened: |name, key| {
        format!("Filtro spento per un momento per mostrare {name} – {key} lo riattiva.")
    },
    unsaved_fact: |n| {
        if n == 1 {
            "1 contrassegno non salvato".to_owned()
        } else {
            format!("{n} contrassegni non salvati")
        }
    },
    unsaved_tooltip: "Cerno non è riuscito a scriverli nei file e riprova. Fai clic per vedere quali e perché.",
    unsaved_text: "Cerno non è riuscito a scrivere i contrassegni di queste foto nei loro file. Riprova da solo – o adesso, ad esempio dopo aver chiuso il programma che tiene aperto un file.",
    unsaved_exit_text: "Se esci ora, vanno persi: i file mantengono ciò che avevano.",
    unsaved_more: |n| format!("… e altri {n}"),
    unsaved_retrying: "Nuovo tentativo…",
    unsaved_all_saved: "Tutti i contrassegni salvati.",
    label_red: "Rosso",
    label_yellow: "Giallo",
    label_green: "Verde",
    label_blue: "Blu",
    label_purple: "Viola",
    meter_aesthetics_tooltip: "Estetica: media di LAION e V2.5 su una scala fissa. Una foto ha lo stesso valore in ogni cartella, come la nitidezza.\nValori separati: pannello dei dettagli (Tab)",
    meter_sharpness: "Nitidezza",
    eyes_soft: "occhi sfocati",
    eyes_soft_tooltip: "Occhi sfocati: il volto più grande è sfocato – la messa a fuoco è altrove, o si è mosso.",
    probably_blurry: "probabilmente sfocata",
    incomplete_fact: "File incompleto",
    incomplete_tooltip: "Il file finisce prima dell'immagine – la parte mancante è grigia. Controlla l'originale, ad esempio sulla scheda di memoria.",
    analyzing: "Analisi in corso…",
    saving: "Salvataggio…",
    auto_advance_on: "Avanzamento automatico",
    series_position: |index, len| format!("Serie {index} / {len}"),
    duplicate_of: |name| format!("Duplicato di {name}"),
    rejected: "Rifiutata",
    filmstrip_video: "Video",
    star_tooltip: |n| format!("{n} ★ – tasto {n}"),
    personal_hint: |stars| {
        format!(
            "Previsione: {stars:.1} ★ – le stelle che Cerno pensa daresti. Non è ancora il tuo voto"
        )
    },
    zoom: |percent| format!("Zoom {percent:.0} %"),
    zoom_preview: |percent| format!("Zoom {percent:.0} % dell'anteprima"),
    small_preview_tooltip: |px| {
        format!(
            "Anteprima di soli {px} px – troppo piccola per giudicare la nitidezza; scattare in RAW+JPG"
        )
    },
    digital_zoom: |ratio| format!("Zoom digitale {ratio:.1}×"),
    button_toolbar: "Barra dei filtri",
    button_details: "Pannello dettagli",
    button_filmstrip: "Striscia di miniature",
    button_help: "Aiuto",
    view_photo: "Foto",
    view_grid: "Griglia",
    view_scenes: "Scene",
    view_faces: "Volti",
    faces_video: "Nei video non si cercano volti",
    filmstrip_in_grid: "Non serve nella griglia – F5 torna alla foto",
    grid_no_date: "senza data",
    filmstrip_in_scenes: "Non serve nelle scene – F5 torna alla foto",
    sort_in_scenes: "La vista per scene segue sempre l'ora di scatto – questo ordinamento torna fuori da essa",
    scene_untimed: "Senza ora di scatto",
    scene_singles: "Foto singole",
    faces_button: |n| {
        if n == 1 {
            "Mostra 1 volto in grande (F8)".to_owned()
        } else {
            format!("Mostra {n} volti in grande (F8)")
        }
    },
    button_side_bar: "Barra dei menu",
    bar_rotate: "Ruota",
    bar_colour: "Colore",
    bar_stars: "Stelle",
    bar_align_camera: "Allinea fotocamere",
    bar_overlay_sharpness: "Nitidezza",
    bar_overlay_exposure: "Esposizione",
    bar_none_rejected: "Nessuna foto della cartella è rifiutata.",
    bar_none_deleted: "Nessuna foto eliminata mostrata: la casella del cestino nella barra dei filtri le mostra.",
    button_language: |name| format!("Lingua: {name}"),

    cmd_fullscreen: "Schermo intero",
    cmd_compare: "Confronta",
    cmd_quad: "Vista a quattro",
    cmd_zoom: "Vista al 100 %",
    cmd_split: "Divisa: intera e 100 %",
    menu_overlay: "Controllo",
    overlay_off: "Disattivato",
    overlay_sharpness: "Bordi nitidi",
    overlay_exposure: "Luci e ombre tagliate",
    overlay_fact_sharpness: "Controllo: nitidezza",
    overlay_fact_exposure: "Controllo: esposizione",
    overlay_hint_sharpness: "Nitidezza: il viola segna i bordi più nitidi della foto",
    overlay_hint_exposure: "Esposizione: rosso = bruciato, blu = nero chiuso",
    overlay_hint_off: "Controllo disattivato",
    overlay_show_on_photo: "Mostra sulla foto (O)",
    cmd_reject: "Rifiuta",
    cmd_delete_rejected: "Elimina le rifiutate",
    cmd_auto_advance: "Avanti dopo un segno",
    cmd_pad_advance: "Gamepad: avanti dopo un segno",
    pad_advance_hint: "Stelle e rifiuto dal gamepad passano alla foto successiva, come il tasto con Maiusc",
    pad_none: "Nessun gamepad collegato",
    pad_found: "Gamepad riconosciuto: i grilletti e lo stick sinistro scorrono le foto, la croce dà da 2 a 5 stelle, X rifiuta, Start mostra altro",
    cmd_subfolders: "Includi sottocartelle",
    subfolders_on: "Sottocartelle incluse",
    subfolders_off: "Solo questa cartella, senza sottocartelle",
    menu_view: "Vista",
    menu_external: "Modifica altrove",
    external_other: "Altro programma …",
    external_chooser: "«Apri con» del sistema …",
    external_default: "Apri con il programma predefinito",
    reveal_explorer: "Mostra in Esplora file",
    reveal_file_manager: "Mostra nel gestore file",
    external_pick_title: "Scegli un programma per modificare",
    external_opened: |name| {
        format!(
            "Aperto in {name} – dopo il salvataggio Cerno mostra la nuova versione; l'originale resta in .originals"
        )
    },
    external_reloaded: |name| format!("{name} è stato salvato altrove – ricaricato"),
    external_failed: |err| format!("Non aperto: {err}"),
    menu_language: "Lingua",
    menu_models: "Modelli di IA",
    settings_general: "Generale",
    settings_photos: "Foto",
    settings_marking: "Valutazione",
    settings_data: "Dati",
    auto_advance_hint: "Dopo stelle, un colore o un rifiuto arriva subito la foto successiva, senza Maiusc",
    exiftool_explain: "ExifTool scrive stelle, colori, commenti e parole chiave nelle foto.",
    data_folder: "Cartella dati",
    models_folder: "Cartella modelli",
    menu_visible: "Foto mostrate",
    menu_selection: "Selezione",
    menu_folder: "Cartella intera",
    menu_pins: "Fissate · tutte le cartelle",
    menu_filter: "Filtra",
    menu_hidden: |n| format!("{n} nascost{}", if n == 1 { "a" } else { "e" }),
    menu_settings: "Impostazioni",
    label_none: "Senza colore",
    loading: "Caricamento…",
    cannot_show: "Impossibile mostrare questa immagine",
    no_match: "Nessuna foto corrisponde al filtro",
    deleted_only: |n| {
        if n == 1 {
            "Nessuna foto qui – 1 foto eliminata può essere rimessa a posto.".to_owned()
        } else {
            format!("Nessuna foto qui – {n} foto eliminate possono essere rimesse a posto.")
        }
    },
    deleted_show: |n| format!("Mostra foto eliminate ({n})"),
    aside_none: "Nessuna foto eliminata in .originals – si vedono le foto della cartella.",
    aside_opened: |n| {
        if n == 1 {
            "1 foto eliminata di questa cartella. Ctrl+Z la rimette a posto; togli la spunta a «Eliminate» nel filtro per vedere tutte le foto.".to_owned()
        } else {
            format!(
                "{n} foto eliminate di questa cartella. Ctrl+Z rimette a posto quella mostrata; togli la spunta a «Eliminate» nel filtro per vedere tutte le foto."
            )
        }
    },
    aside_kept: |name| {
        format!(
            "L'originale conservato di {name} – si vede la foto modificata, Ctrl+Z la riporta all'originale."
        )
    },
    drop_to_open: "Rilascia per aprire",
    compare_left: "Sinistra",
    compare_right: "Destra",
    compare_left_badge: "S",
    keeps_this: |key| format!("{key} tiene questa"),
    compare_needs_two: "Per confrontare servono almeno due foto",
    compare_last: "Non ci sono altre foto: il confronto finisce",
    deleting: |n| {
        if n == 1 {
            "1 foto va nella cartella nascosta .originals   ·   Esc per annullare".to_owned()
        } else {
            format!("{n} foto vanno nella cartella nascosta .originals   ·   Esc per annullare")
        }
    },
    delete_failed: |n, name, err| format!("Impossibile eliminare {n} foto – {name}: {err}"),
    blurry_tooltip: |missed, percent| {
        if missed {
            format!("Occhi sfocati: la messa a fuoco è altrove (nitidezza {percent:.0} %)")
        } else {
            format!("Probabilmente sfocata: nitidezza solo {percent:.0} %")
        }
    },

    db_unavailable: |err| format!("I punteggi non vengono salvati in questa sessione: {err}"),
    writer_stopped: "I contrassegni non vengono più scritti nei file – errore interno (crash.log nella cartella dei dati). Riavvia Cerno.",
    internal_error: "Errore interno – il comando è stato interrotto, Cerno continua (dettagli in crash.log nella cartella dei dati).",
    cannot_open: |path, err| format!("Impossibile aprire {path}: {err}"),
    no_photos_in: |dir| format!("Nessuna foto o video supportato in {dir}"),
    rating_not_saved: |name| format!("Contrassegno non salvato: {name} – Cerno riprova"),
    open_folder: "Apri cartella",
    transfer_copy_cmd: "Copia tutto ciò che mostra il filtro attuale in …",
    transfer_move_cmd: "Sposta tutto ciò che mostra il filtro attuale in …",
    transfer_same_folder: "È già la cartella aperta",
    transfer_busy: "Una copia o uno spostamento è già in corso",
    transfer_done: |moved, done, skipped, name, err| {
        let verb = if moved { "spostate" } else { "copiate" };
        let mut text = format!("{done} {verb}, {skipped} saltate");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    transfer_progress: |moved, at, total, sizes, file| {
        let verb = if moved { "Spostamento di" } else { "Copia di" };
        let mut text = format!("{verb} {at} / {total} foto – {sizes}");
        if !file.is_empty() {
            text.push_str(&format!(" – {file}"));
        }
        text
    },
    rename_progress: |at, total| format!("Rinomino {at} / {total} foto …"),
    download_title: "Attiva la valutazione estetica",
    download_text: |clip, v25, size| {
        let mut text = String::from("Per la valutazione estetica manca:\n");
        if clip {
            text.push_str("\n• CLIP ViT-L/14 – da Hugging Face (Xenova/clip-vit-large-patch14)");
        }
        if v25 {
            text.push_str("\n• SigLIP + Aesthetic Predictor V2.5 – dalla release GitHub models-1 di Cerno (la parte V2.5 è AGPL-3.0)");
        }
        text.push_str(&format!(
            "\n\nScaricare ora ({size})? I file vanno nella cartella dati di Cerno e vengono scaricati una sola volta; un download interrotto riprende la volta successiva."
        ));
        text
    },
    btn_download: "Scarica",
    btn_cancel: "Annulla",
    btn_close: "Chiudi (Esc)",
    btn_retry: "Riprova",
    btn_quit_anyway: "Esci comunque",
    aesthetics_offer: |size| {
        format!(
            "La valutazione estetica richiede modelli di immagini ({size}): Impostazioni (Ctrl+,) › Modelli di IA."
        )
    },
    exiftool_offer: |size| {
        format!("Cerno salva stelle e colori con ExifTool ({size}): Impostazioni (Ctrl+,) › Dati.")
    },
    exiftool_title: "Scarica ExifTool",
    exiftool_text: |size| {
        format!(
            "Cerno scrive stelle, colori, commenti e modifiche nelle foto con ExifTool, lo strumento libero di Phil Harvey.\n\nScaricarlo ora dalla fonte ufficiale (SourceForge, {size})? Va nella cartella dati di Cerno; un download interrotto riprende la volta successiva."
        )
    },

    section_aesthetics: "Estetica",
    section_sharpness: "Nitidezza",
    section_exposure: "Esposizione",
    section_attributes: "Caratteristiche CLIP",
    row_aesthetics: "Estetica (media)",
    section_histogram: "Istogramma",
    section_file: "File",
    row_size: "Dimensioni",
    row_load_time: "Tempo di caricamento",
    row_file_size: "Dimensione file",
    row_jpeg_quality: "Qualità JPEG",
    explain_jpeg_quality: "Stimata dalle tabelle di quantizzazione del file: la qualità in sé non vi è salvata. 4:2:0 significa colore a metà risoluzione (comune nelle fotocamere), 4:4:4 a risoluzione piena.",
    row_complete: "Completo",
    incomplete_value: "no – manca la fine",
    explain_raw_preview: "Per i file RAW Cerno mostra il JPEG incorporato dalla fotocamera, senza sviluppo RAW. Colore ed esposizione sono quelli della fotocamera e il 100 % è la dimensione di questa anteprima, non del sensore. Istogramma ed esposizione misurano l'anteprima.",
    row_sharpness_check: "Controllo nitidezza",
    small_preview_value: "anteprima troppo piccola",
    row_container: "Contenitore",
    row_duration: "Durata",
    row_video: "Video",
    row_frame_rate: "Fotogrammi/s",
    row_video_bitrate: "Bitrate video",
    row_audio: "Audio",
    row_audio_bitrate: "Bitrate audio",
    row_bitrate: "Bitrate totale",
    no_audio: "nessuna traccia audio",
    variable_frame_rate: "variabile",
    channels: |n| match n {
        1 => "Mono".to_owned(),
        2 => "Stereo".to_owned(),
        6 => "5.1".to_owned(),
        8 => "7.1".to_owned(),
        n => format!("{n} canali"),
    },
    row_location: "Posizione",
    row_camera: "Fotocamera",
    camera_only_this: "Mostra solo le foto di questa fotocamera",
    camera_show_all: "Mostra di nuovo tutte le fotocamere",
    tab_values: "Valori",
    tab_edit: "Modifica",
    grid_size_small: "Miniature piccole",
    grid_size_medium: "Miniature medie",
    grid_size_large: "Miniature grandi",
    grid_size_wheel: "Anche Ctrl+rotellina cambia la dimensione",
    grid_size_none: "In questa cartella non ci sono foto",
    tab_description: "Descrizione",
    tab_menu: "Menu",
    tab_folders: "Cartelle",
    folders_all: "Tutte le cartelle",
    folders_unreadable: "Non leggibile",
    folders_up: "Un livello più su",
    folders_more: |n| format!("+{n} altre"),
    section_comment: "Commento",
    section_keywords: "Parole chiave",
    comment_hint: "Scrivi un commento …",
    keyword_hint: "Aggiungi parola chiave …",
    keyword_remove: "Rimuovi",
    keyword_too_long: "I programmi più vecchi ne vedono solo i primi 64 caratteri (le lettere accentate contano doppio). Viene salvata per intero.",
    comment_too_long: "I programmi più vecchi ne vedono solo i primi 2000 caratteri (le lettere accentate contano doppio). Viene salvato per intero.",
    description_note: "Invio aggiunge una parola chiave, ↑/↓ scelgono un suggerimento, Esc esce dal campo. Commento e parole chiave vengono scritti nel file (IPTC e XMP), dove Windows, Lightroom e digiKam li leggono.",
    description_waiting: "Lettura …",
    row_laion: "LAION (CLIP)",
    row_v25: "V2.5 (SigLIP)",
    row_personal: "Previsione",
    row_frame: "Immagine intera",
    row_eyes: "Occhi",
    row_highlights: "Luci bruciate",
    row_shadows: "Ombre chiuse",
    attributes: [
        "Qualità generale",
        "Nitida",
        "Buona luce",
        "Ben composta",
        "Poco rumore",
        "Colorata",
    ],
    explain_laion: "Quanto è bella la foto per un'IA addestrata su molte valutazioni di persone. Apprezza soprattutto persone, ritratti e cibo.",
    explain_v25: "Un'IA più recente per la stessa domanda, migliore con le foto di tutti i giorni. Apprezza soprattutto paesaggi, acqua e riprese aeree.",
    explain_personal: "Le stelle che secondo Cerno daresti tu. Impara dalle tue stelle e dalle foto che rifiuti.",
    explain_aesthetics: "Il valore sotto la foto: la media delle due IA qui sotto, da 0 % (poco attraente) a 100 % (molto attraente). La maggior parte delle foto sta tra 40 e 60 %, da 80 % in su è molto buona. La scala è fissa – una foto ha lo stesso valore in ogni cartella.",
    explain_frame: "Quanto sono nitide le parti più nitide, su una scala fissa: una foto ha lo stesso valore in ogni cartella. Sotto il 50 % è probabilmente sfocata.",
    explain_eyes: "Nitidezza sugli occhi del volto più grande, qualunque sia la sua grandezza nell’immagine. Se sono sfocati, la messa a fuoco era altrove o il volto si è mosso: Cerno mostra allora un simbolo accanto alla nitidezza.",
    explain_highlights: "Parti completamente bianche, senza più alcun dettaglio. Oltre l'1 % merita un'occhiata.",
    explain_shadows: "Parti completamente nere, senza più alcun dettaglio. Spesso è voluto; oltre il 5 % viene segnalato.",
    explain_attributes: "L'IA confronta la foto con due descrizioni opposte. 50 % significa indecisa, vicino al 100 % chiaramente la prima.",
    explain_attribute: [
        "bella foto – brutta foto",
        "nitida – sfocata",
        "buona luce – cattiva luce",
        "ben composta – mal composta",
        "pulita – con rumore",
        "colorata – spenta",
    ],
    explain_models: "Dove viene eseguita ogni IA: DirectML = scheda grafica, CPU = processore. ± indica di quanto la previsione di solito sbaglia.",
    models_intro: "Un’IA valuta la bellezza di ogni foto. Poi puoi ordinare e filtrare secondo quel valore. Cerno impara anche dalle tue stelle cosa ti piace. Tutto gira sul tuo computer, nessuna foto lo lascia.",
    models_details: "Dettagli",
    note_no_embedding: "ancora nessun dato CLIP",
    note_learning: |n, of| format!("in apprendimento – {n} di {of} foto"),
    note_analysing: "analisi in corso…",
    note_no_face: "nessun volto",
    note_faces_too_small: |n| {
        if n == 1 {
            "1 volto, troppo piccolo".to_owned()
        } else {
            format!("{n} volti, troppo piccoli")
        }
    },
    note_needs_clip: "serve il modello CLIP",
    model_missing: "non installato",
    model_downloading: |percent| format!("download {percent:.0} %"),
    model_ready: "pronto",
    model_loading: "caricamento…",
    model_removing: "rimozione…",
    model_failed: "errore",
    model_faces: "Volti",
    model_personal: "Previsione",
    taste_trained: |n, error| format!("{n} foto, ±{error:.1} ★"),
    taste_photos: |n| format!("{n} foto"),
    taste_untrained: "non ancora addestrato",
    exiftool_found: |version, downloaded| {
        let from = if downloaded {
            "scaricato da Cerno"
        } else {
            "installato"
        };
        if version.is_empty() {
            from.to_owned()
        } else {
            format!("{version} · {from}")
        }
    },
    exiftool_absent: "mancante",
    exiftool_bundled: |version| {
        if version.is_empty() {
            "incluso".to_owned()
        } else {
            format!("{version} · incluso")
        }
    },
    exiftool_install_with: "Installalo con questo comando in un terminale:",
    exiftool_old_state: |version| format!("{version}: troppo vecchio (serve 12.24 o successivo)"),
    exiftool_downloading: |percent| format!("download in corso … {percent:.0} %"),
    btn_exiftool: |size| format!("Scarica ExifTool ({size})"),
    exiftool_outdated: |version, newer| {
        format!("{version} · scaricato da Cerno – disponibile la {newer}")
    },
    btn_exiftool_update: |newer, size| format!("Scarica ExifTool {newer} ({size})"),
    exiftool_update_hint: |version, newer| {
        format!(
            "È disponibile ExifTool {newer} (Cerno usa la {version}): Impostazioni (Ctrl+,) › Dati."
        )
    },
    taste_sources: |stars, rejected| {
        format!(
            "Appresa da {stars} foto con stelle e {rejected} rifiutate – le foto rifiutate contano come 0 ★, quelle eliminate per niente."
        )
    },
    btn_reset_taste: "Reimposta la previsione",
    btn_delete_models: "Elimina modelli",
    index_label: "Indice",
    btn_check_index: "Controlla e compatta",
    check_index_tooltip: "Controlla l'indice, ne conserva una copia (cerno-backup.db) e libera lo spazio inutilizzato. Le foto non vengono toccate.",
    index_in_memory: "Non è stato possibile aprire l'indice: Cerno funziona senza.",
    index_checking: "Controllo …",
    index_repairing: "Riparazione …",
    confirm_repair_index_title: "Indice danneggiato",
    btn_repair_index: "Ripara",
    index_repaired: "Indice riparato. Il file danneggiato resta accanto, nella cartella dei dati.",
    index_compacted: |before, after| {
        format!("Indice integro · {before} → {after} · copia: cerno-backup.db")
    },
    confirm_repair_index_text: |n| {
        format!(
            "Il controllo ha trovato {n} errori nell'indice; non è stato compattato nulla. Ripara ne conserva prima una copia (cerno-backup.db), poi ricostruisce l'indice da tutto ciò che è ancora leggibile. Il file danneggiato resta accanto. Poi Cerno indica cosa non è stato possibile leggere."
        )
    },
    index_repaired_lost: |tables| {
        format!(
            "Indice riparato, ma non tutto era leggibile: {tables}. Il file danneggiato resta accanto, nella cartella dei dati."
        )
    },
    index_failed: |err| {
        format!("Manutenzione dell'indice non riuscita, l'indice è invariato: {err}")
    },
    models_deleted: "Modelli eliminati",
    models_downloaded: "Modelli scaricati: ora viene calcolata l'estetica",
    download_failed: |err| {
        format!("Download non riuscito: {err}. Un nuovo tentativo riprende da dove si era fermato")
    },
    exiftool_ready: "ExifTool è pronto: ora stelle e colori vengono salvati",
    exiftool_failed: |err| {
        format!("Impossibile scaricare ExifTool: {err}. Un nuovo tentativo riprende da lì")
    },
    copy_path: "Copia percorso",
    path_copied: "Percorso copiato",
    confirm_reset_taste_title: "Reimpostare la previsione?",
    confirm_reset_taste_text: "Cerno dimenticherà ciò che ha imparato dalle tue stelle e dalle foto rifiutate. Le stelle nei file foto restano invariate.",
    confirm_delete_models_title: "Eliminare i modelli scaricati?",
    confirm_delete_models_text: |size| {
        format!(
            "Rimuove dal disco i file dei modelli scaricati ({size}). I punteggi salvati restano nel database; i modelli possono essere scaricati di nuovo."
        )
    },

    cmd_rotate_ccw: "Ruota di 90° a sinistra",
    cmd_rotate_cw: "Ruota di 90° a destra",
    cmd_crop: "Ritaglia e raddrizza",
    cmd_undo: "Annulla modifica",
    edit_not_jpeg: "Raddrizza, ritaglio, rotazione e Ctrl+Z solo per JPEG.",
    video_play_hint: "Riproduci (Spazio)",
    video_play_pause: "Riproduci / pausa (Spazio)",
    video_mute: "Audio sì / no",
    video_volume: "Volume (↑ ↓)",
    video_volume_live: "Volume",
    video_no_zoom: "I video non si ingrandiscono",
    video_no_compare: "I video non si possono confrontare",
    video_no_sound: "Nessun audio: Cerno non ha trovato un'uscita audio; il video viene riprodotto senza suono",
    video_play_failed: |err| format!("Impossibile riprodurre il video: {err}"),
    edit_writing: "Scrittura della foto…",
    edit_cancelled: "È visualizzata un'altra foto – modifica annullata",
    busy_editing: "La modifica è ancora aperta – Invio applica, Esc annulla",
    busy_copying: "La foto è in fase di copia – di nuovo possibile tra poco",
    busy_moving: "La foto è in fase di spostamento",
    busy_renaming: "In fase di rinomina",
    busy_repairing: "L'indice è in riparazione – di nuovo possibile tra un momento",
    full_unavailable: "Anteprima – non è stato possibile leggere la risoluzione piena",
    busy_deleted: "Foto eliminata: rimettila prima a posto (Ctrl+Z)",
    edit_needs_index: "La modifica richiede l'indice, che non è stato possibile aprire",
    exiftool_missing: "Stelle, colori e modifiche richiedono ExifTool: Impostazioni (Ctrl+,) › Dati",
    exiftool_too_old: "L'ExifTool installato è troppo vecchio (serve 12.24 o successivo): Impostazioni (Ctrl+,) › Dati",
    exiftool_loading: "Download di ExifTool in corso: tra poco si potranno assegnare stelle e colori",
    exiftool_install: |command| {
        match command {
        Some(command) => format!("Stelle, colori e modifiche richiedono ExifTool. Installalo con: {command}"),
        None => "Stelle, colori e modifiche richiedono ExifTool. Installalo con il gestore di pacchetti (pacchetto «exiftool» o «perl-image-exiftool»).".to_owned(),
    }
    },
    edit_reencoded: "JPEG ricodificato – Ctrl+Z ripristina l'originale.",
    undo_done: "Originale ripristinato",
    undo_nothing: "Nessun originale conservato per questa foto",
    undo_mark_row: |what, name| format!("Annulla {what} – {name}"),
    undo_what_stars: "le stelle",
    undo_what_reject: "il rifiuto",
    undo_what_colour: "il colore",
    undo_what_edit: "la modifica",
    undo_what_rename: "rinomina",
    undo_what_pin: "fissaggio",
    undo_mark_done: |name, value| format!("Annullato – {name}: {value}"),
    cmd_restore: "Rimetti a posto",
    restored: |n, renamed, name| match (n, renamed) {
        (1, 0) => format!("Rimessa a posto: {name}"),
        (1, _) => format!("Rimessa a posto come {name}: il nome era già usato"),
        (n, 0) => format!("{n} foto rimesse a posto"),
        (n, r) => format!("{n} foto rimesse a posto, {r} con un nuovo nome"),
    },
    restore_failed: |n, name, err| {
        format!("Impossibile rimettere a posto {n} foto – {name}: {err}")
    },
    deleted_mark: "Eliminata",
    faces_loading: "Ricerca dei volti…",
    faces_unknown: "Non ancora analizzata: i volti arriveranno.",
    faces_none: "Nessun volto rilevato",
    faces_only_small: "Solo volti piccoli: troppo piccoli per giudicare",
    faces_zoom_hint: "Clic per ingrandire questo volto",
    faces_grid_hint: "Un clic o il suo numero (1–9) ingrandisce un volto · ← → cambia foto · Esc chiude",
    cmd_face_grid: "Tutti i volti in grande",
    raw_preview_fact: "Anteprima RAW",
    preview_word: "anteprima",
    edit_failed: |detail| format!("Non scritto: {detail}"),
    edit_hint_crop: "Rotella o , . ruota · frecce spostano · +/− dimensione · A: proporzioni · X: orizzontale/verticale · Maiusc più fine · Invio applica, Esc annulla",
    ratio_original: "Originale",
    crop_landscape: "Orizzontale",
    crop_portrait: "Verticale",

    help_title: "Aiuto",
    help_intro: "Cerno mostra subito le tue foto e ti aiuta a fare una selezione. Stelle e colori finiscono nel file della foto, senza cambiarne la data; tutto il resto resta nel database di Cerno.",
    help_drop: "o trascinala sulla finestra · Ctrl+O",
    help_close: "Esc, H o F1 chiude questa pagina",
    help_tab_keys: "Scorciatoie",
    help_tab_tips: "Suggerimenti",
    help_pages_hint: "←/→ cambia pagina",
    settings_about: "Informazioni",
    help_tab_pad: "Gamepad",
    pad_intro: "Cerno riconosce da solo un gamepad USB o Bluetooth. I nomi sono quelli del gamepad Xbox; sugli altri conta il posto del pulsante (PlayStation: ✕ = A, ○ = B, □ = X, △ = Y).",
    pad_labels: [
        ["LT", "Foto precedente", "tenuto premuto, continua"],
        ["LB", "Confronta", "sì / no"],
        [
            "Stick sinistro",
            "Scorri ← →",
            "nella griglia anche le righe ↑ ↓",
        ],
        ["Croce", "2 · 3 · 4 · 5 stelle", "di nuovo: senza stelle"],
        ["Back", "Annulla", "l'ultima azione, anche un'eliminazione"],
        ["RT", "Foto successiva", "tenuto premuto, continua"],
        ["RB", "Griglia", "sì / no"],
        ["Y", "Fissa", "di nuovo: sblocca"],
        ["B", "Indietro", "ovunque, come Esc"],
        ["A", "Entra", "100 %, apri la foto, scegli"],
        ["X", "Rifiuta", "di nuovo: togli il rifiuto"],
        ["Stick destro", "Spostati", "nella foto ingrandita"],
        ["Start", "Menu rapido", "elimina, schermo intero, pulsanti"],
    ],
    pad_buttons: "Mostra i pulsanti",
    pad_choose: "scegli",
    pad_close: "indietro",
    pad_notes: [
        "Poco dopo le stelle o un rifiuto arriva la foto successiva; fino ad allora la valutazione si può cambiare. «Gamepad: avanti dopo un segno» nelle impostazioni lo disattiva. Una sola stella si dà con la tastiera o il mouse.",
        "Dopo l'eliminazione restano 5 secondi per recuperare la foto con B, come sempre.",
        "Nel menu e nella guida lo stick sinistro sposta la selezione. In una domanda A sceglie e B torna indietro; ciò che non si può annullare si conferma solo con mouse o tastiera. Il gamepad è a riposo durante la scrittura e il ritaglio, negli elenchi e quando un'altra finestra è davanti.",
    ],
    about_intro: "Cerno mostra le foto senza attese e aiuta a selezionarle, in locale, senza account né cloud. Software libero: il codice sorgente è aperto.",
    about_version: "Versione",
    about_license: "Licenza",
    about_source: "Codice sorgente",
    about_bugs: "Segnala un problema",
    about_bugs_text: "Qualcosa non funziona? Descrivilo in una issue su GitHub: serve un account GitHub gratuito. Versione e sistema sono già compilati; foto e nomi di file non servono. Se Cerno si è chiuso all'improvviso, allega i file crash.log e cerno.previous.log della cartella dati (sezione Dati). Il registro nomina le cartelle aperte: se vuoi, controllalo prima.",
    about_bug_link: "Segnalalo su GitHub",
    about_open_data: "Apri la cartella dati",
    about_wishes: "Idee",
    about_wishes_text: "Un'idea che renda la selezione con Cerno più semplice o più veloce? Scrivila come proposta, sempre con un account GitHub.",
    about_wish_link: "Proponila su GitHub",
    crash_title: "Cerno si è chiuso in modo inatteso",
    crash_text: "L’ultima volta Cerno si è bloccato.",
    crash_gpu: "L’ultima volta la valutazione IA girava sulla scheda grafica. Questa volta Cerno la calcola sul processore: più lento, ma più sicuro.",
    crash_gpu_always: "Per la seconda volta la valutazione IA girava sulla scheda grafica. D’ora in poi Cerno la calcola sempre sul processore. Si può cambiare in Impostazioni ▸ Modelli di IA.",
    crash_where: "Cosa è successo si trova in crash.log e cerno.previous.log nella cartella dati. Se succede di nuovo, segnalalo in Impostazioni ▸ Informazioni.",
    btn_keep_cpu: "Usa sempre il processore",
    btn_crash_close: "Chiudi",
    cmd_analysis_cpu: "Valutazione IA sul processore",
    analysis_cpu_hint: "Più lento, ma sicuro se il driver grafico si blocca durante la valutazione IA. Vale dal prossimo avvio.",
    analysis_cpu_fixed: "Su Linux Cerno calcola sempre la valutazione IA sul processore.",
    crash_last: |message| format!("Ultimo messaggio: {message}"),
    about_third_party: "Terze parti",
    about_third_party_text: "Cerno usa librerie libere di altri, tra cui libheif e GStreamer con FFmpeg (LGPL), e su richiesta scarica ExifTool e i modelli di estetica (V2.5 sotto AGPL). Le loro licenze accompagnano il programma.",
    about_third_party_link: "Tutte le terze parti e le licenze",
    update_never: "Non ancora controllato.",
    update_checking: "Controllo in corso …",
    update_current: "Cerno è aggiornato.",
    update_failed: "GitHub non è raggiungibile – riprova più tardi.",
    update_newer: |v| format!("Cerno {v} è disponibile."),
    update_check_now: "Controlla ora",
    help_tips: [
        (
            "Selezionare in due passate",
            &[
                "Prima scorrere veloce (Spazio) e rifiutare con X ciò che non va, senza pensarci troppo.",
                "Poi «senza ×» nella barra dei filtri: le rifiutate spariscono, ora valutare da 1 a 5.",
                "Infine barra dei menu (F10) › Cartella intera › «Elimina le rifiutate».",
            ],
        ),
        (
            "Serie e confronto",
            &[
                "Ordinate per data di scatto, le serie restano insieme, la foto più nitida per prima.",
                "C mostra due foto affiancate; A tiene quella a sinistra, D quella a destra, l'altra viene rifiutata.",
                "M mostra solo le foto simili a quella attuale.",
                "Due fotocamere con l'ora diversa: confronta due foto scattate nello stesso momento, poi Pannello dettagli › Modifica › «Allinea la fotocamera destra alla sinistra».",
                "Maiusc+C mostra quattro foto insieme: la cornice è la foto attuale, ↑ ↓ la spostano di una riga.",
            ],
        ),
        (
            "Le foto migliori",
            &[
                "Scegliere «Top 50 foto» nella prima casella della barra dei filtri: Cerno propone le migliori, prima una per serie.",
                "Estetica e nitidezza sotto la foto aiutano a decidere; le stelle le dai tu.",
                "Barra dei menu (F10) › Filtra › Per elenco di file …: incolla i nomi scelti da un cliente – restano solo quelle foto.",
                "Filtra › Per parola chiave …: solo le foto con una delle parole chiave scelte. Mentre scrivi una parola chiave, Cerno propone quelle già in uso.",
            ],
        ),
        (
            "Etichette colore",
            &[
                "In Cerno i colori non hanno un significato fisso. Due letture comuni:",
                "Avanzamento: rosso da controllare · giallo da ritoccare · verde finito · blu esportato",
                "Uso: rosso cliente · giallo social · verde portfolio · blu stampa",
                "6–9 impostano da rosso a blu; la barra dei filtri mostra un colore.",
            ],
        ),
        (
            "Eliminata non è persa",
            &[
                "Le foto eliminate finiscono nella cartella nascosta .originals accanto alle foto.",
                "La casella del cestino nella barra dei filtri le mostra; Ctrl+Z ne rimette a posto una.",
                "Prima del primo raddrizzamento, ritaglio o rotazione Cerno conserva l'originale; Ctrl+Z lo ripristina.",
            ],
        ),
        (
            "La previsione",
            &[
                "Cerno impara dalle tue stelle e dalle foto rifiutate che cosa ti piace; quelle eliminate non contano: spesso era solo una di troppo tra tante simili.",
                "Sulle foto senza stelle mostra la sua stima con stelle appena riempite; darle resta compito tuo.",
                "Ordinate per previsione, vengono prima le foto che probabilmente ti piaceranno.",
            ],
        ),
        (
            "Buono a sapersi",
            &[
                "La rotellina sopra la striscia di miniature scorre le foto; sopra la foto ingrandisce e riduce.",
                "Trascina una cartella sulla finestra per aprirla. Tieni premuto → per scorrere le foto.",
                "Una cartella si riapre sulla foto dove ti eri fermato; Home torna alla prima. Impostazioni › «Riprendere dall'ultima foto» lo disattiva.",
                "Maiusc con 0–9, X, V, S, A o D segna e passa alla successiva; con C, Tab o F fa di più: quattro foto, tutte le barre, tutte le foto.",
                "Nella griglia (F6) ↑ ↓ cambiano riga, + − la dimensione, Invio apre la foto.",
                "Nelle scene (F7) ogni scena inizia una riga; Pag su e Pag giù saltano da una scena all'altra.",
                "Ritaglia e raddrizza (R): la rotella o , e . ruotano la foto, Maiusc più fine. Traccia una cornice o spostala con le frecce, +/− ne cambiano la dimensione, A cambia le proporzioni, X la mette orizzontale/verticale. Invio salva entrambi in una volta.",
                "La barra dei menu (F10 o il pulsante in basso a destra) raccoglie ciò che agisce sulle foto visibili e sulla vista, più le impostazioni – tutto con il mouse. Ciò che agisce su questa foto è nella scheda Modifica dei dettagli (Tab).",
                "Le foto fissate (V) e la selezione (S, Ctrl+A) restano in Cerno; nulla finisce nel file. La selezione termina con la cartella, le foto fissate restano.",
                "Nella modalità filtri (Ctrl+F) 0–9, X, V e S attivano o disattivano solo i filtri – le foto restano come sono.",
                "Nella descrizione, Invio porta il cursore nel campo delle parole chiave.",
            ],
        ),
    ],
    welcome_intro: "Guarda, valuta e scarta le foto senza attese: le stelle finiscono nel file, la sua data resta.",
    welcome_keys: [
        ("←, →", "scorrere"),
        ("1 – 5", "stelle"),
        ("X", "rifiuta"),
        ("Canc", "elimina"),
        ("F10", "menu"),
        ("H", "scorciatoie"),
    ],
    welcome_recent: "Aperte di recente",
    welcome_recent_missing: "Non trovata: manca la cartella o la sua unità",
    setup_title: "Primi passi",
    setup_marks: "Salvare stelle e colori nelle foto",
    setup_marks_why: "Per questo Cerno ha bisogno di ExifTool, uno strumento libero.",
    setup_aesthetics: "Ordinare le foto per bellezza",
    setup_aesthetics_why: |size| {
        format!("Facoltativo. Un’IA sul tuo computer valuta ogni foto. Un solo download di {size}.")
    },
    setup_ready: "Pronto",
    setup_loading: |percent| format!("Download: {percent:.0} %"),
    setup_too_old: "L’ExifTool installato è troppo vecchio, serve la 12.24 o successiva",
    btn_setup_aesthetics: "Scarica la valutazione IA",
    btn_copy_command: "Copia il comando",
    command_copied: "Comando copiato. Incollalo in un terminale ed eseguilo.",
    help_keys: [
        (
            "Sfogliare",
            &[
                ("→, Spazio, Pag giù", "Foto successiva"),
                ("←, Backspace, Pag su", "Foto precedente"),
                ("Home, Fine", "Prima / ultima foto"),
            ],
        ),
        (
            "Valutare e selezionare",
            &[
                ("0 – 5", "Stelle (0: nessuna)"),
                ("6 – 9", "Rosso, giallo, verde, blu"),
                ("X", "Rifiuta"),
                ("V, S, Ctrl+A", "Fissa / seleziona / tutte le mostrate"),
                ("Alt+V, Ctrl+Maiusc+V", "Fissate di tutte / sblocca tutte"),
                ("Maiusc+…", "Idem, poi foto successiva"),
                ("Canc", "Elimina, o la selezione – Esc annulla"),
            ],
        ),
        (
            "Viste",
            &[
                ("F5 – F8", "Foto · griglia · scene · volti"),
                ("Esc", "Torna alla foto"),
                ("F11, T", "Schermo intero / presentazione"),
            ],
        ),
        (
            "Confrontare",
            &[
                ("C, Maiusc+C", "Confronta due / quattro foto"),
                ("Alt+C", "Foto intera e 100 % affiancate"),
                ("A, D", "Tieni sinistra / destra"),
            ],
        ),
        (
            "Zoom e controllo",
            &[
                ("Z, Doppio clic", "Foto intera ↔ 100 %"),
                ("Ctrl+0, Ctrl+1", "Foto intera / 100 %"),
                ("+, −, Rotellina, Trascina", "Ingrandisci / riduci, sposta"),
                ("O", "Controllo: nitidezza, tagli"),
            ],
        ),
        (
            "Pannelli",
            &[
                ("F10, Alt+1", "Barra dei menu"),
                ("F9", "Cartelle nella barra sinistra"),
                ("Ctrl+F9", "Cartelle da tastiera"),
                ("Tab, Alt+2", "Pannello dettagli"),
                ("F, Alt+3", "Barra dei filtri"),
                ("F4, Alt+4", "Striscia di miniature"),
                ("Maiusc+Tab, Alt+0", "Tutti e quattro i pannelli"),
                ("Ctrl+Tab", "Scheda successiva dei dettagli"),
            ],
        ),
        (
            "Filtri",
            &[
                ("Ctrl+F", "Filtri da tastiera"),
                ("Maiusc+F", "Filtro via un momento / di nuovo"),
                ("M", "Foto simili («altre così»)"),
            ],
        ),
        (
            "Modificare",
            &[
                ("R", "Ritaglia e raddrizza"),
                ("Invio, Esc", "Applica / annulla"),
                ("Ctrl+←, Ctrl+→", "Ruota di 90°"),
                ("Ctrl+Z", "Annulla"),
                ("E", "Modifica in un altro programma"),
                ("F2, Maiusc+F2", "Rinomina questa / tutte"),
            ],
        ),
        (
            "Video",
            &[
                ("Spazio", "Riproduci / pausa, anche Live Photo"),
                ("Maiusc+Spazio", "Senza riprodurre, foto successiva"),
                ("Alt+←, Alt+→", "5 s indietro / avanti"),
                (",, .", "Un fotogramma indietro / avanti"),
                ("↑, ↓", "Volume"),
            ],
        ),
        (
            "Altro",
            &[
                ("Ctrl+O", "Apri una cartella"),
                ("Ctrl+U", "Sottocartelle sì / no"),
                ("Ctrl+,", "Impostazioni"),
                ("Ctrl+L", "Lingua"),
                ("F1, H", "Questa guida"),
                ("I", "Informazioni su Cerno"),
                ("Esc", "Torna indietro"),
            ],
        ),
    ],
};
