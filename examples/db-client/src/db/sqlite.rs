use super::{missed, Answer, Change, Driver, Field, Head, Kind, Result, Stop, Table, Value};
use rusqlite::types::{ToSqlOutput, ValueRef};
use rusqlite::{Connection, OpenFlags, ToSql};
use std::sync::Arc;
use std::time::Duration;

pub struct Sqlite(Connection);

fn text(e: rusqlite::Error) -> String {
    match e {
        // Its own words, without the wrapping.
        rusqlite::Error::SqliteFailure(_, Some(m)) => m,
        rusqlite::Error::SqlInputError { msg, .. } => msg,
        e => e.to_string(),
    }
}

impl Sqlite {
    /// Opens a file that exists: a mistyped path must not make a new one.
    pub fn open(file: &str) -> Result<Self> {
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let c =
            Connection::open_with_flags(file, flags).map_err(|e| format!("{file}: {}", text(e)))?;
        c.busy_timeout(Duration::from_secs(5)).map_err(text)?;
        // Reads the file, so what isn't a database fails here.
        c.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))
            .map_err(|e| format!("{file}: {}", text(e)))?;
        Ok(Self(c))
    }

    fn fields(&self, table: &str) -> rusqlite::Result<Vec<Field>> {
        let mut q = self
            .0
            .prepare("SELECT name, type, \"notnull\", dflt_value, pk FROM pragma_table_info(?1)")?;
        let all = q.query_map([table], |r| {
            Ok(Field {
                name: r.get(0)?,
                kind: r.get(1)?,
                not_null: r.get(2)?,
                default: r.get(3)?,
                key: r.get::<_, i64>(4)? > 0,
            })
        })?;
        all.collect()
    }
}

impl ToSql for Value {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Borrowed(match self {
            Value::Null => ValueRef::Null,
            Value::Int(v) => ValueRef::Integer(*v),
            Value::Real(v) => ValueRef::Real(*v),
            Value::Text(v) => ValueRef::Text(v.as_bytes()),
            Value::Blob(v) => ValueRef::Blob(v),
        }))
    }
}

impl From<ValueRef<'_>> for Value {
    fn from(v: ValueRef<'_>) -> Self {
        match v {
            ValueRef::Null => Value::Null,
            ValueRef::Integer(v) => Value::Int(v),
            ValueRef::Real(v) => Value::Real(v),
            ValueRef::Text(v) => Value::Text(String::from_utf8_lossy(v).into_owned()),
            ValueRef::Blob(v) => Value::Blob(v.to_vec()),
        }
    }
}

impl Driver for Sqlite {
    fn tables(&mut self) -> Result<Vec<Table>> {
        let list = || -> rusqlite::Result<Vec<Table>> {
            let mut q = self.0.prepare(
                "SELECT name, type = 'view' FROM sqlite_master
                 WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'
                 ORDER BY lower(name)",
            )?;
            let names = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get(1)?)))?;
            let mut all = Vec::new();
            for row in names {
                let (name, view) = row?;
                all.push(Table {
                    schema: String::new(),
                    // A view of a table that is gone still shows, without columns.
                    fields: self.fields(&name).unwrap_or_default(),
                    name,
                    view,
                });
            }
            Ok(all)
        };
        list().map_err(text)
    }

    fn run(&mut self, sql: &str, limit: usize) -> Result<Answer> {
        let mut q = self.0.prepare(sql).map_err(text)?;
        if q.column_count() == 0 {
            let before = self.0.total_changes();
            q.raw_execute().map_err(text)?;
            return Ok(Answer {
                changed: self.0.total_changes() - before,
                ..Answer::default()
            });
        }
        let names = q.column_names().into_iter().map(String::from);
        let mut a = Answer {
            columns: names
                .map(|name| Head {
                    name,
                    number: false,
                })
                .collect(),
            ..Answer::default()
        };
        let n = a.columns.len();
        let mut rows = q.raw_query();
        while let Some(r) = rows.next().map_err(text)? {
            if a.rows.len() == limit {
                a.more = true;
                break;
            }
            let cells = (0..n).map(|i| r.get_ref(i).map(Value::from));
            a.rows
                .push(cells.collect::<rusqlite::Result<_>>().map_err(text)?);
        }
        // SQLite's columns have no fixed type: go by what is in them.
        for (i, c) in a.columns.iter_mut().enumerate() {
            let mut seen = a
                .rows
                .iter()
                .map(|r| &r[i])
                .filter(|v| **v != Value::Null)
                .peekable();
            c.number =
                seen.peek().is_some() && seen.all(|v| matches!(v, Value::Int(_) | Value::Real(_)));
        }
        Ok(a)
    }

    fn apply(&mut self, table: &Table, changes: &[Change]) -> Result<()> {
        // Dropped without a commit, it rolls back. A savepoint also works
        // inside a transaction begun in the editor.
        let t = self.0.savepoint().map_err(text)?;
        for c in changes {
            let (sql, values) = c.prepared(Kind::Sqlite, table);
            let n = t
                .execute(&sql, rusqlite::params_from_iter(&values))
                .map_err(text)?;
            if n != 1 {
                return Err(missed(n as u64));
            }
        }
        t.commit().map_err(text)
    }

    fn definition(&mut self, table: &Table) -> Result<String> {
        let mut q = self
            .0
            .prepare("SELECT sql FROM sqlite_master WHERE tbl_name = ?1 AND sql IS NOT NULL ORDER BY type != 'table'")
            .map_err(text)?;
        let all = q
            .query_map([&table.name], |r| r.get::<_, String>(0))
            .map_err(text)?;
        let all: Vec<String> = all.collect::<rusqlite::Result<_>>().map_err(text)?;
        Ok(all.join(";\n\n") + ";")
    }

    fn stop(&self) -> Stop {
        let handle = self.0.get_interrupt_handle();
        Arc::new(move || handle.interrupt())
    }
}
