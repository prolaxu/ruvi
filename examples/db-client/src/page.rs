//! One tab: a query or a table, what it shows, and the edits not saved yet.

use crate::db::{Answer, Change, Kind, Set, Table, Value};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// Rows loaded at a time.
pub const PAGE: usize = 500;

#[derive(Clone, Debug, Default)]
pub struct Page {
    /// Which tab asked, when an answer comes back.
    pub id: usize,
    pub title: String,
    /// The table it shows; none for a query.
    pub table: Option<Table>,
    pub text: String,
    pub caret: ruvi::Sel,
    pub answer: Answer,
    pub widths: Vec<f32>,
    /// By which column, and whether from the highest.
    pub order: Option<(usize, bool)>,
    /// What comes after WHERE.
    pub filter: String,
    pub offset: usize,
    pub note: String,
    pub error: String,
    /// The chosen cell.
    pub at: Option<(usize, usize)>,
    edited: BTreeMap<(usize, usize), Value>,
    /// Rows from here on are new.
    loaded: usize,
    deleted: BTreeSet<usize>,
}

impl Page {
    pub fn query(title: String, text: String) -> Self {
        Self {
            title,
            text,
            ..Self::default()
        }
    }

    pub fn of(table: Table) -> Self {
        Self {
            title: table.name.clone(),
            table: Some(table),
            ..Self::default()
        }
    }

    /// Shows what a statement gave, without edits.
    pub fn show(&mut self, answer: Answer) {
        let same = answer.columns == self.answer.columns;
        self.revert();
        self.loaded = answer.rows.len();
        self.answer = answer;
        if !same {
            self.widths = self.fitting_widths();
            self.order = self.order.filter(|_| self.table.is_some());
        }
        let (rows, cols) = (self.answer.rows.len(), self.answer.columns.len());
        self.at = self.at.filter(|&(r, c)| r < rows && c < cols);
    }

    /// Wide enough for the name and the first rows, within reason.
    fn fitting_widths(&self) -> Vec<f32> {
        let of = |(i, c): (usize, &crate::db::Head)| {
            let cells = self
                .answer
                .rows
                .iter()
                .take(50)
                .map(|r| r[i].to_string().chars().count());
            let n = cells.max().unwrap_or(0).max(c.name.chars().count() + 2);
            (n as f32 * 8.0 + 26.0).clamp(84.0, 320.0).round()
        };
        self.answer.columns.iter().enumerate().map(of).collect()
    }

    /// The statement that loads a table's rows.
    pub fn select(&self, kind: Kind, limit: Option<usize>) -> Option<String> {
        let t = self.table.as_ref()?;
        let mut sql = format!("SELECT * FROM {}{}", t.path(kind), self.wheres());
        let order: Vec<String> = match self
            .order
            .and_then(|(c, down)| Some((self.answer.columns.get(c)?, down)))
        {
            Some((c, down)) => vec![kind.quote(&c.name) + if down { " DESC" } else { "" }],
            // So that the pages don't overlap.
            None => t.keys().map(|f| kind.quote(&f.name)).collect(),
        };
        if !order.is_empty() {
            sql += &format!(" ORDER BY {}", order.join(", "));
        }
        if let Some(n) = limit {
            sql += &format!(" LIMIT {n} OFFSET {}", self.offset);
        }
        Some(sql)
    }

    pub fn count(&self, kind: Kind) -> Option<String> {
        let t = self.table.as_ref()?;
        Some(format!(
            "SELECT count(*) FROM {}{}",
            t.path(kind),
            self.wheres()
        ))
    }

    fn wheres(&self) -> String {
        match self.filter.trim() {
            "" => String::new(),
            // On its own line: it may end in a comment.
            f => format!(" WHERE (\n{f}\n)"),
        }
    }

