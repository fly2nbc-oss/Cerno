use super::*;

const STAMP: FileStamp = FileStamp {
    size: 1000,
    mtime_ns: 42,
};

#[test]
fn lookup_requires_matching_stamp() {
    let db = Db::open_in_memory().unwrap();
    db.put_file(
        "a.jpg",
        STAMP,
        u64::MAX - 7,
        Rating::Stars(3),
        Some(Label::Red),
    )
    .unwrap();
    let record = db.lookup("a.jpg", STAMP).unwrap().unwrap();
    assert_eq!(
        record.fingerprint,
        u64::MAX - 7,
        "u64 survives the i64 column"
    );
    assert_eq!(record.rating, Rating::Stars(3));
    assert_eq!(record.label, Some(Label::Red));
    assert_eq!(record.image, ImageRecord::default());

    let changed = FileStamp {
        size: 1001,
        ..STAMP
    };
    assert!(db.lookup("a.jpg", changed).unwrap().is_none());
    assert_eq!(record.keywords, None, "not read yet");
    db.update_after_write(
        "a.jpg",
        changed,
        Rating::Rejected,
        None,
        &["Bodensee".to_owned()],
    )
    .unwrap();
    let updated = db.lookup("a.jpg", changed).unwrap().unwrap();
    assert_eq!(updated.rating, Rating::Rejected);
    assert_eq!(updated.label, None);
    assert_eq!(
        updated.keywords.as_deref(),
        Some(&["Bodensee".to_owned()][..])
    );
}

/// A file's keywords: NULL until read, empty for none; the index counts each spelling once
/// per live file (CER-68).
#[test]
fn keywords_are_kept_per_file() {
    let db = Db::open_in_memory().unwrap();
    let words = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    for (path, keywords) in [
        ("/p/a.jpg", words(&["Bodensee", "Familie"])),
        ("/p/b.jpg", words(&["Bodensee", "Bodensee"])),
        ("/p/c.jpg", Vec::new()),
        ("/p/.originals/d.jpg", words(&["Bodensee"])),
    ] {
        db.put_file(path, STAMP, 1, Rating::Unrated, None).unwrap();
        db.put_keywords(path, &keywords).unwrap();
    }
    db.put_file("/p/e.jpg", STAMP, 1, Rating::Unrated, None)
        .unwrap();
    let keywords = |path| db.lookup(path, STAMP).unwrap().unwrap().keywords;
    assert_eq!(keywords("/p/a.jpg"), Some(words(&["Bodensee", "Familie"])));
    assert_eq!(keywords("/p/c.jpg"), Some(Vec::new()), "read: none");
    assert_eq!(keywords("/p/e.jpg"), None, "not read yet");
    let mut counts = db.keyword_counts().unwrap();
    counts.sort();
    assert_eq!(
        counts,
        [("Bodensee".to_owned(), 2), ("Familie".to_owned(), 1)],
        "a deleted photo's keywords don't count"
    );
}

#[test]
fn scores_follow_the_fingerprint() {
    let db = Db::open_in_memory().unwrap();
    db.put_sharpness(7, 0.75, crate::analysis::sharpness::VERSION)
        .unwrap();
    db.put_aesthetic(7, 6.25, "m1", &[0.5; 768]).unwrap();
    db.put_aesthetic25(7, 5.5, "v25").unwrap();
    db.put_exposure(7, 0.01, 0.2, 1).unwrap();
    db.put_faces(7, Some(0.6), 2, crate::analysis::faces::VERSION)
        .unwrap();
    db.put_thumbnail(7, &[1, 2, 3]).unwrap();
    // A renamed file pointing at the same pixels sees the same scores.
    db.put_file("renamed.jpg", STAMP, 7, Rating::Unrated, None)
        .unwrap();
    let image = db.lookup("renamed.jpg", STAMP).unwrap().unwrap().image;
    assert_eq!(image.scores.sharpness, Some(0.75));
    assert_eq!(image.scores.aesthetic, Some(6.25));
    assert_eq!(image.scores.aesthetic25, Some(5.5));
    assert_eq!(image.scores.highlights, Some(0.01));
    assert_eq!(image.scores.shadows, Some(0.2));
    assert_eq!(image.scores.eyes, Some(0.6));
    assert_eq!(image.scores.faces, Some(2));
    assert_eq!(image.sharpness_version, crate::analysis::sharpness::VERSION);
    assert_eq!(image.exposure_version, 1);
    assert_eq!(image.faces_version, crate::analysis::faces::VERSION);
    assert_eq!(image.aesthetic_model.as_deref(), Some("m1"));
    assert_eq!(image.aesthetic25_model.as_deref(), Some("v25"));
    assert_eq!(image.embedding.as_deref(), Some(&[0.5f32; 768][..]));
    assert!(image.has_thumbnail);
    assert_eq!(db.thumbnail(7).unwrap(), Some(vec![1, 2, 3]));
    assert_eq!(db.image(7).unwrap(), image);
    assert_eq!(db.image(8).unwrap(), ImageRecord::default());
}

