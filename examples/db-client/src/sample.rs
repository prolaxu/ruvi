//! A small shop in SQLite, to try the client with: `db-client --sample`.

use rusqlite::{params, Connection};
use std::path::Path;

const TABLES: &str = "
CREATE TABLE customers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    country TEXT,
    credit REAL NOT NULL DEFAULT 0
);
CREATE TABLE products (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    price REAL NOT NULL,
    stock INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE orders (
    id INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL REFERENCES customers (id),
    ordered_on TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open',
    note TEXT
);
CREATE TABLE order_items (
    order_id INTEGER NOT NULL REFERENCES orders (id),
    product_id INTEGER NOT NULL REFERENCES products (id),
    quantity INTEGER NOT NULL,
    PRIMARY KEY (order_id, product_id)
);
CREATE TABLE log (at TEXT, message TEXT);
CREATE INDEX orders_by_customer ON orders (customer_id);
CREATE VIEW sales AS
    SELECT p.name AS product, sum(i.quantity) AS sold, round(sum(i.quantity * p.price), 2) AS total
    FROM order_items i JOIN products p ON p.id = i.product_id
    GROUP BY p.id ORDER BY total DESC;
";

/// Fills a new file; the same rows every time.
pub fn create(file: &Path) -> rusqlite::Result<()> {
    let mut c = Connection::open(file)?;
    let t = c.transaction()?;
    t.execute_batch(TABLES)?;
    let first = [
        "Ada", "Grace", "Alan", "Edsger", "Barbara", "Donald", "Radia", "Linus", "Margaret", "Ken",
    ];
    let last = [
        "Lovelace", "Hopper", "Turing", "Dijkstra", "Liskov", "Knuth", "Perlman", "Torvalds",
        "Hamilton",
    ];
    let countries = [
        Some("Nepal"),
        Some("Norway"),
        Some("Japan"),
        None,
        Some("Brazil"),
        Some("Kenya"),
    ];
    for i in 0..1200_usize {
        let (a, b) = (first[i % first.len()], last[i % last.len()]);
        let email = format!("{}.{}{i}@example.com", a.to_lowercase(), b.to_lowercase());
        t.execute(
            "INSERT INTO customers (name, email, country, credit) VALUES (?, ?, ?, ?)",
            params![
                format!("{a} {b}"),
                email,
                countries[i % countries.len()],
                (i * 37 % 500) as f64 / 4.0
            ],
        )?;
    }
    let products = [
        "Keyboard",
        "Mouse",
        "Screen",
        "Desk lamp",
        "Notebook",
        "Headphones",
        "Webcam",
        "Chair",
        "Sticker",
    ];
    for (i, p) in products.iter().enumerate() {
        let price = (999 + i * 1750) as f64 / 100.0;
        t.execute(
            "INSERT INTO products (name, price, stock) VALUES (?, ?, ?)",
            params![p, price, i * 13 % 40],
        )?;
    }
    for i in 1..=3000_usize {
        let day = format!("2026-{:02}-{:02}", i % 12 + 1, i % 28 + 1);
        let status = ["open", "paid", "sent", "sent"][i % 4];
        let note = (i % 9 == 0).then_some("Leave it at the door, please");
        t.execute(
            "INSERT INTO orders (customer_id, ordered_on, status, note) VALUES (?, ?, ?, ?)",
            params![i * 7 % 1200 + 1, day, status, note],
        )?;
        for k in 0..i % 3 + 1 {
            t.execute(
                "INSERT INTO order_items VALUES (?, ?, ?)",
                params![i, (i + k * 3) % 8 + 1, k + 1],
            )?;
        }
    }
    t.execute(
        "INSERT INTO log VALUES ('2026-01-01', 'The shop opened')",
        [],
    )?;
    t.commit()
}
