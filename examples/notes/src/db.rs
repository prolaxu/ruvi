//! The notes in SQLite, used by the window app (`ui/stores/notes.rs`) and `notes-cli`.

use rusqlite::{params, Connection, OptionalExtension};
use std::env;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub updated_at: String,
}

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn open(path: &str) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );",
        )?;
        Ok(Self { conn })
    }

    pub fn create(&self, title: &str, body: &str) -> Result<Note, rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO notes (title, body) VALUES (?1, ?2)",
            params![title, body],
        )?;
        let id = self.conn.last_insert_rowid();
        self.get(id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
    }

    pub fn list(&self) -> Result<Vec<Note>, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, body, updated_at FROM notes ORDER BY id")?;
        let rows = stmt.query_map([], map_note)?;
        rows.collect()
    }

    pub fn get(&self, id: i64) -> Result<Option<Note>, rusqlite::Error> {
        self.conn
            .query_row(
                "SELECT id, title, body, updated_at FROM notes WHERE id = ?1",
                params![id],
                map_note,
            )
            .optional()
    }

    pub fn update(
        &self,
        id: i64,
        title: &str,
        body: &str,
    ) -> Result<Option<Note>, rusqlite::Error> {
        let changed = self.conn.execute(
            "UPDATE notes
             SET title = ?1, body = ?2, updated_at = datetime('now')
             WHERE id = ?3",
            params![title, body, id],
        )?;
        if changed == 0 {
            return Ok(None);
        }
        self.get(id)
    }

    pub fn delete(&self, id: i64) -> Result<bool, rusqlite::Error> {
        let changed = self
            .conn
            .execute("DELETE FROM notes WHERE id = ?1", params![id])?;
        Ok(changed > 0)
    }
}

fn map_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<Note> {
    Ok(Note {
        id: row.get(0)?,
        title: row.get(1)?,
        body: row.get(2)?,
        updated_at: row.get(3)?,
    })
}

pub fn db_path() -> String {
    let own = || {
        // Phones have no folder one starts an app in.
        let phone = cfg!(any(target_os = "android", target_os = "ios"));
        let dir = phone.then(|| ruvi::data_dir("notes")).flatten();
        dir.unwrap_or_default().join("notes.db")
    };
    env::var("NOTES_DB").unwrap_or_else(|_| own().display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_db() -> (TempDb, Db) {
        let path = std::env::temp_dir().join(format!(
            "ruvi-crud-{}-{}.db",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let store = Db::open(path.to_str().unwrap()).unwrap();
        (TempDb(path), store)
    }

    struct TempDb(PathBuf);

    impl Drop for TempDb {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn create_list_get_update_delete() {
        let (_path, store) = temp_db();

        let created = store.create("Milk", "2 liters").unwrap();
        assert_eq!(created.title, "Milk");
        assert!(created.id > 0);

        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].body, "2 liters");

        let fetched = store.get(created.id).unwrap().unwrap();
        assert_eq!(fetched.title, "Milk");

        let updated = store
            .update(created.id, "Oat milk", "1 liter")
            .unwrap()
            .unwrap();
        assert_eq!(updated.title, "Oat milk");
        assert_eq!(updated.body, "1 liter");

        assert!(store.get(999).unwrap().is_none());
        assert!(store.update(999, "x", "y").unwrap().is_none());
        assert!(!store.delete(999).unwrap());

        assert!(store.delete(created.id).unwrap());
        assert!(store.list().unwrap().is_empty());
        assert!(store.get(created.id).unwrap().is_none());
    }
}
