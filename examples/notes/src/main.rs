//! A notes app in one file: `ui/app.rui` holds the UI (built from `rui:kit`)
//! and, in its `<rscript>`, the store that keeps notes in SQLite.
//!
//! ```text
//! cargo run -p notes              # NOTES_DB picks the database file
//! ```

rui::main!("app");

#[cfg(test)]
mod tests {
    use super::*;
    use rui::{Key, KeyPress, ModifiersState, NamedKey, View};

    fn press(ui: &mut ui::UiState, key: Key, text: Option<&str>) -> bool {
        let used = ui.key(&KeyPress {
            key: &key,
            text,
            modifiers: ModifiersState::empty(),
        });
        ui.sync();
        used
    }

    fn type_text(ui: &mut ui::UiState, s: &str) {
        for c in s.chars() {
            let t = c.to_string();
            assert!(press(ui, Key::Character(t.as_str().into()), Some(&t)));
        }
    }

    fn label(ui: &ui::UiState, text: &str) -> bool {
        ui.texts().iter().any(|t| t.text == text)
    }

    /// Typing, Tab, Enter and clicks, driven the way the window drives them.
    #[test]
    fn write_search_and_delete_notes() {
        let db = std::env::temp_dir().join(format!("rui-notes-test-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&db);
        std::env::set_var("NOTES_DB", &db);

        let mut ui = ui::UiState::new();
        assert_eq!(ui.focused_input(), Some("notes.title"), "autofocus");

        // Click the title field, type, Tab to the body, type, Enter saves.
        assert!(ui.action("input.notes.title", None));
        type_text(&mut ui, "Groceries");
        assert!(label(&ui, "Groceries"), "the field shows what was typed");
        assert!(press(&mut ui, Key::Named(NamedKey::Tab), None));
        assert_eq!(ui.focused_input(), Some("notes.body"));
        type_text(&mut ui, "milk, eggs");
        assert!(press(&mut ui, Key::Named(NamedKey::Enter), None));
        assert_eq!(ui.notes.status, "Saved.");
        assert_eq!(ui.notes.all.len(), 1);
        assert!(ui.notes.all[0].selected);
        assert!(label(&ui, "milk, eggs"));

        // A second note, then search narrows the list as you type.
        ui.action("notes.new_note", None);
        assert_eq!(
            ui.focused_input(),
            None,
            "clicking a button takes focus from the field"
        );
        ui.notes.title = "Ideas".into();
        ui.action("notes.save", None);
        ui.sync();
        assert_eq!(ui.notes.all.len(), 2);
        ui.action("input.notes.query", None);
        type_text(&mut ui, "milk");
        assert_eq!(ui.notes.all.len(), 1);
        assert_eq!(ui.notes.all[0].title, "Groceries");
        assert!(press(&mut ui, Key::Named(NamedKey::Backspace), None));
        assert_eq!(ui.notes.query, "mil");

        // Open it from the list and delete it.
        ui.action("notes.open", Some(0));
        assert_eq!(ui.notes.title, "Groceries");
        ui.action("notes.delete", None);
        ui.sync();
        assert_eq!(ui.notes.total, 1);
        assert_eq!(ui.notes.status, "Deleted.");

        // An empty title is refused with a message.
        ui.action("notes.new_note", None);
        ui.action("notes.save", None);
        assert!(ui.notes.error);
        let _ = std::fs::remove_file(&db);
    }
}