#[test]
fn settings_round_trip() {
    let db = Db::open_in_memory().unwrap();
    assert_eq!(db.setting("sort"), None);
    db.put_setting("sort", "aesthetics");
    assert_eq!(db.setting("sort").as_deref(), Some("aesthetics"));
}

/// An index written by the first release (without the newer columns) must open and work.
#[test]
fn migrates_an_index_from_the_first_release() {
    const FIRST_RELEASE: &str = "
            CREATE TABLE files (path TEXT PRIMARY KEY, size INTEGER NOT NULL,
                mtime_ns INTEGER NOT NULL, fingerprint INTEGER NOT NULL, rating INTEGER);
            CREATE TABLE images (fingerprint INTEGER PRIMARY KEY, sharpness REAL,
                sharpness_version INTEGER NOT NULL DEFAULT 0, aesthetic REAL,
                aesthetic_model TEXT, embedding BLOB, thumbnail BLOB);
            CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            INSERT INTO images (fingerprint, sharpness, sharpness_version) VALUES (9, 50.0, 1);
            INSERT INTO files VALUES ('old.jpg', 1000, 42, 9, 4);";
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(FIRST_RELEASE).unwrap();
    let db = Db::init(conn, true).unwrap();

    let record = db.lookup("old.jpg", STAMP).unwrap().unwrap();
    assert_eq!(record.rating, Rating::Stars(4));
    // Measured the old way: it reads as not measured, and is measured again.
    assert_eq!(record.image.scores.sharpness, None);
    assert_eq!(record.image.sharpness_version, 1);
    assert_eq!(record.image.exposure_version, 0);
    assert_eq!(record.image.metadata_version, 0);
    assert_eq!(record.label, None);
    assert_eq!(record.image.camera, None);
    assert_eq!(record.image.camera_serial, None);
    db.put_metadata("old.jpg", 9, Some(1_000), Some("Pixel 7a"), None, 2)
        .unwrap();
    assert_eq!(db.image(9).unwrap().taken_ms, Some(1_000));
    assert_eq!(db.image(9).unwrap().camera.as_deref(), Some("Pixel 7a"));
    assert_eq!(db.image(9).unwrap().metadata_version, 2);
    db.put_faces(9, None, 0, 1).unwrap();
    assert_eq!(db.image(9).unwrap().scores.faces, Some(0));
    assert_eq!(record.image.scores.truncated, None, "not checked yet");
    db.put_truncated("old.jpg", 9, true).unwrap();
    assert_eq!(db.image(9).unwrap().scores.truncated, Some(true));
    db.put_truncated("old.jpg", 9, false).unwrap();
    let record = db.lookup("old.jpg", STAMP).unwrap().unwrap();
    assert_eq!(record.image.scores.truncated, Some(false));
}

/// The body's serial number (`metadata::VERSION` 3) is a column of its own beside the model;
/// writing the metadata again replaces it, also with none.
#[test]
fn the_body_serial_is_stored_with_the_model() {
    let db = Db::open_in_memory().unwrap();
    db.put_thumbnail(5, b"jpeg").unwrap();
    db.put_metadata("a.arw", 5, Some(7), Some("ILCE-7M4"), Some("04821"), 3)
        .unwrap();
    let image = db.image(5).unwrap();
    assert_eq!(image.camera.as_deref(), Some("ILCE-7M4"));
    assert_eq!(image.camera_serial.as_deref(), Some("04821"));
    assert_eq!(image.metadata_version, 3);
    db.put_metadata("a.arw", 5, Some(7), Some("ILCE-7M4"), None, 3)
        .unwrap();
    assert_eq!(db.image(5).unwrap().camera_serial, None);
}

