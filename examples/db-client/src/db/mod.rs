//! The databases, behind one interface. Nothing here knows of the UI: `sqlite`
//! and `mysql` talk to theirs, `change` writes the SQL for edited rows.

pub mod change;
pub mod mysql;
pub mod sqlite;

pub use change::{Change, Set};

use std::fmt;
use std::sync::Arc;

/// Where a database is. The password is not part of what gets saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub kind: Kind,
    /// SQLite: the file.
    pub file: String,
    /// MySQL: a name, an address, or the path of a socket on this machine.
    pub host: String,
    pub port: u16,
    pub user: String,
    /// MySQL: the database to start in; empty for all of them.
    pub database: String,
    pub security: Security,
    /// It opened without a password: there is no need to ask for one.
    pub no_password: bool,
}

impl Target {
    /// The socket it goes through, if not the network.
    pub fn socket(&self) -> Option<&str> {
        Some(self.host.as_str()).filter(|h| h.starts_with('/'))
    }
}

/// How a MySQL connection to another machine is kept private. To this machine
/// it is never encrypted: nothing in between can listen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Security {
    /// Encrypted, and the server proves who it is.
    #[default]
    Checked,
    /// Encrypted, with any certificate: for a server that made its own.
    Any,
    Plain,
}

impl Security {
    pub fn name(self) -> &'static str {
        match self {
            Security::Checked => "checked",
            Security::Any => "any",
            Security::Plain => "plain",
        }
    }

    pub fn of(name: &str) -> Self {
        let all = [Security::Any, Security::Plain];
        all.into_iter()
            .find(|s| s.name() == name)
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Sqlite,
    Mysql,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Sqlite => "SQLite",
            Kind::Mysql => "MySQL",
        }
    }

    /// A name as it goes into SQL.
    pub fn quote(self, name: &str) -> String {
        match self {
            Kind::Sqlite => format!("\"{}\"", name.replace('"', "\"\"")),
            Kind::Mysql => format!("`{}`", name.replace('`', "``")),
        }
    }
}

/// One cell.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Int(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

impl fmt::Display for Value {
    /// As the grid shows it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => f.write_str("NULL"),
            Value::Int(v) => write!(f, "{v}"),
            Value::Real(v) => write!(f, "{v}"),
            Value::Text(v) => f.write_str(v),
            Value::Blob(v) => write!(f, "({} bytes)", v.len()),
        }
    }
}

/// What a statement gave back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    /// Empty for a statement without a result, like an UPDATE.
    pub columns: Vec<Head>,
    pub rows: Vec<Vec<Value>>,
    /// There are more rows than were asked for.
    pub more: bool,
    /// Rows changed, by a statement without a result.
    pub changed: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Head {
    pub name: String,
    pub number: bool,
}

/// A table or view in the tree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    /// MySQL: the database it is in. SQLite: empty.
    pub schema: String,
    pub name: String,
    pub view: bool,
    pub fields: Vec<Field>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub kind: String,
    /// Part of the primary key.
    pub key: bool,
    pub not_null: bool,
    /// Its default, as SQL shows it.
    pub default: Option<String>,
}

impl Table {
    /// Its name for a statement.
    pub fn path(&self, kind: Kind) -> String {
        match self.schema.as_str() {
            "" => kind.quote(&self.name),
            s => format!("{}.{}", kind.quote(s), kind.quote(&self.name)),
        }
    }

    pub fn keys(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|f| f.key)
    }
}

pub type Result<T> = std::result::Result<T, String>;

/// Stops the statement that is running, from another thread.
pub type Stop = Arc<dyn Fn() + Send + Sync>;

/// An open connection.
pub trait Driver: Send {
    fn tables(&mut self) -> Result<Vec<Table>>;
    /// Runs one statement and keeps at most `limit` rows.
    fn run(&mut self, sql: &str, limit: usize) -> Result<Answer>;
    /// Makes all the changes to `table`, or none of them.
    fn apply(&mut self, table: &Table, changes: &[Change]) -> Result<()>;
    /// The statement that makes `table`.
    fn definition(&mut self, table: &Table) -> Result<String>;
    fn stop(&self) -> Stop;
}

pub fn open(target: &Target, password: &str) -> Result<Box<dyn Driver>> {
    Ok(match target.kind {
        Kind::Sqlite => Box::new(sqlite::Sqlite::open(&target.file)?),
        Kind::Mysql => Box::new(mysql::Mysql::open(target, password)?),
    })
}

/// An UPDATE or DELETE by primary key that did not find its one row.
fn missed(n: u64) -> String {
    format!(
        "Nothing was saved: a change matched {n} rows instead of 1. \
         The row may have been changed or deleted by someone else; reload to see it."
    )
}