    /// Why its rows can't be edited, if they can't.
    pub fn read_only(&self) -> Option<&'static str> {
        match &self.table {
            None => Some("The result of a query is read only. Open the table to edit it."),
            Some(t) if t.view => Some("A view is read only."),
            Some(t) if t.keys().next().is_none() => {
                Some("Read only: without a primary key, a row can't be told from the others.")
            }
            Some(_) => None,
        }
    }

    pub fn value(&self, r: usize, c: usize) -> &Value {
        self.edited.get(&(r, c)).unwrap_or(&self.answer.rows[r][c])
    }

    pub fn is_edited(&self, r: usize, c: usize) -> bool {
        self.edited.contains_key(&(r, c))
    }

    pub fn is_new(&self, r: usize) -> bool {
        r >= self.loaded
    }

    pub fn is_deleted(&self, r: usize) -> bool {
        self.deleted.contains(&r)
    }

    /// Puts what was typed in a cell. Numbers stay numbers.
    pub fn type_in(&mut self, r: usize, c: usize, text: &str) {
        let number = match &self.answer.rows[r][c] {
            Value::Int(_) | Value::Real(_) => true,
            Value::Null => self.answer.columns[c].number,
            _ => false,
        };
        let value = match (text.parse::<i64>(), text.parse::<f64>()) {
            (Ok(v), _) if number && v.to_string() == text => Value::Int(v),
            (_, Ok(v)) if number && v.is_finite() => Value::Real(v),
            _ => Value::Text(text.into()),
        };
        self.set(r, c, value);
    }

    pub fn set(&mut self, r: usize, c: usize, value: Value) {
        if self.read_only().is_some() {
            return;
        }
        // Back to what it was is no edit; in a new row, NULL can be meant.
        if !self.is_new(r) && self.answer.rows[r][c] == value {
            self.edited.remove(&(r, c));
        } else {
            self.edited.insert((r, c), value);
        }
    }

    /// Adds an empty row and returns where.
    pub fn add_row(&mut self) -> Option<usize> {
        if self.read_only().is_some() || self.answer.columns.is_empty() {
            return None;
        }
        self.answer
            .rows
            .push(vec![Value::Null; self.answer.columns.len()]);
        Some(self.answer.rows.len() - 1)
    }

    /// Marks a row to be deleted, or takes that back.
    pub fn toggle_deleted(&mut self, r: usize) {
        if self.read_only().is_none() && !self.deleted.remove(&r) {
            self.deleted.insert(r);
        }
    }

    pub fn revert(&mut self) {
        self.edited.clear();
        self.deleted.clear();
        self.answer.rows.truncate(self.loaded);
    }

    /// What the edits come to: deletes first, so that a new row can take the
    /// place of a deleted one.
    pub fn changes(&self) -> Vec<Change> {
        let Some(t) = &self.table else {
            return Vec::new();
        };
        let name = |c: usize| self.answer.columns[c].name.clone();
        let key = |r: usize| -> Set {
            let of =
                |f: &crate::db::Field| self.answer.columns.iter().position(|h| h.name == f.name);
            t.keys()
                .filter_map(of)
                .map(|c| (name(c), self.answer.rows[r][c].clone()))
                .collect()
        };
        let gone = |r: usize| self.deleted.contains(&r);
        let mut out: Vec<Change> = Vec::new();
        out.extend(
            self.deleted
                .iter()
                .filter(|r| !self.is_new(**r))
                .map(|&r| Change::Delete { key: key(r) }),
        );
        let mut rows: BTreeMap<usize, Set> = (self.loaded..self.answer.rows.len())
            .map(|r| (r, vec![]))
            .collect();
        for (&(r, c), v) in &self.edited {
            rows.entry(r).or_default().push((name(c), v.clone()));
        }
        let left = rows.into_iter().filter(|(r, _)| !gone(*r));
        out.extend(left.map(|(r, set)| match self.is_new(r) {
            true => Change::Insert { set },
            false => Change::Update { key: key(r), set },
        }));
        out
    }

    /// Sorts the rows that are here, for a result that can't be asked again.
    pub fn sort_here(&mut self) {
        if let Some((c, down)) = self.order {
            self.answer.rows.sort_by(|a, b| {
                let o = compare(&a[c], &b[c]);
                if down {
                    o.reverse()
                } else {
                    o
                }
            });
        }
    }
}

