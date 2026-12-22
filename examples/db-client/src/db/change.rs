//! Edited rows as SQL: with `?` for the database, and written out to read.

use super::{Kind, Table, Value};

/// Columns and their new values.
pub type Set = Vec<(String, Value)>;

/// One row's change. `key` is the row's primary key as it was loaded.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Insert { set: Set },
    Update { key: Set, set: Set },
    Delete { key: Set },
}

impl Change {
    /// The statement with a `?` per value, and the values.
    pub fn prepared(&self, kind: Kind, table: &Table) -> (String, Vec<Value>) {
        let mut values = Vec::new();
        let sql = self.write(kind, table, &mut |v| {
            values.push(v.clone());
            "?".into()
        });
        (sql, values)
    }

    /// The statement to show, with its values in it.
    pub fn preview(&self, kind: Kind, table: &Table) -> String {
        self.write(kind, table, &mut |v| literal(kind, v)) + ";"
    }

    fn write(&self, kind: Kind, table: &Table, value: &mut dyn FnMut(&Value) -> String) -> String {
        let path = table.path(kind);
        let mut pairs = |set: &Set, sep: &str, of_key: bool| {
            let all = set.iter().map(|(name, v)| match v {
                Value::Null if of_key => format!("{} IS NULL", kind.quote(name)),
                v => format!("{} = {}", kind.quote(name), value(v)),
            });
            all.collect::<Vec<_>>().join(sep)
        };
        match self {
            Change::Update { key, set } => {
                let set = pairs(set, ", ", false);
                format!(
                    "UPDATE {path} SET {set} WHERE {}",
                    pairs(key, " AND ", true)
                )
            }
            Change::Delete { key } => {
                format!("DELETE FROM {path} WHERE {}", pairs(key, " AND ", true))
            }
            Change::Insert { set } if set.is_empty() => match kind {
                Kind::Sqlite => format!("INSERT INTO {path} DEFAULT VALUES"),
                Kind::Mysql => format!("INSERT INTO {path} () VALUES ()"),
            },
            Change::Insert { set } => {
                let names: Vec<_> = set.iter().map(|(n, _)| kind.quote(n)).collect();
                let values: Vec<_> = set.iter().map(|(_, v)| value(v)).collect();
                format!(
                    "INSERT INTO {path} ({}) VALUES ({})",
                    names.join(", "),
                    values.join(", ")
                )
            }
        }
    }
}

/// A value as SQL.
pub fn literal(kind: Kind, value: &Value) -> String {
    match value {
        Value::Null => "NULL".into(),
        Value::Int(v) => v.to_string(),
        Value::Real(v) => format!("{v:?}"),
        // A backslash escapes in MySQL.
        Value::Text(v) if kind == Kind::Mysql => {
            format!("'{}'", v.replace('\\', "\\\\").replace('\'', "''"))
        }
        Value::Text(v) => format!("'{}'", v.replace('\'', "''")),
        Value::Blob(v) => {
            let hex: String = v.iter().map(|b| format!("{b:02X}")).collect();
            format!("X'{hex}'")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(name: &str, v: Value) -> Set {
        vec![(name.into(), v)]
    }

    #[test]
    fn writes_each_change() {
        let t = Table {
            name: "odd \"name".into(),
            ..Table::default()
        };
        let text = || Value::Text("it's".into());
        let c = Change::Update {
            key: set("id", Value::Int(3)),
            set: set("a", text()),
        };
        assert_eq!(
            c.preview(Kind::Sqlite, &t),
            r#"UPDATE "odd ""name" SET "a" = 'it''s' WHERE "id" = 3;"#
        );
        let (sql, values) = c.prepared(Kind::Mysql, &t);
        assert_eq!(sql, r#"UPDATE `odd "name` SET `a` = ? WHERE `id` = ?"#);
        assert_eq!(values, [text(), Value::Int(3)]);
        let c = Change::Delete {
            key: set("id", Value::Null),
        };
        assert!(c
            .preview(Kind::Sqlite, &t)
            .ends_with(r#"WHERE "id" IS NULL;"#));
        assert_eq!(c.prepared(Kind::Sqlite, &t).1, [], "IS NULL takes no value");
        let c = Change::Insert { set: vec![] };
        assert!(c.preview(Kind::Mysql, &t).ends_with("() VALUES ();"));
    }

    #[test]
    fn literals_are_safe_in_both() {
        let v = Value::Text(r"\' OR 1".into());
        assert_eq!(literal(Kind::Mysql, &v), r"'\\'' OR 1'");
        assert_eq!(literal(Kind::Sqlite, &v), r"'\'' OR 1'");
        assert_eq!(literal(Kind::Sqlite, &Value::Real(2.0)), "2.0");
        assert_eq!(literal(Kind::Sqlite, &Value::Blob(vec![1, 255])), "X'01FF'");
    }
}
