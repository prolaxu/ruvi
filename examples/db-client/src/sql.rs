//! Enough SQL to help while writing it: its parts and their colors, where a
//! statement starts and ends, and what could come next.

use crate::db::{Kind, Table};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Word,
    /// A quoted name.
    Name,
    Text,
    Number,
    Comment,
    Symbol,
}

const KEYWORDS: &[&str] = &[
    "ADD",
    "ALL",
    "ALTER",
    "ANALYZE",
    "AND",
    "AS",
    "ASC",
    "AUTO_INCREMENT",
    "AUTOINCREMENT",
    "BEGIN",
    "BETWEEN",
    "BY",
    "CASCADE",
    "CASE",
    "CAST",
    "CHECK",
    "COLLATE",
    "COLUMN",
    "COMMIT",
    "CONSTRAINT",
    "CREATE",
    "CROSS",
    "CURRENT_DATE",
    "CURRENT_TIMESTAMP",
    "DATABASE",
    "DEFAULT",
    "DELETE",
    "DESC",
    "DESCRIBE",
    "DISTINCT",
    "DROP",
    "ELSE",
    "END",
    "EXCEPT",
    "EXISTS",
    "EXPLAIN",
    "FALSE",
    "FOREIGN",
    "FROM",
    "FULL",
    "FUNCTION",
    "GROUP",
    "HAVING",
    "IF",
    "IN",
    "INDEX",
    "INNER",
    "INSERT",
    "INTERSECT",
    "INTERVAL",
    "INTO",
    "IS",
    "JOIN",
    "KEY",
    "LEFT",
    "LIKE",
    "LIMIT",
    "NATURAL",
    "NOT",
    "NULL",
    "OFFSET",
    "ON",
    "OR",
    "ORDER",
    "OUTER",
    "OVER",
    "PARTITION",
    "PRAGMA",
    "PRIMARY",
    "PROCEDURE",
    "RECURSIVE",
    "REFERENCES",
    "RENAME",
    "REPLACE",
    "RETURNING",
    "RIGHT",
    "ROLLBACK",
    "SELECT",
    "SET",
    "SHOW",
    "TABLE",
    "THEN",
    "TO",
    "TRANSACTION",
    "TRIGGER",
    "TRUE",
    "TRUNCATE",
    "UNION",
    "UNIQUE",
    "UPDATE",
    "USE",
    "USING",
    "VALUES",
    "VIEW",
    "WHEN",
    "WHERE",
    "WINDOW",
    "WITH",
];

const FUNCTIONS: &[&str] = &[
    "ABS",
    "AVG",
    "COALESCE",
    "CONCAT",
    "COUNT",
    "DATE",
    "GROUP_CONCAT",
    "IFNULL",
    "LENGTH",
    "LOWER",
    "MAX",
    "MIN",
    "NOW",
    "NULLIF",
    "ROUND",
    "ROW_NUMBER",
    "STRFTIME",
    "SUBSTR",
    "SUM",
    "TRIM",
    "UPPER",
];

fn is_keyword(word: &str) -> bool {
    KEYWORDS.iter().any(|k| k.eq_ignore_ascii_case(word))
}

/// The parts of `text`, without the spaces between them.
pub fn parts(text: &str, kind: Kind) -> Vec<(Part, Range<usize>)> {
    let b = text.as_bytes();
    let letter = |c: u8| c.is_ascii_alphabetic() || c == b'_' || c >= 0x80;
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let upto = |from: usize, end: &str| {
            text[from..]
                .find(end)
                .map(|n| from + n + end.len())
                .unwrap_or(b.len())
        };
        let part = match b[i] {
            c if c.is_ascii_whitespace() => {
                i += 1;
                continue;
            }
            b'-' if text[i..].starts_with("--") => {
                i = text[i..].find('\n').map_or(b.len(), |n| i + n);
                Part::Comment
            }
            b'#' if kind == Kind::Mysql => {
                i = text[i..].find('\n').map_or(b.len(), |n| i + n);
                Part::Comment
            }
            b'/' if text[i..].starts_with("/*") => {
                i = upto(i + 2, "*/");
                Part::Comment
            }
            q @ (b'\'' | b'"' | b'`') => {
                i += 1;
                while i < b.len() {
                    if b[i] == b'\\' && kind == Kind::Mysql && q != b'`' {
                        i += 2;
                    } else if b[i] != q {
                        i += 1;
                    } else if b.get(i + 1) == Some(&q) {
                        i += 2;
                    } else {
                        break;
                    }
                }
                i = (i + 1).min(b.len());
                match q {
                    b'\'' => Part::Text,
                    b'"' if kind == Kind::Mysql => Part::Text,
                    _ => Part::Name,
                }
            }
            c if c.is_ascii_digit() => {
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.') {
                    i += 1;
                }
                Part::Number
            }
            c if letter(c) => {
                while i < b.len() && (letter(b[i]) || b[i].is_ascii_digit() || b[i] == b'$') {
                    i += 1;
                }
                Part::Word
            }
            _ => {
                i += 1;
                Part::Symbol
            }
        };
        out.push((part, start..i));
    }
    out
}

