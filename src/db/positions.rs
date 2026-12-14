//! Where each folder was left (CER-84): the photo shown then, so the folder reopens there.
//! Only in the index; the newest `resume::MAX` folders are kept.

use super::*;
use crate::resume::{MAX, Position};

impl Db {
    /// Where `dir` was left, if it was.
    pub fn folder_position(&self, dir: &str) -> Result<Option<Position>> {
        let row = self
            .conn()
            .query_row(
                "SELECT path, taken_ms FROM folder_positions WHERE dir = ?1",
                [dir],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?)),
            )
            .optional()?;
        Ok(row.map(|(path, taken_ms)| Position {
            path: path.into(),
            taken_ms,
        }))
    }

    /// `dir` was left at `at`; only the newest `MAX` folders stay.
    pub fn put_folder_position(&self, dir: &str, at: &Position) -> Result<()> {
        let conn = self.conn();
        conn.execute(
            "INSERT OR REPLACE INTO folder_positions (dir, path, taken_ms, at_ms)
             VALUES (?1, ?2, ?3, ?4)",
            params![dir, at.path.to_string_lossy(), at.taken_ms, now_ms()],
        )?;
        conn.execute(
            "DELETE FROM folder_positions WHERE dir NOT IN
             (SELECT dir FROM folder_positions ORDER BY at_ms DESC, rowid DESC LIMIT ?1)",
            [MAX as i64],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(path: &str, taken_ms: Option<i64>) -> Position {
        Position {
            path: path.into(),
            taken_ms,
        }
    }

    /// A folder keeps its last place; another folder its own.
    #[test]
    fn each_folder_keeps_its_place() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(db.folder_position("/a").unwrap(), None);
        db.put_folder_position("/a", &at("/a/IMG_1.jpg", Some(5)))
            .unwrap();
        db.put_folder_position("/b", &at("/b/IMG_9.jpg", None))
            .unwrap();
        db.put_folder_position("/a", &at("/a/IMG_4.jpg", None))
            .unwrap();
        assert_eq!(
            db.folder_position("/a").unwrap(),
            Some(at("/a/IMG_4.jpg", None))
        );
        assert_eq!(
            db.folder_position("/b").unwrap(),
            Some(at("/b/IMG_9.jpg", None))
        );
    }

    /// Only the newest `MAX` folders stay.
    #[test]
    fn only_the_newest_folders_stay() {
        let db = Db::open_in_memory().unwrap();
        for n in 0..=MAX {
            let dir = format!("/f{n}");
            db.put_folder_position(&dir, &at(&format!("{dir}/IMG_1.jpg"), Some(1)))
                .unwrap();
        }
        assert_eq!(db.folder_position("/f0").unwrap(), None, "the oldest went");
        assert!(db.folder_position("/f1").unwrap().is_some());
        assert!(db.folder_position(&format!("/f{MAX}")).unwrap().is_some());
        let rows: i64 = db
            .conn()
            .query_row("SELECT COUNT(*) FROM folder_positions", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(rows, MAX as i64);
    }
}
