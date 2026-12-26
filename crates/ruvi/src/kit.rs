//! Small helpers that most apps need: keyboard input, a text field, list
//! selection, sortable columns, number formatting and colors.
//!
//! None of them draw anything; they keep app state tidy so handlers stay short.

use crate::{Key, ModifiersState, NamedKey};
use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};

// ------------------------------------------------------------------ keys

/// A key press, with helpers for the common questions about it.
#[derive(Clone, Copy, Debug)]
pub struct KeyPress<'a> {
    pub key: &'a Key,
    pub text: Option<&'a str>,
    pub modifiers: ModifiersState,
}

impl KeyPress<'_> {
    /// True for a named key such as `NamedKey::Escape`.
    pub fn is(&self, named: NamedKey) -> bool {
        matches!(self.key, Key::Named(k) if *k == named)
    }

    /// True for a character key, ignoring case: `key.is_char('q')`.
    pub fn is_char(&self, c: char) -> bool {
        match self.key {
            Key::Character(s) => {
                let mut chars = s.chars();
                chars.next().is_some_and(|k| k.eq_ignore_ascii_case(&c)) && chars.next().is_none()
            }
            _ => false,
        }
    }

    /// Ctrl plus a character: `key.ctrl_char('s')` for Ctrl+S.
    pub fn ctrl_char(&self, c: char) -> bool {
        self.ctrl() && self.is_char(c)
    }

    pub fn ctrl(&self) -> bool {
        self.modifiers.control_key()
    }

    pub fn shift(&self) -> bool {
        self.modifiers.shift_key()
    }

    pub fn alt(&self) -> bool {
        self.modifiers.alt_key()
    }

    /// The text this key types, if it types any: no control characters, and
    /// nothing while Ctrl, Alt or Super is held.
    pub fn typed(&self) -> Option<&str> {
        if self.ctrl() || self.alt() || self.modifiers.super_key() {
            return None;
        }
        self.text
            .filter(|t| !t.is_empty() && !t.chars().any(char::is_control))
    }
}

// ------------------------------------------------------------------ text input

/// A single-line text field's contents, edited from key presses.
///
/// Typing appends, Backspace deletes a character, Ctrl+Backspace a word, and
/// Ctrl+U clears. Show it with a string state variable:
///
/// ```ignore
/// search.handle(&key);
/// ui.search = search.as_str().into();
/// ```
#[derive(Clone, Debug, Default)]
pub struct TextInput {
    text: String,
    max_chars: usize,
}

