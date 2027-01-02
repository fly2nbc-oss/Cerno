use super::{DateStyle, Texts};

pub static TEXTS: Texts = Texts {
    date_style: DateStyle::DayMonthYear('/'),
    compass: ["N", "S", "E", "O"],
    size_units: ["Ko", "Mo", "Go"],
    key_ctrl: "Ctrl",
    key_shift: "Maj",
    key_delete: "Suppr",

    sort: |key| format!("Tri : {key}"),
    filter_stars: |n| {
        if n == 1 {
            "1 étoile".to_owned()
        } else {
            format!("{n} étoiles")
        }
    },
    filter_blurry: "Floues",
    filter_blurry_tooltip: "Nettement floues, ou les yeux flous alors qu’autre chose est net",
    filter_duplicate: "Doublons",
    filter_duplicate_tooltip: "Chaque photo sauf le premier chemin identique",
    filter_incomplete: "Incomplètes",
    filter_incomplete_tooltip: "JPEG dont le fichier s'arrête avant la fin de l'image – coupé pendant une copie ou un téléchargement ; la partie manquante est grise",
    filter_people: "Avec des personnes",
    filter_no_people: "Sans personnes",
    filter_people_tooltip: "Repérées à leur visage : les personnes de dos ou toutes petites dans l'image ne comptent pas.",
    filter_deleted: "Supprimées",
    filter_pinned: "Épinglées",
    pins_open_all: "Photos épinglées de tous les dossiers",
    pins_clear_all: "Tout désépingler",
    pin_filter_hint: "Gardé dans Cerno seulement, pas dans le fichier",
    pin_set: "Épinglée – dans Cerno seulement, pas dans le fichier",
    pin_cleared: "Désépinglée",
    cloud_only: "En ligne uniquement – chargée à l'ouverture",
    cloud_loading: "Chargement depuis le cloud …",
    pins_cleared: "Toutes les photos désépinglées",
    pin_fact: "Épinglée",
    cmd_pin: "Épingler",
    cmd_clear_pins: "Tout désépingler",
    cmd_open_pins: "Voir la collection",
    cmd_show: "Diaporama",
    show_hint: "Montre photos et vidéos en plein écran, au rythme de la musique",
    show_photos: "Photos",
    show_from: ["Sélection", "Affichées", "Retenues"],
    show_from_hints: [
        "Les photos sélectionnées que le filtre affiche – toutes passent",
        "Toutes les photos affichées – si la musique est trop courte, Cerno laisse les plus faibles de côté",
        "Les photos retenues de ce dossier – toutes passent",
    ],
    show_music: "Musique",
    show_folder_pick: "Choisir le dossier de musique …",
    show_folder_change: "Changer …",
    show_folder_empty: "Pas de musique dans ce dossier",
    show_drop: "On peut aussi déposer des fichiers de musique ici",
    show_style: "Style",
    show_styles: [
        "Calme", "Noir", "Net", "Glissé", "Poussé", "Calques", "Album", "Pouls",
    ],
    show_style_hints: [
        "Longs fondus, lentement vers les visages",
        "Chaque photo s'éteint au noir, la suivante en sort",
        "Coupes nettes sur la mesure, portraits par deux",
        "Les photos défilent en bande",
        "Sur la mesure, chaque photo pousse la précédente",
        "Deux ou trois photos se construisent ensemble",
        "Des tirages à bord blanc, posés l'un sur l'autre",
        "Coupes rapides sur les temps",
    ],
    show_tempo: "Rythme",
    show_tempos: ["Calme", "Selon la musique", "Vif"],
    show_name: "Titre",
    show_name_hint: "Sur la première photo ; vide : pas de titre",
    show_sound: "Son des vidéos",
    show_sounds: ["Coupé", "Doux"],
    show_sound_hint: "Doux : la musique baisse pendant une vidéo",
    show_no_videos: "Aucune vidéo parmi elles",
    show_start: "Lancer",
    show_listening: "Cerno écoute la musique …",
    show_line: |length, photos, of, videos, all| {
        let photos = if photos == of {
            format!("{photos} photos")
        } else {
            format!("{photos} photos sur {of}")
        };
        match (videos, all) {
            (_, 0) => format!("{length} · {photos}"),
            (1, 1) => format!("{length} · {photos} · 1 vidéo"),
            _ if videos == all => format!("{length} · {photos} · {videos} vidéos"),
            _ => format!("{length} · {photos} · {videos} vidéos sur {all}"),
        }
    },
    show_choose: "Choisir …",
    show_choose_hint: "Ce qui passe dans le diaporama et ce qui reste dehors",
    show_choose_title: "Images du diaporama",
    show_choose_tabs: ["Toutes", "Dedans", "Dehors", "Vidéos"],
    show_choose_auto: "Cerno choisit selon la durée de la musique. Un clic retire une image ou l’ajoute.",
    show_choose_hand: "Choisies par vous : exactement les images claires passent.",
    show_auto: "Choix automatique",
    show_auto_hint: "Cerno choisit de nouveau, selon la musique",
    show_done: "Terminé",
    show_choose_keys: "Clic ou Espace : dedans ou dehors · Maj + clic : jusqu’ici · Entrée termine",
    show_reasons: [
        "Rejetée",
        "Probablement floue",
        "Fichier incomplet",
        "Doublon",
        "Série : une autre est meilleure",
        "Musique trop courte",
        "À la main",
    ],
    show_suggest: |name, length, all| {
        if all {
            format!("Avec « {name} » ({length}), toutes les bonnes passent")
        } else {
            format!("Avec « {name} » ({length}), plus de photos passent")
        }
    },
    show_add: "Ajouter",
    show_rounds: |n| format!("La musique passe {n} fois pour que toutes tiennent"),
    show_online: |n| format!("{n} en ligne seulement – absentes"),
    show_unplayable: "Illisible",
    show_silent: "Aucune sortie audio – le diaporama passe sans musique",
    show_keys: "Entrée lance · Espace fait écouter · ← → style · Échap ferme",
    show_end: "Terminer (Échap)",
    show_hear: "Voir avec la musique",
    show_hear_off: "Couper le son",
    show_hear_none: "Aucune musique cochée",
    show_search: "Chercher …",
    show_export: "Exporter …",
    show_export_hint: "Enregistrer en vidéo (E)",
    export_title: "Diaporama en vidéo",
    export_name: "Nom",
    export_folder: "Dossier",
    export_size: "Taille",
    export_size_hints: [
        "Petit, pour envoyer",
        "Pour téléviseurs et projecteurs",
        "Pour téléviseurs 4K, gros fichier",
    ],
    export_codec: "Format",
    export_codec_hints: [
        "Lisible partout",
        "Fichier plus petit ; illisible sur certains appareils anciens et navigateurs",
    ],
    export_no_codec: "Ce système n’a pas d’encodeur pour ce format",
    export_no_encoder: "Ce système n’a pas d’encodeur vidéo",
    export_line: |length, fps, size| {
        format!("{length} · {fps} images par seconde · environ {size}")
    },
    export_rights: "Pour la publier, il faut les droits de la musique. Les morceaux de Cerno sont libres.",
    export_start: "Exporter",
    export_back: "Retour",
    export_reveal: "Voir la dernière vidéo",
    export_progress: |percent, left| match left {
        Some(left) => format!("{percent} % · encore {left}"),
        None => format!("{percent} %"),
    },
    export_goes_on: "L’export continue en arrière-plan. Vous pouvez regarder et noter des photos pendant ce temps.",
    export_cancel: "Annuler l’export",
    export_stopping: "arrêt …",
    export_done: |name, size, dir| format!("Diaporama enregistré : {name} ({size}) dans {dir}"),
    export_cancelled: "Export annulé",
    export_failed: |err| format!("Le diaporama n’a pas pu être enregistré : {err}"),
    export_quit_title: "Export en cours",
    export_quit_text: "Si vous quittez, Cerno annule l’export du diaporama. La vidéo ne sera pas enregistrée.",
    export_quit_no: "Continuer l’export",
    busy_exporting: "Fait partie d’un diaporama en cours d’export",
    pins_title: "Photos épinglées",
    pins_hint: "Photos épinglées de tous les dossiers – ouvrir un dossier termine la collection",
    pins_folder_only: "Seulement dans un dossier, pas dans les photos épinglées",
    pins_none: "Aucune photo épinglée",
    confirm_clear_pins_title: "Tout désépingler ?",
    confirm_clear_pins_text: |n| {
        if n == 1 {
            return "Une photo est épinglée. L'épingle s'en va, la photo et ses étoiles restent."
                .to_owned();
        }
        format!(
            "{n} photos de tous les dossiers sont épinglées. Les épingles s'en vont, les photos et leurs étoiles restent."
        )
    },
    btn_clear_pins: "Tout désépingler",
    filter_deleted_tooltip: "Photos supprimées de ce dossier. Elles se trouvent dans le dossier caché .originals – Ctrl+Z en remet une en place.",
    filter_deleted_none: "Aucune photo supprimée dans ce dossier",
    filter_hide_rejected: "Masquer les rejetées",
    filter_without: "sans",
    filter_hide_rejected_tooltip: "Les photos rejetées disparaissent, toutes les autres restent. × montre au contraire seulement les rejetées.",
    menu_name_list: "Par liste de fichiers …",
    name_list_title: "Filtrer par liste de fichiers",
    name_list_intro: "Coller les noms de fichiers ou numéros choisis par un client – un par ligne, ou séparés par des virgules ou des points-virgules. Casse et extension sont sans importance ; un numéro trouve les chiffres qui terminent un nom.",
    name_list_hint: "IMG_0345, IMG_0351 …",
    name_list_missing: "Introuvables :",
    name_list_ambiguous: "Dans plusieurs dossiers (tous pris) :",
    name_list_apply: "Appliquer",
    name_list_chip_tooltip: "Seulement les photos de la liste collée – un clic les montre toutes",
    name_list_found: |found, total| format!("{found} sur {total} trouvés"),
    name_list_chip: |found, total| format!("Liste {found}/{total}  ×"),
    menu_keywords: "Par mot-clé …",
    keywords_title: "Filtrer par mot-clé",
    keywords_intro: "Seulement les photos ayant l'un des mots-clés choisis – ou aucun. Le nombre indique combien de photos du dossier l'ont.",
    keywords_search_hint: "Chercher un mot-clé …",
    keywords_none: "Sans mot-clé",
    keywords_empty: "Les photos de ce dossier n'ont pas encore de mots-clés.",
    keywords_unread: |n| {
        if n == 1 {
            "1 photo n'est pas encore lue ; ses mots-clés manquent ici.".to_owned()
        } else {
            format!("{n} photos ne sont pas encore lues ; leurs mots-clés manquent ici.")
        }
    },
    keywords_chip: |label| format!("Mot-clé : {label}  ×"),
    keywords_chip_tooltip: |names| {
        format!("Seulement les photos avec : {names} – un clic les montre toutes")
    },
    align_camera_hint: "Décale l'heure de prise de vue de toutes les photos de l'appareil de droite dans ce dossier, pour que la photo de droite ait été prise au même moment que celle de gauche. Seulement dans l'index – les fichiers gardent leur heure.",
    align_needs_compare: "Comparer d'abord deux photos d'appareils différents (C)",
    align_no_time: "Il manque l'appareil ou l'heure de prise de vue à l'une des deux photos",
    align_same_camera: "Les deux photos viennent du même appareil",
    menu_camera_time: "Heure de l'appareil …",
    camera_time_title: "Heure de l'appareil",
    cmd_rename: "Renommer …",
    cmd_rename_all: "Renommer …",
    rename_title: "Renommer",
    rename_all_title: |n| {
        if n == 1 {
            "Renommer 1 photo".to_owned()
        } else {
            format!("Renommer {n} photos")
        }
    },
    rename_patterns: [
        "Standard",
        "Dropbox / OneDrive",
        "Android / Samsung",
        "Date, texte, compteur",
    ],
    rename_name: "Nouveau nom",
    rename_text: "Texte",
    rename_no_time: "Pas d'heure de prise de vue – saisissez un nom",
    rename_keeps: "garde son nom (pas d'heure de prise de vue)",
    rename_unchanged: "porte déjà ce nom",
    rename_apply: "Renommer",
    rename_keys: "↑ ↓ ou F1 – F4 choisir · Entrée renomme · Échap annule",
    rename_empty: "Le nom est vide",
    rename_bad_char: |c| format!("« {c} » est interdit dans un nom de fichier"),
    rename_reserved: "Windows se réserve ce nom",
    rename_ending: "Pas de point ni d'espace à la fin",
    rename_too_long: "Le nom est trop long",
    rename_taken: "Un autre fichier porte ce nom",
    rename_nothing: "Aucune photo ne change de nom",
    rename_count: |n, total| format!("{n} photos sur {total} changent de nom"),
    rename_done: |done, skipped, name, err| {
        let mut text = format!("{done} renommées, {skipped} ignorées");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    camera_time_intro: "Si l'horloge d'un appareil était fausse, un décalage déplace l'heure de prise de vue de toutes ses photos dans ce dossier – pour le tri par date de prise de vue, les séries et l'affichage. Seulement dans l'index ; les fichiers gardent leur heure.",
    camera_time_reset: "Réinitialiser",
    camera_time_invalid: "Décalage au format +h:mm:ss ou −h:mm:ss, p. ex. +1:30:00",
    camera_time_apply: "Appliquer",
    camera_time_none: "Aucune photo avec appareil et heure de prise de vue dans ce dossier pour l'instant.",
    camera_time_applied: "Heure de l'appareil appliquée",
    camera_aligned: |camera, offset| {
        format!("{camera} : heure de prise de vue décalée de {offset}")
    },
    camera_time_photos: |n| {
        if n == 1 {
            "1 photo".into()
        } else {
            format!("{n} photos")
        }
    },
    camera_time_tooltip: |taken, offset| {
        format!("Heure de l'appareil {taken} – décalée de {offset}")
    },
    cmd_pairs: "RAW+JPG comme une seule photo",
    pairs_hint: "Un RAW et un JPG du même nom apparaissent comme une seule photo – le JPG est affiché. Étoiles, couleur et description vont dans les deux fichiers, copier, déplacer et supprimer les prennent tous les deux ; les retouches ne modifient que le JPG.",
    cmd_update_check: "Mises à jour : voir chaque jour",
    update_check_hint: "Une requête par jour à GitHub – rien sur vous ni sur vos photos. Rien n'est téléchargé ni installé ; les modèles et ExifTool ne le sont que si vous le demandez.",
    update_available: |v| format!("Cerno {v} est disponible – Réglages (Ctrl+,)"),
    cmd_update_download: |v| format!("Télécharger Cerno {v} …"),
    update_ask_title: "Rechercher les mises à jour ?",
    update_ask_text: "Cerno doit-il vérifier une fois par jour s'il existe une nouvelle version ? Rien sur vous ni sur vos photos n'est envoyé. Vous pourrez le changer plus tard dans les Réglages.",
    btn_update_yes: "Oui",
    btn_update_no: "Non",
    pairs_on: "RAW+JPG apparaissent comme une seule photo",
    pairs_off: "RAW et JPG apparaissent séparément",
    pair_badge: "RAW+JPG",
    cmd_live_pairs: "Live Photos comme une photo",
    live_pairs_hint: "Une image d'iPhone et le court MOV du même nom sont une photo : marques dans l'image, copier, déplacer et supprimer prennent les deux, Espace lit le mouvement",
    live_on: "Live Photos comme une photo",
    live_off: "Image et clip d'une Live Photo séparés",
    cmd_resume: "Reprendre à la dernière photo",
    resume_setting_hint: "Un dossier se rouvre sur la dernière photo affichée ; rien n'est écrit dans les photos",
    resume_on: "Les dossiers s'ouvrent sur la dernière photo",
    resume_off: "Les dossiers s'ouvrent sur la première photo",
    resume_notice: |name, at, total| {
        format!("Reprise à {name} ({at} sur {total}) – Début pour revenir au début")
    },
    live_badge: "LIVE",
    live_note: "Live Photo – Espace lit le mouvement",
    pair_edit_jpeg_only: "Ne modifie que le JPG – le RAW reste intact.",
    pair_raw_marks: |marks| format!("RAW : {marks}"),
    filter_clear: "Tout afficher",
    media_all: "Photos et vidéos",
    media_photos: "Photos seulement",
    media_videos: "Vidéos seulement",
    media_no_videos: "Ce dossier ne contient pas de vidéos",
    camera_all: "Tous les appareils",
    camera_tooltip: "Seulement les photos d’un appareil – deux boîtiers du même modèle séparés quand les photos indiquent leur numéro de série. Les vidéos n’ont en général pas de données d’appareil et sont alors écartées. Pour ce dossier seulement.",
    camera_one: "Toutes les photos de ce dossier viennent d’un seul appareil",
    camera_none: "Pas encore de données d’appareil – l’analyse les lit dans les photos",
    top_photos: |n| format!("Top {n} photos"),
    top_purposes: [
        "Temps forts",
        "Aperçu",
        "Diaporama",
        "Livre photo",
        "Galerie",
    ],
    top_tooltip: "Photos, vidéos ou les deux – ou seulement les meilleures photos, selon vos étoiles (sinon la prédiction), l'esthétique et la netteté, la meilleure de chaque série d'abord. Les photos rejetées ou floues et les doublons ne comptent pas. La sélection reste jusqu'à ce qu'un filtre change ou que vous choisissiez « Actualiser l'ordre ». Rien n'est modifié dans les photos.",
    bulk_delete_top: "Pas avec Top – ce sont les meilleures photos",
    top_only_deleted: "Pas tant que seul « Supprimées » est coché – les photos supprimées ne sont jamais parmi les meilleures",
    deleted_with_top: "Pas avec Top – les photos supprimées ne sont jamais parmi les meilleures",
    filter_similar: "≈ Semblables",
    filter_mode_hint: "←/→ choisir · Espace : cocher ou ouvrir · 0–9, X, V, S cocher · Retour arrière : tout afficher · Esc : terminé",
    folder_mode_hint: "↑/↓ choisir · →/← déplier/replier · Entrée : ouvrir · Alt+↑ : dossier parent · Esc : terminé",
    filter_mode_name: "Filtres au clavier",
    filter_similar_to: |name| format!("≈ comme {name}"),
    menu_similar_to: |name| format!("Semblables à {name}"),
    similar_tooltip: |percent| {
        format!(
            "Seulement les photos qui ressemblent à la photo actuelle (dès {percent:.0} %) – touche M"
        )
    },
    similar_fact: |percent| format!("Ressemblance {percent:.0} %"),
    similar_needs_model: "Les photos semblables ont besoin du modèle d'esthétique (CLIP)",
    similar_not_analysed: "Cette photo n'est pas encore analysée",
    similar_none: |percent| format!("Aucune photo semblable (dès {percent:.0} %)"),
    refresh_order: "Actualiser l'ordre",
    refresh_order_tooltip: "De nouveaux scores ont été calculés depuis le tri et le filtrage",
    analyzing_progress: |done, total| format!("Analyse {done} / {total}"),
    enable_aesthetics: "Activer l'esthétique…",
    enable_aesthetics_tooltip: |size| {
        format!("Télécharge une seule fois les modèles d'image pour l'esthétique ({size})")
    },
    add_v25: "Charger V2.5…",
    add_v25_tooltip: |size| {
        format!(
            "Télécharge une seule fois le second modèle d'esthétique (SigLIP + V2.5, {size}) – l'esthétique devient la moyenne des deux modèles"
        )
    },
    downloading_model: |percent| format!("Téléchargement du modèle {percent:.0} %"),
    aesthetics_loading: "Esthétique : chargement du modèle…",
    aesthetics_failed: "Esthétique : échec",

    sort_name: "Nom",
    sort_rating: "Étoiles",
    sort_aesthetics: "Esthétique",
    sort_personal: "Prédiction",
    sort_sharpness: "Netteté",
    sort_taken: "Date de prise",
    filter_unrated: "Sans étoiles",

    filter_rejected: "Rejetées",
    selection_delete: "Supprimer",
    bulk_copy: "Copier vers …",
    bulk_move: "Déplacer vers …",
    bulk_delete: "Supprimer",
    bulk_delete_hint: "Toutes les photos que le filtre affiche. Après 5 secondes, elles vont dans le dossier caché .originals à côté d'elles – rien n'est supprimé définitivement, Esc les ramène.",
    filter_selected: "Sélectionnées",
    selection_hint: "Ctrl+clic sélectionne une photo ou la retire, Maj+clic une plage, un cadre tracé à la souris dans la grille ou les scènes toutes les photos qu'il touche, S la photo actuelle, Ctrl+A toutes les photos affichées. Tant que des photos sont sélectionnées, copier, déplacer, supprimer (Suppr aussi) et renommer toutes les photos affichées ne prennent qu'elles ; F2 renomme toujours la photo à l'écran. La sélection dure jusqu'à l'ouverture d'un autre dossier ; elle n'est enregistrée nulle part.",
    selection_none: "Aucune photo sélectionnée",
    selection_all_hidden: "Le filtre masque toutes les photos sélectionnées",
    drop_card_open: "Fermez d'abord ce qui est ouvert (Échap), puis déposez de nouveau le dossier sur la fenêtre",
    selection_cleared: "Sélection effacée",
    selection_deleted: "Une photo supprimée ne peut pas être sélectionnée",
    selection_clear_tooltip: "Un clic ou Échap efface la sélection",
    sel_bulk_hint: "Les photos sélectionnées que le filtre affiche. Celles qu'il masque ne sont pas touchées. Sans sélection, la ligne prend toutes les photos affichées.",
    cmd_select_all: "Tout sélectionner",
    cmd_clear_selection: "Effacer la sélection",
    cmd_pin_selection: "Épingler",
    selected_count: |n, hidden| {
        let s = if n == 1 { "" } else { "s" };
        if hidden == 0 {
            format!("{n} sélectionnée{s}")
        } else {
            format!(
                "{n} sélectionnée{s} · {hidden} masquée{}",
                if hidden == 1 { "" } else { "s" }
            )
        }
    },
    selection_pinned: |n| {
        if n == 1 {
            "1 photo épinglée".to_owned()
        } else {
            format!("{n} photos épinglées")
        }
    },
    delete_rejected_hint: "Toutes les photos rejetées du dossier, même celles que le filtre masque. Après 5 secondes, elles vont dans le dossier caché .originals – rien n'est supprimé définitivement.",
    bulk_restore: "Restaurer les supprimées",
    bulk_restore_hint: "Toutes les photos supprimées que montre le filtre retournent dans leur dossier. Si le nom y est déjà pris, la photo reçoit un numéro – rien n'est écrasé.",
    photos_shown: |shown, total| format!("{shown} sur {total} photos"),
    photos_count: |n| format!("{n} {}", if n == 1 { "photo" } else { "photos" }),
    photos_badge_tooltip: "Le nombre de photos que le filtre affiche – « Photos affichées » de la barre de menu agit sur exactement celles-ci.",
    filtered_position: |pos, shown, total| format!("{pos} / {shown} sur {total}"),
    filtered_hint: |key| {
        format!(
            "Un filtre masque des photos. Cliquez ou appuyez sur F pour afficher la barre de filtres, sur {key} pour le désactiver un instant."
        )
    },
    filter_aside_set: |key| {
        format!("Filtre désactivé – toutes les photos s'affichent. {key} le rétablit.")
    },
    filter_aside_mark: |key| format!("Filtre désactivé – {key}"),
    filter_aside_hint: |key| {
        format!(
            "Le filtre est mis de côté : toutes les photos s'affichent. Cliquez ou appuyez sur {key} pour le rétablir."
        )
    },
    filter_aside_none: |key| format!("Aucun filtre actif – {key} n'a rien à désactiver."),
    filter_aside_opened: |name, key| {
        format!("Filtre désactivé un instant pour afficher {name} – {key} le rétablit.")
    },
    unsaved_fact: |n| {
        if n == 1 {
            "1 marque non enregistrée".to_owned()
        } else {
            format!("{n} marques non enregistrées")
        }
    },
    unsaved_tooltip: "Cerno n'a pas pu les écrire dans les fichiers et réessaie. Cliquez pour voir lesquelles et pourquoi.",
    unsaved_text: "Cerno n'a pas pu écrire les marques de ces photos dans leurs fichiers. Il réessaie de lui-même – ou maintenant, par exemple après avoir fermé le programme qui garde un fichier ouvert.",
    unsaved_exit_text: "Si vous quittez maintenant, elles sont perdues : les fichiers gardent ce qu'ils avaient.",
    unsaved_more: |n| format!("… et {n} de plus"),
    unsaved_retrying: "Nouvel essai…",
    unsaved_all_saved: "Toutes les marques sont enregistrées.",
    label_red: "Rouge",
    label_yellow: "Jaune",
    label_green: "Vert",
    label_blue: "Bleu",
    label_purple: "Violet",
    meter_aesthetics_tooltip: "Esthétique : moyenne de LAION et V2.5 sur une échelle fixe. Une photo a la même valeur dans chaque dossier, comme pour la netteté.\nValeurs séparées : panneau des détails (Tab)",
    meter_sharpness: "Netteté",
    eyes_soft: "yeux flous",
    eyes_soft_tooltip: "Yeux flous : le plus grand visage est flou – la mise au point est ailleurs, ou il a bougé.",
    probably_blurry: "sans doute floue",
    incomplete_fact: "Fichier incomplet",
    incomplete_tooltip: "Le fichier s'arrête avant la fin de l'image – la partie manquante est grise. Vérifiez l'original, par exemple sur la carte mémoire.",
    analyzing: "Analyse en cours…",
    saving: "Enregistrement…",
    auto_advance_on: "Avance auto",
    series_position: |index, len| format!("Série {index} / {len}"),
    duplicate_of: |name| format!("Doublon de {name}"),
    rejected: "Rejetée",
    filmstrip_video: "Vidéo",
    star_tooltip: |n| format!("{n} ★ – touche {n}"),
    personal_hint: |stars| {
        format!(
            "Prédiction : {stars:.1} ★ – les étoiles que Cerno pense que vous donneriez. Pas encore votre note"
        )
    },
    zoom: |percent| format!("Zoom {percent:.0} %"),
    zoom_preview: |percent| format!("Zoom {percent:.0} % de l'aperçu"),
    small_preview_tooltip: |px| {
        format!(
            "Aperçu de {px} px seulement – trop petit pour juger la netteté ; photographier en RAW+JPG"
        )
    },
    digital_zoom: |ratio| format!("Zoom numérique {ratio:.1}×"),
    button_toolbar: "Barre de filtres",
    button_details: "Panneau de détails",
    button_filmstrip: "Pellicule",
    button_help: "Aide",
    view_photo: "Photo",
    view_grid: "Grille",
    view_scenes: "Scènes",
    view_faces: "Visages",
    faces_video: "Les vidéos ne sont pas analysées pour les visages",
    filmstrip_in_grid: "Inutile dans la grille – F5 revient à la photo",
    grid_no_date: "sans date",
    filmstrip_in_scenes: "Inutile dans les scènes – F5 revient à la photo",
    sort_in_scenes: "La vue par scènes suit toujours la date de prise – ce tri revient en dehors",
    scene_untimed: "Sans heure de prise de vue",
    scene_singles: "Photos isolées",
    faces_button: |n| {
        if n == 1 {
            "Afficher 1 visage en grand (F8)".to_owned()
        } else {
            format!("Afficher {n} visages en grand (F8)")
        }
    },
    button_side_bar: "Barre de menu",
    bar_rotate: "Pivoter",
    bar_colour: "Couleur",
    bar_stars: "Étoiles",
    bar_align_camera: "Caler les appareils",
    bar_overlay_sharpness: "Netteté",
    bar_overlay_exposure: "Exposition",
    bar_none_rejected: "Aucune photo du dossier n'est rejetée.",
    bar_none_deleted: "Aucune photo supprimée affichée : la case corbeille de la barre de filtres les montre.",
    button_language: |name| format!("Langue : {name}"),

    cmd_fullscreen: "Plein écran",
    cmd_compare: "Comparer",
    cmd_quad: "Vue à quatre",
    cmd_zoom: "Vue à 100 %",
    cmd_split: "Divisée : entière, 100 %",
    menu_overlay: "Contrôle",
    overlay_off: "Désactivé",
    overlay_sharpness: "Contours nets",
    overlay_exposure: "Hautes lumières et ombres écrêtées",
    overlay_fact_sharpness: "Contrôle : netteté",
    overlay_fact_exposure: "Contrôle : exposition",
    overlay_hint_sharpness: "Netteté : le violet marque les contours les plus nets de la photo",
    overlay_hint_exposure: "Exposition : rouge = brûlé, bleu = bouché",
    overlay_hint_off: "Contrôle désactivé",
    overlay_show_on_photo: "Afficher sur la photo (O)",
    cmd_reject: "Rejeter",
    cmd_delete_rejected: "Supprimer les rejetées",
    cmd_auto_advance: "Avancer après une marque",
    cmd_pad_advance: "Manette : avancer après une marque",
    pad_advance_hint: "Les étoiles et le rejet à la manette passent à la photo suivante, comme la touche avec Maj",
    pad_none: "Aucune manette connectée",
    pad_found: "Manette reconnue : les gâchettes et le stick gauche font défiler, la croix donne 2 à 5 étoiles, X rejette, Start en montre plus",
    cmd_subfolders: "Inclure les sous-dossiers",
    subfolders_on: "Sous-dossiers inclus",
    subfolders_off: "Ce dossier seulement, sans sous-dossiers",
    menu_view: "Affichage",
    menu_external: "Modifier ailleurs",
    external_other: "Autre programme …",
    external_chooser: "« Ouvrir avec » du système …",
    external_default: "Ouvrir avec le programme par défaut",
    reveal_explorer: "Afficher dans l'Explorateur",
    reveal_file_manager: "Afficher dans le gestionnaire de fichiers",
    external_pick_title: "Choisir un programme pour modifier",
    external_opened: |name| {
        format!(
            "Ouvert dans {name} – après l'enregistrement, Cerno affiche la nouvelle version ; l'original reste dans .originals"
        )
    },
    external_reloaded: |name| format!("{name} a été enregistré ailleurs – rechargé"),
    external_failed: |err| format!("Pas ouvert : {err}"),
    menu_language: "Langue",
    menu_models: "Modèles d'IA",
    settings_general: "Général",
    settings_photos: "Photos",
    settings_marking: "Notation",
    settings_data: "Données",
    auto_advance_hint: "Après des étoiles, une couleur ou un rejet, la photo suivante arrive aussitôt, sans Maj",
    exiftool_explain: "ExifTool écrit étoiles, couleurs, commentaires et mots-clés dans les photos.",
    data_folder: "Dossier de données",
    models_folder: "Dossier des modèles",
    menu_visible: "Photos affichées",
    menu_selection: "Sélection",
    menu_folder: "Dossier entier",
    menu_pins: "Épinglées · partout",
    menu_filter: "Filtrer",
    menu_hidden: |n| format!("{n} masquée{}", if n == 1 { "" } else { "s" }),
    menu_settings: "Réglages",
    label_none: "Sans couleur",
    loading: "Chargement…",
    cannot_show: "Impossible d'afficher cette image",
    no_match: "Aucune photo ne correspond au filtre",
    deleted_only: |n| {
        if n == 1 {
            "Aucune photo ici – 1 photo supprimée peut être remise en place.".to_owned()
        } else {
            format!("Aucune photo ici – {n} photos supprimées peuvent être remises en place.")
        }
    },
    deleted_show: |n| format!("Afficher les photos supprimées ({n})"),
    aside_none: "Aucune photo supprimée dans .originals – les photos du dossier s'affichent.",
    aside_opened: |n| {
        if n == 1 {
            "1 photo supprimée de ce dossier. Ctrl+Z la remet en place ; décochez « Supprimées » dans le filtre pour revoir toutes les photos.".to_owned()
        } else {
            format!(
                "{n} photos supprimées de ce dossier. Ctrl+Z remet en place celle affichée ; décochez « Supprimées » dans le filtre pour revoir toutes les photos."
            )
        }
    },
    aside_kept: |name| {
        format!(
            "L'original conservé de {name} – la photo modifiée s'affiche, Ctrl+Z la ramène à l'original."
        )
    },
    drop_to_open: "Relâchez pour ouvrir",
    compare_left: "Gauche",
    compare_right: "Droite",
    compare_left_badge: "G",
    keeps_this: |key| format!("{key} garde celle-ci"),
    compare_needs_two: "Il faut au moins deux photos pour comparer",
    compare_last: "Plus de photos après celle-ci – la comparaison se termine",
    deleting: |n| {
        if n == 1 {
            "1 photo va dans le dossier caché .originals   ·   Esc pour annuler".to_owned()
        } else {
            format!("{n} photos vont dans le dossier caché .originals   ·   Esc pour annuler")
        }
    },
    delete_failed: |n, name, err| format!("Impossible de supprimer {n} photo(s) – {name} : {err}"),
    blurry_tooltip: |missed, percent| {
        if missed {
            format!("Yeux flous : la mise au point est ailleurs (netteté {percent:.0} %)")
        } else {
            format!("Sans doute floue : netteté de {percent:.0} % seulement")
        }
    },

    db_unavailable: |err| {
        format!("Les scores ne sont pas enregistrés pendant cette session : {err}")
    },
    writer_stopped: "Les marques ne sont plus écrites dans les fichiers – erreur interne (crash.log dans le dossier de données). Veuillez redémarrer Cerno.",
    internal_error: "Erreur interne – la commande a été interrompue, Cerno continue (détails dans crash.log du dossier de données).",
    cannot_open: |path, err| format!("Impossible d'ouvrir {path} : {err}"),
    no_photos_in: |dir| format!("Aucune photo ni vidéo prise en charge dans {dir}"),
    rating_not_saved: |name| format!("Marque non enregistrée : {name} – Cerno réessaie"),
    open_folder: "Ouvrir un dossier",
    transfer_copy_cmd: "Copier tout ce que le filtre actuel affiche vers …",
    transfer_move_cmd: "Déplacer tout ce que le filtre actuel affiche vers …",
    transfer_same_folder: "C'est déjà le dossier ouvert",
    transfer_busy: "Une copie ou un déplacement est déjà en cours",
    transfer_done: |moved, done, skipped, name, err| {
        let verb = if moved { "déplacées" } else { "copiées" };
        let mut text = format!("{done} {verb}, {skipped} ignorées");
        if !name.is_empty() {
            text.push_str(&format!(" – {name} : {err}"));
        }
        text
    },
    transfer_progress: |moved, at, total, sizes, file| {
        let verb = if moved { "Déplacement de" } else { "Copie de" };
        let mut text = format!("{verb} {at} / {total} photos – {sizes}");
        if !file.is_empty() {
            text.push_str(&format!(" – {file}"));
        }
        text
    },
    rename_progress: |at, total| format!("Renommage {at} / {total} photos …"),
    download_title: "Activer l'évaluation esthétique",
    download_text: |clip, v25, size| {
        let mut text = String::from("Il manque pour l'évaluation esthétique :\n");
        if clip {
            text.push_str(
                "\n• CLIP ViT-L/14 – depuis Hugging Face (Xenova/clip-vit-large-patch14)",
            );
        }
        if v25 {
            text.push_str("\n• SigLIP + Aesthetic Predictor V2.5 – depuis la release GitHub models-1 de Cerno (la partie V2.5 est sous AGPL-3.0)");
        }
        text.push_str(&format!(
            "\n\nTélécharger maintenant ({size}) ? Les fichiers vont dans le dossier de données de Cerno et ne sont téléchargés qu'une fois ; un téléchargement interrompu reprend la fois suivante."
        ));
        text
    },
    btn_download: "Télécharger",
    btn_cancel: "Annuler",
    btn_close: "Fermer (Échap)",
    btn_retry: "Réessayer",
    btn_quit_anyway: "Quitter quand même",
    aesthetics_offer: |size| {
        format!(
            "L'évaluation esthétique a besoin de modèles d'image ({size}) : Réglages (Ctrl+,) › Modèles d'IA."
        )
    },
    exiftool_offer: |size| {
        format!(
            "Cerno enregistre étoiles et couleurs avec ExifTool ({size}) : Réglages (Ctrl+,) › Données."
        )
    },
    exiftool_title: "Télécharger ExifTool",
    exiftool_text: |size| {
        format!(
            "Cerno écrit les étoiles, les couleurs, les commentaires et les retouches dans les photos avec ExifTool – l'outil libre de Phil Harvey.\n\nLe télécharger maintenant depuis la source officielle (SourceForge, {size}) ? Il va dans le dossier de données de Cerno ; un téléchargement interrompu reprend la prochaine fois."
        )
    },

    section_aesthetics: "Esthétique",
    section_sharpness: "Netteté",
    section_exposure: "Exposition",
    section_attributes: "Critères CLIP",
    row_aesthetics: "Esthétique (moyenne)",
    section_histogram: "Histogramme",
    section_file: "Fichier",
    row_size: "Taille",
    row_load_time: "Temps de chargement",
    row_file_size: "Taille du fichier",
    row_jpeg_quality: "Qualité JPEG",
    explain_jpeg_quality: "Estimée d'après les tables de quantification du fichier – la qualité elle-même n'y est pas enregistrée. 4:2:0 : couleur en demi-résolution (courant pour les appareils), 4:4:4 : en pleine résolution.",
    row_complete: "Complet",
    incomplete_value: "non – la fin manque",
    explain_raw_preview: "Pour les fichiers RAW, Cerno montre le JPEG intégré par l'appareil – aucun développement RAW. Couleurs et exposition sont celles de l'appareil, et 100 % correspond à la taille de cet aperçu, pas à celle du capteur. L'histogramme et l'exposition mesurent l'aperçu.",
    row_sharpness_check: "Contrôle de netteté",
    small_preview_value: "aperçu trop petit",
    row_container: "Conteneur",
    row_duration: "Durée",
    row_video: "Vidéo",
    row_frame_rate: "Images/s",
    row_video_bitrate: "Débit vidéo",
    row_audio: "Audio",
    row_audio_bitrate: "Débit audio",
    row_bitrate: "Débit total",
    no_audio: "pas de piste audio",
    variable_frame_rate: "variable",
    channels: |n| match n {
        1 => "Mono".to_owned(),
        2 => "Stéréo".to_owned(),
        6 => "5.1".to_owned(),
        8 => "7.1".to_owned(),
        n => format!("{n} canaux"),
    },
    row_location: "Lieu",
    row_camera: "Appareil",
    camera_only_this: "Afficher seulement les photos de cet appareil",
    camera_show_all: "Afficher de nouveau tous les appareils",
    tab_values: "Valeurs",
    tab_edit: "Modifier",
    grid_size_small: "Petites vignettes",
    grid_size_medium: "Vignettes moyennes",
    grid_size_large: "Grandes vignettes",
    grid_size_wheel: "Ctrl+molette change aussi la taille",
    grid_size_none: "Ce dossier ne contient aucune photo",
    tab_description: "Description",
    tab_menu: "Menu",
    tab_folders: "Dossiers",
    folders_all: "Tous les dossiers",
    folders_unreadable: "Illisible",
    folders_up: "Un niveau plus haut",
    folders_more: |n| format!("+{n} autres"),
    section_comment: "Commentaire",
    section_keywords: "Mots-clés",
    comment_hint: "Écrire un commentaire …",
    keyword_hint: "Ajouter un mot-clé …",
    keyword_remove: "Retirer",
    keyword_too_long: "Les anciens programmes n'en voient que les 64 premiers caractères (les lettres accentuées comptent double). Il est enregistré en entier.",
    comment_too_long: "Les anciens programmes n'en voient que les 2000 premiers caractères (les lettres accentuées comptent double). Il est enregistré en entier.",
    description_note: "Entrée ajoute un mot-clé, ↑/↓ choisissent une suggestion, Échap quitte le champ. Le commentaire et les mots-clés sont écrits dans le fichier (IPTC et XMP), là où Windows, Lightroom et digiKam les lisent.",
    description_waiting: "Lecture …",
    row_laion: "LAION (CLIP)",
    row_v25: "V2.5 (SigLIP)",
    row_personal: "Prédiction",
    row_frame: "Image entière",
    row_eyes: "Yeux",
    row_highlights: "Hautes lumières brûlées",
    row_shadows: "Ombres bouchées",
    attributes: [
        "Qualité globale",
        "Nette",
        "Bonne lumière",
        "Bien composée",
        "Peu de bruit",
        "Colorée",
    ],
    explain_laion: "La beauté de la photo aux yeux d'une IA qui a appris de nombreuses notes données par des personnes. Elle aime surtout les personnes, les portraits et les plats.",
    explain_v25: "Une IA plus récente pour la même question, meilleure avec les photos du quotidien. Elle aime surtout les paysages, l'eau et les vues aériennes.",
    explain_personal: "Les étoiles que vous donneriez selon Cerno. Elle apprend de vos propres étoiles et des photos que vous rejetez.",
    explain_aesthetics: "La valeur sous la photo : la moyenne des deux IA ci-dessous, de 0 % (peu attrayante) à 100 % (très attrayante). La plupart des photos se situent entre 40 et 60 %, à partir de 80 % c'est très bon. L'échelle est fixe – une photo a la même valeur dans chaque dossier.",
    explain_frame: "La netteté des zones les plus nettes, sur une échelle fixe : une photo a la même valeur dans chaque dossier. En dessous de 50 %, elle est sans doute floue.",
    explain_eyes: "La netteté aux yeux du plus grand visage, quelle que soit sa taille dans l’image. S’ils sont flous, la mise au point était ailleurs ou le visage a bougé : Cerno affiche alors un symbole à côté de la netteté.",
    explain_highlights: "Les zones d'un blanc pur, où il ne reste aucun détail. Au-delà de 1 %, mieux vaut vérifier.",
    explain_shadows: "Les zones d'un noir pur, où il ne reste aucun détail. C'est souvent voulu ; au-delà de 5 %, c'est signalé.",
    explain_attributes: "L'IA compare la photo à deux descriptions opposées. 50 % signifie indécis, près de 100 % clairement la première.",
    explain_attribute: [
        "bonne photo – mauvaise photo",
        "nette – floue",
        "bonne lumière – mauvaise lumière",
        "bien composée – mal composée",
        "propre – bruitée",
        "colorée – terne",
    ],
    explain_models: "Où tourne chaque IA : DirectML = carte graphique, CPU = processeur. ± indique de combien la prédiction se trompe en général.",
    models_intro: "Une IA évalue la beauté de chaque photo. Vous pouvez ensuite trier et filtrer selon cette valeur. Cerno apprend aussi de vos étoiles ce qui vous plaît. Tout tourne sur votre ordinateur, aucune photo ne le quitte.",
    models_details: "Détails",
    note_no_embedding: "pas encore de données CLIP",
    note_learning: |n, of| format!("apprentissage – {n} sur {of} photos"),
    note_analysing: "analyse en cours…",
    note_no_face: "aucun visage",
    note_faces_too_small: |n| {
        if n == 1 {
            "1 visage, trop petit".to_owned()
        } else {
            format!("{n} visages, trop petits")
        }
    },
    note_needs_clip: "nécessite le modèle CLIP",
    model_missing: "non installé",
    model_downloading: |percent| format!("téléchargement {percent:.0} %"),
    model_ready: "prêt",
    model_loading: "chargement…",
    model_removing: "suppression…",
    model_failed: "échec",
    model_faces: "Visages",
    model_personal: "Prédiction",
    taste_trained: |n, error| format!("{n} photos, ±{error:.1} ★"),
    taste_photos: |n| format!("{n} photos"),
    taste_untrained: "pas encore entraîné",
    exiftool_found: |version, downloaded| {
        let from = if downloaded {
            "téléchargé par Cerno"
        } else {
            "installé"
        };
        if version.is_empty() {
            from.to_owned()
        } else {
            format!("{version} · {from}")
        }
    },
    exiftool_absent: "absent",
    exiftool_bundled: |version| {
        if version.is_empty() {
            "fourni".to_owned()
        } else {
            format!("{version} · fourni")
        }
    },
    exiftool_install_with: "Installez-le avec cette commande dans un terminal :",
    exiftool_old_state: |version| format!("{version} – trop ancien (12.24 ou plus récent requis)"),
    exiftool_downloading: |percent| format!("téléchargement … {percent:.0} %"),
    btn_exiftool: |size| format!("Télécharger ExifTool ({size})"),
    exiftool_outdated: |version, newer| {
        format!("{version} · téléchargé par Cerno – {newer} est disponible")
    },
    btn_exiftool_update: |newer, size| format!("Télécharger ExifTool {newer} ({size})"),
    exiftool_update_hint: |version, newer| {
        format!(
            "ExifTool {newer} est disponible (Cerno utilise {version}) : Réglages (Ctrl+,) › Données."
        )
    },
    taste_sources: |stars, rejected| {
        format!(
            "Apprise de {stars} photos avec étoiles et {rejected} rejetées – les photos rejetées comptent pour 0 ★, les supprimées pas du tout."
        )
    },
    btn_reset_taste: "Réinitialiser la prédiction",
    btn_delete_models: "Supprimer les modèles",
    index_label: "Index",
    btn_check_index: "Vérifier et compacter",
    check_index_tooltip: "Vérifie l'index, en garde une copie (cerno-backup.db) et libère l'espace inutilisé. Les photos elles-mêmes ne sont pas touchées.",
    index_in_memory: "L'index n'a pas pu être ouvert – Cerno fonctionne sans lui.",
    index_checking: "Vérification …",
    index_repairing: "Réparation …",
    confirm_repair_index_title: "Index endommagé",
    btn_repair_index: "Réparer",
    index_repaired: "Index réparé. Le fichier endommagé reste à côté, dans le dossier de données.",
    index_compacted: |before, after| {
        format!("Index intact · {before} → {after} · copie : cerno-backup.db")
    },
    confirm_repair_index_text: |n| {
        format!(
            "La vérification a trouvé {n} erreurs dans l'index ; rien n'a été compacté. Réparer en garde d'abord une copie (cerno-backup.db), puis reconstruit l'index à partir de tout ce qui est encore lisible. Le fichier endommagé reste à côté. Cerno indique ensuite ce qui n'a pas pu être lu."
        )
    },
    index_repaired_lost: |tables| {
        format!(
            "Index réparé, mais tout n'était pas lisible : {tables}. Le fichier endommagé reste à côté, dans le dossier de données."
        )
    },
    index_failed: |err| format!("La maintenance de l'index a échoué, l'index est inchangé : {err}"),
    models_deleted: "Modèles supprimés",
    models_downloaded: "Modèles téléchargés – l'esthétique est en cours de calcul",
    download_failed: |err| {
        format!("Échec du téléchargement : {err} – un nouvel essai reprend là où il s'est arrêté")
    },
    exiftool_ready: "ExifTool est prêt – étoiles et couleurs sont enregistrées désormais",
    exiftool_failed: |err| {
        format!("Impossible de télécharger ExifTool : {err} – un nouvel essai reprend là")
    },
    copy_path: "Copier le chemin",
    path_copied: "Chemin copié",
    confirm_reset_taste_title: "Réinitialiser la prédiction ?",
    confirm_reset_taste_text: "Cerno oubliera ce qu'il a appris de vos étoiles et de vos photos rejetées. Les étoiles dans les fichiers photo restent inchangées.",
    confirm_delete_models_title: "Supprimer les modèles téléchargés ?",
    confirm_delete_models_text: |size| {
        format!(
            "Supprime les fichiers de modèles téléchargés du disque ({size}). Les scores enregistrés restent dans la base ; les modèles pourront être téléchargés à nouveau."
        )
    },

    cmd_rotate_ccw: "Pivoter de 90° vers la gauche",
    cmd_rotate_cw: "Pivoter de 90° vers la droite",
    cmd_crop: "Recadrer et redresser",
    cmd_undo: "Annuler la retouche",
    edit_not_jpeg: "Redressement, recadrage, rotation et Ctrl+Z uniquement pour les JPEG.",
    video_play_hint: "Lire (Espace)",
    video_play_pause: "Lecture / pause (Espace)",
    video_mute: "Son activé / coupé",
    video_volume: "Volume (↑ ↓)",
    video_volume_live: "Volume",
    video_no_zoom: "Les vidéos ne se zooment pas",
    video_no_compare: "Les vidéos ne se comparent pas",
    video_no_sound: "Pas de son : Cerno n'a trouvé aucune sortie audio – la vidéo est lue sans le son",
    video_play_failed: |err| format!("Impossible de lire la vidéo : {err}"),
    edit_writing: "Écriture de la photo…",
    edit_cancelled: "Une autre photo est affichée – retouche annulée",
    busy_editing: "La retouche est encore ouverte – Entrée applique, Échap annule",
    busy_copying: "Cette photo est en cours de copie – possible dans un instant",
    busy_moving: "Cette photo est en cours de déplacement",
    busy_renaming: "En cours de renommage",
    busy_repairing: "L'index est en cours de réparation – de nouveau possible dans un instant",
    full_unavailable: "Aperçu – la pleine résolution n'a pas pu être lue",
    busy_deleted: "Photo supprimée – remettez-la d'abord en place (Ctrl+Z)",
    edit_needs_index: "La retouche a besoin de l'index, qui n'a pas pu être ouvert",
    exiftool_missing: "Les étoiles, les couleurs et les retouches ont besoin d'ExifTool – Réglages (Ctrl+,) › Données",
    exiftool_too_old: "L'ExifTool installé est trop ancien (12.24 ou plus récent requis) – Réglages (Ctrl+,) › Données",
    exiftool_loading: "Téléchargement d'ExifTool – étoiles et couleurs fonctionnent dans un instant",
    exiftool_install: |command| {
        match command {
        Some(command) => format!("Les étoiles, les couleurs et les retouches ont besoin d'ExifTool. Installation : {command}"),
        None => "Les étoiles, les couleurs et les retouches ont besoin d'ExifTool. Installez-le avec le gestionnaire de paquets (paquet « exiftool » ou « perl-image-exiftool »).".to_owned(),
    }
    },
    edit_reencoded: "JPEG réencodé – Ctrl+Z restaure l'original.",
    undo_done: "Original restauré",
    undo_nothing: "Aucun original conservé pour cette photo",
    undo_mark_row: |what, name| format!("Annuler {what} – {name}"),
    undo_what_stars: "les étoiles",
    undo_what_reject: "le rejet",
    undo_what_colour: "la couleur",
    undo_what_edit: "la retouche",
    undo_what_rename: "renommage",
    undo_what_pin: "épingle",
    undo_mark_done: |name, value| format!("Annulé – {name} : {value}"),
    cmd_restore: "Remettre en place",
    restored: |n, renamed, name| match (n, renamed) {
        (1, 0) => format!("Remise en place : {name}"),
        (1, _) => format!("Remise en place sous le nom {name} – le nom était pris"),
        (n, 0) => format!("{n} photos remises en place"),
        (n, r) => format!("{n} photos remises en place, dont {r} sous un nouveau nom"),
    },
    restore_failed: |n, name, err| {
        format!("Impossible de remettre en place {n} photo(s) – {name} : {err}")
    },
    deleted_mark: "Supprimée",
    faces_loading: "Recherche des visages…",
    faces_unknown: "Pas encore analysée – les visages suivront.",
    faces_none: "Aucun visage détecté",
    faces_only_small: "Seulement de petits visages – trop petits pour juger",
    faces_zoom_hint: "Cliquer pour zoomer sur ce visage",
    faces_grid_hint: "Un clic ou son numéro (1–9) zoome sur un visage · ← → change de photo · Échap ferme",
    cmd_face_grid: "Tous les visages en grand",
    raw_preview_fact: "Aperçu RAW",
    preview_word: "aperçu",
    edit_failed: |detail| format!("Pas enregistré : {detail}"),
    edit_hint_crop: "Molette ou , . : tourner · flèches : déplacer · +/− : taille · A : format · X : paysage/portrait · Maj plus fin · Entrée applique, Échap annule",
    ratio_original: "Original",
    crop_landscape: "Paysage",
    crop_portrait: "Portrait",

    help_title: "Aide",
    help_intro: "Cerno affiche vos photos instantanément et vous aide à faire le tri. Étoiles et couleurs vont dans le fichier photo, dont la date ne change pas ; tout le reste reste dans la base de données de Cerno.",
    help_drop: "ou déposez-le sur la fenêtre · Ctrl+O",
    help_close: "Esc, H ou F1 ferme cette page",
    help_tab_keys: "Raccourcis",
    help_tab_tips: "Conseils",
    help_pages_hint: "←/→ change de page",
    settings_about: "À propos",
    help_tab_pad: "Manette",
    pad_intro: "Cerno reconnaît seul une manette en USB ou Bluetooth. Les noms sont ceux de la manette Xbox ; sur les autres, c'est la place du bouton qui compte (PlayStation : ✕ = A, ○ = B, □ = X, △ = Y).",
    pad_labels: [
        ["LT", "Photo précédente", "maintenu, ça continue"],
        ["LB", "Comparer", "oui / non"],
        [
            "Stick gauche",
            "Défiler ← →",
            "en grille aussi les lignes ↑ ↓",
        ],
        ["Croix", "2 · 3 · 4 · 5 étoiles", "encore : sans étoiles"],
        [
            "Back",
            "Annuler",
            "la dernière action, même une suppression",
        ],
        ["RT", "Photo suivante", "maintenu, ça continue"],
        ["RB", "Grille", "oui / non"],
        ["Y", "Épingler", "encore : désépingler"],
        ["B", "Retour", "partout, comme Esc"],
        ["A", "Entrer", "100 %, ouvrir la photo, choisir"],
        ["X", "Rejeter", "encore : annuler le rejet"],
        ["Stick droit", "Se déplacer", "dans la photo agrandie"],
        ["Start", "Menu rapide", "supprimer, plein écran, boutons"],
    ],
    pad_buttons: "Voir les boutons",
    pad_choose: "choisir",
    pad_close: "retour",
    pad_notes: [
        "Peu après des étoiles ou un rejet, la photo suivante arrive ; d'ici là, la note peut être changée. « Manette : avancer après une marque » dans les réglages le désactive. Une seule étoile se donne au clavier ou à la souris.",
        "Après une suppression, il reste 5 secondes pour récupérer la photo avec B, comme toujours.",
        "Dans le menu et l'aide, le stick gauche déplace la sélection. Dans une question, A choisit et B revient ; ce qui est irréversible ne se confirme qu'à la souris ou au clavier. La manette est au repos pendant la saisie et le recadrage, dans les listes et quand une autre fenêtre est devant.",
    ],
    about_intro: "Cerno affiche les photos sans attendre et aide à faire le tri – en local, sans compte ni cloud. Logiciel libre : le code source est ouvert.",
    about_version: "Version",
    about_license: "Licence",
    about_source: "Code source",
    about_bugs: "Signaler un problème",
    about_bugs_text: "Quelque chose ne fonctionne pas ? Décrivez-le dans un ticket GitHub – il faut pour cela un compte GitHub gratuit. La version et le système sont déjà remplis ; photos et noms de fichiers ne sont pas nécessaires. Si Cerno s'est fermé brutalement, joignez les fichiers crash.log et cerno.previous.log du dossier de données (section Données). Le journal nomme les dossiers ouverts : parcourez-le d'abord si vous le souhaitez.",
    about_bug_link: "Le signaler sur GitHub",
    about_open_data: "Ouvrir le dossier de données",
    about_wishes: "Idées",
    about_wishes_text: "Une idée qui rend le tri avec Cerno plus simple ou plus rapide ? Proposez-la – également avec un compte GitHub.",
    about_wish_link: "La proposer sur GitHub",
    crash_title: "Cerno s’est fermé de façon inattendue",
    crash_text: "Cerno a planté la dernière fois.",
    crash_gpu: "La dernière fois, l’évaluation par IA tournait sur la carte graphique. Cette fois, Cerno la calcule sur le processeur : plus lent, mais plus sûr.",
    crash_gpu_always: "Pour la deuxième fois, l’évaluation par IA tournait sur la carte graphique. Désormais, Cerno la calcule toujours sur le processeur. Modifiable dans Réglages ▸ Modèles d'IA.",
    crash_where: "Ce qui s’est passé figure dans crash.log et cerno.previous.log, dans le dossier de données. Si cela se reproduit, signalez-le dans Réglages ▸ À propos.",
    btn_keep_cpu: "Toujours utiliser le processeur",
    btn_crash_close: "Fermer",
    cmd_analysis_cpu: "Évaluation par IA sur le processeur",
    analysis_cpu_hint: "Plus lent, mais sûr si le pilote graphique plante pendant l’évaluation par IA. S’applique au prochain démarrage.",
    analysis_cpu_fixed: "Sous Linux, Cerno calcule toujours l’évaluation par IA sur le processeur.",
    crash_last: |message| format!("Dernier message : {message}"),
    about_third_party: "Tiers",
    about_third_party_text: "Cerno utilise des bibliothèques libres d'autres auteurs, dont libheif et GStreamer avec FFmpeg (LGPL), et télécharge sur demande ExifTool et les modèles d'esthétique (V2.5 sous AGPL). Leurs licences sont fournies avec le programme.",
    about_third_party_link: "Tous les tiers et leurs licences",
    update_never: "Pas encore vérifié.",
    update_checking: "Vérification …",
    update_current: "Cerno est à jour.",
    update_failed: "GitHub est injoignable – réessayez plus tard.",
    update_newer: |v| format!("Cerno {v} est disponible."),
    update_check_now: "Vérifier maintenant",
    help_tips: [
        (
            "Trier en deux passes",
            &[
                "D'abord parcourir vite (Espace) et rejeter les ratés avec X – sans trop réfléchir.",
                "Puis « sans × » dans la barre de filtres : les rejetées disparaissent, noter alors de 1 à 5.",
                "Pour finir, barre de menu (F10) › Dossier entier › « Supprimer les rejetées ».",
            ],
        ),
        (
            "Séries et comparaison",
            &[
                "Triées par date de prise de vue, les séries restent ensemble, la photo la plus nette en premier.",
                "C montre deux photos côte à côte ; A garde celle de gauche, D celle de droite, l'autre est rejetée.",
                "M ne montre que les photos qui ressemblent à la photo actuelle.",
                "Deux appareils à l'heure différente : comparer deux photos prises au même moment, puis Panneau de détails › Modifier › « Caler l'appareil de droite sur celui de gauche ».",
                "Maj+C affiche quatre photos à la fois : le cadre est la photo actuelle, ↑ ↓ le déplacent d'une rangée.",
            ],
        ),
        (
            "Les meilleures photos",
            &[
                "Choisir « Top 50 photos » dans la première case de la barre de filtres : Cerno propose les meilleures, d'abord une par série.",
                "L'esthétique et la netteté sous la photo aident à décider – les étoiles, c'est vous qui les donnez.",
                "Barre de menu (F10) › Filtrer › Par liste de fichiers … : collez les noms choisis par un client – seules ces photos restent.",
                "Filtrer › Par mot-clé … : seulement les photos ayant l'un des mots-clés choisis. Quand vous tapez un mot-clé, Cerno propose ceux qui existent déjà.",
            ],
        ),
        (
            "Étiquettes de couleur",
            &[
                "Les couleurs n'ont pas de sens fixe dans Cerno. Deux lectures courantes :",
                "Avancement : rouge à vérifier · jaune à retoucher · vert terminé · bleu exporté",
                "Usage : rouge client · jaune réseaux sociaux · vert portfolio · bleu impression",
                "6–9 posent rouge à bleu ; la barre de filtres montre une couleur.",
            ],
        ),
        (
            "Supprimé n'est pas perdu",
            &[
                "Les photos supprimées vont dans le dossier caché .originals à côté des photos.",
                "La case corbeille de la barre de filtres les montre ; Ctrl+Z en remet une en place.",
                "Avant le premier redressement, recadrage ou rotation, Cerno garde l'original – Ctrl+Z le restaure.",
            ],
        ),
        (
            "La prédiction",
            &[
                "Cerno apprend de vos étoiles et de vos photos rejetées ce qui vous plaît – les photos supprimées ne comptent pas : souvent, c'était juste une de trop parmi des photos semblables.",
                "Sur les photos sans étoiles, il montre son estimation en étoiles légèrement remplies – c'est toujours à vous de les donner.",
                "Triées par prédiction, les photos qui vous plairont probablement viennent en premier.",
            ],
        ),
        (
            "Bon à savoir",
            &[
                "La molette sur la pellicule fait défiler les photos ; sur la photo, elle zoome.",
                "Déposez un dossier sur la fenêtre pour l'ouvrir. Maintenez → pour faire défiler les photos.",
                "Un dossier se rouvre sur la photo où vous vous étiez arrêté ; Début revient à la première. Réglages › « Reprendre à la dernière photo » le désactive.",
                "Maj avec 0–9, X, V, S, A ou D marque et passe à la suivante ; avec C, Tab ou F elle en fait plus : quatre photos, toutes les barres, toutes les photos.",
                "Dans la grille (F6), ↑ ↓ changent de ligne, + − la taille, Entrée ouvre la photo.",
                "Dans les scènes (F7), chaque scène commence une ligne ; Pg préc et Pg suiv sautent de scène en scène.",
                "Recadrer et redresser (R) : la molette ou , et . tournent la photo, Maj plus fin. Tracer un cadre ou le déplacer avec les flèches, +/− changent sa taille, A change le format, X passe en paysage/portrait. Entrée enregistre les deux d'un coup.",
                "La barre de menu (F10 ou le bouton en bas à droite) réunit ce qui agit sur les photos affichées et la vue, plus les réglages – tout à la souris. Ce qui agit sur cette photo se trouve dans l'onglet Modifier des détails (Tab).",
                "Les épingles (V) et la sélection (S, Ctrl+A) restent dans Cerno ; rien n'est écrit dans le fichier. La sélection prend fin avec le dossier, les épingles restent.",
                "En mode filtres (Ctrl+F), 0–9, X, V et S ne font que cocher ou décocher des filtres – les photos restent telles quelles.",
                "Dans la description, Entrée place le curseur dans le champ des mots-clés.",
            ],
        ),
    ],
    welcome_intro: "Voir, noter et trier vos photos sans attendre – les étoiles vont dans le fichier, sa date reste.",
    welcome_keys: [
        ("←, →", "parcourir"),
        ("1 – 5", "étoiles"),
        ("X", "rejeter"),
        ("Suppr", "supprimer"),
        ("F10", "menu"),
        ("H", "raccourcis"),
    ],
    welcome_recent: "Ouverts récemment",
    welcome_recent_missing: "Introuvable – le dossier ou son disque est absent",
    setup_title: "Premiers pas",
    setup_marks: "Enregistrer étoiles et couleurs dans les photos",
    setup_marks_why: "Cerno a besoin pour cela d’ExifTool, un outil libre.",
    setup_aesthetics: "Trier les photos selon leur beauté",
    setup_aesthetics_why: |size| {
        format!(
            "Facultatif. Une IA sur votre ordinateur évalue chaque photo. Un seul téléchargement de {size}."
        )
    },
    setup_ready: "Prêt",
    setup_loading: |percent| format!("Téléchargement : {percent:.0} %"),
    setup_too_old: "L’ExifTool installé est trop ancien, il faut la version 12.24 ou plus récente",
    btn_setup_aesthetics: "Télécharger l’évaluation IA",
    btn_copy_command: "Copier la commande",
    command_copied: "Commande copiée. Collez-la dans un terminal et exécutez-la.",
    help_keys: [
        (
            "Parcourir",
            &[
                ("→, Espace, Pg suiv", "Photo suivante"),
                ("←, Retour arrière, Pg préc", "Photo précédente"),
                ("Début, Fin", "Première / dernière photo"),
            ],
        ),
        (
            "Noter et trier",
            &[
                ("0 – 5", "Étoiles (0 : aucune)"),
                ("6 – 9", "Rouge, jaune, vert, bleu"),
                ("X", "Rejeter"),
                ("V, S, Ctrl+A", "Épingler / sélectionner / toutes"),
                (
                    "Alt+V, Ctrl+Maj+V",
                    "Épinglées de partout / tout désépingler",
                ),
                ("Maj+…", "Idem, puis photo suivante"),
                ("Suppr", "Supprimer, sélection – Échap annule"),
            ],
        ),
        (
            "Vues",
            &[
                ("F5 – F8", "Photo · grille · scènes · visages"),
                ("Esc", "Retour à la photo"),
                ("F11, T", "Plein écran / diaporama"),
            ],
        ),
        (
            "Comparer",
            &[
                ("C, Maj+C", "Comparer deux / quatre photos"),
                ("Alt+C", "Photo entière et 100 % côte à côte"),
                ("A, D", "Garder la gauche / la droite"),
            ],
        ),
        (
            "Zoom et contrôle",
            &[
                ("Z, Double-clic", "Photo entière ↔ 100 %"),
                ("Ctrl+0, Ctrl+1", "Photo entière / 100 %"),
                ("+, −, Molette, Glisser", "Zoomer, déplacer la photo zoomée"),
                ("O", "Contrôle : netteté, écrêtage"),
            ],
        ),
        (
            "Panneaux",
            &[
                ("F10, Alt+1", "Barre de menu"),
                ("F9", "Dossiers dans la barre de gauche"),
                ("Ctrl+F9", "Dossiers au clavier"),
                ("Tab, Alt+2", "Panneau de détails"),
                ("F, Alt+3", "Barre de filtres"),
                ("F4, Alt+4", "Pellicule"),
                ("Maj+Tab, Alt+0", "Les quatre panneaux"),
                ("Ctrl+Tab", "Onglet suivant des détails"),
            ],
        ),
        (
            "Filtres",
            &[
                ("Ctrl+F", "Filtres au clavier"),
                ("Maj+F", "Filtre coupé un instant / rétabli"),
                ("M", "Photos semblables (« plus comme ça »)"),
            ],
        ),
        (
            "Retouche",
            &[
                ("R", "Recadrer et redresser"),
                ("Entrée, Échap", "Appliquer / annuler"),
                ("Ctrl+←, Ctrl+→", "Pivoter de 90°"),
                ("Ctrl+Z", "Annuler"),
                ("E", "Modifier dans un autre programme"),
                ("F2, Maj+F2", "Renommer celle-ci / toutes"),
            ],
        ),
        (
            "Vidéo",
            &[
                ("Espace", "Lire / pause, Live Photos aussi"),
                ("Maj+Espace", "Sans lire, photo suivante"),
                ("Alt+←, Alt+→", "5 s en arrière / en avant"),
                (",, .", "Une image en arrière / avant"),
                ("↑, ↓", "Volume"),
            ],
        ),
        (
            "Divers",
            &[
                ("Ctrl+O", "Ouvrir un dossier"),
                ("Ctrl+U", "Sous-dossiers oui / non"),
                ("Ctrl+,", "Réglages"),
                ("Ctrl+L", "Langue"),
                ("F1, H", "Cette aide"),
                ("I", "À propos de Cerno"),
                ("Esc", "Revenir en arrière"),
            ],
        ),
    ],
};
