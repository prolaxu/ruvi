//! The `notes` store: the list on the left, the note being edited, and the
//! actions the buttons and fields call. Notes are kept in SQLite.

use crate::db::{db_path, Db, Note};
use rui::{Items, Query};
use std::sync::{LazyLock, Mutex, MutexGuard};

type Result<T = ()> = std::result::Result<T, rusqlite::Error>;

#[derive(rui::Store)]
pub struct Notes {
    #[rui(max = 500)]
    pub all: Vec<Row>,
    pub total: usize,
    pub query: String,
    /// The note in the editor; 0 for a new one.
    pub id: i64,
    pub title: String,
    pub body: String,
    pub updated: String,
    pub status: String,
    pub error: bool,
}

#[derive(rui::Item)]
pub struct Row {
    pub id: i64,
    pub title: String,
    pub preview: String,
    pub selected: bool,
}

impl Notes {
    pub fn init(&mut self) -> Result {
        self.load()
    }

    // Getters.
    pub fn is_new(&self) -> bool {
        self.id == 0
    }

    pub fn searching(&self) -> bool {
        !self.query.is_empty()
    }

    // Actions. Errors (the `?`s) go to `on_error`.

    /// Refills the list from the database, filtered by the search box.
    pub fn load(&mut self) -> Result {
        let all = db().list()?;
        let q = Query::new(&self.query);
        self.total = all.len();
        let shown = all.iter().rev().filter(|n| q.any([&*n.title, &*n.body]));
        rui::assign(&mut self.all, shown.take(Self::ALL_MAX), |n| Row {
            id: n.id,
            title: n.title.clone(),
            preview: rui::preview(&n.body, 38),
            selected: false,
        });
        let open = self.id;
        self.all.mark(|r| &mut r.selected, |r| r.id == open);
        Ok(())
    }

    /// Opens the clicked note in the editor.
    pub fn open(&mut self, index: usize) -> Result {
        if let Some(note) = db().get(self.all[index].id)? {
            self.show(&note);
            self.status.clear();
        }
        self.load()
    }

    pub fn new_note(&mut self) -> Result {
        self.show(&Note::default());
        self.status.clear();
        self.load()
    }

    pub fn save(&mut self) -> Result {
        if self.title.trim().is_empty() {
            self.say("Give the note a title first.", true);
            return Ok(());
        }
        let saved = if self.is_new() {
            Some(db().create(self.title.trim(), &self.body)?)
        } else {
            db().update(self.id, self.title.trim(), &self.body)?
        };
        match saved {
            Some(note) => {
                self.show(&note);
                self.say("Saved.", false);
            }
            None => self.say("That note was deleted elsewhere.", true),
        }
        self.load()
    }

    pub fn delete(&mut self) -> Result {
        db().delete(self.id)?;
        self.new_note()?;
        self.say("Deleted.", false);
        Ok(())
    }

    pub fn on_error(&mut self, error: String) {
        self.say(&format!("Database error: {error}"), true);
    }

    fn show(&mut self, note: &Note) {
        self.id = note.id;
        self.title.clone_from(&note.title);
        self.body.clone_from(&note.body);
        self.updated.clone_from(&note.updated_at);
    }

    fn say(&mut self, text: &str, error: bool) {
        text.clone_into(&mut self.status);
        self.error = error;
    }
}

/// The database, opened on first use.
static DB: LazyLock<Mutex<Db>> = LazyLock::new(|| {
    let path = db_path();
    Mutex::new(Db::open(&path).unwrap_or_else(|e| panic!("cannot open {path}: {e}")))
});

fn db() -> MutexGuard<'static, Db> {
    DB.lock().unwrap_or_else(|e| e.into_inner())
}
