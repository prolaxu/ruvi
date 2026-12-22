//! The SQLite driver, on a real file.

use db_client::db::{self, Change, Driver, Kind, Table, Target, Value};
use std::path::PathBuf;

struct Sample(PathBuf);

impl Sample {
    fn new(name: &str) -> Self {
        let file = std::env::temp_dir().join(format!("db-client-{name}-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&file);
        db_client::sample::create(&file).expect("the sample");
        Self(file)
    }

    fn open(&self) -> Box<dyn Driver> {
        let target = Target {
            kind: Kind::Sqlite,
            file: self.0.display().to_string(),
            ..Target::default()
        };
        db::open(&target, "").expect("opens")
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn table(d: &mut dyn Driver, name: &str) -> Table {
    let all = d.tables().expect("tables");
    all.into_iter().find(|t| t.name == name).expect(name)
}

#[test]
fn reads_the_schema() {
    let s = Sample::new("schema");
    let mut d = s.open();
    let names: Vec<String> = d
        .tables()
        .expect("tables")
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(
        names,
        [
            "customers",
            "log",
            "order_items",
            "orders",
            "products",
            "sales"
        ]
    );
    let t = table(&mut *d, "order_items");
    assert_eq!(t.keys().count(), 2);
    assert!(table(&mut *d, "sales").view);
    let orders = table(&mut *d, "orders");
    let made = d.definition(&orders).expect("made");
    assert!(
        made.starts_with("CREATE TABLE orders") && made.contains("CREATE INDEX"),
        "{made}"
    );
}

#[test]
fn runs_statements() {
    let s = Sample::new("runs");
    let mut d = s.open();
    let a = d
        .run("SELECT id, name, country FROM customers", 10)
        .expect("rows");
    assert_eq!((a.rows.len(), a.more), (10, true));
    assert!(a.columns[0].number && !a.columns[1].number);
    assert_eq!(a.rows[3][2], Value::Null);
    let a = d
        .run("UPDATE products SET stock = 1 WHERE id < 4", 10)
        .expect("runs");
    assert_eq!((a.changed, a.columns.len()), (3, 0));
    let a = d.run("SELECT 1 WHERE 0", 10).expect("no rows");
    assert_eq!((a.columns.len(), a.rows.len()), (1, 0));
    let e = d.run("SELECT nme FROM products", 10).expect_err("a typo");
    assert!(e.contains("no such column: nme"), "{e}");
}

#[test]
fn saves_all_changes_or_none() {
    let s = Sample::new("saves");
    let mut d = s.open();
    let t = table(&mut *d, "products");
    let id = |i| vec![("id".to_string(), Value::Int(i))];
    let name = |n: &str| vec![("name".to_string(), Value::Text(n.into()))];
    let good = Change::Update {
        key: id(1),
        set: name("It's new"),
    };
    let missing = Change::Update {
        key: id(999),
        set: name("x"),
    };
    let e = d
        .apply(&t, &[good.clone(), missing])
        .expect_err("no row 999");
    assert!(e.contains("Nothing was saved"), "{e}");
    let read = |d: &mut dyn Driver| {
        d.run("SELECT name FROM products WHERE id = 1", 1)
            .expect("reads")
            .rows[0][0]
            .to_string()
    };
    assert_eq!(read(&mut *d), "Keyboard");
    d.apply(&t, &[good]).expect("saves");
    assert_eq!(read(&mut *d), "It's new");
    // What the database refuses takes the rest back too.
    let empty = Change::Insert { set: vec![] };
    assert!(d
        .apply(&t, &[Change::Delete { key: id(2) }, empty])
        .is_err());
    let left = d.run("SELECT count(*) FROM products", 1).expect("counts");
    assert_eq!(left.rows[0][0], Value::Int(9));
}

#[test]
fn a_statement_can_be_stopped() {
    let s = Sample::new("stops");
    let mut d = s.open();
    let stop = d.stop();
    let long =
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT count(*) FROM n";
    let t = std::thread::spawn(move || d.run(long, 1));
    while !t.is_finished() {
        std::thread::sleep(std::time::Duration::from_millis(20));
        stop();
    }
    assert!(t
        .join()
        .expect("no panic")
        .expect_err("stopped")
        .contains("interrupted"));
}

#[test]
fn does_not_make_new_files() {
    let gone = std::env::temp_dir().join("db-client-not-there.db");
    let target = Target {
        file: gone.display().to_string(),
        ..Target::default()
    };
    assert!(db::open(&target, "").is_err() && !gone.exists());
    let text = std::env::temp_dir().join(format!("db-client-text-{}.db", std::process::id()));
    std::fs::write(&text, "This is only some text, not a database at all.").expect("writes");
    let target = Target {
        file: text.display().to_string(),
        ..Target::default()
    };
    let e = db::open(&target, "").err();
    std::fs::remove_file(&text).expect("cleans up");
    assert!(e.is_some_and(|e| e.contains("not a database")));
}
