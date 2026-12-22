use super::{
    missed, Answer, Change, Driver, Field, Head, Kind, Result, Security, Stop, Table, Target, Value,
};
use mysql::consts::{CapabilityFlags, ColumnType};
use mysql::prelude::Queryable;
use mysql::{Conn, Opts, OptsBuilder, SslOpts, TxOpts};
use std::sync::Arc;
use std::time::Duration;

pub struct Mysql {
    conn: Conn,
    opts: Opts,
    database: String,
}

fn text(e: mysql::Error) -> String {
    match e {
        // The account has no password to compare: the server looks at who
        // runs the program, which it only can through its socket.
        mysql::Error::MySqlError(e) if e.code == 1698 => format!(
            "{}. This account doesn't log in with a password, but as the system user of the same name. \
             If that is you, enter the server's socket as the host, like /var/run/mysqld/mysqld.sock. \
             For root, as Ubuntu sets it up, make another account: sudo mysql -e \"CREATE USER 'me'@'localhost' \
             IDENTIFIED BY 'a password'; GRANT ALL ON *.* TO 'me'@'localhost'\"",
            e.message
        ),
        mysql::Error::MySqlError(e) => format!("{} (error {})", e.message, e.code),
        e => e.to_string(),
    }
}

/// On this machine: nothing in between can listen.
fn local(host: &str) -> bool {
    host.starts_with('/') || matches!(host, "" | "localhost" | "127.0.0.1" | "::1")
}

impl Mysql {
    pub fn open(target: &Target, password: &str) -> Result<Self> {
        let host = &target.host;
        // With a socket the address is not used.
        let address = match host.is_empty() || target.socket().is_some() {
            true => "127.0.0.1",
            false => host,
        };
        // Another crate in the program may bring a second one, and rustls
        // would not know which to take. An error says one was chosen already.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
        let opts = OptsBuilder::new()
            .ip_or_hostname(Some(address))
            .tcp_port(if target.port == 0 { 3306 } else { target.port })
            // Else it may leave a tunnel's or container's port for the socket
            // of another server, on this machine.
            .prefer_socket(false)
            .socket(target.socket())
            .user(some(&target.user))
            .pass(some(password))
            .db_name(some(&target.database))
            .tcp_connect_timeout(Some(Duration::from_secs(8)))
            // An UPDATE that changes nothing still says it found its row.
            .additional_capabilities(CapabilityFlags::CLIENT_FOUND_ROWS)
            .ssl_opts(match target.security {
                _ if local(host) => None,
                Security::Checked => Some(SslOpts::default()),
                Security::Any => Some(SslOpts::default().with_danger_accept_invalid_certs(true)),
                Security::Plain => None,
            });
        let opts = Opts::from(opts);
        let conn = Conn::new(opts.clone()).map_err(text)?;
        Ok(Self {
            conn,
            opts,
            database: target.database.clone(),
        })
    }
}

fn value(v: mysql::Value, integer: bool) -> Value {
    match v {
        mysql::Value::NULL => Value::Null,
        mysql::Value::Int(v) => Value::Int(v),
        mysql::Value::UInt(v) => {
            i64::try_from(v).map_or_else(|_| Value::Text(v.to_string()), Value::Int)
        }
        mysql::Value::Float(v) => Value::Real(v.into()),
        mysql::Value::Double(v) => Value::Real(v),
        mysql::Value::Bytes(b) => match String::from_utf8(b) {
            Ok(s) => match s.parse() {
                Ok(v) if integer => Value::Int(v),
                _ => Value::Text(s),
            },
            Err(e) => Value::Blob(e.into_bytes()),
        },
        v => Value::Text(v.as_sql(true).trim_matches('\'').into()),
    }
}

impl From<&Value> for mysql::Value {
    fn from(v: &Value) -> Self {
        match v {
            Value::Null => mysql::Value::NULL,
            Value::Int(v) => mysql::Value::Int(*v),
            Value::Real(v) => mysql::Value::Double(*v),
            Value::Text(v) => mysql::Value::Bytes(v.clone().into_bytes()),
            Value::Blob(v) => mysql::Value::Bytes(v.clone()),
        }
    }
}