/// Two copies with the same pixels (one fingerprint) but their own capture time, camera
/// and end keep each their own, whichever is read last; a row from before these moved to
/// `files` shows the fingerprint's until its file is read again (CER-92).
#[test]
fn copies_with_the_same_pixels_keep_their_own_file_facts() {
    let dir = Path::new("photos");
    let (a, b, c) = (dir.join("a.jpg"), dir.join("b.jpg"), dir.join("c.jpg"));
    let key = |path: &Path| path.to_string_lossy().into_owned();
    for order in [[&a, &b], [&b, &a]] {
        let db = Db::open_in_memory().unwrap();
        db.put_thumbnail(9, b"jpeg").unwrap();
        for path in order {
            db.put_file(&key(path), STAMP, 9, Rating::Unrated, None)
                .unwrap();
            let (taken, camera, cut) = if *path == a {
                (1_000, "ILCE-7M4", false)
            } else {
                (2_000, "Pixel 7a", true)
            };
            db.put_metadata(&key(path), 9, Some(taken), Some(camera), None, 5)
                .unwrap();
            db.put_truncated(&key(path), 9, cut).unwrap();
        }
        let first = db.lookup(&key(&a), STAMP).unwrap().unwrap().image;
        let second = db.lookup(&key(&b), STAMP).unwrap().unwrap().image;
        assert_eq!(
            (first.taken_ms, first.camera.as_deref()),
            (Some(1_000), Some("ILCE-7M4"))
        );
        assert_eq!(
            (second.taken_ms, second.camera.as_deref()),
            (Some(2_000), Some("Pixel 7a"))
        );
        assert_eq!(first.scores.truncated, Some(false), "{order:?}");
        assert_eq!(second.scores.truncated, Some(true), "{order:?}");
        assert_eq!((first.metadata_version, second.metadata_version), (5, 5));
        let under = db.records_under(dir).unwrap();
        assert_eq!(under[&key(&a)].1.image.taken_ms, Some(1_000));
        assert_eq!(under[&key(&b)].1.image.scores.truncated, Some(true));

        // A row of an older index: the file's columns are empty.
        db.put_file(&key(&c), STAMP, 9, Rating::Unrated, None)
            .unwrap();
        let old = db.lookup(&key(&c), STAMP).unwrap().unwrap().image;
        assert!(old.taken_ms.is_some(), "the fingerprint's stands in");
        assert_eq!(old.metadata_version, 0, "and the file is read again");
    }
}

#[test]
fn the_image_columns_are_counted() {
    assert_eq!(IMAGE_COLUMNS.split(',').count(), IMAGE_COLUMN_COUNT);
}

/// Stars count with their number, rejections as 0; a deleted photo is no example.
#[test]
fn rejections_teach_and_deletions_do_not() {
    let db = Db::open_in_memory().unwrap();
    for (fp, path, rating) in [
        (1, "liked.jpg", Rating::Stars(5)),
        (2, "binned.jpg", Rating::Unrated),
        (3, "rejected.jpg", Rating::Rejected),
        (4, "unrated.jpg", Rating::Unrated),
    ] {
        db.put_aesthetic(fp, 5.0, "m", &[fp as f32; 768]).unwrap();
        db.put_file(path, STAMP, fp, rating, None).unwrap();
    }
    db.record_deletion("binned.jpg", "/.originals/binned.jpg")
        .unwrap();
    assert!(db.lookup("binned.jpg", STAMP).unwrap().is_none());

    let (examples, sources) = db.taste_examples().unwrap();
    let mut examples: Vec<(f32, f32)> = examples
        .into_iter()
        .map(|(embedding, label)| (embedding[0], label))
        .collect();
    examples.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(examples, [(1.0, 5.0), (3.0, 0.0)]);
    assert_eq!(
        sources,
        TasteSources {
            stars: 1,
            rejected: 1,
        }
    );
}

