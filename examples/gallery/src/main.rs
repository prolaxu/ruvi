rui::main!("app");

#[cfg(test)]
mod tests {
    use rui::View;

    #[test]
    fn controls_change_the_store() {
        let mut s = super::ui::UiState::new();
        s.sync();
        assert!(s.action("dark", None));
        assert!(s.demo.dark);
        assert!(s.action("tab_b", None));
        assert_eq!(s.demo.tab, "b");
    }

    #[test]
    fn text_edits_at_the_caret() {
        use rui::{Key, KeyPress, ModifiersState, NamedKey};
        let mut s = super::ui::UiState::new();
        s.sync();
        s.focus(Some("demo.name"));
        let press = |s: &mut super::ui::UiState, k: Key, text: Option<&str>, m: ModifiersState| {
            s.key(&KeyPress {
                key: &k,
                text,
                modifiers: m,
            })
        };
        let none = ModifiersState::empty();
        press(&mut s, Key::Character("d".into()), Some("d"), none);
        press(&mut s, Key::Named(NamedKey::Home), None, none);
        press(&mut s, Key::Character("A".into()), Some("A"), none);
        assert_eq!(s.demo.name, "Ad", "typed at the start after Home");
        // The textarea: Enter adds a line, Ctrl+Enter does not.
        s.focus(Some("demo.bio"));
        press(&mut s, Key::Named(NamedKey::Enter), None, none);
        assert!(s.demo.bio.ends_with('\n'));
        let e = s.editing().expect("editing the bio");
        assert!(e.multiline && e.label.is_some());
    }

    #[test]
    fn virtual_list_shows_the_rows_on_screen() {
        let mut s = super::ui::UiState::new();
        s.sync();
        let k = s
            .meta()
            .lists
            .iter()
            .position(|l| l.pitch > 0.0)
            .expect("a virtual list");
        let l = &s.meta().lists[k];
        assert!(l.max < 100, "a few slots, not 10,000");
        let measure =
            &mut |t: &str, size: f32, _: u16, _: f32| [t.len() as f32 * size * 0.5, size * 1.3];
        s.layout(1000.0, 800.0, measure);
        let row = |s: &super::ui::UiState, name: &str| {
            s.texts().iter().find(|t| t.text == name).map(|t| t.y)
        };
        let y0 = row(&s, "Row 0").expect("row 0 shown");
        assert!(row(&s, "Row 500").is_none(), "far rows are not laid out");
        assert!(s.set_window(k, 496));
        s.layout(1000.0, 800.0, measure);
        let y500 = row(&s, "Row 500").expect("row 500 shown after moving the window");
        assert!(
            (y500 - y0 - 500.0 * l.pitch).abs() < 0.5,
            "placed where it is in the whole list"
        );
        // A click on a slot reaches the row it shows.
        let id = s.meta().box_ids[l.first_box + 4 * l.stride].expect("rows are clickable");
        assert!(s.action(id, Some(500)));
        assert_eq!(s.demo.chosen, "Row 500");
    }

    #[test]
    fn sliders_follow_the_pointer() {
        let mut s = super::ui::UiState::new();
        s.sync();
        // The drag area inside <slider>: the handler that moves the volume.
        let ids: Vec<String> = (1..200).map(|n| format!("@{n}")).collect();
        let id = ids
            .iter()
            .find(|id| {
                let mut t = super::ui::UiState::new();
                t.drag(id, 0.75, 0.5, None) && t.demo.volume == 75
            })
            .expect("a drag handler sets the volume");
        assert!(s.drag(id, 2.0, 0.5, None));
        assert_eq!(s.demo.volume, 100, "clamped");
    }

    #[test]
    fn overlays_open_and_close() {
        let mut s = super::ui::UiState::new();
        s.sync();
        assert!(s.action("open_menu", None));
        assert!(s.demo.menu);
        // A click on a menu item runs it and closes the menu.
        assert!(s.action("menu_delete", None));
        assert_eq!(s.demo.deleted, 1);
        assert!(!s.demo.menu);
        // Esc closes the open overlay.
        assert!(s.action("open_dialog", None));
        assert!(s.demo.dialog);
        let esc = rui::Key::Named(rui::NamedKey::Escape);
        let press = rui::KeyPress {
            key: &esc,
            text: None,
            modifiers: rui::ModifiersState::default(),
        };
        assert!(s.key(&press));
        assert!(!s.demo.dialog);
    }
}