impl Driver for Mysql {
    fn tables(&mut self) -> Result<Vec<Table>> {
        // One database, or all but the server's own.
        let which = "(TABLE_SCHEMA = ? OR (? = '' AND TABLE_SCHEMA NOT IN
                      ('mysql', 'sys', 'information_schema', 'performance_schema')))";
        let d = &self.database;
        let mut all: Vec<Table> = self
            .conn
            .exec_map(
                format!(
                    "SELECT TABLE_SCHEMA, TABLE_NAME, TABLE_TYPE LIKE '%VIEW' FROM information_schema.TABLES
                     WHERE {which} ORDER BY TABLE_SCHEMA, TABLE_NAME"
                ),
                (d, d),
                |(schema, name, view)| Table {
                    schema,
                    name,
                    view,
                    fields: Vec::new(),
                },
            )
            .map_err(text)?;
        type Row = (
            String,
            String,
            String,
            String,
            String,
            String,
            Option<String>,
        );
        let fields: Vec<Row> = self
            .conn
            .exec(
                format!(
                    "SELECT TABLE_SCHEMA, TABLE_NAME, COLUMN_NAME, COLUMN_TYPE, COLUMN_KEY, IS_NULLABLE,
                     COLUMN_DEFAULT FROM information_schema.COLUMNS
                     WHERE {which} ORDER BY TABLE_SCHEMA, TABLE_NAME, ORDINAL_POSITION"
                ),
                (d, d),
            )
            .map_err(text)?;
        let place: std::collections::HashMap<(String, String), usize> = all
            .iter()
            .enumerate()
            .map(|(i, t)| ((t.schema.clone(), t.name.clone()), i))
            .collect();
        for (schema, table, name, kind, key, null, default) in fields {
            if let Some(&i) = place.get(&(schema, table)) {
                all[i].fields.push(Field {
                    name,
                    kind,
                    key: key == "PRI",
                    not_null: null == "NO",
                    default,
                });
            }
        }
        Ok(all)
    }

    fn run(&mut self, sql: &str, limit: usize) -> Result<Answer> {
        // So a big table is not sent whole. A LIMIT in the statement wins.
        self.conn
            .query_drop(format!("SET SQL_SELECT_LIMIT = {}", limit + 1))
            .map_err(text)?;
        let mut a = Answer::default();
        let mut result = self.conn.query_iter(sql).map_err(text)?;
        let mut whole = Vec::new();
        for c in result.columns().as_ref() {
            let kind = c.column_type();
            a.columns.push(Head {
                name: c.name_str().into_owned(),
                number: kind.is_numeric_type(),
            });
            whole.push(matches!(
                kind,
                ColumnType::MYSQL_TYPE_TINY
                    | ColumnType::MYSQL_TYPE_SHORT
                    | ColumnType::MYSQL_TYPE_INT24
                    | ColumnType::MYSQL_TYPE_LONG
                    | ColumnType::MYSQL_TYPE_LONGLONG
                    | ColumnType::MYSQL_TYPE_YEAR
            ));
        }
        if a.columns.is_empty() {
            a.changed = result.affected_rows();
            return Ok(a);
        }
        for row in result.by_ref() {
            let row = row.map_err(text)?;
            if a.rows.len() == limit {
                // The rest is read and dropped with the result.
                a.more = true;
                break;
            }
            let cells = row.unwrap().into_iter().zip(&whole);
            a.rows
                .push(cells.map(|(v, &whole)| value(v, whole)).collect());
        }
        Ok(a)
    }

    fn apply(&mut self, table: &Table, changes: &[Change]) -> Result<()> {
        let mut t = self
            .conn
            .start_transaction(TxOpts::default())
            .map_err(text)?;
        for c in changes {
            let (sql, values) = c.prepared(Kind::Mysql, table);
            let values: Vec<mysql::Value> = values.iter().map(Into::into).collect();
            t.exec_drop(sql, values).map_err(text)?;
            if t.affected_rows() != 1 {
                // Dropped without a commit, it rolls back.
                return Err(missed(t.affected_rows()));
            }
        }
        t.commit().map_err(text)
    }

    fn definition(&mut self, table: &Table) -> Result<String> {
        let what = if table.view { "VIEW" } else { "TABLE" };
        let sql = format!("SHOW CREATE {what} {}", table.path(Kind::Mysql));
        let row: Option<mysql::Row> = self.conn.query_first(sql).map_err(text)?;
        let made = row.and_then(|r| r.get::<String, _>(1));
        Ok(made.ok_or("The server gave no definition")? + ";")
    }

    fn stop(&self) -> Stop {
        let (opts, id) = (self.opts.clone(), self.conn.connection_id());
        Arc::new(move || {
            if let Ok(mut c) = Conn::new(opts.clone()) {
                let _ = c.query_drop(format!("KILL QUERY {id}"));
            }
        })
    }
}
