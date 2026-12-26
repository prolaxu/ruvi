//! What `<data-table>` is made of: its columns, and the order its rows are
//! shown in. The rows stay where they are in the app's `Vec`; sorting and
//! filtering only make a list of their numbers.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::fmt::{self, Write as _};
use std::ops::Index;

/// A column of a `<data-table>`, in a list of a store:
///
/// ```
/// use ruvi::Column;
///
/// # fn main() {
/// let columns = vec![
///     Column::new("name", "Name").sortable(),
///     Column::new("price", "Price").format("price_text").right().width(90.0).sortable(),
/// ];
/// # assert_eq!(columns[1].align, "right");
/// # }
/// ```
#[derive(Debug, ruvi_macros::Item)]
pub struct Column {
    /// What it is called in code; no other column has it.
    pub name: String,
    /// What it is called in the table's head.
    pub label: String,
    /// The field of a row, or a method that takes only `&self`, that it is
    /// sorted by and shows. The same as `name`, if empty.
    pub field: String,
    /// Another field or method that it shows, like a price with its currency.
    pub format: String,
    /// `left`, `center` or `right`.
    #[ruvi(default = "left")]
    pub align: String,
    /// In pixels. The columns with 0 share what is left.
    pub width: f32,
    /// A click on its head sorts by it.
    pub sortable: bool,
    /// It isn't shown, unless `visible-columns` names it.
    pub hidden: bool,
    /// It is always shown: the user can't put it away.
    pub required: bool,
}

impl Column {
    /// A column of the field `name`, with `label` in the head.
    pub fn new(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            ..Self::default()
        }
    }

    /// Sorted by this field or method, and shows it, instead of the one with
    /// the column's name.
    pub fn field(mut self, field: impl Into<String>) -> Self {
        self.field = field.into();
        self
    }

    /// Shows this field or method instead of what it is sorted by.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = format.into();
        self
    }

    /// At the right side, as numbers are.
    pub fn right(mut self) -> Self {
        self.align = "right".into();
        self
    }

    /// In the middle.
    pub fn center(mut self) -> Self {
        self.align = "center".into();
        self
    }

    /// As wide as this, in pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// A click on its head sorts by it.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// It isn't shown.
    pub fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }

    /// Always shown: the user can't put it away.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Whether it is shown where `visible` names columns, with a comma or a
    /// line end between them; without any, all are that aren't hidden.
    #[doc(hidden)]
    pub fn __shown(&self, visible: &str) -> bool {
        let mut named = visible.split([',', '\n']);
        match visible.is_empty() {
            true => !self.hidden,
            false => self.required || named.any(|n| n.trim() == self.name),
        }
    }

    /// The field that it is sorted by.
    pub fn sorts(&self) -> &str {
        match self.field.is_empty() {
            true => &self.name,
            false => &self.field,
        }
    }

    /// The field that it shows.
    pub fn shows(&self) -> &str {
        match self.format.is_empty() {
            true => self.sorts(),
            false => &self.format,
        }
    }
}

/// What a row has in a field, borrowed from it.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub enum Cell<'a> {
    Number(f64),
    /// An `f32`, which has fewer digits to show.
    Small(f32),
    Text(Cow<'a, str>),
    Bool(bool),
}

impl fmt::Display for Cell<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cell::Number(n) => n.fmt(f),
            Cell::Small(n) => n.fmt(f),
            Cell::Text(t) => f.write_str(t),
            Cell::Bool(b) => b.fmt(f),
        }
    }
}

/// A field, by reference, or what a method returns.
#[doc(hidden)]
pub trait IntoCell<'a> {
    fn into_cell(self) -> Cell<'a>;
}

macro_rules! numbers {
    ($($t:ty)*) => {$(
        impl<'a> IntoCell<'a> for $t {
            fn into_cell(self) -> Cell<'a> {
                Cell::Number(self as f64)
            }
        }
        impl<'a> IntoCell<'a> for &'a $t {
            fn into_cell(self) -> Cell<'a> {
                Cell::Number(*self as f64)
            }
        }
    )*};
}
numbers!(f64 i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize);