/// NULL first, then numbers, then text, as SQLite has it.
fn compare(a: &Value, b: &Value) -> Ordering {
    let rank = |v: &Value| match v {
        Value::Null => 0,
        Value::Int(_) | Value::Real(_) => 1,
        Value::Text(_) => 2,
        Value::Blob(_) => 3,
    };
    let number = |v: &Value| match v {
        Value::Int(v) => *v as f64,
        Value::Real(v) => *v,
        _ => 0.0,
    };
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => a.cmp(b),
        (Value::Text(a), Value::Text(b)) => a.cmp(b),
        (Value::Blob(a), Value::Blob(b)) => a.cmp(b),
        _ => rank(a).cmp(&rank(b)).then(number(a).total_cmp(&number(b))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Field, Head};

    fn page() -> Page {
        let field = |name: &str, key| Field {
            name: name.into(),
            key,
            ..Field::default()
        };
        let mut p = Page {
            table: Some(Table {
                name: "t".into(),
                fields: vec![field("id", true), field("name", false)],
                ..Table::default()
            }),
            ..Page::default()
        };
        let head = |name: &str, number| Head {
            name: name.into(),
            number,
        };
        p.show(Answer {
            columns: vec![head("id", true), head("name", false)],
            rows: (1..=3)
                .map(|i| vec![Value::Int(i), Value::Text(format!("n{i}"))])
                .collect(),
            ..Answer::default()
        });
        p
    }

    fn sql(p: &Page) -> Vec<String> {
        let t = p.table.clone().expect("a table");
        p.changes()
            .iter()
            .map(|c| c.preview(Kind::Sqlite, &t))
            .collect()
    }

    #[test]
    fn edits_become_changes() {
        let mut p = page();
        p.type_in(1, 1, "new");
        p.type_in(1, 0, "20");
        p.toggle_deleted(0);
        let r = p.add_row().expect("a row");
        p.type_in(r, 1, "added");
        assert_eq!(
            sql(&p),
            [
                r#"DELETE FROM "t" WHERE "id" = 1;"#,
                r#"UPDATE "t" SET "id" = 20, "name" = 'new' WHERE "id" = 2;"#,
                r#"INSERT INTO "t" ("name") VALUES ('added');"#,
            ]
        );
        // Typed back to what it was, and a new row deleted again.
        p.type_in(1, 1, "n2");
        p.type_in(1, 0, "2");
        p.toggle_deleted(0);
        p.toggle_deleted(r);
        assert_eq!(sql(&p), Vec::<String>::new());
        p.revert();
        assert_eq!(p.answer.rows.len(), 3);
    }

    #[test]
    fn what_has_no_key_is_read_only() {
        let mut p = page();
        p.table.as_mut().expect("a table").fields[0].key = false;
        p.type_in(0, 1, "x");
        assert!(p.changes().is_empty() && p.add_row().is_none() && p.read_only().is_some());
    }

    #[test]
    fn asks_for_a_page() {
        let mut p = page();
        p.offset = 500;
        assert_eq!(
            p.select(Kind::Sqlite, Some(501)).as_deref(),
            Some(r#"SELECT * FROM "t" ORDER BY "id" LIMIT 501 OFFSET 500"#)
        );
        p.filter = "id > 1 -- all".into();
        p.order = Some((1, true));
        assert_eq!(
            p.select(Kind::Mysql, None).as_deref(),
            Some("SELECT * FROM `t` WHERE (\nid > 1 -- all\n) ORDER BY `name` DESC")
        );
    }

    #[test]
    fn sorts_mixed_values() {
        let mut p = page();
        p.answer.rows[0][0] = Value::Text("a".into());
        p.answer.rows[2][0] = Value::Null;
        p.order = Some((0, false));
        p.sort_here();
        let first: Vec<String> = p.answer.rows.iter().map(|r| r[0].to_string()).collect();
        assert_eq!(first, ["NULL", "2", "a"]);
    }
}
