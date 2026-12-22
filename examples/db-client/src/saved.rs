//! What is kept between runs, in the user's config folder: connections,
//! without their passwords, and the statements that ran.

use crate::db::{Kind, Security, Target};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const STATEMENTS: usize = 200;

/// `$DB_CLIENT_DIR`, else `db-client` in the user's config folder.
pub fn folder() -> Option<PathBuf> {
    let var = |n: &str| {
        std::env::var_os(n)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    var("DB_CLIENT_DIR").or_else(|| {
        let config = var("XDG_CONFIG_HOME").or_else(|| Some(var("HOME")?.join(".config")))?;
        Some(config.join("db-client"))
    })
}

/// A line per entry, its fields separated by tabs.
fn line(fields: &[&str]) -> String {
    let escape = |s: &&str| {
        s.replace('\\', "\\\\")
            .replace('\t', "\\t")
            .replace('\n', "\\n")
    };
    fields.iter().map(escape).collect::<Vec<_>>().join("\t") + "\n"
}

fn fields(line: &str) -> Vec<String> {
    let unescape = |s: &str| {
        let (mut out, mut chars) = (String::new(), s.chars());
        while let Some(c) = chars.next() {
            match (c, if c == '\\' { chars.next() } else { None }) {
                (_, Some('t')) => out.push('\t'),
                (_, Some('n')) => out.push('\n'),
                (_, Some(c)) => out.push(c),
                (c, None) => out.push(c),
            }
        }
        out
    };
    line.split('\t').map(unescape).collect()
}

/// Written beside it first, so a crash can't leave half a file.
fn write(dir: &Path, name: &str, text: &str) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let new = dir.join(format!("{name}.new"));
    fs::write(&new, text)?;
    fs::rename(new, dir.join(name))
}

fn read(dir: &Path, name: &str) -> Vec<Vec<String>> {
    let text = fs::read_to_string(dir.join(name)).unwrap_or_default();
    text.lines().map(fields).collect()
}

pub fn connections(dir: &Path) -> Vec<Target> {
    let all = read(dir, "connections").into_iter();
    all.filter_map(|mut f| {
        // Older files have fewer fields.
        f.resize(f.len().max(9), String::new());
        let [name, kind, file, host, port, user, database, security, no_password] =
            <[String; 9]>::try_from(f).ok()?;
        Some(Target {
            name,
            kind: if kind == "MySQL" {
                Kind::Mysql
            } else {
                Kind::Sqlite
            },
            file,
            host,
            port: port.parse().unwrap_or(0),
            user,
            database,
            security: Security::of(&security),
            no_password: no_password == "no password",
        })
    })
    .collect()
}

pub fn save_connections(dir: &Path, all: &[Target]) -> io::Result<()> {
    let one = |t: &Target| {
        let port = t.port.to_string();
        line(&[
            &t.name,
            t.kind.name(),
            &t.file,
            &t.host,
            &port,
            &t.user,
            &t.database,
            t.security.name(),
            if t.no_password { "no password" } else { "" },
        ])
    };
    write(dir, "connections", &all.iter().map(one).collect::<String>())
}

/// The statements that ran, the last one first.
pub fn history(dir: &Path) -> Vec<String> {
    read(dir, "history")
        .into_iter()
        .filter_map(|mut f| f.pop())
        .collect()
}

/// Puts `sql` first in `all`, once, and saves them.
pub fn remember(dir: Option<&Path>, all: &mut Vec<String>, sql: &str) -> io::Result<()> {
    all.retain(|s| s != sql);
    all.insert(0, sql.into());
    all.truncate(STATEMENTS);
    match dir {
        Some(dir) => write(
            dir,
            "history",
            &all.iter().map(|s| line(&[s])).collect::<String>(),
        ),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_back_as_it_was() {
        let dir = std::env::temp_dir().join(format!("db-client-saved-{}", std::process::id()));
        let t = Target {
            name: "a\tb\\n".into(),
            kind: Kind::Mysql,
            host: "db.example.com".into(),
            port: 3307,
            user: "me".into(),
            security: Security::Any,
            no_password: true,
            ..Target::default()
        };
        save_connections(&dir, std::slice::from_ref(&t)).expect("saves");
        assert_eq!(connections(&dir), [t]);
        fs::write(
            dir.join("connections"),
            "old\tMySQL\t\thost\t1\tme\t\tany\n",
        )
        .expect("writes");
        let old = &connections(&dir)[0];
        assert_eq!((old.security, old.no_password), (Security::Any, false));
        let mut all = Vec::new();
        for sql in ["select 1", "select\n2", "select 1"] {
            remember(Some(&dir), &mut all, sql).expect("saves");
        }
        assert_eq!(history(&dir), ["select 1", "select\n2"]);
        fs::remove_dir_all(dir).expect("cleans up");
    }
}