macro_rules! cells {
    ($($t:ty, $v:ident => $cell:expr;)*) => {$(
        impl<'a> IntoCell<'a> for $t {
            fn into_cell(self) -> Cell<'a> {
                let $v = self;
                $cell
            }
        }
    )*};
}
cells! {
    f32, v => Cell::Small(v);
    &'a f32, v => Cell::Small(*v);
    bool, v => Cell::Bool(v);
    &'a bool, v => Cell::Bool(*v);
    String, v => Cell::Text(Cow::Owned(v));
    &'a String, v => Cell::Text(Cow::Borrowed(v));
    &'a str, v => Cell::Text(Cow::Borrowed(v));
    &'a &str, v => Cell::Text(Cow::Borrowed(v));
    Cow<'a, str>, v => Cell::Text(v);
    &'a Cow<'_, str>, v => Cell::Text(Cow::Borrowed(v));
}

#[doc(hidden)]
pub fn cell<'a>(v: impl IntoCell<'a>) -> Cell<'a> {
    v.into_cell()
}

/// An entry of a `v-by` list: the number of a row.
#[doc(hidden)]
pub trait At {
    fn at(&self) -> usize;
}

impl At for usize {
    fn at(&self) -> usize {
        *self
    }
}

/// The rows of a list in the order of another one, for `v-by`.
#[doc(hidden)]
pub struct By<'a, T, O> {
    rows: &'a [T],
    order: &'a [O],
}

#[doc(hidden)]
pub fn by<'a, T, O: At>(rows: &'a [T], order: &'a [O]) -> By<'a, T, O> {
    By { rows, order }
}

impl<'a, T, O: At> By<'a, T, O> {
    pub fn len(&self) -> usize {
        match self.rows.is_empty() {
            true => 0,
            false => self.order.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, i: usize) -> Option<&'a T> {
        // An order that is older than the rows can have a number too many.
        let at = self.order.get(i)?.at();
        self.rows.get(at).or(self.rows.first())
    }

    pub fn iter(&self) -> impl Iterator<Item = &'a T> {
        let rows = self.rows;
        let some = self.order.iter().take(self.len());
        some.filter_map(move |o| rows.get(o.at()).or(rows.first()))
    }
}

impl<T, O: At> Index<usize> for By<'_, T, O> {
    type Output = T;
    fn index(&self, i: usize) -> &T {
        self.get(i).expect("a row there is")
    }
}

/// The row at `i` of the order, to be changed.
#[doc(hidden)]
pub fn by_mut<'a, T, O: At>(rows: &'a mut [T], order: &[O], i: usize) -> Option<&'a mut T> {
    rows.get_mut(order.get(i)?.at())
}

/// The number in the app's list of the row at `i` of the order.
#[doc(hidden)]
pub fn at<O: At>(order: &[O], i: usize) -> usize {
    order.get(i).map_or(usize::MAX, At::at)
}

/// How the rows of a `<data-table>` are wanted.
#[doc(hidden)]
pub struct Wanted<'a> {
    /// The names of those shown, or nothing.
    pub visible: &'a str,
    pub columns: &'a [Column],
    /// The rows to begin with and their order, if the app gives one.
    pub own: Option<&'a [usize]>,
    /// Text that a shown column has to have.
    pub filter: &'a str,
    /// The name of the column to sort by; empty for none.
    pub sort_by: &'a str,
    pub descending: bool,
}

/// What a row is sorted by, made once for each and not for each comparison.
enum Key {
    Number(f64),
    Text(String),
}

/// The numbers of the rows to show, in order. `read` has what a row has in a
/// field, if it has that field.
#[doc(hidden)]
pub fn arrange<T>(
    rows: &[T],
    read: impl for<'a> Fn(&'a T, &str) -> Option<Cell<'a>>,
    want: Wanted,
) -> Vec<usize> {
    let mut order: Vec<usize> = match want.own {
        Some(own) => own.iter().copied().filter(|&i| i < rows.len()).collect(),
        None => (0..rows.len()).collect(),
    };
    if let Some(row) = rows.first() {
        for c in want.columns {
            // One without a field at all is for a slot, like a column of buttons.
            let sorts = (c.sortable || !c.field.is_empty()).then(|| c.sorts());
            let shows = (!c.format.is_empty()).then(|| c.shows());
            for field in sorts.into_iter().chain(shows) {
                if read(row, field).is_none() {
                    unknown(&c.name, field);
                }
            }
        }
    }

    let filter = want.filter.trim().to_lowercase();
    if !filter.is_empty() {
        let shown: Vec<&str> = want
            .columns
            .iter()
            .filter(|c| c.__shown(want.visible))
            .map(Column::shows)
            .collect();
        let mut text = String::new();
        order.retain(|&i| {
            shown.iter().any(|field| {
                let Some(cell) = read(&rows[i], field) else {
                    return false;
                };
                has(&cell, &filter, &mut text)
            })
        });
    }

    let by = want.columns.iter().find(|c| c.name == want.sort_by);
    if let Some(field) = by.map(Column::sorts) {
        let key = |i: usize| match read(&rows[i], field) {
            Some(Cell::Number(n)) => Key::Number(n),
            Some(Cell::Small(n)) => Key::Number(f64::from(n)),
            Some(Cell::Bool(b)) => Key::Number(f64::from(u8::from(b))),
            Some(Cell::Text(t)) => Key::Text(t.to_lowercase()),
            None => Key::Text(String::new()),
        };
        let mut keys: Vec<(Key, usize)> = order.iter().map(|&i| (key(i), i)).collect();
        // Stable, also downwards: those that are the same stay as they were.
        keys.sort_by(|(a, _), (b, _)| {
            let up = match (a, b) {
                (Key::Number(a), Key::Number(b)) => numbers(*a, *b),
                (Key::Text(a), Key::Text(b)) => natural(a, b),
                (Key::Number(_), Key::Text(_)) => Ordering::Less,
                (Key::Text(_), Key::Number(_)) => Ordering::Greater,
            };
            match want.descending {
                true => up.reverse(),
                false => up,
            }
        });
        order.clear();
        order.extend(keys.into_iter().map(|(_, i)| i));
    }
    order
}

