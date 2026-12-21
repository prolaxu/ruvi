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
    fn nested_lists_show_and_act_on_inner_rows() {
        let mut s = super::ui::UiState::new();
        s.sync();
        let measure =
            &mut |t: &str, size: f32, _: u16, _: f32| [t.len() as f32 * size * 0.5, size * 1.3];
        s.layout(1000.0, 800.0, measure);
        let y = |s: &super::ui::UiState, name: &str| {
            s.texts().iter().find(|t| t.text == name).map(|t| t.y)
        };
        let (today, docs, pr) = (
            y(&s, "Today").unwrap(),
            y(&s, "Write the docs").unwrap(),
            y(&s, "Review the pull request").unwrap(),
        );
        let (later, release) = (y(&s, "Later").unwrap(), y(&s, "Plan the release").unwrap());
        assert!(
            today < docs && docs < pr && pr < later && later < release,
            "in order"
        );
        assert!(
            s.texts().iter().any(|t| t.text == "3 tasks"),
            "outer rows count their tasks"
        );
        // A click on the second group's first task reaches that task.
        let meta = s.meta();
        let k = meta
            .lists
            .iter()
            .position(|l| l.parent.is_some())
            .expect("a nested list");
        let (l, o) = (&meta.lists[k], &meta.lists[meta.lists[k].parent.unwrap()]);
        let task = l.first_box + o.stride; // outer row 1, inner slot 0
        let id = meta.box_ids[task].expect("tasks are clickable");
        assert_eq!(meta.slot_of(task), Some((k, l.max)), "row 1, slot 0");
        assert!(s.action(id, Some(l.max)));
        assert!(s.demo.groups[1].tasks[0].done);
        assert!(!s.demo.groups[0].tasks[0].done);
        // Folding a group hides its tasks, which changes what is shown.
        let fold = meta.box_ids[o.first_box + o.stride].expect("group rows are clickable");
        assert!(s.action(fold, Some(1)));
        assert!(s.sync());
        s.layout(1000.0, 800.0, measure);
        let shown = |y: Option<f32>| y.is_some_and(|y| y > -1.0e6);
        assert!(!shown(y(&s, "Plan the release")), "hidden");
        assert!(shown(y(&s, "Write the docs")), "the other group stays open");
    }

    #[test]
    fn components_in_a_list_keep_state_per_row() {
        let mut s = super::ui::UiState::new();
        s.sync();
        assert_eq!(s.expansion_item_2.len(), 8, "a copy per row slot");
        // The header's handler: opens the clicked row's item only.
        let id = (1..400)
            .map(|n| format!("@{n}"))
            .find(|id| {
                let mut t = super::ui::UiState::new();
                t.action(id, Some(1)) && t.expansion_item_2[1].open
            })
            .expect("a handler that opens row 1");
        assert!(s.action(&id, Some(1)));
        assert!(s.expansion_item_2[1].open && !s.expansion_item_2[0].open);
        assert!(s.sync());
        let measure =
            &mut |t: &str, size: f32, _: u16, _: f32| [t.len() as f32 * size * 0.5, size * 1.3];
        s.layout(1000.0, 800.0, measure);
        // Row 1 ("Later") shows its tasks; row 0 ("Today") does not.
        let shown = |s: &super::ui::UiState, name: &str| {
            s.texts()
                .iter()
                .filter(|t| t.text == name && t.y > -1.0e6)
                .count()
        };
        assert_eq!(
            shown(&s, "Plan the release"),
            2,
            "in the nested list and the open item"
        );
        assert_eq!(shown(&s, "Write the docs"), 1, "only in the nested list");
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