/// The editor's colors.
pub fn colors(text: &str) -> Vec<(Range<usize>, ruvi::Color)> {
    let hex = |c: u32| [16, 8, 0].map(|s| ((c >> s) & 255) as f32 / 255.0);
    let color = |c: u32| {
        let [r, g, b] = hex(c);
        [r, g, b, 1.0]
    };
    let all = parts(text, Kind::Sqlite).into_iter();
    all.filter_map(|(part, r)| {
        let c = match part {
            Part::Word if is_keyword(&text[r.clone()]) => 0x8b9bff,
            Part::Word if text[r.end..].starts_with('(') => 0x38bdf8,
            Part::Name => 0xe2c08d,
            Part::Text => 0x7ddba3,
            Part::Number => 0xfbbf24,
            Part::Comment => 0x7f8ba8,
            _ => return None,
        };
        Some((r, color(c)))
    })
    .collect()
}

/// Where each statement is, without the `;` and the spaces around it.
pub fn statements(text: &str, kind: Kind) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut now: Option<Range<usize>> = None;
    // In a trigger's or procedure's body, a `;` ends only a step of it.
    let (mut words, mut body, mut depth) = (0, false, 0);
    for (part, r) in parts(text, kind) {
        if part == Part::Comment {
            continue;
        }
        if &text[r.clone()] == ";" && depth == 0 {
            out.extend(now.take());
            (words, body) = (0, false);
            continue;
        }
        if part == Part::Word {
            let word = text[r.clone()].to_ascii_uppercase();
            if words == 0 {
                body = word == "CREATE";
            } else if words < 8
                && body
                && matches!(
                    word.as_str(),
                    "TRIGGER" | "PROCEDURE" | "FUNCTION" | "EVENT"
                )
            {
                words = 100;
            }
            if words >= 100 {
                match word.as_str() {
                    "BEGIN" | "CASE" => depth += 1,
                    "END" => depth = (depth - 1).max(0),
                    _ => {}
                }
            }
            words += 1;
        }
        now = Some(now.map_or(r.start, |n| n.start)..r.end);
    }
    out.extend(now);
    out
}

/// The statement the caret is in or right after; else the next one.
pub fn statement_at(text: &str, caret: usize, kind: Kind) -> Option<Range<usize>> {
    let all = statements(text, kind);
    let same_line = |r: &Range<usize>| !text.get(r.end..caret).unwrap_or("").contains('\n');
    let near = |r: &&Range<usize>| r.start <= caret && (caret <= r.end || same_line(r));
    all.iter()
        .rev()
        .find(near)
        .or_else(|| all.iter().find(|r| r.start >= caret))
        .or(all.last())
        .cloned()
}

fn words(sql: &str, kind: Kind) -> Vec<String> {
    let all = parts(sql, kind).into_iter();
    all.filter(|(p, _)| *p == Part::Word)
        .map(|(_, r)| sql[r].to_ascii_uppercase())
        .collect()
}

/// An UPDATE or DELETE of every row: worth a question first.
pub fn hits_every_row(sql: &str, kind: Kind) -> bool {
    let w = words(sql, kind);
    let first = w.first().map(String::as_str);
    match first {
        Some("UPDATE" | "DELETE") => !w.iter().any(|w| w == "WHERE"),
        Some("TRUNCATE") => true,
        Some("DROP") => w
            .get(1)
            .is_some_and(|w| matches!(w.as_str(), "TABLE" | "DATABASE" | "SCHEMA")),
        _ => false,
    }
}