/// Whether what is shown of `cell` has `filter`, in lower case, in it.
fn has(cell: &Cell, filter: &str, text: &mut String) -> bool {
    text.clear();
    match cell {
        Cell::Text(t) if t.is_ascii() => {
            text.push_str(t);
            text.make_ascii_lowercase();
        }
        Cell::Text(t) => text.push_str(&t.to_lowercase()),
        other => {
            let _ = write!(text, "{other}");
        }
    }
    text.contains(filter)
}

/// What is no number comes first, and 0 is the same as -0.
fn numbers(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b)
        .unwrap_or_else(|| b.is_nan().cmp(&a.is_nan()))
}

/// The order of texts, with the numbers in them as numbers: `room 9` comes
/// before `room 10`. That is right for dates like `2026-03-09` as well.
fn natural(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut k) = (0, 0);
    while i < a.len() && k < b.len() {
        if a[i].is_ascii_digit() && b[k].is_ascii_digit() {
            let (x, y) = (digits(&a[i..]), digits(&b[k..]));
            (i, k) = (i + x.len(), k + y.len());
            let (x, y) = (without_zeros(x), without_zeros(y));
            match x.len().cmp(&y.len()).then_with(|| x.cmp(y)) {
                Ordering::Equal => continue,
                other => return other,
            }
        }
        match a[i].cmp(&b[k]) {
            Ordering::Equal => (i, k) = (i + 1, k + 1),
            other => return other,
        }
    }
    let left = (a.len() - i).cmp(&(b.len() - k));
    left.then_with(|| a.cmp(b))
}

fn digits(s: &[u8]) -> &[u8] {
    let n = s.iter().take_while(|c| c.is_ascii_digit()).count();
    &s[..n]
}

fn without_zeros(s: &[u8]) -> &[u8] {
    let n = s.iter().take_while(|c| **c == b'0').count();
    &s[n..]
}

