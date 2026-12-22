//! Rows as text: CSV, JSON, INSERTs, and tab-separated for a spreadsheet.

use crate::db::{change::literal, Answer, Kind, Value};

fn table(a: &Answer, sep: &str, cell: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut line = |cells: Vec<String>| {
        out += &cells.join(sep);
        out.push('\n');
    };
    line(a.columns.iter().map(|c| cell(&c.name)).collect());
    for r in &a.rows {
        line(
            r.iter()
                .map(|v| {
                    if *v == Value::Null {
                        String::new()
                    } else {
                        cell(&plain(v))
                    }
                })
                .collect(),
        );
    }
    out
}

/// A value in full; bytes as hex.
pub fn plain(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Blob(b) => b.iter().map(|b| format!("{b:02x}")).collect(),
        v => v.to_string(),
    }
}

/// NULL is an empty field, an empty text is `""`.
pub fn csv(a: &Answer) -> String {
    table(a, ",", |s| {
        match s.is_empty() || s.contains([',', '"', '\n', '\r']) {
            true => format!("\"{}\"", s.replace('"', "\"\"")),
            false => s.into(),
        }
    })
}

pub fn tsv(a: &Answer) -> String {
    table(a, "\t", |s| s.replace(['\t', '\n', '\r'], " "))
}

fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\r' => out += "\\r",
            '\t' => out += "\\t",
            c if c < ' ' => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}

pub fn json(a: &Answer) -> String {
    let value = |v: &Value| match v {
        Value::Null => "null".into(),
        Value::Int(v) => v.to_string(),
        Value::Real(v) if v.is_finite() => v.to_string(),
        v => quoted(&plain(v)),
    };
    let row = |r: &Vec<Value>| {
        let all = a
            .columns
            .iter()
            .zip(r)
            .map(|(c, v)| format!("{}: {}", quoted(&c.name), value(v)));
        format!("  {{{}}}", all.collect::<Vec<_>>().join(", "))
    };
    let rows: Vec<String> = a.rows.iter().map(row).collect();
    match rows.is_empty() {
        true => "[]\n".into(),
        false => format!("[\n{}\n]\n", rows.join(",\n")),
    }
}

/// One INSERT per row, into `path`.
pub fn inserts(a: &Answer, path: &str, kind: Kind) -> String {
    let names: Vec<String> = a.columns.iter().map(|c| kind.quote(&c.name)).collect();
    let one = |r: &Vec<Value>| {
        let values: Vec<String> = r.iter().map(|v| literal(kind, v)).collect();
        format!(
            "INSERT INTO {path} ({}) VALUES ({});\n",
            names.join(", "),
            values.join(", ")
        )
    };
    a.rows.iter().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Head;

    #[test]
    fn each_format_keeps_odd_values() {
        let head = |n: &str| Head {
            name: n.into(),
            number: false,
        };
        let text = |s: &str| Value::Text(s.into());
        let a = Answer {
            columns: vec![head("a"), head("b,c")],
            rows: vec![
                vec![text("x\"y\n"), Value::Null],
                vec![text(""), Value::Real(1.5)],
            ],
            ..Answer::default()
        };
        assert_eq!(csv(&a), "a,\"b,c\"\n\"x\"\"y\n\",\n\"\",1.5\n");
        assert_eq!(
            json(&a),
            "[\n  {\"a\": \"x\\\"y\\n\", \"b,c\": null},\n  {\"a\": \"\", \"b,c\": 1.5}\n]\n"
        );
        assert_eq!(tsv(&a), "a\tb,c\nx\"y \t\n\t1.5\n");
        assert!(inserts(&a, "t", Kind::Sqlite)
            .starts_with("INSERT INTO t (\"a\", \"b,c\") VALUES ('x\"y\n', NULL);"));
    }
}
