//! Stores in stores, and structs in list items.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("nested");
}

fn person(name: &str, town: &str) -> ui::Person {
    ui::Person {
        name: name.into(),
        home: ui::Address {
            town: town.into(),
            open: false,
            rooms: vec![
                ui::Room {
                    name: format!("{name}'s hall"),
                },
                ui::Room {
                    name: format!("{name}'s attic"),
                },
            ],
        },
    }
}

fn page() -> Screen<ui::UiState> {
    let mut s = Screen::with_size(ui::UiState::new(), 700.0, 900.0);
    let app = &mut s.ui_mut().app;
    app.player.queue = vec![
        ui::Song {
            name: "one".into(),
            by: person("ada", "rome"),
        },
        ui::Song {
            name: "two".into(),
            by: person("bo", "oslo"),
        },
    ];
    app.people = vec![person("cy", "lima"), person("di", "bern")];
    s.update();
    s
}

#[test]
fn parts_start_first() {
    let s = page();
    assert!(s.shows("started with radio"));
    assert!(s.shows("bass 3"));
}

#[test]
fn fields_getters_and_actions() {
    let mut s = page();
    s.click("up");
    assert!(s.shows("radio at 4") && !s.shows("app loud"));
    s.click("up");
    assert!(s.shows("app loud") && s.shows("player loud"));
    s.click("quiet");
    assert!(s.shows("radio at 0") && !s.shows("app loud"));
    s.click("more bass");
    s.click("mute");
    assert!(s.shows("bass 4") && s.shows("muted"));
}

#[test]
fn an_input_writes_into_it() {
    let mut s = page();
    s.click_nth("radio", 0);
    s.press(ruvi::NamedKey::End);
    s.type_text("!");
    assert_eq!(s.ui().app.player.name, "radio!");
    assert!(s.shows("radio! at 0"));
}

#[test]
fn lists_and_items_with_structs() {
    let mut s = page();
    assert!(s.shows("queue 2") && s.shows("ada of rome") && s.shows("2 rooms"));
    s.click("play two");
    assert!(s.shows("two at 0"));
    s.click("rooms of bo");
    assert!(s.shows("bo's attic") && !s.shows("ada's attic"));
    s.ui_mut().app.player.queue[1].by.home.rooms[1].name = "cellar".into();
    s.ui_mut().app.player.queue[0].by.home.town = "pisa".into();
    s.update();
    assert!(s.shows("cellar") && s.shows("ada of pisa"));
}

#[test]
fn in_a_component_one_per_use_and_row() {
    let mut s = page();
    assert!(s.shows("first: 90") && s.shows("cy: 90") && s.shows("di: 90"));
    s.click("tune di");
    s.click("mark di");
    s.click("tune first");
    assert!(s.shows("di: 91") && s.shows("di marked 91"));
    assert!(s.shows("cy: 90") && s.shows("first: 91"));
    assert!(!s.shows("cy marked 91"));
}

#[test]
fn it_holds_together() {
    let mut s = page();
    s.check();
    s.monkey(5, 300);
}

#[test]
fn holds_up_under_stress() {
    crate::stress::stress(page, |ui, n| match n % 3 {
        0 => crate::stress::shuffle(&mut ui.app.people, n / 3, |n| person("new", &n.to_string())),
        1 => drop(ui.app.player.queue.pop()),
        _ => ui.app.people.iter_mut().for_each(|p| p.home.rooms.clear()),
    });
}
