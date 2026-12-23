//! The whole client on a sample file, used as a person would.

use db_client::db::{Kind, Target};
use db_client::ui::UiState;
use ruvi::testing::Screen;
use ruvi::{Key, ModifiersState, NamedKey};
use std::path::PathBuf;

struct App {
    screen: Screen<UiState, db_client::App>,
    dir: PathBuf,
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl App {
    /// The start screen, with a folder of its own.
    fn start(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("db-client-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a folder");
        db_client::sample::create(&dir.join("shop.db")).expect("the sample");
        let mut state = UiState::new();
        state.client.load(Some(dir.clone()));
        let mut screen = Screen::with_app(state, db_client::App);
        screen.resize(1280.0, 820.0);
        Self { screen, dir }
    }

    fn open(name: &str) -> Self {
        let mut a = Self::start(name);
        let target = Target {
            name: "Shop".into(),
            kind: Kind::Sqlite,
            file: a.dir.join("shop.db").display().to_string(),
            ..Target::default()
        };
        a.screen.ui_mut().client.connect(target, String::new());
        a.screen.settle();
        assert!(
            a.screen.ui().client.connected,
            "{}",
            a.screen.ui().client.error
        );
        a
    }

    fn ctrl(&mut self, key: Key) {
        self.screen.press_with(ModifiersState::CONTROL, key);
        self.screen.settle();
    }

    /// Writes `sql` in the editor and runs it.
    fn run(&mut self, sql: &str) {
        self.screen.ui_mut().focus(Some("client.text"));
        self.ctrl(Key::Character("a".into()));
        self.screen.type_text(sql);
        self.ctrl(Key::Named(NamedKey::Enter));
    }

    fn click(&mut self, text: &str) {
        self.screen.click(text);
        self.screen.settle();
    }

    /// What is in the database, asked past the client.
    fn asked(&self, sql: &str) -> String {
        let c = rusqlite::Connection::open(self.dir.join("shop.db")).expect("opens");
        let v = c
            .query_row(sql, [], |r| r.get::<_, rusqlite::types::Value>(0))
            .expect("a row");
        format!("{v:?}")
    }
}

#[test]
fn connects_with_the_form_and_remembers() {
    let mut a = App::start("form");
    a.screen.check();
    a.click("New connection");
    a.click("Connect");
    assert!(a.screen.shows("Enter the path of a database file."));
    a.screen.ui_mut().focus(Some("client.form_file"));
    let file = a.dir.join("shop.db").display().to_string();
    a.screen.type_text(&file);
    a.click("Test");
    assert!(
        a.screen.shows("It works: 6 tables and views."),
        "{:?}",
        a.screen.texts()
    );
    a.screen.check();
    a.click("Connect");
    assert!(a.screen.shows("customers") && a.screen.shows("shop.db"));
    // The next run lists it.
    let mut state = UiState::new();
    state.client.load(Some(a.dir.clone()));
    let mut next = Screen::new(state);
    next.click("shop.db");
    next.settle();
    assert!(next.shows("customers"));
}

#[test]
fn a_password_is_not_written_down() {
    let mut a = App::start("password");
    a.click("New connection");
    a.click("MySQL");
    let c = &mut a.screen.ui_mut().client;
    // Nothing listens there.
    (c.form_host, c.form_port) = ("127.0.0.1".into(), "1".into());
    (c.form_user, c.form_password) = ("me".into(), "s3cret".into());
    a.screen.update();
    assert!(!a.screen.shows("s3cret"), "it is hidden");
    a.screen.check();
    a.click("Connect");
    assert!(a.screen.ui().client.form_error && !a.screen.ui().client.connected);
    for f in std::fs::read_dir(&a.dir).expect("lists").flatten() {
        let bytes = std::fs::read(f.path()).expect("reads");
        assert!(
            !String::from_utf8_lossy(&bytes).contains("s3cret"),
            "{:?}",
            f.path()
        );
    }
}

#[test]
fn runs_the_statement_at_the_caret() {
    let mut a = App::open("runs");
    a.run("select name from products where id = 3");
    assert!(a.screen.shows("Screen") && a.screen.shows("1 to 1"));
    a.run("select 1 as one;\nselect 2 as two");
    assert!(a.screen.shows("two") && !a.screen.shows("one"));
    a.click("Run all");
    assert!(a.screen.ui().client.note.starts_with("2 statements"));
    a.run("select nme from products");
    assert!(a.screen.ui().client.error.contains("no such column: nme"));
    a.run("update products set stock = 5 where id < 3");
    assert!(
        a.screen.ui().client.note.starts_with("2 rows changed"),
        "{}",
        a.screen.ui().client.note
    );
    assert!(a.screen.ui().client.error.is_empty());
    a.run("create table fresh (id integer primary key)");
    assert!(a.screen.shows("fresh"), "the tree follows");
    a.click("History");
    assert!(a.screen.shows("select nme from products"));
    a.click("select nme from products");
    assert!(a
        .screen
        .ui()
        .client
        .text
        .ends_with("select nme from products;"));
}

#[test]
fn asks_before_changing_every_row() {
    let mut a = App::open("asks");
    a.run("delete from log");
    assert!(a.screen.shows("Change every row?"));
    a.click("Cancel");
    assert_eq!(a.asked("select count(*) from log"), "Integer(1)");
    a.run("delete from log");
    a.click("Run it");
    assert_eq!(a.asked("select count(*) from log"), "Integer(0)");
}

#[test]
fn hints_complete_what_is_typed() {
    let mut a = App::open("hints");
    a.screen.type_text("select * from cus");
    assert!(a.screen.ui().client.hinting);
    a.screen.press(NamedKey::Tab);
    assert_eq!(a.screen.ui().client.text, "select * from customers");
    a.screen.type_text(" where c");
    assert_eq!(a.screen.ui().client.hints[0].text, "country");
    a.screen.press(NamedKey::ArrowDown);
    a.screen.press(NamedKey::Enter);
    assert_eq!(
        a.screen.ui().client.text,
        "select * from customers where credit"
    );
    a.screen.type_text(" > 1 or n");
    a.screen.press(NamedKey::Escape);
    a.screen.press(NamedKey::Enter);
    assert!(
        a.screen.ui().client.text.ends_with("or n\n"),
        "Enter is a new line again"
    );
    a.screen.type_text("na");
    a.click("name");
    a.screen.type_text("!");
    assert!(a.screen.ui().client.text.ends_with("name!"));
}

#[test]
fn edits_a_table_and_saves() {
    let mut a = App::open("edits");
    a.click("products");
    assert!(a.screen.shows("Keyboard") && a.screen.shows("9.99"));
    a.click("Keyboard");
    a.ctrl(Key::Character("a".into()));
    a.screen.type_text("Big \"key\" 'board'");
    assert_eq!(a.screen.ui().client.changes, 1);
    // Down to the next row's name, then its price.
    a.screen.press(NamedKey::ArrowDown);
    assert_eq!(a.screen.ui().client.cell, "Mouse");
    a.screen.press(NamedKey::Tab);
    a.ctrl(Key::Character("a".into()));
    a.screen.type_text("12.5");
    a.click("Sticker");
    a.click("Delete");
    a.click("Row");
    a.screen.press(NamedKey::Tab);
    a.screen.type_text("Cable");
    a.screen.press(NamedKey::Tab);
    a.screen.type_text("3");
    assert_eq!(a.screen.ui().client.changes, 4);
    a.screen.check();
    a.click("Save 4");
    let review = a.screen.ui().client.review.clone();
    assert!(
        review.starts_with("DELETE FROM \"products\" WHERE \"id\" = 9;"),
        "{review}"
    );
    assert!(review.contains("'Big \"key\" ''board'''"), "{review}");
    assert_eq!(
        a.asked("select count(*) from products where name = 'Sticker'"),
        "Integer(1)",
        "not yet"
    );
    a.click("Save");
    assert_eq!(a.screen.ui().client.error, "");
    assert_eq!(
        a.asked("select name from products where id = 1"),
        "Text(\"Big \\\"key\\\" 'board'\")"
    );
    assert_eq!(
        a.asked("select price from products where id = 2"),
        "Real(12.5)"
    );
    assert_eq!(
        a.asked("select price from products where name = 'Cable'"),
        "Real(3.0)"
    );
    assert_eq!(
        a.asked("select count(*) from products where name = 'Sticker'"),
        "Integer(0)"
    );
    assert_eq!(a.screen.ui().client.changes, 0);
}

#[test]
fn what_is_refused_keeps_the_edits() {
    let mut a = App::open("refused");
    a.click("customers");
    a.click("Ada Lovelace");
    a.click("Set NULL");
    a.click("Save 1");
    a.click("Save");
    let c = &a.screen.ui().client;
    assert!(
        c.error
            .contains("NOT NULL constraint failed: customers.name"),
        "{}",
        c.error
    );
    assert_eq!(c.changes, 1);
    // Closing the tab asks first.
    let open = c.open;
    a.screen.ui_mut().client.close_tab(open);
    a.screen.update();
    assert!(a.screen.shows("Lose your changes?"));
    a.click("Keep them");
    assert_eq!(a.screen.ui().client.tabs.len(), 2);
    // So does closing the window.
    a.screen.close();
    assert!(a.screen.shows("Lose your changes?") && !a.screen.exited());
    a.click("Keep them");
    assert!(!a.screen.exited());
    a.screen.ui_mut().client.close_tab(open);
    a.screen.update();
    a.click("Lose them");
    assert_eq!(a.screen.ui().client.tabs.len(), 1);
    a.screen.close();
    assert!(a.screen.exited(), "nothing to lose any more");
}

#[test]
fn closes_without_the_edits_if_told_to() {
    let mut a = App::open("quit");
    a.click("customers");
    a.click("Ada Lovelace");
    a.click("Set NULL");
    a.screen.close();
    assert!(!a.screen.exited());
    a.click("Lose them");
    assert!(a.screen.exited());
}

#[test]
fn filters_sorts_and_turns_pages() {
    let mut a = App::open("pages");
    a.click("customers");
    assert_eq!(a.screen.ui().client.range, "1 to 500");
    a.screen.ui_mut().client.turn(true);
    a.screen.settle();
    a.screen.ui_mut().client.turn(true);
    a.screen.settle();
    let c = &a.screen.ui().client;
    assert_eq!(
        (c.range.as_str(), c.more, c.before),
        ("1001 to 1200", false, true)
    );
    assert_eq!(c.lines[0].cells[0].text, "1001");
    a.screen.ui_mut().focus(Some("client.filter"));
    a.screen.type_text("country is null -- nobody");
    a.screen.press(NamedKey::Enter);
    a.screen.settle();
    assert_eq!(a.screen.ui().client.range, "1 to 200");
    a.click("Count");
    assert!(a.screen.shows("200 rows in all"));
    a.click("credit");
    a.click("credit");
    assert_eq!(a.screen.ui().client.lines[0].cells[4].text, "124.75");
    a.screen.ui_mut().focus(Some("client.filter"));
    a.ctrl(Key::Character("a".into()));
    a.screen.type_text("nope = 1");
    a.screen.press(NamedKey::Enter);
    a.screen.settle();
    assert!(a.screen.ui().client.error.contains("no such column: nope"));
}

#[test]
fn copies_and_exports() {
    let mut a = App::open("export");
    a.click("products");
    a.screen.right_click("Mouse");
    a.click("Copy row as JSON");
    assert!(a
        .screen
        .clipboard()
        .is_some_and(|c| c.contains("\"name\": \"Mouse\"")));
    a.click("Export");
    let file = a.dir.join("out.csv").display().to_string();
    a.screen.ui_mut().client.export_file = file.clone();
    a.screen.ui_mut().client.export();
    a.screen.settle();
    let text = std::fs::read_to_string(&file).expect("the file");
    assert_eq!(text.lines().count(), 10);
    assert!(
        text.starts_with("id,name,price,stock\n1,Keyboard,9.99,0\n"),
        "{text}"
    );
    // Never over a file that is there.
    a.screen.ui_mut().client.export();
    a.screen.settle();
    assert!(a.screen.ui().client.export_error.contains("already there"));
}

#[test]
fn tabs_keep_what_is_in_them() {
    let mut a = App::open("tabs");
    a.screen.type_text("select 1 as first");
    a.ctrl(Key::Named(NamedKey::Enter));
    a.click("orders");
    assert!(a.screen.shows("ordered_on"));
    a.click("New query");
    a.screen.type_text("-- two");
    a.click("Query 1");
    assert_eq!(a.screen.ui().client.text, "select 1 as first");
    assert!(a.screen.shows("first"));
    a.screen.type_text("!");
    assert_eq!(
        a.screen.ui().client.text,
        "select 1 as first!",
        "the caret is where it was"
    );
    a.click("Query 2");
    assert_eq!(a.screen.ui().client.text, "-- two");
}

#[test]
fn a_view_and_a_table_without_a_key_are_read_only() {
    let mut a = App::open("readonly");
    a.click("sales");
    a.click("Row");
    assert!(a.screen.shows("A view is read only."));
    a.click("log");
    a.click("The shop opened");
    assert!(!a.screen.ui().client.editable);
}

#[test]
fn a_slow_statement_can_be_stopped() {
    let mut a = App::open("stop");
    a.screen.type_text(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT count(*) FROM n",
    );
    a.screen
        .press_with(ModifiersState::CONTROL, Key::Named(NamedKey::Enter));
    assert!(a.screen.shows("Stop"));
    std::thread::sleep(std::time::Duration::from_millis(100));
    a.screen.click("Stop");
    a.screen.settle();
    assert_eq!(a.screen.ui().client.error, "interrupted");
}

#[test]
fn looks_right_and_survives_random_input() {
    let mut a = App::open("monkey");
    a.screen.check();
    a.click("customers");
    a.click("Ada Lovelace");
    a.screen.check();
    for (w, h) in [(900.0, 560.0), (1920.0, 1080.0)] {
        a.screen.resize(w, h);
        a.screen.check();
    }
    a.screen.resize(1280.0, 820.0);
    a.screen.monkey(7, 60);
}