/// An index of 1.8.0 or before: its deletion examples are cleared when it opens.
#[test]
fn old_deletion_examples_are_cleared() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(SCHEMA).unwrap();
    conn.execute(
        "INSERT INTO feedback (fingerprint, label, at) VALUES (1, 0.0, 0), (2, 0.0, 0)",
        [],
    )
    .unwrap();
    conn.execute("INSERT INTO restored (path) VALUES ('/p/a.jpg')", [])
        .unwrap();
    let db = Db::init(conn, true).unwrap();
    let count = |table: &str| -> i64 {
        db.conn()
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    };
    assert_eq!((count("feedback"), count("restored")), (0, 0));
}

fn sources(db: &Db) -> TasteSources {
    db.taste_examples().unwrap().1
}

/// A deleted photo's row lies in `.originals` with it (scores and thumbnail are found there
/// at once) and teaches nothing, not even its stars – on both kinds of separator. Put back,
/// it counts with its stars again.
#[test]
fn a_deleted_photo_counts_again_once_it_is_back() {
    for (dir, sep) in [("/p", "/"), (r"C:\p", r"\")] {
        let db = Db::open_in_memory().unwrap();
        let (photo, aside) = (
            format!("{dir}{sep}IMG.jpg"),
            format!("{dir}{sep}.originals{sep}IMG.jpg"),
        );
        db.put_aesthetic(5, 5.0, "m", &[5.0; 768]).unwrap();
        db.put_file(&photo, STAMP, 5, Rating::Stars(5), None)
            .unwrap();
        db.record_deletion(&photo, &aside).unwrap();
        assert!(db.lookup(&photo, STAMP).unwrap().is_none());
        assert_eq!(db.lookup(&aside, STAMP).unwrap().unwrap().fingerprint, 5);
        assert_eq!(sources(&db), TasteSources::default(), "{dir}");
        assert_eq!(
            db.set_aside_in(&format!("{dir}{sep}.originals")).unwrap(),
            [(aside.clone(), photo.clone())]
        );

        let back = format!("{dir}{sep}IMG (2).jpg");
        db.record_restore(&aside, &back, &photo).unwrap();
        assert_eq!(db.lookup(&back, STAMP).unwrap().unwrap().fingerprint, 5);
        assert!(
            db.set_aside_in(&format!("{dir}{sep}.originals"))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            sources(&db),
            TasteSources {
                stars: 1,
                ..TasteSources::default()
            }
        );
    }
}

/// Back under another name, the photo takes the kept originals from before its deletion
/// along; a later one belongs to the photo that has the name now.
#[test]
fn kept_originals_follow_a_photo_put_back_under_another_name() {
    let db = Db::open_in_memory().unwrap();
    db.put_file("/p/IMG.jpg", STAMP, 7, Rating::Unrated, None)
        .unwrap();
    db.push_backup("/p/IMG.jpg", "/p/.originals/IMG.jpg", 1)
        .unwrap();
    db.record_deletion("/p/IMG.jpg", "/p/.originals/IMG (2).jpg")
        .unwrap();
    db.push_backup("/p/IMG.jpg", "/p/.originals/IMG (3).jpg", i64::MAX)
        .unwrap();
    db.record_restore("/p/.originals/IMG (2).jpg", "/p/IMG (2).jpg", "/p/IMG.jpg")
        .unwrap();
    let backups = |path| -> Vec<String> {
        db.backups_of(path)
            .unwrap()
            .into_iter()
            .map(|(_, b)| b)
            .collect()
    };
    assert_eq!(backups("/p/IMG (2).jpg"), ["/p/.originals/IMG.jpg"]);
    assert_eq!(backups("/p/IMG.jpg"), ["/p/.originals/IMG (3).jpg"]);
}

/// Faces round-trip with their points and eye measure; storing again replaces them.
#[test]
fn faces_are_stored_per_photo() {
    let db = Db::open_in_memory().unwrap();
    assert_eq!(db.faces_of(3).unwrap(), None);
    let face = |x: f32, eyes| FaceRow {
        score: 0.9,
        bbox: [x, 0.2, 0.1, 0.15],
        landmarks: [
            [x + 0.02, 0.25],
            [x + 0.07, 0.25],
            [x + 0.05, 0.28],
            [x + 0.03, 0.31],
            [x + 0.07, 0.31],
        ],
        eyes,
    };
    db.put_face_rows(3, &[face(0.1, Some(120.0)), face(0.5, None)])
        .unwrap();
    assert_eq!(
        db.faces_of(3).unwrap(),
        Some(vec![face(0.1, Some(120.0)), face(0.5, None)])
    );
    db.put_face_rows(3, &[face(0.7, None)]).unwrap();
    assert_eq!(db.faces_of(3).unwrap(), Some(vec![face(0.7, None)]));
    assert_eq!(db.faces_of(4).unwrap(), None);
}

#[test]
fn taste_reset_skips_old_ratings_until_they_change() {
    let db = Db::open_in_memory().unwrap();
    db.put_aesthetic(1, 5.0, "m", &[1.0; 768]).unwrap();
    db.put_file("a.jpg", STAMP, 1, Rating::Stars(4), None)
        .unwrap();
    assert_eq!(db.taste_examples().unwrap().0.len(), 1);
    db.reset_taste_learning().unwrap();
    assert!(db.taste_examples().unwrap().0.is_empty());
    db.allow_taste_for(1).unwrap();
    db.put_file("a.jpg", STAMP, 1, Rating::Stars(3), None)
        .unwrap();
    assert_eq!(db.taste_examples().unwrap().0.len(), 1);
}

#[test]
fn retarget_path_keeps_the_fingerprint() {
    let db = Db::open_in_memory().unwrap();
    db.put_file("old.jpg", STAMP, 9, Rating::Stars(4), Some(Label::Red))
        .unwrap();
    db.put_file("stale.jpg", STAMP, 1, Rating::Unrated, None)
        .unwrap();
    db.retarget_path("old.jpg", "stale.jpg").unwrap();
    assert!(db.lookup("old.jpg", STAMP).unwrap().is_none());
    let moved = db.lookup("stale.jpg", STAMP).unwrap().unwrap();
    assert_eq!(moved.fingerprint, 9);
    assert_eq!(moved.rating, Rating::Stars(4));
    assert_eq!(moved.label, Some(Label::Red));
    db.retarget_path("missing.jpg", "other.jpg").unwrap();
}

/// Offsets are per folder and camera; 0 removes one. A camera id above `i64::MAX` comes
/// back as it went in.
#[test]
fn camera_offsets_per_folder() {
    let db = Db::open_in_memory().unwrap();
    let big = u64::MAX - 7;
    db.set_camera_offset("/trip", 1, -7_777_000).unwrap();
    db.set_camera_offset("/trip", big, 3_000).unwrap();
    db.set_camera_offset("/other", 1, 60_000).unwrap();
    let trip = db.camera_offsets("/trip").unwrap();
    assert_eq!(trip, HashMap::from([(1, -7_777_000), (big, 3_000)]));
    db.set_camera_offset("/trip", 1, 0).unwrap();
    assert_eq!(
        db.camera_offsets("/trip").unwrap(),
        HashMap::from([(big, 3_000)])
    );
    assert_eq!(db.camera_offsets("/other").unwrap()[&1], 60_000);
}

#[test]
fn records_under_reads_the_folder_and_its_subfolders_only() {
    let db = Db::open_in_memory().unwrap();
    let s = std::path::MAIN_SEPARATOR;
    let key = |rel: &str| format!("{s}fotos{s}{}", rel.replace('/', &s.to_string()));
    let inside = [key("a/1.jpg"), key("a/sub/2.jpg")];
    let outside = [
        key("a 2/3.jpg"),
        key("ab/4.jpg"),
        key("b/5.jpg"),
        key("a.jpg"),
    ];
    for path in inside.iter().chain(&outside) {
        db.put_file(path, STAMP, 7, Rating::Stars(2), None).unwrap();
    }
    let records = db.records_under(Path::new(&key("a"))).unwrap();
    let mut found: Vec<&String> = records.keys().collect();
    found.sort();
    assert_eq!(found, inside.iter().collect::<Vec<_>>());
    let (stamp, record) = &records[&inside[0]];
    assert_eq!(*stamp, STAMP);
    assert_eq!(record.rating, Rating::Stars(2));
    assert_eq!(
        Some(record.clone()),
        db.lookup(&inside[0], STAMP).unwrap(),
        "the same record as one lookup"
    );
    // A folder key that already ends in the separator (a drive's root) works too.
    assert_eq!(
        db.records_under(Path::new(&format!("{s}"))).unwrap().len(),
        6
    );
}
