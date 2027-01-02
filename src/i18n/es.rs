use super::{DateStyle, Texts};

pub static TEXTS: Texts = Texts {
    date_style: DateStyle::DayMonthYear('/'),
    compass: ["N", "S", "E", "O"],
    size_units: ["KB", "MB", "GB"],
    key_ctrl: "Ctrl",
    key_shift: "Mayús",
    key_delete: "Supr",

    sort: |key| format!("Orden: {key}"),
    filter_stars: |n| {
        if n == 1 {
            "1 estrella".to_owned()
        } else {
            format!("{n} estrellas")
        }
    },
    filter_blurry: "Borrosas",
    filter_blurry_tooltip: "Claramente desenfocadas, o los ojos borrosos mientras otra cosa está nítida",
    filter_duplicate: "Duplicados",
    filter_duplicate_tooltip: "Cada foto salvo la primera ruta idéntica",
    filter_incomplete: "Incompletas",
    filter_incomplete_tooltip: "JPEG cuyo archivo termina antes que la imagen – cortado al copiar o descargar; la parte que falta se ve gris",
    filter_people: "Con personas",
    filter_no_people: "Sin personas",
    filter_people_tooltip: "Detectadas por la cara: las personas de espaldas o muy pequeñas en la imagen no cuentan.",
    filter_deleted: "Eliminadas",
    filter_pinned: "Fijadas",
    pins_open_all: "Fotos fijadas de todas las carpetas",
    pins_clear_all: "Desfijar todas",
    pin_filter_hint: "Solo se guarda en Cerno, no en el archivo",
    pin_set: "Fijada – solo en Cerno, no en el archivo",
    pin_cleared: "Ya no está fijada",
    cloud_only: "Solo en línea – se carga al abrirla",
    cloud_loading: "Cargando desde la nube …",
    pins_cleared: "Ninguna foto fijada ya",
    pin_fact: "Fijada",
    cmd_pin: "Fijar",
    cmd_clear_pins: "Desfijar todas",
    cmd_open_pins: "Ver la colección",
    cmd_show: "Presentación",
    show_hint: "Muestra fotos y vídeos a pantalla completa, al compás de la música",
    show_photos: "Fotos",
    show_from: ["Selección", "Mostradas", "Fijadas"],
    show_from_hints: [
        "Las fotos seleccionadas que muestra el filtro: salen todas",
        "Todas las fotos mostradas: si la música es corta, Cerno deja fuera las más flojas",
        "Las fotos fijadas de esta carpeta: salen todas",
    ],
    show_music: "Música",
    show_folder_pick: "Elegir carpeta de música …",
    show_folder_change: "Cambiar …",
    show_folder_empty: "No hay música en esta carpeta",
    show_drop: "También se pueden soltar aquí archivos de música",
    show_style: "Estilo",
    show_styles: [
        "Sereno", "A negro", "Claro", "Deslizar", "Empujar", "Capas", "Álbum", "Pulso",
    ],
    show_style_hints: [
        "Fundidos largos, acercándose despacio a las caras",
        "Cada foto se funde a negro y la siguiente sale de él",
        "Cortes limpios en el compás, verticales de dos en dos",
        "Las fotos pasan como una cinta",
        "En el compás, cada foto empuja a la anterior",
        "Dos o tres fotos se forman juntas",
        "Copias con borde blanco, una sobre otra",
        "Cortes rápidos en los tiempos",
    ],
    show_tempo: "Ritmo",
    show_tempos: ["Tranquilo", "Según la música", "Vivo"],
    show_name: "Título",
    show_name_hint: "Sobre la primera foto; vacío: sin título",
    show_sound: "Sonido de vídeo",
    show_sounds: ["Sin", "Suave"],
    show_sound_hint: "Suave: la música baja mientras suena un vídeo",
    show_no_videos: "No hay vídeos entre ellas",
    show_start: "Iniciar",
    show_listening: "Cerno escucha la música …",
    show_line: |length, photos, of, videos, all| {
        let photos = if photos == of {
            format!("{photos} fotos")
        } else {
            format!("{photos} de {of} fotos")
        };
        match (videos, all) {
            (_, 0) => format!("{length} · {photos}"),
            (1, 1) => format!("{length} · {photos} · 1 vídeo"),
            _ if videos == all => format!("{length} · {photos} · {videos} vídeos"),
            _ => format!("{length} · {photos} · {videos} de {all} vídeos"),
        }
    },
    show_choose: "Elegir …",
    show_choose_hint: "Qué sale en la presentación y qué no",
    show_choose_title: "Imágenes de la presentación",
    show_choose_tabs: ["Todas", "Dentro", "Fuera", "Vídeos"],
    show_choose_auto: "Cerno elige según la duración de la música. Un clic saca una imagen o la mete.",
    show_choose_hand: "Elegidas por ti: salen exactamente las imágenes claras.",
    show_auto: "Elegir automáticamente",
    show_auto_hint: "Cerno vuelve a elegir, según la música",
    show_done: "Listo",
    show_choose_keys: "Clic o Espacio: dentro o fuera · Mayús + clic: hasta aquí · Intro termina",
    show_reasons: [
        "Rechazada",
        "Probablemente borrosa",
        "Archivo incompleto",
        "Duplicada",
        "Serie: otra es mejor",
        "Música corta",
        "A mano",
    ],
    show_suggest: |name, length, all| {
        if all {
            format!("Con «{name}» ({length}) caben todas las buenas")
        } else {
            format!("Con «{name}» ({length}) caben más")
        }
    },
    show_add: "Añadir",
    show_rounds: |n| format!("La música suena {n} veces para que quepan todas"),
    show_online: |n| format!("{n} solo en línea: no salen"),
    show_unplayable: "No legible",
    show_silent: "Sin salida de audio: la presentación va sin música",
    show_keys: "Intro inicia · Espacio suena la música · ← → estilo · Esc cierra",
    show_end: "Terminar (Esc)",
    show_hear: "Ver con música",
    show_hear_off: "Sin sonido",
    show_hear_none: "No hay música marcada",
    show_search: "Buscar …",
    show_export: "Exportar …",
    show_export_hint: "Guardar como vídeo (E)",
    export_title: "Presentación en vídeo",
    export_name: "Nombre",
    export_folder: "Carpeta",
    export_size: "Tamaño",
    export_size_hints: [
        "Pequeño, para enviar",
        "Para televisores y proyectores",
        "Para televisores 4K, archivo grande",
    ],
    export_codec: "Formato",
    export_codec_hints: [
        "Se reproduce en todas partes",
        "Archivo más pequeño; algunos aparatos antiguos y navegadores no lo reproducen",
    ],
    export_no_codec: "Este sistema no tiene codificador para ello",
    export_no_encoder: "Este sistema no tiene codificador de vídeo",
    export_line: |length, fps, size| format!("{length} · {fps} imágenes por segundo · unos {size}"),
    export_rights: "Para publicarla necesitas los derechos de la música. Las piezas de Cerno son libres.",
    export_start: "Exportar",
    export_back: "Atrás",
    export_reveal: "Ver último vídeo",
    export_progress: |percent, left| match left {
        Some(left) => format!("{percent} % · faltan {left}"),
        None => format!("{percent} %"),
    },
    export_goes_on: "La exportación sigue en segundo plano. Mientras tanto puedes ver y valorar fotos.",
    export_cancel: "Cancelar exportación",
    export_stopping: "cancelando …",
    export_done: |name, size, dir| format!("Presentación guardada: {name} ({size}) en {dir}"),
    export_cancelled: "Exportación cancelada",
    export_failed: |err| format!("No se pudo guardar la presentación: {err}"),
    export_quit_title: "Exportación en curso",
    export_quit_text: "Si sales, Cerno cancela la exportación de la presentación. El vídeo no se guardará.",
    export_quit_no: "Seguir exportando",
    busy_exporting: "Forma parte de una presentación que se está exportando",
    pins_title: "Fotos fijadas",
    pins_hint: "Fotos fijadas de todas las carpetas – abrir una carpeta termina la colección",
    pins_folder_only: "Solo en una carpeta, no en las fotos fijadas",
    pins_none: "Ninguna foto fijada",
    confirm_clear_pins_title: "¿Desfijar todas las fotos?",
    confirm_clear_pins_text: |n| {
        if n == 1 {
            return "Hay una foto fijada. Deja de estarlo; la foto y sus estrellas se quedan."
                .to_owned();
        }
        format!(
            "{n} fotos de todas las carpetas están fijadas. Dejan de estarlo; las fotos y sus estrellas se quedan."
        )
    },
    btn_clear_pins: "Desfijar todas",
    filter_deleted_tooltip: "Fotos eliminadas de esta carpeta. Están en la carpeta oculta .originals: Ctrl+Z devuelve una a su sitio.",
    filter_deleted_none: "No hay fotos eliminadas en esta carpeta",
    filter_hide_rejected: "Ocultar rechazadas",
    filter_without: "sin",
    filter_hide_rejected_tooltip: "Las fotos rechazadas desaparecen y las demás se quedan. ×, en cambio, muestra solo las rechazadas.",
    menu_name_list: "Por lista de archivos …",
    name_list_title: "Filtrar por lista de archivos",
    name_list_intro: "Pega los nombres de archivo o números que eligió un cliente, uno por línea o separados por comas o puntos y coma. Mayúsculas y extensión dan igual; un número encuentra las cifras con las que termina un nombre.",
    name_list_hint: "IMG_0345, IMG_0351 …",
    name_list_missing: "No encontrados:",
    name_list_ambiguous: "En varias carpetas (se toman todas):",
    name_list_apply: "Aplicar",
    name_list_chip_tooltip: "Solo las fotos de la lista pegada: un clic vuelve a mostrar todas",
    name_list_found: |found, total| format!("{found} de {total} encontrados"),
    name_list_chip: |found, total| format!("Lista {found}/{total}  ×"),
    menu_keywords: "Por palabra clave …",
    keywords_title: "Filtrar por palabra clave",
    keywords_intro: "Solo las fotos con una de las palabras clave elegidas, o sin ninguna. El número indica cuántas fotos de la carpeta la tienen.",
    keywords_search_hint: "Buscar una palabra clave …",
    keywords_none: "Sin palabras clave",
    keywords_empty: "Las fotos de esta carpeta aún no tienen palabras clave.",
    keywords_unread: |n| {
        if n == 1 {
            "1 foto aún no se ha leído; sus palabras clave faltan aquí.".to_owned()
        } else {
            format!("{n} fotos aún no se han leído; sus palabras clave faltan aquí.")
        }
    },
    keywords_chip: |label| format!("Palabra clave: {label}  ×"),
    keywords_chip_tooltip: |names| format!("Solo fotos con: {names} – un clic muestra todas"),
    align_camera_hint: "Desplaza la hora de captura de todas las fotos de la cámara derecha en esta carpeta, para que la foto derecha se tomara en el mismo momento que la izquierda. Solo en el índice: los archivos conservan su hora.",
    align_needs_compare: "Primero compara dos fotos de cámaras distintas (C)",
    align_no_time: "A una de las dos fotos le falta la cámara o la hora de captura",
    align_same_camera: "Las dos fotos son de la misma cámara",
    menu_camera_time: "Hora de la cámara …",
    camera_time_title: "Hora de la cámara",
    cmd_rename: "Renombrar …",
    cmd_rename_all: "Renombrar …",
    rename_title: "Renombrar",
    rename_all_title: |n| {
        if n == 1 {
            "Renombrar 1 foto".to_owned()
        } else {
            format!("Renombrar {n} fotos")
        }
    },
    rename_patterns: [
        "Estándar",
        "Dropbox / OneDrive",
        "Android / Samsung",
        "Fecha, texto, contador",
    ],
    rename_name: "Nombre nuevo",
    rename_text: "Texto",
    rename_no_time: "Sin hora de captura – escribe un nombre",
    rename_keeps: "conserva su nombre (sin hora de captura)",
    rename_unchanged: "ya tiene este nombre",
    rename_apply: "Renombrar",
    rename_keys: "↑ ↓ o F1 – F4 eligen · Intro renombra · Esc cancela",
    rename_empty: "El nombre está vacío",
    rename_bad_char: |c| format!("«{c}» no puede ir en un nombre de archivo"),
    rename_reserved: "Windows reserva este nombre",
    rename_ending: "No puede terminar en punto o espacio",
    rename_too_long: "El nombre es demasiado largo",
    rename_taken: "Otro archivo ya tiene este nombre",
    rename_nothing: "Ninguna foto cambia de nombre",
    rename_count: |n, total| format!("{n} de {total} fotos cambian de nombre"),
    rename_done: |done, skipped, name, err| {
        let mut text = format!("{done} renombradas, {skipped} omitidas");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    camera_time_intro: "Si el reloj de una cámara iba mal, un desfase mueve la hora de captura de todas sus fotos en esta carpeta, para ordenar por hora de captura, las series y lo que se muestra. Solo en el índice; los archivos conservan su hora.",
    camera_time_reset: "Restablecer",
    camera_time_invalid: "Desfase como +h:mm:ss o −h:mm:ss, p. ej. +1:30:00",
    camera_time_apply: "Aplicar",
    camera_time_none: "Aún no hay fotos con cámara y hora de captura en esta carpeta.",
    camera_time_applied: "Hora de la cámara aplicada",
    camera_aligned: |camera, offset| format!("{camera}: hora de captura desplazada {offset}"),
    camera_time_photos: |n| {
        if n == 1 {
            "1 foto".into()
        } else {
            format!("{n} fotos")
        }
    },
    camera_time_tooltip: |taken, offset| format!("Hora de la cámara {taken}, ajustada {offset}"),
    cmd_pairs: "RAW+JPG como una sola foto",
    pairs_hint: "Un RAW y un JPG con el mismo nombre aparecen como una sola foto: se muestra el JPG. Estrellas, color y descripción van a los dos archivos, copiar, mover y eliminar se llevan ambos; las ediciones solo cambian el JPG.",
    cmd_update_check: "Buscar actualizaciones a diario",
    update_check_hint: "Una consulta al día a GitHub – nada sobre ti ni sobre tus fotos. No se descarga ni instala nada; los modelos y ExifTool solo se descargan si lo pides.",
    update_available: |v| format!("Cerno {v} está disponible – Configuración (Ctrl+,)"),
    cmd_update_download: |v| format!("Descargar Cerno {v} …"),
    update_ask_title: "¿Buscar actualizaciones?",
    update_ask_text: "¿Debe Cerno comprobar una vez al día si hay una versión nueva? No se envía nada sobre ti ni sobre tus fotos. Puedes cambiarlo más tarde en Configuración.",
    btn_update_yes: "Sí",
    btn_update_no: "No",
    pairs_on: "RAW+JPG aparecen como una sola foto",
    pairs_off: "RAW y JPG aparecen por separado",
    pair_badge: "RAW+JPG",
    cmd_live_pairs: "Live Photos como una foto",
    live_pairs_hint: "Una imagen del iPhone y el MOV corto del mismo nombre son una foto: las marcas van a la imagen, copiar, mover y eliminar llevan ambos, Espacio reproduce el movimiento",
    live_on: "Live Photos como una foto",
    live_off: "Imagen y clip de una Live Photo por separado",
    cmd_resume: "Seguir en la última foto",
    resume_setting_hint: "Una carpeta se abre de nuevo en la última foto mostrada; no se escribe nada en las fotos",
    resume_on: "Las carpetas se abren en la última foto",
    resume_off: "Las carpetas se abren en la primera foto",
    resume_notice: |name, at, total| {
        format!("Sigue en {name} ({at} de {total}) – Inicio para volver al principio")
    },
    live_badge: "LIVE",
    live_note: "Live Photo – Espacio reproduce el movimiento",
    pair_edit_jpeg_only: "Solo cambia el JPG: el RAW queda intacto.",
    pair_raw_marks: |marks| format!("RAW: {marks}"),
    filter_clear: "Mostrar todas",
    media_all: "Fotos y vídeos",
    media_photos: "Solo fotos",
    media_videos: "Solo vídeos",
    media_no_videos: "Esta carpeta no tiene vídeos",
    camera_all: "Todas las cámaras",
    camera_tooltip: "Solo las fotos de una cámara – dos cuerpos del mismo modelo por separado cuando las fotos indican su número de serie. Los vídeos no suelen tener datos de cámara y quedan fuera. Solo para esta carpeta.",
    camera_one: "Todas las fotos de esta carpeta son de una sola cámara",
    camera_none: "Aún no hay datos de cámara – el análisis los lee de las fotos",
    top_photos: |n| format!("Top {n} fotos"),
    top_purposes: [
        "Destacadas",
        "Avance",
        "Presentación",
        "Fotolibro",
        "Galería",
    ],
    top_tooltip: "Fotos, vídeos o ambos – o solo las mejores fotos, según tus estrellas (si no, la predicción), la estética y la nitidez, la mejor de cada serie primero. Las fotos rechazadas o borrosas y los duplicados no cuentan. La selección se mantiene hasta que cambie un filtro o elijas «Actualizar orden». En las fotos no cambia nada.",
    bulk_delete_top: "No con Top – son las mejores fotos",
    top_only_deleted: "No mientras solo «Eliminadas» esté marcado – las fotos eliminadas nunca están entre las mejores",
    deleted_with_top: "No con Top – las fotos eliminadas nunca están entre las mejores",
    filter_similar: "≈ Parecidas",
    filter_mode_hint: "←/→ elegir · Espacio: marcar o abrir · 0–9, X, V, S marcar · Retroceso: mostrar todo · Esc: listo",
    folder_mode_hint: "↑/↓ elegir · →/← desplegar/plegar · Intro: abrir · Alt+↑: carpeta superior · Esc: listo",
    filter_mode_name: "Filtros con el teclado",
    filter_similar_to: |name| format!("≈ como {name}"),
    menu_similar_to: |name| format!("Parecidas a {name}"),
    similar_tooltip: |percent| {
        format!("Solo las fotos que se parecen a la actual (desde {percent:.0} %) – tecla M")
    },
    similar_fact: |percent| format!("Parecido {percent:.0} %"),
    similar_needs_model: "Las fotos parecidas necesitan el modelo de estética (CLIP)",
    similar_not_analysed: "Esta foto aún no se ha analizado",
    similar_none: |percent| format!("Ninguna foto parecida (desde {percent:.0} %)"),
    refresh_order: "Actualizar orden",
    refresh_order_tooltip: "Hay puntuaciones nuevas desde que ordenaste y filtraste",
    analyzing_progress: |done, total| format!("Analizando {done} / {total}"),
    enable_aesthetics: "Activar estética…",
    enable_aesthetics_tooltip: |size| {
        format!("Descarga una sola vez los modelos de imagen para la estética ({size})")
    },
    add_v25: "Cargar V2.5…",
    add_v25_tooltip: |size| {
        format!(
            "Descarga una sola vez el segundo modelo de estética (SigLIP + V2.5, {size}): la estética pasa a ser la media de ambos modelos"
        )
    },
    downloading_model: |percent| format!("Descargando modelo {percent:.0} %"),
    aesthetics_loading: "Estética: cargando modelo…",
    aesthetics_failed: "Estética: error",

    sort_name: "Nombre",
    sort_rating: "Estrellas",
    sort_aesthetics: "Estética",
    sort_personal: "Predicción",
    sort_sharpness: "Nitidez",
    sort_taken: "Hora de captura",
    filter_unrated: "Sin estrellas",

    filter_rejected: "Rechazadas",
    selection_delete: "Eliminar",
    bulk_copy: "Copiar a …",
    bulk_move: "Mover a …",
    bulk_delete: "Eliminar",
    bulk_delete_hint: "Todas las fotos que muestra el filtro. A los 5 segundos pasan a la carpeta oculta .originals junto a ellas – nada se borra para siempre, Esc las recupera.",
    filter_selected: "Seleccionadas",
    selection_hint: "Ctrl+clic selecciona una foto o la quita, Mayús+clic un rango, un marco arrastrado en la cuadrícula o las escenas todas las fotos que toca, S la foto actual, Ctrl+A todas las fotos mostradas. Mientras haya fotos seleccionadas, copiar, mover, eliminar (también Supr) y renombrar todas las mostradas solo toman esas; F2 sigue renombrando la foto en pantalla. La selección dura hasta que se abre otra carpeta; no se guarda en ninguna parte.",
    selection_none: "No hay fotos seleccionadas",
    selection_all_hidden: "El filtro oculta todas las fotos seleccionadas",
    drop_card_open: "Cierra primero lo que está abierto (Esc) y vuelve a arrastrar la carpeta a la ventana",
    selection_cleared: "Selección borrada",
    selection_deleted: "Una foto eliminada no se puede seleccionar",
    selection_clear_tooltip: "Un clic o Esc borra la selección",
    sel_bulk_hint: "Las fotos seleccionadas que muestra el filtro. Las que oculta no se tocan. Sin selección, la fila toma todas las fotos mostradas.",
    cmd_select_all: "Seleccionar todas",
    cmd_clear_selection: "Borrar selección",
    cmd_pin_selection: "Fijar",
    selected_count: |n, hidden| {
        let s = if n == 1 { "" } else { "s" };
        if hidden == 0 {
            format!("{n} seleccionada{s}")
        } else {
            format!(
                "{n} seleccionada{s} · {hidden} oculta{}",
                if hidden == 1 { "" } else { "s" }
            )
        }
    },
    selection_pinned: |n| {
        if n == 1 {
            "1 foto fijada".to_owned()
        } else {
            format!("{n} fotos fijadas")
        }
    },
    delete_rejected_hint: "Todas las fotos rechazadas de la carpeta, también las que el filtro oculta ahora. A los 5 segundos pasan a la carpeta oculta .originals – nada se borra para siempre.",
    bulk_restore: "Devolver las eliminadas",
    bulk_restore_hint: "Todas las fotos eliminadas que muestra el filtro vuelven a su carpeta. Si el nombre ya está ocupado, la foto recibe un número: no se sobrescribe nada.",
    photos_shown: |shown, total| format!("{shown} de {total} fotos"),
    photos_count: |n| format!("{n} {}", if n == 1 { "foto" } else { "fotos" }),
    photos_badge_tooltip: "Cuántas fotos muestra ahora el filtro – «Fotos mostradas» de la barra de menú actúa exactamente sobre estas.",
    filtered_position: |pos, shown, total| format!("{pos} / {shown} de {total}"),
    filtered_hint: |key| {
        format!(
            "Un filtro oculta fotos. Haz clic o pulsa F para mostrar la barra de filtros, {key} para desactivarlo un momento."
        )
    },
    filter_aside_set: |key| {
        format!("Filtro desactivado – se ven todas las fotos. {key} lo recupera.")
    },
    filter_aside_mark: |key| format!("Filtro desactivado – {key}"),
    filter_aside_hint: |key| {
        format!(
            "El filtro está apartado: se ven todas las fotos. Haz clic o pulsa {key} para recuperarlo."
        )
    },
    filter_aside_none: |key| {
        format!("No hay ningún filtro activo – {key} no tiene nada que apartar.")
    },
    filter_aside_opened: |name, key| {
        format!("Filtro desactivado un momento para mostrar {name}; {key} lo recupera.")
    },
    unsaved_fact: |n| {
        if n == 1 {
            "1 marca no guardada".to_owned()
        } else {
            format!("{n} marcas no guardadas")
        }
    },
    unsaved_tooltip: "Cerno no pudo escribirlas en los archivos y lo vuelve a intentar. Haz clic para ver cuáles y por qué.",
    unsaved_text: "Cerno no pudo escribir las marcas de estas fotos en sus archivos. Lo vuelve a intentar solo – o ahora, por ejemplo tras cerrar el programa que tiene un archivo abierto.",
    unsaved_exit_text: "Si sales ahora, se pierden: los archivos conservan lo que tenían.",
    unsaved_more: |n| format!("… y {n} más"),
    unsaved_retrying: "Reintentando…",
    unsaved_all_saved: "Todas las marcas guardadas.",
    label_red: "Rojo",
    label_yellow: "Amarillo",
    label_green: "Verde",
    label_blue: "Azul",
    label_purple: "Morado",
    meter_aesthetics_tooltip: "Estética: media de LAION y V2.5 en una escala fija. Una foto tiene el mismo valor en cualquier carpeta, como la nitidez.\nValores por separado: panel de detalles (Tab)",
    meter_sharpness: "Nitidez",
    eyes_soft: "ojos borrosos",
    eyes_soft_tooltip: "Ojos borrosos: la cara más grande está borrosa; el enfoque está en otro sitio, o se movió.",
    probably_blurry: "probablemente borrosa",
    incomplete_fact: "Archivo incompleto",
    incomplete_tooltip: "El archivo termina antes que la imagen – la parte que falta se ve gris. Revisa el original, por ejemplo en la tarjeta de memoria.",
    analyzing: "Analizando…",
    saving: "Guardando…",
    auto_advance_on: "Avance automático",
    series_position: |index, len| format!("Serie {index} / {len}"),
    duplicate_of: |name| format!("Duplicado de {name}"),
    rejected: "Rechazada",
    filmstrip_video: "Vídeo",
    star_tooltip: |n| format!("{n} ★ – tecla {n}"),
    personal_hint: |stars| {
        format!(
            "Predicción: {stars:.1} ★ – las estrellas que Cerno cree que darías. Aún no es tu valoración"
        )
    },
    zoom: |percent| format!("Zoom {percent:.0} %"),
    zoom_preview: |percent| format!("Zoom {percent:.0} % de la vista previa"),
    small_preview_tooltip: |px| {
        format!(
            "Vista previa de solo {px} px – demasiado pequeña para juzgar la nitidez; fotografiar en RAW+JPG"
        )
    },
    digital_zoom: |ratio| format!("Zoom digital {ratio:.1}×"),
    button_toolbar: "Barra de filtros",
    button_details: "Panel de detalles",
    button_filmstrip: "Tira de miniaturas",
    button_help: "Ayuda",
    view_photo: "Foto",
    view_grid: "Cuadrícula",
    view_scenes: "Escenas",
    view_faces: "Caras",
    faces_video: "En los vídeos no se buscan caras",
    filmstrip_in_grid: "No hace falta en la cuadrícula – F5 vuelve a la foto",
    grid_no_date: "sin fecha",
    filmstrip_in_scenes: "No hace falta en las escenas – F5 vuelve a la foto",
    sort_in_scenes: "La vista de escenas siempre sigue la hora de captura – este orden vuelve fuera de ella",
    scene_untimed: "Sin hora de captura",
    scene_singles: "Fotos sueltas",
    faces_button: |n| {
        if n == 1 {
            "Mostrar 1 cara en grande (F8)".to_owned()
        } else {
            format!("Mostrar {n} caras en grande (F8)")
        }
    },
    button_side_bar: "Barra de menú",
    bar_rotate: "Girar",
    bar_colour: "Color",
    bar_stars: "Estrellas",
    bar_align_camera: "Igualar cámaras",
    bar_overlay_sharpness: "Nitidez",
    bar_overlay_exposure: "Exposición",
    bar_none_rejected: "Ninguna foto de la carpeta está rechazada.",
    bar_none_deleted: "No se muestran fotos eliminadas: la casilla de la papelera de la barra de filtros las muestra.",
    button_language: |name| format!("Idioma: {name}"),

    cmd_fullscreen: "Pantalla completa",
    cmd_compare: "Comparar",
    cmd_quad: "Vista de cuatro",
    cmd_zoom: "Vista al 100 %",
    cmd_split: "Dividida: entera, 100 %",
    menu_overlay: "Revisar",
    overlay_off: "Desactivada",
    overlay_sharpness: "Bordes nítidos",
    overlay_exposure: "Luces y sombras recortadas",
    overlay_fact_sharpness: "Revisar: nitidez",
    overlay_fact_exposure: "Revisar: exposición",
    overlay_hint_sharpness: "Nitidez: el morado marca los bordes más nítidos de la foto",
    overlay_hint_exposure: "Exposición: rojo = quemado, azul = negro empastado",
    overlay_hint_off: "Revisión desactivada",
    overlay_show_on_photo: "Mostrar en la foto (O)",
    cmd_reject: "Rechazar",
    cmd_delete_rejected: "Eliminar las rechazadas",
    cmd_auto_advance: "Avanzar tras marcar",
    cmd_pad_advance: "Mando: avanzar tras marcar",
    pad_advance_hint: "Las estrellas y el rechazo con el mando pasan a la foto siguiente, como la tecla con Mayús",
    pad_none: "Ningún mando conectado",
    pad_found: "Mando reconocido: los gatillos y el stick izquierdo pasan las fotos, la cruceta da de 2 a 5 estrellas, X rechaza, Start muestra más",
    cmd_subfolders: "Incluir subcarpetas",
    subfolders_on: "Subcarpetas incluidas",
    subfolders_off: "Solo esta carpeta, sin subcarpetas",
    menu_view: "Vista",
    menu_external: "Editar en otro programa",
    external_other: "Otro programa …",
    external_chooser: "«Abrir con» del sistema …",
    external_default: "Abrir con el programa predeterminado",
    reveal_explorer: "Mostrar en el Explorador",
    reveal_file_manager: "Mostrar en el gestor de archivos",
    external_pick_title: "Elegir un programa para editar",
    external_opened: |name| {
        format!(
            "Abierto en {name}: al guardar, Cerno muestra la nueva versión; el original queda en .originals"
        )
    },
    external_reloaded: |name| format!("{name} se guardó en otro programa: recargado"),
    external_failed: |err| format!("No se abrió: {err}"),
    menu_language: "Idioma",
    menu_models: "Modelos de IA",
    settings_general: "General",
    settings_photos: "Fotos",
    settings_marking: "Valoración",
    settings_data: "Datos",
    auto_advance_hint: "Tras estrellas, un color o un rechazo llega enseguida la foto siguiente, sin Mayús",
    exiftool_explain: "ExifTool escribe estrellas, colores, comentarios y palabras clave en las fotos.",
    data_folder: "Carpeta de datos",
    models_folder: "Carpeta de modelos",
    menu_visible: "Fotos mostradas",
    menu_selection: "Selección",
    menu_folder: "Carpeta completa",
    menu_pins: "Fijadas · todas las carpetas",
    menu_filter: "Filtrar",
    menu_hidden: |n| format!("{n} oculta{}", if n == 1 { "" } else { "s" }),
    menu_settings: "Configuración",
    label_none: "Sin color",
    loading: "Cargando…",
    cannot_show: "No se puede mostrar esta imagen",
    no_match: "Ninguna foto coincide con el filtro",
    deleted_only: |n| {
        if n == 1 {
            "No hay fotos aquí: 1 foto eliminada se puede devolver.".to_owned()
        } else {
            format!("No hay fotos aquí: {n} fotos eliminadas se pueden devolver.")
        }
    },
    deleted_show: |n| format!("Mostrar fotos eliminadas ({n})"),
    aside_none: "No hay fotos eliminadas en .originals: se ven las fotos de la carpeta.",
    aside_opened: |n| {
        if n == 1 {
            "1 foto eliminada de esta carpeta. Ctrl+Z la devuelve; desmarca «Eliminadas» en el filtro para ver todas las fotos.".to_owned()
        } else {
            format!(
                "{n} fotos eliminadas de esta carpeta. Ctrl+Z devuelve la que se ve; desmarca «Eliminadas» en el filtro para ver todas las fotos."
            )
        }
    },
    aside_kept: |name| {
        format!(
            "El original guardado de {name}: se ve la foto editada, Ctrl+Z la devuelve al original."
        )
    },
    drop_to_open: "Suelta para abrir",
    compare_left: "Izquierda",
    compare_right: "Derecha",
    compare_left_badge: "I",
    keeps_this: |key| format!("{key} conserva esta"),
    compare_needs_two: "Para comparar hacen falta al menos dos fotos",
    compare_last: "No hay más fotos: termina la comparación",
    deleting: |n| {
        if n == 1 {
            "1 foto pasa a la carpeta oculta .originals   ·   Esc para deshacer".to_owned()
        } else {
            format!("{n} fotos pasan a la carpeta oculta .originals   ·   Esc para deshacer")
        }
    },
    delete_failed: |n, name, err| format!("No se pudieron eliminar {n} foto(s) – {name}: {err}"),
    blurry_tooltip: |missed, percent| {
        if missed {
            format!("Ojos borrosos: el enfoque está en otro sitio (nitidez {percent:.0} %)")
        } else {
            format!("Probablemente borrosa: nitidez de solo {percent:.0} %")
        }
    },

    db_unavailable: |err| format!("Las puntuaciones no se guardan en esta sesión: {err}"),
    writer_stopped: "Las marcas ya no se escriben en los archivos – error interno (crash.log en la carpeta de datos). Reinicia Cerno.",
    internal_error: "Error interno – se detuvo el comando, Cerno sigue funcionando (detalles en crash.log de la carpeta de datos).",
    cannot_open: |path, err| format!("No se puede abrir {path}: {err}"),
    no_photos_in: |dir| format!("No hay fotos ni vídeos compatibles en {dir}"),
    rating_not_saved: |name| format!("Marca no guardada: {name} – Cerno lo vuelve a intentar"),
    open_folder: "Abrir carpeta",
    transfer_copy_cmd: "Copia todo lo que muestra el filtro actual a …",
    transfer_move_cmd: "Mueve todo lo que muestra el filtro actual a …",
    transfer_same_folder: "Esa ya es la carpeta abierta",
    transfer_busy: "Ya hay una copia o un movimiento en curso",
    transfer_done: |moved, done, skipped, name, err| {
        let verb = if moved { "movidas" } else { "copiadas" };
        let mut text = format!("{done} {verb}, {skipped} omitidas");
        if !name.is_empty() {
            text.push_str(&format!(" – {name}: {err}"));
        }
        text
    },
    transfer_progress: |moved, at, total, sizes, file| {
        let verb = if moved { "Moviendo" } else { "Copiando" };
        let mut text = format!("{verb} {at} / {total} fotos – {sizes}");
        if !file.is_empty() {
            text.push_str(&format!(" – {file}"));
        }
        text
    },
    rename_progress: |at, total| format!("Cambiando el nombre {at} / {total} fotos …"),
    download_title: "Activar la puntuación estética",
    download_text: |clip, v25, size| {
        let mut text = String::from("A la puntuación estética le falta:\n");
        if clip {
            text.push_str("\n• CLIP ViT-L/14 – de Hugging Face (Xenova/clip-vit-large-patch14)");
        }
        if v25 {
            text.push_str("\n• SigLIP + Aesthetic Predictor V2.5 – de la release de GitHub models-1 de Cerno (la parte V2.5 es AGPL-3.0)");
        }
        text.push_str(&format!(
            "\n\n¿Descargar ahora ({size})? Los archivos van a la carpeta de datos de Cerno y solo se descargan una vez; una descarga interrumpida continúa la próxima vez."
        ));
        text
    },
    btn_download: "Descargar",
    btn_cancel: "Cancelar",
    btn_close: "Cerrar (Esc)",
    btn_retry: "Reintentar",
    btn_quit_anyway: "Salir de todos modos",
    aesthetics_offer: |size| {
        format!(
            "La puntuación estética necesita modelos de imagen ({size}): Configuración (Ctrl+,) › Modelos de IA."
        )
    },
    exiftool_offer: |size| {
        format!(
            "Cerno guarda estrellas y colores con ExifTool ({size}): Configuración (Ctrl+,) › Datos."
        )
    },
    exiftool_title: "Descargar ExifTool",
    exiftool_text: |size| {
        format!(
            "Cerno escribe estrellas, colores, comentarios y ediciones en las fotos con ExifTool, la herramienta libre de Phil Harvey.\n\n¿Descargarla ahora desde la fuente oficial (SourceForge, {size})? Va a la carpeta de datos de Cerno; una descarga interrumpida continúa la próxima vez."
        )
    },

    section_aesthetics: "Estética",
    section_sharpness: "Nitidez",
    section_exposure: "Exposición",
    section_attributes: "Atributos CLIP",
    row_aesthetics: "Estética (media)",
    section_histogram: "Histograma",
    section_file: "Archivo",
    row_size: "Tamaño",
    row_load_time: "Tiempo de carga",
    row_file_size: "Tamaño del archivo",
    row_jpeg_quality: "Calidad JPEG",
    explain_jpeg_quality: "Estimada a partir de las tablas de cuantización del archivo: la calidad en sí no se guarda. 4:2:0 significa color a media resolución (habitual en cámaras), 4:4:4 a resolución completa.",
    row_complete: "Completo",
    incomplete_value: "no – falta el final",
    explain_raw_preview: "En los archivos RAW, Cerno muestra el JPEG que incrustó la cámara, sin revelado RAW. El color y la exposición son los de la cámara, y el 100 % es el tamaño de esta vista previa, no el del sensor. El histograma y la exposición miden la vista previa.",
    row_sharpness_check: "Control de nitidez",
    small_preview_value: "vista previa muy pequeña",
    row_container: "Contenedor",
    row_duration: "Duración",
    row_video: "Vídeo",
    row_frame_rate: "Fotogramas/s",
    row_video_bitrate: "Tasa de vídeo",
    row_audio: "Audio",
    row_audio_bitrate: "Tasa de audio",
    row_bitrate: "Tasa total",
    no_audio: "sin pista de audio",
    variable_frame_rate: "variable",
    channels: |n| match n {
        1 => "Mono".to_owned(),
        2 => "Estéreo".to_owned(),
        6 => "5.1".to_owned(),
        8 => "7.1".to_owned(),
        n => format!("{n} canales"),
    },
    row_location: "Ubicación",
    row_camera: "Cámara",
    camera_only_this: "Mostrar solo las fotos de esta cámara",
    camera_show_all: "Volver a mostrar todas las cámaras",
    tab_values: "Valores",
    tab_edit: "Editar",
    grid_size_small: "Miniaturas pequeñas",
    grid_size_medium: "Miniaturas medianas",
    grid_size_large: "Miniaturas grandes",
    grid_size_wheel: "Ctrl+rueda del ratón también cambia el tamaño",
    grid_size_none: "No hay fotos en esta carpeta",
    tab_description: "Descripción",
    tab_menu: "Menú",
    tab_folders: "Carpetas",
    folders_all: "Todas las carpetas",
    folders_unreadable: "No se puede leer",
    folders_up: "Un nivel más arriba",
    folders_more: |n| format!("+{n} más"),
    section_comment: "Comentario",
    section_keywords: "Palabras clave",
    comment_hint: "Escribir un comentario …",
    keyword_hint: "Añadir palabra clave …",
    keyword_remove: "Quitar",
    keyword_too_long: "Los programas antiguos solo ven los primeros 64 caracteres (las letras acentuadas cuentan doble). Se guarda completa.",
    comment_too_long: "Los programas antiguos solo ven los primeros 2000 caracteres (las letras acentuadas cuentan doble). Se guarda completo.",
    description_note: "Intro añade una palabra clave, ↑/↓ eligen una sugerencia, Esc sale del campo. El comentario y las palabras clave se escriben en el archivo (IPTC y XMP), donde Windows, Lightroom y digiKam los leen.",
    description_waiting: "Leyendo …",
    row_laion: "LAION (CLIP)",
    row_v25: "V2.5 (SigLIP)",
    row_personal: "Predicción",
    row_frame: "Imagen completa",
    row_eyes: "Ojos",
    row_highlights: "Luces quemadas",
    row_shadows: "Sombras empastadas",
    attributes: [
        "Calidad general",
        "Nítida",
        "Buena luz",
        "Bien compuesta",
        "Poco ruido",
        "Colorida",
    ],
    explain_laion: "Lo bonita que le parece la foto a una IA entrenada con muchas valoraciones de personas. Le gustan sobre todo las personas, los retratos y la comida.",
    explain_v25: "Una IA más reciente para la misma pregunta, mejor con fotos del día a día. Le gustan sobre todo los paisajes, el agua y las tomas aéreas.",
    explain_personal: "Las estrellas que Cerno cree que le darías. Aprende de tus propias estrellas y de las fotos que rechazas.",
    explain_aesthetics: "El valor bajo la foto: la media de las dos IA de abajo, de 0 % (poco atractiva) a 100 % (muy atractiva). La mayoría de las fotos queda entre 40 y 60 %; a partir de 80 % es muy bueno. La escala es fija – una foto tiene el mismo valor en cualquier carpeta.",
    explain_frame: "La nitidez de las zonas más nítidas, en una escala fija: una foto tiene el mismo valor en cualquier carpeta. Por debajo del 50 % cuenta como probablemente borrosa.",
    explain_eyes: "Nitidez en los ojos de la cara más grande, sea cual sea su tamaño en la imagen. Si están borrosos, el enfoque estaba en otro sitio o la cara se movió, y Cerno muestra un símbolo junto a la nitidez.",
    explain_highlights: "Zonas de blanco puro, sin ningún detalle. Más del 1 % merece un vistazo.",
    explain_shadows: "Zonas de negro puro, sin ningún detalle. A menudo es intencionado; más del 5 % se marca.",
    explain_attributes: "La IA compara la foto con dos descripciones opuestas. 50 % significa empate, cerca de 100 % claramente la primera.",
    explain_attribute: [
        "buena foto – mala foto",
        "nítida – borrosa",
        "buena luz – mala luz",
        "bien compuesta – mal compuesta",
        "limpia – con ruido",
        "colorida – apagada",
    ],
    explain_models: "Dónde se ejecuta cada IA: DirectML = tarjeta gráfica, CPU = procesador. ± indica cuánto suele desviarse la predicción.",
    models_intro: "Una IA valora la belleza de cada foto. Después puedes ordenar y filtrar por ese valor. Cerno también aprende de tus estrellas lo que te gusta. Todo funciona en tu ordenador, ninguna foto sale de él.",
    models_details: "Detalles",
    note_no_embedding: "aún sin datos CLIP",
    note_learning: |n, of| format!("aprendiendo – {n} de {of} fotos"),
    note_analysing: "analizando…",
    note_no_face: "ninguna cara",
    note_faces_too_small: |n| {
        if n == 1 {
            "1 cara, demasiado pequeña".to_owned()
        } else {
            format!("{n} caras, demasiado pequeñas")
        }
    },
    note_needs_clip: "necesita el modelo CLIP",
    model_missing: "no instalado",
    model_downloading: |percent| format!("descargando {percent:.0} %"),
    model_ready: "listo",
    model_loading: "cargando…",
    model_removing: "eliminando…",
    model_failed: "error",
    model_faces: "Caras",
    model_personal: "Predicción",
    taste_trained: |n, error| format!("{n} fotos, ±{error:.1} ★"),
    taste_photos: |n| format!("{n} fotos"),
    taste_untrained: "aún sin entrenar",
    exiftool_found: |version, downloaded| {
        let from = if downloaded {
            "descargado por Cerno"
        } else {
            "instalado"
        };
        if version.is_empty() {
            from.to_owned()
        } else {
            format!("{version} · {from}")
        }
    },
    exiftool_absent: "falta",
    exiftool_bundled: |version| {
        if version.is_empty() {
            "incluido".to_owned()
        } else {
            format!("{version} · incluido")
        }
    },
    exiftool_install_with: "Instálalo con este comando en un terminal:",
    exiftool_old_state: |version| {
        format!("{version}: demasiado antiguo (se necesita 12.24 o posterior)")
    },
    exiftool_downloading: |percent| format!("descargando … {percent:.0} %"),
    btn_exiftool: |size| format!("Descargar ExifTool ({size})"),
    exiftool_outdated: |version, newer| {
        format!("{version} · descargado por Cerno – {newer} disponible")
    },
    btn_exiftool_update: |newer, size| format!("Descargar ExifTool {newer} ({size})"),
    exiftool_update_hint: |version, newer| {
        format!(
            "ExifTool {newer} está disponible (Cerno usa {version}): Configuración (Ctrl+,) › Datos."
        )
    },
    taste_sources: |stars, rejected| {
        format!(
            "Aprendida de {stars} fotos con estrellas y {rejected} rechazadas – las rechazadas cuentan como 0 ★, las eliminadas no cuentan."
        )
    },
    btn_reset_taste: "Restablecer la predicción",
    btn_delete_models: "Eliminar modelos",
    index_label: "Índice",
    btn_check_index: "Comprobar y compactar",
    check_index_tooltip: "Comprueba el índice, guarda una copia (cerno-backup.db) y libera el espacio sin usar. Las fotos no se tocan.",
    index_in_memory: "No se pudo abrir el índice: Cerno funciona sin él.",
    index_checking: "Comprobando …",
    index_repairing: "Reparando …",
    confirm_repair_index_title: "Índice dañado",
    btn_repair_index: "Reparar",
    index_repaired: "Índice reparado. El archivo dañado queda al lado, en la carpeta de datos.",
    index_compacted: |before, after| {
        format!("Índice correcto · {before} → {after} · copia: cerno-backup.db")
    },
    confirm_repair_index_text: |n| {
        format!(
            "La comprobación encontró {n} errores en el índice; no se compactó nada. Reparar guarda primero una copia (cerno-backup.db) y luego reconstruye el índice con todo lo que aún se puede leer. El archivo dañado queda al lado. Después Cerno indica lo que no se pudo leer."
        )
    },
    index_repaired_lost: |tables| {
        format!(
            "Índice reparado, pero no todo era legible: {tables}. El archivo dañado queda al lado, en la carpeta de datos."
        )
    },
    index_failed: |err| {
        format!("El mantenimiento del índice falló, el índice no ha cambiado: {err}")
    },
    models_deleted: "Modelos eliminados",
    models_downloaded: "Modelos descargados: ahora se calcula la estética",
    download_failed: |err| {
        format!("La descarga falló: {err}. Un nuevo intento continúa donde se detuvo")
    },
    exiftool_ready: "ExifTool está listo: ahora se guardan estrellas y colores",
    exiftool_failed: |err| {
        format!("No se pudo descargar ExifTool: {err}. Un nuevo intento continúa desde ahí")
    },
    copy_path: "Copiar ruta",
    path_copied: "Ruta copiada",
    confirm_reset_taste_title: "¿Restablecer la predicción?",
    confirm_reset_taste_text: "Cerno olvidará lo aprendido de tus estrellas y fotos rechazadas. Las estrellas en los archivos de foto no cambian.",
    confirm_delete_models_title: "¿Eliminar los modelos descargados?",
    confirm_delete_models_text: |size| {
        format!(
            "Quita del disco los archivos de modelos descargados ({size}). Los valores guardados permanecen en la base de datos; los modelos se pueden volver a descargar."
        )
    },

    cmd_rotate_ccw: "Girar 90° a la izquierda",
    cmd_rotate_cw: "Girar 90° a la derecha",
    cmd_crop: "Recortar y enderezar",
    cmd_undo: "Deshacer",
    edit_not_jpeg: "Enderezar, recortar, girar y Ctrl+Z solo funcionan con JPEG.",
    video_play_hint: "Reproducir (Espacio)",
    video_play_pause: "Reproducir / pausa (Espacio)",
    video_mute: "Sonido sí / no",
    video_volume: "Volumen (↑ ↓)",
    video_volume_live: "Volumen",
    video_no_zoom: "Los vídeos no se amplían",
    video_no_compare: "Los vídeos no se pueden comparar",
    video_no_sound: "Sin sonido: Cerno no encontró ninguna salida de audio; el vídeo se reproduce sin sonido",
    video_play_failed: |err| format!("No se puede reproducir el vídeo: {err}"),
    edit_writing: "Escribiendo la foto…",
    edit_cancelled: "Se muestra otra foto: edición cancelada",
    busy_editing: "La edición sigue abierta: Intro aplica, Esc cancela",
    busy_copying: "Esta foto se está copiando; en un momento vuelve a ser posible",
    busy_moving: "Esta foto se está moviendo",
    busy_renaming: "Se está renombrando",
    busy_repairing: "Se está reparando el índice – posible de nuevo en un momento",
    full_unavailable: "Vista previa – no se pudo leer la resolución completa",
    busy_deleted: "Foto eliminada: devuélvela primero a su sitio (Ctrl+Z)",
    edit_needs_index: "Editar necesita el índice, que no se pudo abrir",
    exiftool_missing: "Estrellas, colores y edición necesitan ExifTool: Configuración (Ctrl+,) › Datos",
    exiftool_too_old: "El ExifTool instalado es demasiado antiguo (se necesita 12.24 o posterior): Configuración (Ctrl+,) › Datos",
    exiftool_loading: "Descargando ExifTool: enseguida se podrán poner estrellas y colores",
    exiftool_install: |command| {
        match command {
        Some(command) => format!("Estrellas, colores y edición necesitan ExifTool. Instálalo con: {command}"),
        None => "Estrellas, colores y edición necesitan ExifTool. Instálalo con el gestor de paquetes (paquete «exiftool» o «perl-image-exiftool»).".to_owned(),
    }
    },
    edit_reencoded: "JPEG recodificado – Ctrl+Z recupera el original.",
    undo_done: "Original recuperado",
    undo_nothing: "No se guarda ningún original de esta foto",
    undo_mark_row: |what, name| format!("Deshacer {what} – {name}"),
    undo_what_stars: "las estrellas",
    undo_what_reject: "el rechazo",
    undo_what_colour: "el color",
    undo_what_edit: "la edición",
    undo_what_rename: "renombrado",
    undo_what_pin: "fijación",
    undo_mark_done: |name, value| format!("Deshecho – {name}: {value}"),
    cmd_restore: "Devolver a su sitio",
    restored: |n, renamed, name| match (n, renamed) {
        (1, 0) => format!("Devuelta a su sitio: {name}"),
        (1, _) => format!("Devuelta como {name}: el nombre estaba ocupado"),
        (n, 0) => format!("{n} fotos devueltas a su sitio"),
        (n, r) => format!("{n} fotos devueltas a su sitio, {r} con un nombre nuevo"),
    },
    restore_failed: |n, name, err| format!("No se pudieron devolver {n} foto(s) – {name}: {err}"),
    deleted_mark: "Eliminada",
    faces_loading: "Buscando caras…",
    faces_unknown: "Aún sin analizar: las caras llegarán después.",
    faces_none: "No se detectaron caras",
    faces_only_small: "Solo caras pequeñas: demasiado pequeñas para juzgar",
    faces_zoom_hint: "Haz clic para acercar esta cara",
    faces_grid_hint: "Un clic o su número (1–9) acerca una cara · ← → cambia de foto · Esc cierra",
    cmd_face_grid: "Todas las caras en grande",
    raw_preview_fact: "Vista previa RAW",
    preview_word: "vista previa",
    edit_failed: |detail| format!("No se ha escrito: {detail}"),
    edit_hint_crop: "Rueda o , . gira · flechas mueven · +/− tamaño · A: proporción · X: horizontal/vertical · Mayús más fino · Intro aplica, Esc cancela",
    ratio_original: "Original",
    crop_landscape: "Horizontal",
    crop_portrait: "Vertical",

    help_title: "Ayuda",
    help_intro: "Cerno muestra tus fotos al instante y te ayuda a seleccionarlas. Las estrellas y los colores se guardan en el archivo, sin cambiar su fecha; todo lo demás queda en la base de datos de Cerno.",
    help_drop: "o arrástrala a la ventana · Ctrl+O",
    help_close: "Esc, H o F1 cierra esta página",
    help_tab_keys: "Atajos",
    help_tab_tips: "Consejos",
    help_pages_hint: "←/→ cambia de página",
    settings_about: "Acerca de Cerno",
    help_tab_pad: "Mando",
    pad_intro: "Cerno reconoce solo un mando por USB o Bluetooth. Los nombres son los del mando de Xbox; en otros cuenta el lugar del botón (PlayStation: ✕ = A, ○ = B, □ = X, △ = Y).",
    pad_labels: [
        ["LT", "Foto anterior", "mantenido, sigue"],
        ["LB", "Comparar", "sí / no"],
        [
            "Stick izquierdo",
            "Pasar fotos ← →",
            "en la cuadrícula también filas ↑ ↓",
        ],
        [
            "Cruceta",
            "2 · 3 · 4 · 5 estrellas",
            "otra vez: sin estrellas",
        ],
        ["Back", "Deshacer", "la última acción, también eliminar"],
        ["RT", "Foto siguiente", "mantenido, sigue"],
        ["RB", "Cuadrícula", "sí / no"],
        ["Y", "Fijar", "otra vez: desfijar"],
        ["B", "Atrás", "en todas partes, como Esc"],
        ["A", "Entrar", "100 %, abrir la foto, elegir"],
        ["X", "Rechazar", "otra vez: quitar el rechazo"],
        ["Stick derecho", "Moverse", "por la foto ampliada"],
        [
            "Start",
            "Menú rápido",
            "eliminar, pantalla completa, botones",
        ],
    ],
    pad_buttons: "Ver los botones",
    pad_choose: "elegir",
    pad_close: "atrás",
    pad_notes: [
        "Poco después de las estrellas o un rechazo llega la foto siguiente; hasta entonces se puede cambiar la valoración. «Mando: avanzar tras marcar» en la configuración lo desactiva. Una sola estrella se da con el teclado o el ratón.",
        "Tras eliminar quedan 5 segundos para recuperar la foto con B, como siempre.",
        "En el menú y la ayuda, el stick izquierdo mueve la selección. En una pregunta, A elige y B vuelve atrás; lo que no se puede deshacer solo se confirma con el ratón o el teclado. El mando descansa al escribir y recortar, en las listas y cuando otra ventana está delante.",
    ],
    about_intro: "Cerno muestra las fotos sin esperas y ayuda a seleccionarlas, en local, sin cuenta ni nube. Software libre: el código fuente es abierto.",
    about_version: "Versión",
    about_license: "Licencia",
    about_source: "Código fuente",
    about_bugs: "Informar de un error",
    about_bugs_text: "¿Algo no funciona? Descríbelo en un issue de GitHub; hace falta una cuenta gratuita de GitHub. La versión y el sistema ya están rellenados; no hacen falta fotos ni nombres de archivo. Si Cerno se cerró de golpe, adjunta los archivos crash.log y cerno.previous.log de la carpeta de datos (sección Datos). El registro nombra las carpetas abiertas: revísalo antes si quieres.",
    about_bug_link: "Informar en GitHub",
    about_open_data: "Abrir la carpeta de datos",
    about_wishes: "Ideas",
    about_wishes_text: "¿Una idea que haga más simple o rápido seleccionar fotos con Cerno? Escríbela como propuesta, también con una cuenta de GitHub.",
    about_wish_link: "Proponerla en GitHub",
    crash_title: "Cerno se cerró de forma inesperada",
    crash_text: "Cerno falló la última vez.",
    crash_gpu: "La última vez la valoración por IA se ejecutaba en la tarjeta gráfica. Esta vez Cerno la calcula en el procesador: más lento, pero más seguro.",
    crash_gpu_always: "Por segunda vez la valoración por IA se ejecutaba en la tarjeta gráfica. A partir de ahora Cerno la calcula siempre en el procesador. Se puede cambiar en Configuración ▸ Modelos de IA.",
    crash_where: "Lo ocurrido está en crash.log y cerno.previous.log, en la carpeta de datos. Si vuelve a pasar, avísanos en Configuración ▸ Acerca de Cerno.",
    btn_keep_cpu: "Usar siempre el procesador",
    btn_crash_close: "Cerrar",
    cmd_analysis_cpu: "Valoración por IA en el procesador",
    analysis_cpu_hint: "Más lento, pero seguro si el controlador gráfico falla durante la valoración por IA. Se aplica desde el próximo inicio.",
    analysis_cpu_fixed: "En Linux Cerno calcula siempre la valoración por IA en el procesador.",
    crash_last: |message| format!("Último mensaje: {message}"),
    about_third_party: "Terceros",
    about_third_party_text: "Cerno usa bibliotecas libres de otros, entre ellas libheif y GStreamer con FFmpeg (LGPL), y descarga a petición ExifTool y los modelos de estética (V2.5 bajo AGPL). Sus licencias acompañan al programa.",
    about_third_party_link: "Todos los terceros y licencias",
    update_never: "Aún no comprobado.",
    update_checking: "Comprobando …",
    update_current: "Cerno está actualizado.",
    update_failed: "No se pudo contactar con GitHub – inténtalo más tarde.",
    update_newer: |v| format!("Cerno {v} está disponible."),
    update_check_now: "Comprobar ahora",
    help_tips: [
        (
            "Seleccionar en dos pasadas",
            &[
                "Primero recorrer rápido (Espacio) y rechazar lo fallido con X, sin pensarlo mucho.",
                "Después «sin ×» en la barra de filtros: las rechazadas desaparecen; ahora valorar de 1 a 5.",
                "Por último, barra de menú (F10) › Carpeta completa › «Eliminar las rechazadas».",
            ],
        ),
        (
            "Series y comparación",
            &[
                "Ordenadas por fecha de captura, las series quedan juntas, la foto más nítida primero.",
                "C muestra dos fotos juntas; A conserva la izquierda, D la derecha, la otra queda rechazada.",
                "M muestra solo las fotos parecidas a la actual.",
                "Dos cámaras con distinta hora: compara dos fotos tomadas en el mismo momento y luego Panel de detalles › Editar › «Igualar la cámara derecha a la izquierda».",
                "Mayús+C muestra cuatro fotos a la vez: el marco es la foto actual, ↑ ↓ lo mueven una fila.",
            ],
        ),
        (
            "Las mejores fotos",
            &[
                "Elegir «Top 50 fotos» en la primera casilla de la barra de filtros: Cerno propone las mejores, primero una de cada serie.",
                "La estética y la nitidez bajo la foto ayudan a decidir; las estrellas las pones tú.",
                "Barra de menú (F10) › Filtrar › Por lista de archivos …: pega los nombres que eligió un cliente – solo quedan esas fotos.",
                "Filtrar › Por palabra clave …: solo las fotos con una de las palabras clave elegidas. Al escribir una, Cerno propone las que ya existen.",
            ],
        ),
        (
            "Etiquetas de color",
            &[
                "Los colores no tienen un significado fijo en Cerno. Dos lecturas habituales:",
                "Estado: rojo revisar · amarillo editar · verde terminado · azul exportado",
                "Uso: rojo cliente · amarillo redes sociales · verde portfolio · azul impresión",
                "6–9 ponen de rojo a azul; la barra de filtros muestra un color.",
            ],
        ),
        (
            "Eliminada no es perdida",
            &[
                "Las fotos eliminadas van a la carpeta oculta .originals junto a las fotos.",
                "La casilla de la papelera en la barra de filtros las muestra; Ctrl+Z devuelve una a su sitio.",
                "Antes del primer enderezado, recorte o giro, Cerno guarda el original; Ctrl+Z lo recupera.",
            ],
        ),
        (
            "La predicción",
            &[
                "Cerno aprende de tus estrellas y de tus fotos rechazadas lo que te gusta; las eliminadas no cuentan: a menudo solo sobraba una entre muchas parecidas.",
                "En las fotos sin estrellas muestra su estimación como estrellas ligeramente rellenas; ponerlas sigue siendo cosa tuya.",
                "Ordenadas por predicción, primero aparecen las fotos que probablemente te gustarán.",
            ],
        ),
        (
            "Bueno saber",
            &[
                "La rueda del ratón sobre la tira de miniaturas recorre las fotos; sobre la foto, acerca y aleja.",
                "Arrastra una carpeta a la ventana para abrirla. Mantén pulsado → para avanzar sin parar.",
                "Una carpeta se abre de nuevo en la foto donde lo dejaste; Inicio vuelve a la primera. Configuración › «Seguir en la última foto» lo desactiva.",
                "Mayús con 0–9, X, V, S, A o D marca y pasa a la siguiente; con C, Tab o F hace más: cuatro fotos, todas las barras, todas las fotos.",
                "En la cuadrícula (F6), ↑ ↓ cambian de fila, + − el tamaño, Intro abre la foto.",
                "En las escenas (F7), cada escena empieza una fila; Re Pág y Av Pág saltan de escena en escena.",
                "Recortar y enderezar (R): la rueda o , y . giran la foto, Mayús más fino. Traza un marco o muévelo con las flechas, +/− cambian su tamaño, A cambia la proporción, X lo pone horizontal/vertical. Intro guarda ambos a la vez.",
                "La barra de menú (F10 o el botón abajo a la derecha) reúne lo que actúa sobre las fotos visibles y la vista, y los ajustes – todo con el ratón. Lo que actúa sobre esta foto está en la pestaña Editar de los detalles (Tab).",
                "Las fotos fijadas (V) y la selección (S, Ctrl+A) se quedan en Cerno; nada se escribe en el archivo. La selección termina con la carpeta, las fijadas se quedan.",
                "En el modo de filtros (Ctrl+F), 0–9, X, V y S solo marcan o desmarcan filtros – las fotos se quedan como están.",
                "En la descripción, Intro lleva el cursor al campo de palabras clave.",
            ],
        ),
    ],
    welcome_intro: "Ver, puntuar y descartar fotos sin esperas: las estrellas van al archivo y su fecha no cambia.",
    welcome_keys: [
        ("←, →", "pasar"),
        ("1 – 5", "estrellas"),
        ("X", "rechazar"),
        ("Supr", "eliminar"),
        ("F10", "menú"),
        ("H", "atajos"),
    ],
    welcome_recent: "Abiertas recientemente",
    welcome_recent_missing: "No encontrada: falta la carpeta o su unidad",
    setup_title: "Primeros pasos",
    setup_marks: "Guardar estrellas y colores en las fotos",
    setup_marks_why: "Para ello Cerno necesita ExifTool, una herramienta libre.",
    setup_aesthetics: "Ordenar las fotos por su belleza",
    setup_aesthetics_why: |size| {
        format!("Opcional. Una IA en tu ordenador valora cada foto. Una sola descarga de {size}.")
    },
    setup_ready: "Listo",
    setup_loading: |percent| format!("Descargando: {percent:.0} %"),
    setup_too_old: "El ExifTool instalado es demasiado antiguo, se necesita la 12.24 o posterior",
    btn_setup_aesthetics: "Descargar la valoración IA",
    btn_copy_command: "Copiar el comando",
    command_copied: "Comando copiado. Pégalo en un terminal y ejecútalo.",
    help_keys: [
        (
            "Navegar",
            &[
                ("→, Espacio, Av Pág", "Foto siguiente"),
                ("←, Retroceso, Re Pág", "Foto anterior"),
                ("Inicio, Fin", "Primera / última foto"),
            ],
        ),
        (
            "Valorar y descartar",
            &[
                ("0 – 5", "Estrellas (0: ninguna)"),
                ("6 – 9", "Rojo, amarillo, verde, azul"),
                ("X", "Rechazar"),
                ("V, S, Ctrl+A", "Fijar / seleccionar / todas"),
                ("Alt+V, Ctrl+Mayús+V", "Fijadas de todas / desfijar todas"),
                ("Mayús+…", "Igual, y pasar a la siguiente"),
                ("Supr", "Eliminar, o la selección – Esc deshace"),
            ],
        ),
        (
            "Vistas",
            &[
                ("F5 – F8", "Foto · cuadrícula · escenas · caras"),
                ("Esc", "Volver a la foto"),
                ("F11, T", "Pantalla completa / presentación"),
            ],
        ),
        (
            "Comparar",
            &[
                ("C, Mayús+C", "Comparar dos / cuatro fotos"),
                ("Alt+C", "Foto completa y 100 % lado a lado"),
                ("A, D", "Conservar izquierda / derecha"),
            ],
        ),
        (
            "Zoom y revisión",
            &[
                ("Z, Doble clic", "Foto completa ↔ 100 %"),
                ("Ctrl+0, Ctrl+1", "Foto completa / 100 %"),
                (
                    "+, −, Rueda del ratón, Arrastrar",
                    "Acercar / alejar, mover la foto",
                ),
                ("O", "Revisar: nitidez, recortes"),
            ],
        ),
        (
            "Paneles",
            &[
                ("F10, Alt+1", "Barra de menú"),
                ("F9", "Carpetas en la barra izquierda"),
                ("Ctrl+F9", "Carpetas con el teclado"),
                ("Tab, Alt+2", "Panel de detalles"),
                ("F, Alt+3", "Barra de filtros"),
                ("F4, Alt+4", "Tira de miniaturas"),
                ("Mayús+Tab, Alt+0", "Los cuatro paneles"),
                ("Ctrl+Tab", "Pestaña siguiente de detalles"),
            ],
        ),
        (
            "Filtros",
            &[
                ("Ctrl+F", "Filtros con el teclado"),
                ("Mayús+F", "Filtro fuera un momento / de vuelta"),
                ("M", "Fotos parecidas («más como esta»)"),
            ],
        ),
        (
            "Editar",
            &[
                ("R", "Recortar y enderezar"),
                ("Intro, Esc", "Aplicar / cancelar"),
                ("Ctrl+←, Ctrl+→", "Girar 90°"),
                ("Ctrl+Z", "Deshacer"),
                ("E", "Editar en otro programa"),
                ("F2, Mayús+F2", "Renombrar esta / todas"),
            ],
        ),
        (
            "Vídeo",
            &[
                ("Espacio", "Reproducir / pausar, también Live Photo"),
                ("Mayús+Espacio", "Sin reproducir, foto siguiente"),
                ("Alt+←, Alt+→", "5 s atrás / adelante"),
                (",, .", "Un fotograma atrás / adelante"),
                ("↑, ↓", "Volumen"),
            ],
        ),
        (
            "Más",
            &[
                ("Ctrl+O", "Abrir una carpeta"),
                ("Ctrl+U", "Subcarpetas sí / no"),
                ("Ctrl+,", "Configuración"),
                ("Ctrl+L", "Idioma"),
                ("F1, H", "Esta ayuda"),
                ("I", "Acerca de Cerno"),
                ("Esc", "Volver atrás"),
            ],
        ),
    ],
};