impl TextInput {
    /// A field holding at most `max_chars` characters.
    pub fn new(max_chars: usize) -> Self {
        Self {
            text: String::new(),
            max_chars,
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Empties the field. Returns true if it changed.
    pub fn clear(&mut self) -> bool {
        let changed = !self.text.is_empty();
        self.text.clear();
        changed
    }

    /// Replaces the contents. Returns true if they changed.
    pub fn set(&mut self, text: &str) -> bool {
        let text: String = text.chars().take(self.limit()).collect();
        let changed = text != self.text;
        self.text = text;
        changed
    }

    /// Applies an editing key. Returns true if the text changed.
    pub fn handle(&mut self, key: &KeyPress) -> bool {
        edit(&mut self.text, key, self.max_chars)
    }

    fn limit(&self) -> usize {
        if self.max_chars == 0 {
            usize::MAX
        } else {
            self.max_chars
        }
    }
}

/// Applies an editing key to `text`: typing appends, Backspace deletes a
/// character, Ctrl+Backspace a word, Ctrl+U clears. `max_chars` 0 means no
/// limit. Returns true if the key was an editing key, changed or not.
///
/// This is what `input="..."` boxes use; call it for text you edit yourself.
pub fn edit(text: &mut String, key: &KeyPress, max_chars: usize) -> bool {
    if key.is(NamedKey::Backspace) {
        if key.ctrl() {
            let trimmed = text.trim_end();
            let cut = trimmed.rfind(char::is_whitespace).map_or(0, |i| i + 1);
            text.truncate(cut);
        } else {
            text.pop();
        }
        return true;
    }
    if key.ctrl_char('u') {
        text.clear();
        return true;
    }
    let Some(typed) = key.typed() else {
        return false;
    };
    let limit = if max_chars == 0 {
        usize::MAX
    } else {
        max_chars
    };
    let room = limit.saturating_sub(text.chars().count());
    text.extend(typed.chars().take(room));
    true
}

// ------------------------------------------------------------------ selection

/// The selected item of a list, kept by key (an id, a pid, a path) so it
/// survives the list being re-sorted or refreshed.
#[derive(Clone, Debug)]
pub struct Selection<K> {
    current: Option<K>,
}

impl<K> Default for Selection<K> {
    fn default() -> Self {
        Self { current: None }
    }
}

impl<K: PartialEq + Clone> Selection<K> {
    pub fn get(&self) -> Option<&K> {
        self.current.as_ref()
    }

    pub fn is(&self, key: &K) -> bool {
        self.current.as_ref() == Some(key)
    }

    pub fn set(&mut self, key: Option<K>) {
        self.current = key;
    }

    /// Selects `key`, or clears the selection if it is already selected.
    pub fn toggle(&mut self, key: K) {
        self.current = if self.is(&key) { None } else { Some(key) };
    }

    /// Clears the selection. Returns true if something was selected.
    pub fn clear(&mut self) -> bool {
        self.current.take().is_some()
    }

    /// Moves one step through `order` (the keys as shown). With nothing
    /// selected, picks the first. Returns true if the selection changed.
    pub fn step(&mut self, order: &[K], down: bool) -> bool {
        if order.is_empty() {
            return false;
        }
        let pos = self
            .current
            .as_ref()
            .and_then(|k| order.iter().position(|o| o == k));
        let next = match (pos, down) {
            (None, _) => 0,
            (Some(i), true) => (i + 1).min(order.len() - 1),
            (Some(i), false) => i.saturating_sub(1),
        };
        let changed = pos != Some(next);
        self.current = Some(order[next].clone());
        changed
    }

    /// Clears the selection if its key no longer exists.
    pub fn retain(&mut self, exists: impl Fn(&K) -> bool) {
        if self.current.as_ref().is_some_and(|k| !exists(k)) {
            self.current = None;
        }
    }
}

// ------------------------------------------------------------------ sorting

/// Which column a table is sorted by, and in which direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort<C> {
    pub column: C,
    pub descending: bool,
}

impl<C: Copy + PartialEq> Sort<C> {
    pub fn new(column: C, descending: bool) -> Self {
        Self { column, descending }
    }

    /// A header click: the same column flips direction; a new column starts
    /// in `descending_first` direction (usually true for numbers).
    pub fn click(&mut self, column: C, descending_first: bool) {
        if self.column == column {
            self.descending = !self.descending;
        } else {
            self.column = column;
            self.descending = descending_first;
        }
    }

    /// Applies the direction to an ascending comparison.
    pub fn order(&self, ascending: Ordering) -> Ordering {
        if self.descending {
            ascending.reverse()
        } else {
            ascending
        }
    }

    /// A header label: `"CPU ↓"` for the sorted column, `"CPU"` otherwise.
    pub fn header(&self, column: C, label: &str) -> String {
        if self.column == column {
            format!("{label} {}", if self.descending { "↓" } else { "↑" })
        } else {
            label.to_string()
        }
    }
}

// ------------------------------------------------------------------ lists

/// Makes `list` hold `items` mapped by `f`, keeping its allocation: use it
/// to refresh a store's list on every tick instead of collecting a new `Vec`.
///
/// ```ignore
/// ruvi::assign(&mut ui.table.procs, rows.iter().take(ui::PROCS_MAX), view::row);
/// ```
pub fn assign<T, I>(
    list: &mut Vec<T>,
    items: impl IntoIterator<Item = I>,
    mut f: impl FnMut(I) -> T,
) {
    let mut n = 0;
    for item in items {
        let item = f(item);
        match list.get_mut(n) {
            Some(slot) => *slot = item,
            None => list.push(item),
        }
        n += 1;
    }
    list.truncate(n);
}

// ------------------------------------------------------------------ formatting

/// Number formatting for labels.
pub mod fmt {
    /// `1536` -> `1.5 KB`, `314572800` -> `300 MB` (powers of 1024).
    pub fn bytes(b: u64) -> String {
        const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
        let mut v = b as f64;
        let mut u = 0;
        while v >= 1024.0 && u < UNITS.len() - 1 {
            v /= 1024.0;
            u += 1;
        }
        match u {
            0 => format!("{b} B"),
            _ if v >= 100.0 => format!("{v:.0} {}", UNITS[u]),
            _ => format!("{v:.1} {}", UNITS[u]),
        }
    }