/// Says once that a column's field isn't there.
#[cold]
fn unknown(column: &str, field: &str) {
    use std::collections::BTreeSet;
    use std::sync::Mutex;
    static SAID: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let what = format!(
        "<data-table>: the rows have no field '{field}', which the column '{column}' is of; it can be a pub field, or a pub fn that takes only &self, with a number, a bool or text"
    );
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if !said.contains(&what) {
        crate::util::say(&what);
        said.insert(what);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Row(&'static str, f32, bool);

    fn read<'a>(r: &'a Row, field: &str) -> Option<Cell<'a>> {
        Some(match field {
            "name" => cell(r.0),
            "price" => cell(r.1),
            "price_text" => cell(format!("{} €", r.1)),
            "new" => cell(r.2),
            _ => return None,
        })
    }

    fn columns() -> Vec<Column> {
        vec![
            Column::new("name", "Name").sortable(),
            Column::new("price", "Price")
                .format("price_text")
                .sortable(),
            Column::new("new", "New").sortable().hidden(),
        ]
    }

    fn order(rows: &[Row], filter: &str, sort_by: &str, descending: bool) -> Vec<usize> {
        let columns = columns();
        let want = Wanted {
            columns: &columns,
            visible: "",
            own: None,
            filter,
            sort_by,
            descending,
        };
        arrange(rows, read, want)
    }

    const ROWS: &[Row] = &[
        Row("pear 10", 2.5, true),
        Row("Apple", 10.0, false),
        Row("pear 9", 2.5, true),
        Row("École", 9.0, false),
    ];

    #[test]
    fn sorts_up_and_down_and_stays_stable() {
        assert_eq!(order(ROWS, "", "", false), [0, 1, 2, 3]);
        assert_eq!(order(ROWS, "", "name", false), [1, 2, 0, 3]);
        assert_eq!(order(ROWS, "", "name", true), [3, 0, 2, 1]);
        // 9 before 10, and the two that cost the same as they were.
        assert_eq!(order(ROWS, "", "price", false), [0, 2, 3, 1]);
        assert_eq!(order(ROWS, "", "price", true), [1, 3, 0, 2]);
        assert_eq!(order(ROWS, "", "new", false), [1, 3, 0, 2]);
        assert_eq!(order(ROWS, "", "nothing", false), [0, 1, 2, 3]);
    }

    #[test]
    fn filters_what_is_shown() {
        assert_eq!(order(ROWS, "PEAR", "", false), [0, 2]);
        assert_eq!(order(ROWS, " école ", "", false), [3]);
        assert_eq!(order(ROWS, "2.5 €", "name", false), [2, 0]);
        assert_eq!(order(ROWS, "true", "", false), [0; 0], "a hidden column");
        assert_eq!(order(&[], "a", "name", false), [0; 0]);
        let columns = columns();
        let find = |visible| {
            let want = Wanted {
                columns: &columns,
                visible,
                own: None,
                filter: "true",
                sort_by: "",
                descending: false,
            };
            arrange(ROWS, read, want).len()
        };
        assert_eq!(
            [find("name"), find("name, new"), find("new\nprice")],
            [0, 2, 2]
        );
    }

    #[test]
    fn an_own_order_can_leave_rows_out() {
        let columns = columns();
        let mut want = Wanted {
            columns: &columns,
            visible: "",
            own: Some(&[3, 99, 0, 2]),
            filter: "",
            sort_by: "",
            descending: false,
        };
        assert_eq!(arrange(ROWS, read, Wanted { ..want }), [3, 0, 2]);
        want.sort_by = "price";
        assert_eq!(arrange(ROWS, read, want), [0, 2, 3]);
    }

    #[test]
    fn numbers_in_texts() {
        let mut all = [
            "v1.10",
            "v1.9",
            "2026-03-09",
            "2025-12-31",
            "007",
            "7",
            "a",
            "",
            "v1",
            "6",
        ];
        all.sort_by(|a, b| natural(a, b));
        assert_eq!(
            all,
            [
                "",
                "6",
                "007",
                "7",
                "2025-12-31",
                "2026-03-09",
                "a",
                "v1",
                "v1.9",
                "v1.10"
            ]
        );
        let mut all = [2.0, f64::NAN, -1.0, f64::INFINITY, -0.0, 0.0];
        all.sort_by(|a, b| numbers(*a, *b));
        assert!(all[0].is_nan() && all[1..] == [-1.0, 0.0, 0.0, 2.0, f64::INFINITY]);
    }

    #[test]
    fn rows_by_an_order() {
        let mut rows = ["a", "b", "c"];
        let shown = by(&rows, &[2usize, 0]);
        assert_eq!((shown.len(), shown[0], shown.get(1)), (2, "c", Some(&"a")));
        assert_eq!(shown.get(2), None);
        // One that is older than the rows doesn't break.
        let old = by(&rows[..1], &[2usize, 0]);
        assert_eq!(old.iter().collect::<Vec<_>>(), [&"a", &"a"]);
        assert!(by(&rows[..0], &[2usize, 0]).is_empty());
        *by_mut(&mut rows, &[2usize, 0], 0).expect("there") = "z";
        assert_eq!((rows[2], by_mut(&mut rows, &[7usize], 0)), ("z", None));
        assert_eq!((at(&[2usize], 0), at(&[2usize], 1)), (2, usize::MAX));
    }

    #[test]
    fn cells_are_written_as_a_label_is() {
        let shown = |c: Cell| c.to_string();
        assert_eq!(shown(cell(3.3f32)), "3.3");
        assert_eq!(shown(cell(16_777_217i64)), "16777217");
        assert_eq!(
            (shown(cell(true)), shown(cell("x"))),
            ("true".into(), "x".into())
        );
    }
}
