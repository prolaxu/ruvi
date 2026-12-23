//! The MySQL driver, on a server that is there for tests only. It makes and
//! drops a database named `ruvi_db_client_test`. Without `DB_CLIENT_TEST_MYSQL`,
//! these tests do nothing:
//!
//! ```text
//! DB_CLIENT_TEST_MYSQL=user:password@127.0.0.1:3306 cargo test -p db-client --test mysql
//! ```

use db_client::db::{self, Change, Driver, Kind, Security, Table, Target, Value};
use db_client::ui::UiState;
use ruvi::testing::Screen;

const NAME: &str = "ruvi_db_client_test";

fn server() -> Option<(Target, String)> {
    let url = std::env::var("DB_CLIENT_TEST_MYSQL").ok()?;
    let (who, place) = url.rsplit_once('@').expect("user:password@host:port");
    let (user, password) = who.split_once(':').expect("user:password");
    let (host, port) = place.split_once(':').expect("host:port");
    let target = Target {
        kind: Kind::Mysql,
        host: host.into(),
        port: port.parse().expect("a port"),
        user: user.into(),
        ..Target::default()
    };
    Some((target, password.into()))
}

const TABLES: [&str; 5] = [
    "CREATE TABLE people (
        id INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
        name VARCHAR(80) NOT NULL,
        joined DATETIME,
        paid DECIMAL(10, 2) NOT NULL DEFAULT 0,
        share DOUBLE,
        big BIGINT UNSIGNED,
        extra JSON,
        raw_data VARBINARY(16)
    )",
    "CREATE TABLE `odd ``name` (`a b` INT, `key` VARCHAR(9), PRIMARY KEY (`a b`, `key`))",
    "CREATE TABLE many (n INT PRIMARY KEY)",
    "CREATE VIEW names AS SELECT name FROM people",
    "INSERT INTO people (name, joined, paid, share, big, extra, raw_data) VALUES
        ('Zoë \\\\ O''Neil', '2026-02-03 04:05:06', 12.50, 0.1, 18446744073709551615, '{\"a\": 1}', X'00FF'),
        ('Bo', NULL, 3, NULL, 7, NULL, NULL)",
];

fn table(d: &mut dyn Driver, name: &str) -> Table {
    let all = d.tables().expect("tables");
    all.into_iter().find(|t| t.name == name).expect(name)
}