    /// `1234567` -> `1,234,567`.
    pub fn thousands(n: u64) -> String {
        let s = n.to_string();
        let mut out = String::with_capacity(s.len() + s.len() / 3);
        for (i, c) in s.chars().enumerate() {
            if i > 0 && (s.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        out
    }

    /// The first letter of every word in upper case: `ada lovelace` -> `Ada Lovelace`.
    pub fn capitalize(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut start = true;
        for c in s.chars() {
            match std::mem::replace(&mut start, c.is_whitespace()) {
                true => out.extend(c.to_uppercase()),
                false => out.push(c),
            }
        }
        out
    }

    /// The first letter of the first two words, upper case: `Ada Lovelace` -> `AL`.
    pub fn initials(name: &str) -> String {
        name.split_whitespace()
            .filter_map(|w| w.chars().next())
            .take(2)
            .flat_map(char::to_uppercase)
            .collect()
    }

    /// A rough duration: `42s`, `5m`, `3h 2m`, `2d 1h`.
    pub fn duration(secs: f64) -> String {
        let s = secs.max(0.0) as u64;
        let (d, h, m) = (s / 86_400, s / 3600 % 24, s / 60 % 60);
        match (d, h, m) {
            (0, 0, 0) => format!("{s}s"),
            (0, 0, _) => format!("{m}m"),
            (0, _, _) => format!("{h}h {m}m"),
            _ => format!("{d}d {h}h"),
        }
    }

    /// A time of day with AM or PM, as the kit's words have them: `2:30 PM`
    /// for `14:30`. What is no time stays as it is.
    pub fn clock12(time: &str) -> String {
        let (hour, rest) = time.split_once(':').unwrap_or((time, ""));
        let minutes = rest
            .split(':')
            .all(|p| p.parse::<u32>().is_ok_and(|n| n < 60));
        match hour.trim().parse::<u32>() {
            Ok(h) if h < 24 && minutes => {
                let half = crate::words::word(if h < 12 { "am" } else { "pm" });
                format!("{}:{rest} {half}", (h + 11) % 12 + 1)
            }
            _ => time.to_string(),
        }
    }

    /// `part` as a percentage of `whole`; 0 when `whole` is 0.
    pub fn percent(part: u64, whole: u64) -> f32 {
        if whole == 0 {
            0.0
        } else {
            (100.0 * part as f64 / whole as f64) as f32
        }
    }

    /// The nearest of `from`, `from + step`, `from + 2 * step`, ... to `x`,
    /// as written in decimals: steps of 0.1 give 0.7, not 0.70000005.
    pub fn snap(x: f32, step: f32, from: f32) -> f32 {
        if step <= 0.0 || !(x - from).is_finite() {
            return x;
        }
        // An f32 prints as the shortest decimal that means it.
        let exact = |v: f32| v.to_string().parse().unwrap_or(v as f64);
        let steps = ((x - from) / step).round() as f64;
        (exact(from) + steps * exact(step)) as f32
    }
}

// ------------------------------------------------------------------ colors

/// Colors as the `[r, g, b, a]` sRGB arrays that color state holds.
///
/// A color token, like `ui::colors::ACCENT`, is what it is in the theme now:
/// see [`crate::theme`].
pub mod color {
    use crate::theme::now;

    pub type Color = [f32; 4];

    pub const TRANSPARENT: Color = [0.0; 4];
    pub const WHITE: Color = [1.0; 4];
    pub const BLACK: Color = [0.0, 0.0, 0.0, 1.0];

    /// `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`, at compile time:
    /// `const RED: Color = hex("#ef4444");` An invalid color fails the build.
    pub const fn hex(s: &str) -> Color {
        let b = s.as_bytes();
        assert!(!b.is_empty() && b[0] == b'#', "color must start with #");
        let n = b.len() - 1;
        let mut v = [0u8; 4];
        v[3] = 255;
        match n {
            3 | 4 => {
                let mut i = 0;
                while i < n {
                    v[i] = nibble(b[1 + i]) * 17;
                    i += 1;
                }
            }
            6 | 8 => {
                let mut i = 0;
                while i < n / 2 {
                    v[i] = nibble(b[1 + 2 * i]) * 16 + nibble(b[2 + 2 * i]);
                    i += 1;
                }
            }
            _ => panic!("color must be #rgb, #rgba, #rrggbb or #rrggbbaa"),
        }
        [
            v[0] as f32 / 255.0,
            v[1] as f32 / 255.0,
            v[2] as f32 / 255.0,
            v[3] as f32 / 255.0,
        ]
    }

    const fn nibble(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => panic!("invalid hex digit in color"),
        }
    }

    /// `#rrggbb`, or `#rrggbbaa` if it isn't solid.
    pub fn to_hex(c: Color) -> String {
        let [r, g, b, a] = now(c).map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
        match a {
            255 => format!("#{r:02x}{g:02x}{b:02x}"),
            _ => format!("#{r:02x}{g:02x}{b:02x}{a:02x}"),
        }
    }

    /// Reads `#rrggbb` and the other forms [`hex`] takes, at run time, with or
    /// without the `#`. `None` if it isn't a color.
    pub fn parse(s: &str) -> Option<Color> {
        let s = s.trim();
        let s = s.strip_prefix('#').unwrap_or(s);
        let ok = matches!(s.len(), 3 | 4 | 6 | 8) && s.bytes().all(|b| b.is_ascii_hexdigit());
        ok.then(|| hex(&format!("#{s}")))
    }

    /// A color from its hue (0 to 360), saturation and brightness (0 to 1).
    pub fn from_hsv(hue: f32, saturation: f32, value: f32) -> Color {
        let (s, v) = (saturation.clamp(0.0, 1.0), value.clamp(0.0, 1.0));
        let channel = |n: f32| {
            let k = (n + hue.rem_euclid(360.0) / 60.0) % 6.0;
            v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
        };
        [channel(5.0), channel(3.0), channel(1.0), 1.0]
    }

    /// The hue (0 to 360), saturation and brightness (0 to 1) of a color.
    pub fn to_hsv(color: Color) -> [f32; 3] {
        let [r, g, b, _] = now(color);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let d = max - min;
        let hue = if d <= 0.0 {
            0.0
        } else if max == r {
            60.0 * ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        [hue, if max > 0.0 { d / max } else { 0.0 }, max]
    }

    /// The same color with alpha `a`.
    pub const fn alpha(c: Color, a: f32) -> Color {
        [c[0], c[1], c[2], a]
    }

    /// Linear blend from `a` (t = 0) to `b` (t = 1).
    pub fn mix(a: Color, b: Color, t: f32) -> Color {
        let (a, b) = match crate::theme::changed() {
            true => (now(a), now(b)),
            false => (a, b),
        };
        between(a, b, t.clamp(0.0, 1.0))
    }

    pub(crate) fn between(a: Color, b: Color, t: f32) -> Color {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ]
    }

    /// How well one color can be read on the other: 1 to 21. Text needs 4.5,
    /// and what one has to see otherwise, like an icon, 3 (WCAG).
    pub fn contrast(a: Color, b: Color) -> f32 {
        apart(now(a), now(b))
    }

    /// [`contrast`] of colors that are no tokens.
    pub(crate) fn apart(a: Color, b: Color) -> f32 {
        let light = |c: Color| {
            let [r, g, b, _] = c.map(|v| match v <= 0.04045 {
                true => v / 12.92,
                false => ((v + 0.055) / 1.055).powf(2.4),
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Picks a color by thresholds: `steps(v, LOW, &[(50.0, MID), (80.0, HIGH)])`
    /// is LOW below 50, MID from 50, HIGH from 80.
    pub fn steps(value: f32, base: Color, steps: &[(f32, Color)]) -> Color {
        steps
            .iter()
            .rev()
            .find(|(at, _)| value >= *at)
            .map_or(base, |(_, c)| *c)
    }
}

/// What a `:key` can be: hashed, so rows are compared by one number.
pub trait RowKey {
    fn hash_to(&self, to: &mut DefaultHasher);
}

macro_rules! row_key {
    ($($t:ty)*) => { $(impl RowKey for $t {
        fn hash_to(&self, to: &mut DefaultHasher) {
            self.hash(to);
        }
    })* };
}
row_key!((u64, u64) u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize bool char String str std::borrow::Cow<'_, str>);

impl RowKey for f32 {
    fn hash_to(&self, to: &mut DefaultHasher) {
        self.to_bits().hash(to);
    }
}

impl RowKey for f64 {
    fn hash_to(&self, to: &mut DefaultHasher) {
        self.to_bits().hash(to);
    }
}

impl<T: RowKey + ?Sized> RowKey for &T {
    fn hash_to(&self, to: &mut DefaultHasher) {
        (**self).hash_to(to);
    }
}

pub fn key<T: RowKey + ?Sized>(of: &T) -> u64 {
    let mut hash = DefaultHasher::new();
    of.hash_to(&mut hash);
    hash.finish()
}

/// Puts each of `rows`, a component's state, where the item with its key is
/// `now`. An item that wasn't there gets a `new` one, and the state of one
/// that is gone goes too.
pub fn rekey<S>(
    keys: &mut Vec<Option<u64>>,
    now: impl Iterator<Item = Option<u64>> + Clone,
    rows: &mut Vec<S>,
    mut new: impl FnMut() -> S,
) {
    if keys.iter().copied().eq(now.clone()) {
        return;
    }
    let before = std::mem::replace(keys, now.collect());
    if before.is_empty() {
        return; // the first time
    }
    let mut old: Vec<Option<S>> = rows.drain(..).map(Some).collect();
    // Where each key was, and which rows no item has had yet (key `None`).
    let mut places: HashMap<Option<u64>, VecDeque<usize>> = HashMap::new();
    for (i, k) in before.iter().enumerate() {
        places.entry(*k).or_default().push_back(i);
    }
    let mut kept: Vec<Option<S>> = Vec::with_capacity(keys.len());
    for k in keys.iter() {
        let place = k.and_then(|_| places.get_mut(k)?.pop_front());
        kept.push(place.and_then(|i| old.get_mut(i)?.take()));
    }
    let mut unused = places.remove(&None).unwrap_or_default();
    rows.extend(kept.into_iter().map(|row| {
        row.or_else(|| old.get_mut(unused.pop_front()?)?.take())
            .unwrap_or_else(&mut new)
    }));
}

/// How many rows of a virtual list are kept in the layout.
const WINDOW: usize = 64;

/// Whether a virtual list shows something else than when `seen` (its first
/// row and length) and `rows` were kept by [`see_rows`].
pub fn rows_changed<T: PartialEq>(
    all: &[T],
    first: usize,
    rows: &[T],
    seen: (usize, usize),
) -> bool {
    seen != (first, all.len()) || window(all, first) != rows
}

/// Keeps the rows a virtual list shows in `rows`.
pub fn see_rows<T: Clone>(all: &[T], first: usize, rows: &mut Vec<T>) -> (usize, usize) {
    window(all, first).clone_into(rows);
    (first, all.len())
}

fn window<T>(all: &[T], first: usize) -> &[T] {
    let first = first.min(all.len());
    &all[first..all.len().min(first + WINDOW)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_goes_with_its_key() {
        let mut made = 0;
        let mut keys = Vec::new();
        let mut rows = vec![10, 11, 12, 13];
        let mut set = |now: &[u32], rows: &mut Vec<i32>| {
            let now = (0..4).map(|i| now.get(i).map(key));
            rekey(&mut keys, now, rows, || {
                made += 1;
                -made
            });
        };
        set(&[1, 2, 3], &mut rows);
        assert_eq!(rows, [10, 11, 12, 13], "as they were at first");
        set(&[3, 1, 2], &mut rows);
        assert_eq!(rows, [12, 10, 11, 13]);
        set(&[3, 2], &mut rows);
        assert_eq!(rows, [12, 11, 13, -1], "the state of 1 is gone");
        set(&[2, 1, 3], &mut rows);
        assert_eq!(rows, [11, 13, 12, -1], "1 starts anew");
        set(&[2, 2, 1, 1], &mut rows);
        assert_eq!(rows, [11, -1, 13, -2], "the first one keeps it");
    }

    #[test]
    fn snap_counts_in_decimals() {
        for n in 0..=100 {
            let want: f32 = format!("{}.{}", n / 10, n % 10).parse().expect("a number");
            assert_eq!(fmt::snap(n as f32 * 0.1, 0.1, 0.0), want);
        }
        assert_eq!(fmt::snap(7.0, 5.0, 1.0), 6.0, "counted from 1");
        assert_eq!(fmt::snap(0.8, 0.1, 0.7), 0.8);
        assert_eq!(fmt::snap(3.3, 0.0, 0.0), 3.3, "no steps");
    }

    fn press<'a>(key: &'a Key, text: Option<&'a str>, ctrl: bool) -> KeyPress<'a> {
        KeyPress {
            key,
            text,
            modifiers: if ctrl {
                ModifiersState::CONTROL
            } else {
                ModifiersState::empty()
            },
        }
    }

    #[test]
    fn text_input_edits() {
        let mut t = TextInput::new(5);
        let a = Key::Character("a".into());
        assert!(t.handle(&press(&a, Some("a"), false)));
        assert!(
            !t.handle(&press(&a, Some("a"), true)),
            "ctrl+a types nothing"
        );
        let space = Key::Named(NamedKey::Space);
        t.handle(&press(&space, Some(" "), false));
        let bc = Key::Character("bc".into());
        t.handle(&press(&bc, Some("bcdef"), false));
        assert_eq!(t.as_str(), "a bcd", "capped at 5 characters");
        let bs = Key::Named(NamedKey::Backspace);
        assert!(t.handle(&press(&bs, None, true)));
        assert_eq!(t.as_str(), "a ");
        t.handle(&press(&bs, None, false));
        assert_eq!(t.as_str(), "a");
        let u = Key::Character("u".into());
        assert!(t.handle(&press(&u, Some("u"), true)));
        assert!(t.is_empty());
        let tab = Key::Named(NamedKey::Tab);
        assert!(
            !t.handle(&press(&tab, Some("\t"), false)),
            "no control characters"
        );
    }

    #[test]
    fn selection_steps_and_survives_reorder() {
        let mut s = Selection::default();
        assert!(s.step(&[3, 1, 2], true));
        assert_eq!(s.get(), Some(&3));
        assert!(s.step(&[3, 1, 2], true));
        assert!(!s.step(&[3, 1, 2], false) || s.is(&3));
        s.set(Some(2));
        assert!(!s.step(&[3, 1, 2], true), "already last");
        s.retain(|k| *k != 2);
        assert_eq!(s.get(), None);
        s.toggle(7);
        s.toggle(7);
        assert!(!s.clear());
    }

    #[test]
    fn sort_clicks() {
        let mut s = Sort::new("cpu", true);
        s.click("cpu", true);
        assert!(!s.descending, "same column flips");
        s.click("name", false);
        assert_eq!((s.column, s.descending), ("name", false));
        assert_eq!(s.header("name", "Name"), "Name ↑");
        assert_eq!(s.header("cpu", "CPU"), "CPU");
        assert_eq!(s.order(Ordering::Less), Ordering::Less);
    }

    #[test]
    fn colors_go_to_hsv_and_hex_and_back() {
        for hex in [
            "#ff0000", "#00ff00", "#1e90ff", "#8b5cf6", "#000000", "#ffffff",
        ] {
            let c = color::parse(hex).expect("a color");
            let [h, s, v] = color::to_hsv(c);
            assert_eq!(color::to_hex(color::from_hsv(h, s, v)), hex);
        }
        assert_eq!(color::to_hsv(color::hex("#0000ff")), [240.0, 1.0, 1.0]);
        assert_eq!(color::parse(" f00 "), Some(color::hex("#f00")));
        assert_eq!(color::to_hex(color::hex("#ff000080")), "#ff000080");
        for bad in ["", "#12", "red", "#ggg", "ééé"] {
            assert_eq!(color::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn formats_and_colors() {
        assert_eq!(fmt::bytes(512), "512 B");
        assert_eq!(fmt::bytes(1536), "1.5 KB");
        assert_eq!(fmt::bytes(300 * 1024 * 1024), "300 MB");
        assert_eq!(fmt::thousands(1_234_567), "1,234,567");
        for (time, want) in [
            ("00:05", "12:05 AM"),
            ("11:59:09", "11:59:09 AM"),
            ("12:00", "12:00 PM"),
            ("23:30", "11:30 PM"),
            ("24:00", "24:00"),
            ("9:5 pm", "9:5 pm"),
            ("", ""),
        ] {
            assert_eq!(fmt::clock12(time), want);
        }
        assert_eq!(fmt::duration(42.0), "42s");
        assert_eq!(fmt::duration(3.0 * 3600.0 + 120.0), "3h 2m");
        assert_eq!(fmt::duration(2.0 * 86_400.0 + 3600.0), "2d 1h");
        assert_eq!(fmt::percent(1, 4), 25.0);
        assert_eq!(fmt::percent(1, 0), 0.0);

        const RED: color::Color = color::hex("#ff0000");
        assert_eq!(RED, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(color::hex("#fff8"), [1.0, 1.0, 1.0, 136.0 / 255.0]);
        assert_eq!(color::alpha(RED, 0.5)[3], 0.5);
        assert_eq!(color::mix(color::BLACK, color::WHITE, 0.5)[0], 0.5);
        let c = |v| color::steps(v, color::BLACK, &[(50.0, RED), (80.0, color::WHITE)]);
        assert_eq!(
            (c(10.0), c(60.0), c(90.0)),
            (color::BLACK, RED, color::WHITE)
        );
    }
}
