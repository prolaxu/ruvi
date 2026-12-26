//! The kit's components on the gallery's pages.

use gallery::ui;
use ruvi::testing::Screen;
use ruvi::View;

#[test]
fn controls_change_the_store() {
    let mut s = ui::UiState::new();
    s.sync();
    assert!(s.action("dark", None));
    assert!(s.inputs_page_1.dark);
    assert!(s.action("tab_b", None));
    assert_eq!(s.navigation_page_1.tab, "b");
}

#[test]
fn text_edits_at_the_caret() {
    use ruvi::{Key, KeyPress, ModifiersState, NamedKey};
    let mut s = ui::UiState::new();
    s.sync();
    s.focus(Some("inputs_page_1.name"));
    let press = |s: &mut ui::UiState, k: Key, text: Option<&str>, m: ModifiersState| {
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
    assert_eq!(s.inputs_page_1.name, "Ad", "typed at the start after Home");
    // The textarea: Enter adds a line, Ctrl+Enter does not.
    s.focus(Some("inputs_page_1.bio"));
    press(&mut s, Key::Named(NamedKey::Enter), None, none);
    assert!(s.inputs_page_1.bio.ends_with('\n'));
    let e = s.editing().expect("editing the bio");
    assert!(e.multiline && e.label.is_some());
}

#[test]
fn virtual_list_shows_the_rows_on_screen() {
    let mut s = ui::UiState::new();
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
    let row = |s: &ui::UiState, name: &str| s.texts().iter().find(|t| t.text == name).map(|t| t.y);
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
    assert_eq!(s.virtual_list_page_1.chosen, "Row 500");
}

#[test]
fn nested_lists_show_and_act_on_inner_rows() {
    let mut s = ui::UiState::new();
    s.sync();
    let measure =
        &mut |t: &str, size: f32, _: u16, _: f32| [t.len() as f32 * size * 0.5, size * 1.3];
    s.layout(1000.0, 800.0, measure);
    let y = |s: &ui::UiState, name: &str| s.texts().iter().find(|t| t.text == name).map(|t| t.y);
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
    assert!(s.tasks.groups[1].tasks[0].done);
    assert!(!s.tasks.groups[0].tasks[0].done);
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
    let mut s = Screen::new(ui::UiState::new());
    assert_eq!(s.ui().expansion_item_2.len(), 8, "a copy per row slot");
    let tasks = s.count("Plan the release");
    // The expansion items come after the nested lists demo, so the
    // second "Later" on the page is the second item's header.
    s.click_nth("Later", 1);
    let open = &s.ui().expansion_item_2;
    assert!(open[1].open && !open[0].open, "only the clicked row opens");
    assert_eq!(s.count("Plan the release"), tasks + 1, "its tasks show");
    assert_eq!(s.count("Write the docs"), 1, "the other row stays shut");
}

#[test]
fn sliders_follow_the_pointer() {
    let mut s = Screen::new(ui::UiState::new());
    s.drag("Volume", 0.75);
    assert_eq!(s.ui().inputs_page_1.volume, 75);
    s.drag("Volume", 2.0);
    assert_eq!(s.ui().inputs_page_1.volume, 100, "clamped");
}

#[test]
fn overlays_open_and_close() {
    let mut s = ui::UiState::new();
    s.sync();
    assert!(s.action("open_menu", None));
    assert!(s.overlays_page_1.menu);
    // A click on a menu item runs it and closes the menu.
    assert!(s.action("menu_delete", None));
    assert_eq!(s.overlays_page_1.deleted, 1);
    assert!(!s.overlays_page_1.menu);
    // Esc closes the open overlay.
    assert!(s.action("open_dialog", None));
    assert!(s.overlays_page_1.dialog);
    let esc = ruvi::Key::Named(ruvi::NamedKey::Escape);
    let press = ruvi::KeyPress {
        key: &esc,
        text: None,
        modifiers: ruvi::ModifiersState::default(),
    };
    assert!(s.key(&press));
    assert!(!s.overlays_page_1.dialog);
}

#[test]
fn all_of_it_can_be_read_in_both_modes() {
    for width in [390.0, 1100.0] {
        let mut s = Screen::with_size(ui::UiState::new(), width, 9000.0);
        for mode in ["dark", "light"] {
            ruvi::theme::set(mode.parse().expect("a mode"));
            s.update();
            let all = s.issues();
            let hard: Vec<_> = all.iter().filter(|i| i.kind == "contrast").collect();
            assert!(hard.is_empty(), "{mode}: {hard:#?}");
        }
    }
}

#[test]
fn the_button_in_the_header_changes_the_mode() {
    let mut s = Screen::new(ui::UiState::new());
    assert!(ruvi::theme::is_dark());
    s.reader_press("Dark or light");
    assert!(!ruvi::theme::is_dark());
    s.reader_press("Dark or light");
    assert!(ruvi::theme::is_dark());
}

#[test]
fn every_component_is_shown() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut page = String::new();
    for dir in ["ui", "ui/pages", "ui/components"] {
        for f in std::fs::read_dir(here.join(dir)).expect("ui/").flatten() {
            if f.path().extension().is_some_and(|x| x == "rui") {
                page += &std::fs::read_to_string(f.path()).expect("a page");
            }
        }
    }
    let kit = here.join("../../crates/ruvi-build/kit");
    let mut missing = Vec::new();
    for section in std::fs::read_dir(kit).expect("the kit").flatten() {
        // The files beside the sections only import them.
        let Ok(files) = std::fs::read_dir(section.path()) else {
            continue;
        };
        for f in files.flatten() {
            let path = f.path();
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let used = |end: &str| page.contains(&format!("<{name}{end}"));
            // What the fields are made of, and the #menu of a <menu-item>.
            if ["field-frame", "submenu"].contains(&name.as_str()) {
                continue;
            }
            if ![" ", ">", "/", "\n"].iter().any(|end| used(end)) {
                missing.push(name);
            }
        }
    }
    assert!(missing.is_empty(), "not in the gallery: {missing:?}");
}