/// One test, so that nothing else uses the database at the same time.
#[test]
fn works_with_a_server() {
    let Some((mut target, password)) = server() else {
        return eprintln!("skipped: DB_CLIENT_TEST_MYSQL is not set");
    };
    let mut d = db::open(&target, &password).expect("connects");
    let run =
        |d: &mut dyn Driver, sql: &str| d.run(sql, 100).unwrap_or_else(|e| panic!("{sql}: {e}"));
    run(&mut *d, &format!("DROP DATABASE IF EXISTS {NAME}"));
    run(&mut *d, &format!("CREATE DATABASE {NAME}"));
    let all = d.tables().expect("tables");
    assert!(
        all.iter().all(|t| t.schema != "mysql"),
        "only the user's own"
    );
    target.database = NAME.into();
    let mut d = db::open(&target, &password).expect("connects");
    TABLES.iter().for_each(|t| drop(run(&mut *d, t)));

    // The schema.
    let names: Vec<String> = d
        .tables()
        .expect("tables")
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names, ["many", "names", "odd `name", "people"]);
    let people = table(&mut *d, "people");
    assert_eq!(
        people.keys().map(|k| k.name.as_str()).collect::<Vec<_>>(),
        ["id"]
    );
    assert_eq!(people.fields[1].kind, "varchar(80)");
    assert!(table(&mut *d, "names").view);
    assert!(d
        .definition(&people)
        .expect("made")
        .contains("AUTO_INCREMENT"));
    let view = table(&mut *d, "names");
    assert!(d.definition(&view).expect("made").contains("VIEW"));

    // Values as they are.
    let a = run(&mut *d, "SELECT * FROM people ORDER BY id");
    let text = |s: &str| Value::Text(s.into());
    assert_eq!(
        a.rows[0][..5],
        [
            Value::Int(1),
            text("Zoë \\ O'Neil"),
            text("2026-02-03 04:05:06"),
            text("12.50"),
            text("0.1"),
        ]
    );
    assert_eq!(a.rows[0][5], text("18446744073709551615"));
    assert_eq!(a.rows[0][7], Value::Blob(vec![0, 255]));
    assert_eq!(a.rows[1][2], Value::Null);
    assert!(a.columns[0].number && a.columns[3].number && !a.columns[1].number);

    // Changes: all or none, and one that changes nothing is no error.
    let set = |n: &str, v: Value| vec![(n.to_string(), v)];
    let key = |i| set("id", Value::Int(i));
    let rename = Change::Update {
        key: key(2),
        set: set("name", text("It's \\ \"B\"")),
    };
    let missing = Change::Delete { key: key(99) };
    let e = d
        .apply(&people, &[rename.clone(), missing])
        .expect_err("no row 99");
    assert!(e.contains("Nothing was saved"), "{e}");
    assert_eq!(
        run(&mut *d, "SELECT name FROM people WHERE id = 2").rows[0][0],
        text("Bo")
    );
    let same = Change::Update {
        key: key(1),
        set: set("paid", text("12.5")),
    };
    let new = Change::Insert {
        set: set("name", text("New")),
    };
    d.apply(
        &people,
        &[rename.clone(), same, new, Change::Delete { key: key(1) }],
    )
    .expect("saves");
    let a = run(&mut *d, "SELECT id, name FROM people ORDER BY id");
    assert_eq!(
        a.rows,
        [
            vec![Value::Int(2), text("It's \\ \"B\"")],
            vec![Value::Int(3), text("New")]
        ]
    );
    // The preview is the same statement, written out.
    run(&mut *d, "UPDATE people SET name = 'x' WHERE id = 2");
    run(
        &mut *d,
        rename.preview(Kind::Mysql, &people).trim_end_matches(';'),
    );
    assert_eq!(
        run(&mut *d, "SELECT name FROM people WHERE id = 2").rows[0][0],
        text("It's \\ \"B\"")
    );
    let odd = table(&mut *d, "odd `name");
    let set = vec![
        ("a b".to_string(), Value::Int(1)),
        ("key".to_string(), text("k")),
    ];
    d.apply(&odd, &[Change::Insert { set }])
        .expect("odd names are quoted");

    // Long results stop at the limit, and the connection goes on.
    run(&mut *d, "INSERT INTO many WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 900) SELECT i FROM n");
    let a = d.run("SELECT * FROM many", 100).expect("rows");
    assert_eq!((a.rows.len(), a.more), (100, true));
    let a = d.run("SELECT * FROM many LIMIT 300", 100).expect("rows");
    assert_eq!((a.rows.len(), a.more), (100, true));
    assert_eq!(run(&mut *d, "DELETE FROM many WHERE n > 890").changed, 10);
    let e = d.run("SELECT nope FROM many", 1).expect_err("a typo");
    assert!(e.contains("Unknown column 'nope'"), "{e}");

    // A slow one can be stopped.
    let stop = d.stop();
    let slow = std::thread::spawn(move || {
        let start = std::time::Instant::now();
        let _ = d.run("SELECT SLEEP(20)", 1);
        (d, start.elapsed())
    });
    std::thread::sleep(std::time::Duration::from_millis(400));
    stop();
    let (mut d, took) = slow.join().expect("no panic");
    assert!(took.as_secs() < 10, "{took:?}");
    in_the_window(&target, &password);
    run(&mut *d, &format!("DROP DATABASE {NAME}"));

    // An account without a password, and one with it but none given.
    run(&mut *d, "DROP USER IF EXISTS 'ruvi_no_password'@'%'");
    run(
        &mut *d,
        "CREATE USER 'ruvi_no_password'@'%' IDENTIFIED BY ''",
    );
    without_a_password(&target);
    run(&mut *d, "DROP USER 'ruvi_no_password'@'%'");
    let e = db::open(&target, "").err().expect("refused");
    assert!(e.contains("using password: NO"), "{e}");

    // Encrypted, as to another machine: a certificate the server made for
    // itself only passes when that is allowed.
    target.database.clear();
    target.host = target.host.replace("127.0.0.1", "LOCALHOST");
    assert!(db::open(&target, &password).is_err(), "nobody signed it");
    target.security = Security::Any;
    let mut safe = db::open(&target, &password).expect("connects");
    let a = run(&mut *safe, "SHOW STATUS LIKE 'Ssl_version'");
    assert!(a.rows[0][1].to_string().starts_with("TLS"), "{a:?}");

    let e = db::open(&target, "surely not the password")
        .err()
        .expect("refused");
    assert!(e.contains("Access denied"), "{e}");
}

/// The same server through the client's window.
fn in_the_window(target: &Target, password: &str) {
    let mut all = target.clone();
    all.database.clear();
    all.name = "Tests".into();
    let mut s = Screen::with_size(UiState::new(), 1280.0, 820.0);
    s.ui_mut().client.connect(all, password.into());
    s.settle();
    assert!(s.shows(NAME), "{}", s.ui().client.error);
    if !s.shows("people") {
        s.click(NAME);
    }
    s.click("people");
    s.settle();
    s.click("New");
    s.type_text("Newer");
    s.click("Save 1");
    let sql = format!("UPDATE `{NAME}`.`people` SET `name` = 'Newer' WHERE `id` = 3;");
    assert_eq!(s.ui().client.review, sql);
    s.click("Save");
    s.settle();
    assert_eq!(
        (s.ui().client.error.as_str(), s.ui().client.changes),
        ("", 0)
    );
    assert!(s.shows("Newer"));
    s.check();
    s.click("Definition");
    s.settle();
    assert!(s.ui().client.text.starts_with("CREATE TABLE `people`"));
}

/// It opens with the password left empty, and the next time without asking.
fn without_a_password(target: &Target) {
    let mut s = Screen::with_size(UiState::new(), 1280.0, 820.0);
    s.click("New connection");
    s.click("MySQL");
    let c = &mut s.ui_mut().client;
    c.form_port = target.port.to_string();
    c.form_user = "ruvi_no_password".into();
    c.form_name = "Open door".into();
    s.update();
    s.click("Connect");
    s.settle();
    assert!(s.ui().client.connected, "{}", s.ui().client.form_note);
    s.ui_mut().client.disconnect();
    s.update();
    s.click("Open door");
    s.settle();
    assert!(s.ui().client.connected && !s.ui().client.asking);
}