/// A statement that can change what the tree shows.
pub fn changes_schema(sql: &str, kind: Kind) -> bool {
    let w = words(sql, kind);
    matches!(
        w.first().map(String::as_str),
        Some("CREATE" | "DROP" | "ALTER" | "RENAME")
    )
}

/// Something that could be written at the caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    pub text: String,
    pub note: String,
}

fn bare(name: &str) -> &str {
    name.trim_matches(['"', '`', '\''])
}

/// What could complete the word before the caret, and where that word starts:
/// columns of the statement's tables first, then tables, then SQL.
pub fn complete(text: &str, caret: usize, tables: &[Table], kind: Kind) -> (usize, Vec<Hint>) {
    const MOST: usize = 8;
    let none = (caret, Vec::new());
    let Some(before) = text.get(..caret) else {
        return none;
    };
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| word(*c))
        .last()
        .map_or(caret, |(i, _)| i);
    let typed = before[start..].to_lowercase();
    let after_dot = before[..start].ends_with('.');
    let busy = |(p, r): &(Part, Range<usize>)| {
        matches!(p, Part::Text | Part::Comment | Part::Name) && r.start < caret && caret <= r.end
    };
    let numeric = typed.starts_with(|c: char| c.is_ascii_digit());
    if (typed.is_empty() && !after_dot) || numeric || parts(text, kind).iter().any(busy) {
        return none;
    }
    // The tables this statement names, and what it calls them.
    let here = statement_at(text, caret, kind).map_or("", |r| &text[r]);
    let named: Vec<&str> = parts(here, kind)
        .into_iter()
        .filter(|(p, _)| matches!(p, Part::Word | Part::Name))
        .map(|(_, r)| bare(&here[r]))
        .collect();
    let mut used: Vec<(&Table, &str)> = Vec::new();
    for (i, n) in named.iter().enumerate() {
        if let Some(t) = tables.iter().find(|t| t.name.eq_ignore_ascii_case(n)) {
            let skip = named
                .get(i + 1)
                .is_some_and(|w| w.eq_ignore_ascii_case("as")) as usize;
            let alias = named.get(i + 1 + skip).filter(|w| !is_keyword(w));
            used.push((t, alias.copied().unwrap_or(n)));
        }
    }
    let mut out: Vec<Hint> = Vec::new();
    let mut add = |text: &str, note: &str| {
        let fits = text.to_lowercase().starts_with(&typed) && !text.eq_ignore_ascii_case(&typed);
        if out.len() < MOST && fits && !out.iter().any(|h| h.text.eq_ignore_ascii_case(text)) {
            out.push(Hint {
                text: text.into(),
                note: note.into(),
            });
        }
    };
    let plain = |n: &str| match n.chars().all(word) && !is_keyword(n) {
        true => n.to_string(),
        false => kind.quote(n),
    };
    if after_dot {
        let owner = before[..start - 1]
            .rsplit(|c| !word(c) && !"\"`".contains(c))
            .next()
            .unwrap_or("");
        let owner = bare(owner);
        for (t, alias) in &used {
            if alias.eq_ignore_ascii_case(owner) || t.name.eq_ignore_ascii_case(owner) {
                t.fields.iter().for_each(|f| add(&plain(&f.name), &f.kind));
            }
        }
        for t in tables
            .iter()
            .filter(|t| t.schema.eq_ignore_ascii_case(owner))
        {
            add(&plain(&t.name), "table");
        }
        return (start, out);
    }
    // After these a table comes first.
    let last = words(&before[..start], kind).pop().unwrap_or_default();
    let wants_table = matches!(
        last.as_str(),
        "FROM" | "JOIN" | "INTO" | "UPDATE" | "TABLE" | "DESCRIBE"
    );
    if !wants_table {
        for (t, _) in &used {
            t.fields.iter().for_each(|f| add(&plain(&f.name), &f.kind));
        }
    }
    for t in tables {
        add(&plain(&t.name), if t.view { "view" } else { "table" });
    }
    if !wants_table {
        KEYWORDS.iter().for_each(|k| add(k, ""));
        FUNCTIONS.iter().for_each(|f| add(f, "function"));
    }
    (start, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Field;

    fn split(text: &str) -> Vec<&str> {
        statements(text, Kind::Sqlite)
            .into_iter()
            .map(|r| &text[r])
            .collect()
    }

    #[test]
    fn splits_where_statements_end() {
        assert_eq!(
            split("select 1; select ';' ;; -- no; \n select \"a;b\""),
            ["select 1", "select ';'", "select \"a;b\""]
        );
        assert_eq!(split(" -- only a comment"), Vec::<&str>::new());
        let trigger = "CREATE TRIGGER t AFTER INSERT ON a BEGIN UPDATE a SET x = CASE WHEN 1 THEN 2 END; DELETE FROM b; END";
        assert_eq!(
            split(&format!("{trigger}; select 1")),
            [trigger, "select 1"]
        );
        assert_eq!(split("begin; select 1; end"), ["begin", "select 1", "end"]);
        // An unfinished quote is all the rest.
        assert_eq!(split("select 'a; select 2").len(), 1);
        let my = r"select 'it\'s; ok'; select 2 # no; comment";
        assert_eq!(statements(my, Kind::Mysql).len(), 2);
    }

    #[test]
    fn finds_the_statement_at_the_caret() {
        let text = "select 1;\n\nselect 2;\nselect 3";
        let at = |c| statement_at(text, c, Kind::Sqlite).map(|r| &text[r]);
        assert_eq!(at(0), Some("select 1"));
        assert_eq!(at(9), Some("select 1"), "right after its ;");
        assert_eq!(at(10), Some("select 2"), "on the empty line before");
        assert_eq!(at(text.len()), Some("select 3"));
        assert_eq!(statement_at("", 0, Kind::Sqlite), None);
    }

    #[test]
    fn asks_before_touching_every_row() {
        let asks = |s| hits_every_row(s, Kind::Sqlite);
        assert!(asks("delete from a") && asks("UPDATE a SET x = 'where'") && asks("drop table a"));
        assert!(!asks("delete from a where id = 1") && !asks("select 1") && !asks("drop index a"));
        assert!(asks("delete from a -- where id = 1"));
    }

    fn tables() -> Vec<Table> {
        let table = |name: &str, fields: &[&str]| Table {
            name: name.into(),
            fields: fields
                .iter()
                .map(|f| Field {
                    name: f.to_string(),
                    kind: "INTEGER".into(),
                    ..Field::default()
                })
                .collect(),
            ..Table::default()
        };
        vec![
            table("users", &["id", "email", "order"]),
            table("user_roles", &["role"]),
        ]
    }

    fn hints(text: &str) -> Vec<String> {
        let caret = text.find('|').expect("a caret");
        let (_, all) = complete(&text.replace('|', ""), caret, &tables(), Kind::Sqlite);
        all.into_iter().map(|h| h.text).collect()
    }

    #[test]
    fn completes_from_the_schema() {
        assert_eq!(hints("select * from us|"), ["users", "user_roles"]);
        assert_eq!(hints("select e| from users")[0], "email");
        assert_eq!(
            hints("select u.| from users u"),
            ["id", "email", "\"order\""]
        );
        assert_eq!(hints("select u.em| from users as u"), ["email"]);
        assert_eq!(hints("sel|"), ["SELECT"]);
        assert_eq!(
            hints("select * from users where x = 'us|'"),
            Vec::<String>::new()
        );
        assert_eq!(hints("select 1|"), Vec::<String>::new());
        assert_eq!(hints("select é us| from users")[0], "users");
    }

    #[test]
    fn colors_stay_inside_the_text() {
        for t in ["", "é", "'", "sélect 'é", "/*", "--", "a.b(1.5)", "\\"] {
            for (r, _) in colors(t) {
                assert!(t.get(r.clone()).is_some(), "{r:?} of {t:?}");
            }
            parts(t, Kind::Mysql)
                .iter()
                .for_each(|(_, r)| assert!(t.get(r.clone()).is_some(), "{t:?}"));
        }
    }
}
