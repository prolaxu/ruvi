//! Small helpers for store code: search, short text, and list edits that
//! can't panic. All plain functions and traits, no state of their own.

use std::collections::BTreeSet;
use std::fmt::Display;
use std::sync::Mutex;

/// What generated code does with an action's error when its store has no
/// `pub fn on_error(&mut self, error: String)`: print it, and keep going.
#[doc(hidden)]
pub fn report(action: &str, e: &dyn Display) {
    say(&format!("{action} failed: {e}"));
}

/// What generated code calls when a list has more items than the UI has room
/// for: prints it, once for each list. In every build, since the list may only
/// get that long at a user's.
#[doc(hidden)]
#[cold]
pub fn cut(list: &'static str, len: usize, max: usize) {
    static SAID: Mutex<BTreeSet<&str>> = Mutex::new(BTreeSet::new());
    if SAID.lock().unwrap_or_else(|e| e.into_inner()).insert(list) {
        say(&rows_missing(list, len, max));
    }
}

/// Says what went wrong, where a developer looks for it.
pub(crate) fn say(what: &str) {
    #[cfg(not(target_family = "wasm"))]
    eprintln!("ruvi: {what}");
    #[cfg(target_family = "wasm")]
    crate::web::log(&format!("ruvi: {what}"));
}

pub(crate) fn rows_missing(list: &str, len: usize, max: usize) -> String {
    format!("{list} has {len} items but shows only the first {max}; add `virtual`, or #[ruvi(max = {len})] on the field")
}

/// A search box's text, ready to match against: lowercased and trimmed once.
///
/// ```
/// let q = ruvi::Query::new("  Milk ");
/// assert!(q.matches("Buy milk"));
/// assert!(q.any(["Groceries", "eggs, MILK"]));
/// assert!(ruvi::Query::new("").matches("anything"));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query(String);

impl Query {
    pub fn new(text: &str) -> Self {
        Self(text.trim().to_lowercase())
    }

    /// No text: everything matches.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `text` contains the query, ignoring case.
    pub fn matches(&self, text: &str) -> bool {
        self.0.is_empty() || contains_lower(text, &self.0)
    }

    /// Any of `texts` contains the query.
    pub fn any<'t>(&self, texts: impl IntoIterator<Item = &'t str>) -> bool {
        self.0.is_empty() || texts.into_iter().any(|t| contains_lower(t, &self.0))
    }
}

fn contains_lower(text: &str, lower: &str) -> bool {
    if text.is_ascii() && lower.is_ascii() {
        // No allocation for the common case.
        text.as_bytes()
            .windows(lower.len())
            .any(|w| w.eq_ignore_ascii_case(lower.as_bytes()))
    } else {
        text.to_lowercase().contains(lower)
    }
}

/// At most `max` characters of `text`, with `…` when it was cut.
///
/// ```
/// assert_eq!(ruvi::clip("hello world", 5), "hello…");
/// assert_eq!(ruvi::clip("hi", 5), "hi");
/// ```
pub fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", text[..i].trim_end()),
        None => text.to_string(),
    }
}

/// The first line of `text`, clipped to `max` characters: a list preview.
///
/// ```
/// assert_eq!(ruvi::preview("milk, eggs\nbread", 40), "milk, eggs");
/// ```
pub fn preview(text: &str, max: usize) -> String {
    clip(text.lines().next().unwrap_or(""), max)
}

/// List edits for store actions that take an item index. They check the
/// index, so a stale one does nothing instead of panicking.
///
/// ```
/// use ruvi::Items;
/// let mut v = vec![1, 2, 3];
/// v.edit(1, |x| *x *= 10);
/// assert_eq!(v, [1, 20, 3]);
/// assert_eq!(v.take(9), None);
/// v.move_up(2);
/// assert_eq!(v, [1, 3, 20]);
/// v.push_capped(4, 3);
/// assert_eq!(v, [3, 20, 4]);
/// v.push_front_capped(0, 3);
/// assert_eq!(v, [0, 3, 20]);
/// ```
pub trait Items<T> {
    /// Changes item `i` with `f`; false if there is no such item.
    fn edit(&mut self, i: usize, f: impl FnOnce(&mut T)) -> bool;
    /// Removes item `i`, if there is one.
    fn take(&mut self, i: usize) -> Option<T>;
    /// Swaps item `i` with the one before it.
    fn move_up(&mut self, i: usize) -> bool;
    /// Swaps item `i` with the one after it.
    fn move_down(&mut self, i: usize) -> bool;
    /// Adds to the end, dropping the oldest (first) items past `max`.
    fn push_capped(&mut self, item: T, max: usize);
    /// Adds to the front, dropping the last items past `max`: a history.
    fn push_front_capped(&mut self, item: T, max: usize);
    /// Sets a flag on every item: true for the ones `pick` chooses.
    fn mark(&mut self, flag: impl Fn(&mut T) -> &mut bool, pick: impl Fn(&T) -> bool);
}

impl<T> Items<T> for Vec<T> {
    fn edit(&mut self, i: usize, f: impl FnOnce(&mut T)) -> bool {
        self.get_mut(i).map(f).is_some()
    }

    fn take(&mut self, i: usize) -> Option<T> {
        (i < self.len()).then(|| self.remove(i))
    }

    fn move_up(&mut self, i: usize) -> bool {
        let ok = i > 0 && i < self.len();
        if ok {
            self.swap(i - 1, i);
        }
        ok
    }

    fn move_down(&mut self, i: usize) -> bool {
        let ok = i + 1 < self.len();
        if ok {
            self.swap(i, i + 1);
        }
        ok
    }

    fn push_capped(&mut self, item: T, max: usize) {
        self.push(item);
        if self.len() > max {
            self.drain(..self.len() - max);
        }
    }

    fn push_front_capped(&mut self, item: T, max: usize) {
        self.insert(0, item);
        self.truncate(max);
    }

    fn mark(&mut self, flag: impl Fn(&mut T) -> &mut bool, pick: impl Fn(&T) -> bool) {
        for it in self.iter_mut() {
            let on = pick(it);
            *flag(it) = on;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_ignores_case_and_unicode() {
        let q = Query::new("ÄB");
        assert!(q.matches("xxäbyy"));
        assert!(!q.matches("ab"));
        assert!(Query::new("a").matches("A"));
        assert!(!Query::new("abc").matches("ab"));
    }

    #[test]
    fn clip_counts_chars() {
        assert_eq!(clip("ééééé", 3), "ééé…");
        assert_eq!(clip("ab cd", 3), "ab…");
    }
}