/// Each sidebar link shows its own section only, from the top of the page.
#[test]
fn the_sidebar_switches_sections() {
    // The link, and something only its section shows.
    let sections = [
        ("Buttons", "Primary"),
        ("Inputs", "Password"),
        ("Cards and lists", "Alan Turing"),
        ("Nested lists", "3 tasks"),
        ("State in a list", "Components with state in a list"),
        ("Virtual list", "Row 0"),
        ("Display", "Saved a moment ago"),
        ("Navigation", "Overview panel"),
        ("Layout", "Window"),
        ("Overlays", "Confirm"),
        ("Data", "Mathematician"),
    ];
    let only = |s: &Screen<ui::UiState>, open: &str| {
        for (link, inside) in sections {
            assert_eq!(s.shows(inside), link == open, "{open}: {inside}");
        }
    };
    let mut s = Screen::new(ui::UiState::new());
    for (link, inside) in sections {
        assert!(s.shows(link), "a link for {link}");
        assert!(s.shows(inside), "All shows {inside}");
    }
    for (link, _) in sections {
        s.click(link);
        only(&s, link);
    }
    // From far down the page, a short section is still in view.
    s.click("All");
    s.point_at(600.0, 100.0);
    s.wheel(1500.0);
    s.ui_mut().nav.at = "data".into();
    s.update();
    only(&s, "Data");
    s.click("Mathematician");
}

/// In a narrow window every section wraps or shrinks: no label is cut off
/// at the right edge or squeezed away.
#[test]
fn every_section_fits_a_narrow_window() {
    for at in [
        "buttons",
        "inputs",
        "cards",
        "nested",
        "state",
        "virtual",
        "display",
        "navigation",
        "overlays",
        "data",
    ] {
        let mut ui = ui::UiState::new();
        ui.nav.at = at.into();
        let mut s = Screen::with_size(ui, 400.0, 2000.0);
        s.check();
        s.resize(400.0, 2000.0);
        let texts = s.texts();
        assert!(texts.len() > 5, "{at}: {texts:?}");
        for t in texts {
            let p = s.place_of(t).expect("a label shown is somewhere");
            assert!(
                p.x >= 0.0 && p.x + p.w <= 400.5,
                "{at}: {t:?} from {} to {}",
                p.x,
                p.x + p.w
            );
        }
    }
}

#[test]
fn the_table_sorts_and_the_tree_opens() {
    let mut s = Screen::with_size(ui::UiState::new(), 1100.0, 900.0);
    s.click("Data");
    let y = |s: &Screen<ui::UiState>, t: &str| s.place_of(t).map(|r| r.y);
    assert!(y(&s, "Alan") < y(&s, "Grace"));
    s.click("Score");
    assert!(y(&s, "Alan") < y(&s, "Grace") && y(&s, "Grace") < y(&s, "Ada"));
    s.click("Score");
    assert!(y(&s, "Ada") < y(&s, "Grace"), "and the other way");
    s.ui_mut().files.toggle(1);
    s.ui_mut().files.toggle(2);
    s.update();
    assert!(s.shows("home.rui"));
    s.ui_mut().files.toggle(1);
    s.update();
    assert!(!s.shows("home.rui") && !s.shows("app.rui") && s.shows("Cargo.toml"));
}

#[test]
fn nothing_breaks_it() {
    for (seed, at) in ["inputs", "overlays", "nested", "virtual"]
        .iter()
        .enumerate()
    {
        let mut ui = ui::UiState::new();
        ui.nav.at = at.to_string();
        Screen::new(ui).monkey(seed as u64, 60);
    }
}

#[test]
fn open_overlays_are_fine_too() {
    type Open = fn(&mut ui::UiState);
    let overlays: [Open; 4] = [
        |s| s.overlays_page_1.dialog = true,
        |s| s.overlays_page_1.menu = true,
        |s| s.overlays_page_1.drawer = true,
        |s| s.overlays_page_1.ask = true,
    ];
    for open in overlays {
        let mut ui = ui::UiState::new();
        ui.nav.at = "overlays".into();
        open(&mut ui);
        Screen::new(ui).check();
    }
}
