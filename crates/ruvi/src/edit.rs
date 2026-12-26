//! Text editing for `v-model` boxes: the caret and selection, the keys that
//! move and edit, and where the caret is on screen.
//!
//! Positions are character indices (not bytes), so a masked password shows
//! the caret in the same place as the text it hides.

use crate::{cluster, KeyPress, NamedKey};

/// The caret and the other end of the selection, as character indices.
/// Nothing is selected when they are equal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sel {
    pub caret: usize,
    pub anchor: usize,
}

impl Sel {
    /// A caret at `i` with nothing selected.
    pub fn at(i: usize) -> Self {
        Self {
            caret: i,
            anchor: i,
        }
    }

    /// Start and end of the selection, in order.
    pub fn range(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    pub fn is_empty(&self) -> bool {
        self.caret == self.anchor
    }

    /// Keeps both ends inside a text of `len` characters.
    pub fn clamp(&mut self, len: usize) {
        self.caret = self.caret.min(len);
        self.anchor = self.anchor.min(len);
    }
}

/// The focused text box, as the generated code hands it to the runtime.
pub struct Editing<'a> {
    pub text: &'a mut String,
    pub sel: &'a mut Sel,
    /// Most characters it takes; 0 for no limit.
    pub max: usize,
    /// A `textarea`: Enter adds a line.
    pub multiline: bool,
    /// The label that shows the text, to place the caret on.
    pub label: Option<usize>,
    /// The box's id, as its clicks report it.
    pub id: &'static str,
    /// In a list, the row it is in: every row's box has the same id.
    pub item: Option<usize>,
    /// `readonly`: it can be selected and copied, not changed.
    pub readonly: bool,
    /// `accept="number"`: takes only what a number is written with.
    pub digits: bool,
    /// Its `mask`. Its text is then shown in another form than it has in the
    /// store, and `sel` counts in what is shown.
    pub mask: Option<Box<dyn Shape>>,
}

/// How a box with a `mask` shows and edits its text. Behind a trait, so that
/// an app without masks has none of it.
pub trait Shape {
    fn shown(&self, text: &str) -> String;
    /// Keeps the caret where something can be typed.
    fn clamp(&self, text: &str, sel: &mut Sel);
    /// As [`insert`].
    fn insert(&self, text: &mut String, sel: &mut Sel, s: &str, max: usize) -> bool;
    /// As [`key`].
    fn key(&self, text: &mut String, sel: &mut Sel, press: &KeyPress, max: usize) -> Outcome;
}

impl Editing<'_> {
    /// The text as the box shows it, which `sel` is about.
    pub fn shown(&self) -> std::borrow::Cow<'_, str> {
        match &self.mask {
            Some(m) => m.shown(self.text).into(),
            None => self.text.as_str().into(),
        }
    }

    /// Keeps the caret and the selection in it. `new`: it just got the
    /// keyboard, and the caret goes to the end.
    #[doc(hidden)]
    pub fn __clamp(&mut self, new: bool) {
        if new {
            *self.sel = Sel::at(usize::MAX);
        }
        match &self.mask {
            Some(m) => m.clamp(self.text, self.sel),
            None => self.sel.clamp(self.text.chars().count()),
        }
    }

    /// [`insert`], if the box takes it. Returns true if that changed the text.
    pub fn insert(&mut self, s: &str) -> bool {
        if self.readonly {
            return false;
        }
        if let Some(m) = &self.mask {
            return m.insert(self.text, self.sel, s, self.max);
        }
        if !self.digits {
            return insert(self.text, self.sel, s, self.max, self.multiline);
        }
        let taken: String = s.chars().filter(|c| in_number(*c)).collect();
        // Nothing of it is taken: what is selected stays.
        (s.is_empty() || !taken.is_empty())
            && insert(self.text, self.sel, &taken, self.max, self.multiline)
    }

    /// [`key`], if the box takes it.
    pub fn key(&mut self, press: &KeyPress) -> Outcome {
        let typed = press.typed().unwrap_or_default();
        if self.digits && !typed.chars().all(in_number) {
            return Outcome::Moved;
        }
        let on = |text: &mut String, sel: &mut Sel| match &self.mask {
            Some(m) => m.key(text, sel, press, self.max),
            None => key(text, sel, press, self.max, self.multiline),
        };
        if !self.readonly {
            return on(self.text, self.sel);
        }
        // Tried on a copy: only the caret may move.
        let (mut text, mut sel) = (self.text.clone(), *self.sel);
        let done = on(&mut text, &mut sel);
        if done == Outcome::Changed {
            return Outcome::Moved;
        }
        *self.sel = sel;
        done
    }
}

/// Digits, a sign and either decimal mark.
fn in_number(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '-' | '.' | ',')
}

/// `todos.items[2].text` as `focus` takes it: `todos.items[].text` and the
/// rows, `[2]`.
#[doc(hidden)]
pub fn __rows_in(path: &str) -> (String, Vec<usize>) {
    let (mut out, mut rows) = (String::with_capacity(path.len()), Vec::new());
    let mut rest = path;
    while let Some((before, (row, after))) = rest
        .split_once('[')
        .and_then(|(b, r)| Some((b, r.split_once(']')?)))
    {
        out.push_str(before);
        out.push_str("[]");
        rows.extend(row.trim().parse::<usize>());
        rest = after;
    }
    out.push_str(rest);
    (out, rows)
}

/// What a key did to the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Not an editing key.
    Ignored,
    /// It moved the caret or the selection.
    Moved,
    /// It changed the text.
    Changed,
}

fn byte(text: &str, c: usize) -> usize {
    text.char_indices().nth(c).map_or(text.len(), |(b, _)| b)
}

/// The selected text.
pub fn selected<'t>(text: &'t str, sel: &Sel) -> &'t str {
    let (a, b) = sel.range();
    &text[byte(text, a)..byte(text, b)]
}

/// Replaces the selection with `s` (typing, pasting). Newlines become spaces
/// unless `multiline`; past `max` characters the rest is dropped.
pub fn insert(text: &mut String, sel: &mut Sel, s: &str, max: usize, multiline: bool) -> bool {
    let len = text.chars().count();
    sel.clamp(len);
    let s: String = s
        .replace("\r\n", "\n")
        .chars()
        .map(|c| match c {
            '\r' | '\n' | '\u{2028}' | '\u{2029}' if !multiline => ' ',
            '\r' | '\u{2028}' | '\u{2029}' => '\n',
            c => c,
        })
        .filter(|&c| c == '\n' || c == '\t' || !c.is_control())
        .collect();
    let (a, b) = sel.range();
    let room = if max == 0 {
        usize::MAX
    } else {
        max.saturating_sub(len - (b - a))
    };
    let s: String = s.chars().take(room).collect();
    if s.is_empty() && a == b {
        return false;
    }
    let (ba, bb) = (byte(text, a), byte(text, b));
    text.replace_range(ba..bb, &s);
    *sel = Sel::at(a + s.chars().count());
    true
}

/// Deletes characters `a..b`.
fn remove(text: &mut String, sel: &mut Sel, a: usize, b: usize) -> Outcome {
    if a >= b {
        return Outcome::Moved;
    }
    let (ba, bb) = (byte(text, a), byte(text, b));
    text.replace_range(ba..bb, "");
    *sel = Sel::at(a);
    Outcome::Changed
}

/// Start of the word before `i` (skipping spaces first), as Ctrl+Left goes.
pub fn word_left(chars: &[char], mut i: usize) -> usize {
    while i > 0 && chars[i - 1].is_whitespace() {
        i -= 1;
    }
    while i > 0 && !chars[i - 1].is_whitespace() {
        i -= 1;
    }
    i
}

/// End of the word after `i`, as Ctrl+Right goes.
pub fn word_right(chars: &[char], mut i: usize) -> usize {
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    while i < chars.len() && !chars[i].is_whitespace() {
        i += 1;
    }
    i
}

/// The word around `i`, for a double-click.
pub fn word_at(text: &str, i: usize) -> Sel {
    let chars: Vec<char> = text.chars().collect();
    let i = i.min(chars.len());
    let solid = |c: char| c.is_alphanumeric() || c == '_';
    let (mut a, mut b) = (i, i);
    while a > 0 && solid(chars[a - 1]) {
        a -= 1;
    }
    while b < chars.len() && solid(chars[b]) {
        b += 1;
    }
    Sel {
        caret: b,
        anchor: a,
    }
}

fn line_start(chars: &[char], i: usize) -> usize {
    chars[..i]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |p| p + 1)
}

fn line_end(chars: &[char], i: usize) -> usize {
    chars[i..]
        .iter()
        .position(|&c| c == '\n')
        .map_or(chars.len(), |p| i + p)
}

/// Applies a key to the text and selection:
///
/// - typing replaces the selection; Backspace and Delete (with Ctrl, a word);
/// - Left and Right (with Ctrl, by word), Home and End (with Ctrl, the whole
///   text), Up and Down by line; Shift with any of them selects;
/// - Ctrl+A selects all, Ctrl+U clears;
/// - Enter adds a line when `multiline`; otherwise it is left to `@submit`.
///
/// Up and Down here move by lines of the text; the runtime moves by the
/// lines on screen when text wraps.
pub fn key(
    text: &mut String,
    sel: &mut Sel,
    key: &KeyPress,
    max: usize,
    multiline: bool,
) -> Outcome {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    sel.clamp(len);
    let (shift, ctrl) = (key.shift(), key.ctrl());
    let (a, b) = sel.range();
    let c = sel.caret;
    fn move_to(sel: &mut Sel, to: usize, shift: bool) -> Outcome {
        sel.caret = to;
        if !shift {
            sel.anchor = to;
        }
        Outcome::Moved
    }
    if let crate::Key::Named(named) = key.key {
        return match named {
            NamedKey::Backspace if a != b => remove(text, sel, a, b),
            NamedKey::Backspace if ctrl => remove(text, sel, word_left(&chars, c), c),
            NamedKey::Backspace => {
                let from = cluster::before(text, c);
                remove(text, sel, from, c)
            }
            NamedKey::Delete if a != b => remove(text, sel, a, b),
            NamedKey::Delete if ctrl => remove(text, sel, c, word_right(&chars, c)),
            NamedKey::Delete => {
                let to = cluster::after(text, c);
                remove(text, sel, c, to)
            }
            NamedKey::ArrowLeft if a != b && !shift => move_to(sel, a, shift),
            NamedKey::ArrowRight if a != b && !shift => move_to(sel, b, shift),
            NamedKey::ArrowLeft if ctrl => move_to(sel, word_left(&chars, c), shift),
            NamedKey::ArrowRight if ctrl => move_to(sel, word_right(&chars, c), shift),
            NamedKey::ArrowLeft => move_to(sel, cluster::before(text, c), shift),
            NamedKey::ArrowRight => move_to(sel, cluster::after(text, c), shift),
            NamedKey::Home if ctrl || !multiline => move_to(sel, 0, shift),
            NamedKey::End if ctrl || !multiline => move_to(sel, len, shift),
            NamedKey::Home => move_to(sel, line_start(&chars, c), shift),
            NamedKey::End => move_to(sel, line_end(&chars, c), shift),
            NamedKey::ArrowUp | NamedKey::ArrowDown if !multiline => Outcome::Ignored,
            NamedKey::ArrowUp => {
                let start = line_start(&chars, c);
                if start == 0 {
                    return move_to(sel, 0, shift);
                }
                let col = c - start;
                let prev = line_start(&chars, start - 1);
                move_to(sel, (prev + col).min(start - 1), shift)
            }
            NamedKey::ArrowDown => {
                let end = line_end(&chars, c);
                if end == len {
                    return move_to(sel, len, shift);
                }
                let col = c - line_start(&chars, c);
                move_to(sel, (end + 1 + col).min(line_end(&chars, end + 1)), shift)
            }
            NamedKey::Enter if multiline && !ctrl => {
                insert(text, sel, "\n", max, true);
                Outcome::Changed
            }
            NamedKey::Space if !ctrl => {
                if insert(text, sel, " ", max, multiline) {
                    Outcome::Changed
                } else {
                    Outcome::Moved
                }
            }
            _ => Outcome::Ignored,
        };
    }
    if key.ctrl_char('a') {
        *sel = Sel {
            caret: len,
            anchor: 0,
        };
        return Outcome::Moved;
    }
    if key.ctrl_char('u') {
        return remove(text, sel, 0, len);
    }
    match key.typed() {
        Some(t) => {
            if insert(text, sel, t, max, multiline) {
                Outcome::Changed
            } else {
                Outcome::Moved
            }
        }
        None => Outcome::Ignored,
    }
}

// ------------------------------------------------------------------ geometry

/// Where the lines of `text` start that cosmic-text makes of it, in bytes and
/// in characters.
pub(crate) fn line_starts(text: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut chars = text.char_indices().enumerate().peekable();
    let rest = std::iter::from_fn(move || {
        let (_, (_, end)) = chars.find(|(_, (_, c))| matches!(c, '\r' | '\n'))?;
        // "\r\n" is one end, "\n\n" are two.
        let pair = |&(_, (_, c)): &(usize, (usize, char))| matches!(c, '\r' | '\n') && c != end;
        let _ = chars.next_if(pair);
        Some(
            chars
                .peek()
                .map_or_else(|| (text.len(), text.chars().count()), |&(n, (b, _))| (b, n)),
        )
    });
    std::iter::once((0, 0)).chain(rest)
}

/// One line of shaped text, as laid out on screen.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub top: f32,
    pub height: f32,
    /// First and one-past-last character on it.
    pub start: usize,
    pub end: usize,
    /// `xs[i]`: x of the gap before character `start + i`, up to `end`.
    pub xs: Vec<f32>,
}

/// Where each character of a label is, relative to the label's corner.
#[derive(Clone, Debug, Default)]
pub struct Geometry {
    pub lines: Vec<Line>,
}

impl Geometry {
    /// From cosmic-text's layout of `text`.
    pub(crate) fn of(buffer: &glyphon::Buffer, text: &str, size: f32) -> Self {
        // Character index where each text line starts.
        let starts: Vec<usize> = line_starts(text).map(|(_, c)| c).collect();
        let mut lines = Vec::new();
        // Characters before each byte of the text line: a long one that wraps
        // comes in many runs.
        let mut chars: (Option<usize>, Vec<usize>) = (None, Vec::new());
        for run in buffer.layout_runs() {
            let base = starts.get(run.line_i).copied().unwrap_or(0);
            if chars.0 != Some(run.line_i) {
                chars.0 = Some(run.line_i);
                chars.1.clear();
                for (n, c) in run.text.chars().enumerate() {
                    chars.1.extend(std::iter::repeat_n(n, c.len_utf8()));
                }
                chars.1.push(chars.1.last().map_or(0, |n| n + 1));
            }
            // Byte offset in this text line -> character index in the label.
            let to_char = |b: usize| base + chars.1[b.min(run.text.len())];
            let (mut start, mut end) = (usize::MAX, 0);
            for g in run.glyphs {
                start = start.min(to_char(g.start));
                end = end.max(to_char(g.end));
            }
            if start == usize::MAX {
                // An empty line.
                start = base;
                end = base;
            }
            let mut xs = vec![f32::NAN; end - start + 1];
            for g in run.glyphs {
                let (a, b) = (to_char(g.start), to_char(g.end));
                // A glyph covering several characters (a ligature) shares
                // its width between them.
                let n = (b - a).max(1) as f32;
                for k in a..=b {
                    let part = (k - a) as f32 / n;
                    // From right to left, the first is on the right.
                    let part = if g.level.is_rtl() { 1.0 - part } else { part };
                    let x = g.x + g.w * part;
                    let slot = &mut xs[k - start];
                    if slot.is_nan() || k == a {
                        *slot = x;
                    }
                }
            }
            if xs[0].is_nan() {
                xs[0] = 0.0;
            }
            for k in 1..xs.len() {
                if xs[k].is_nan() {
                    xs[k] = xs[k - 1];
                }
            }
            lines.push(Line {
                top: run.line_top,
                height: run.line_height,
                start,
                end,
                xs,
            });
        }
        if lines.is_empty() {
            lines.push(Line {
                top: 0.0,
                height: size * 1.3,
                start: 0,
                end: 0,
                xs: vec![0.0],
            });
        }
        Self { lines }
    }

    /// The line the caret at `c` is on: at a wrap, the start of the next.
    fn line_of(&self, c: usize) -> usize {
        let mut best = 0;
        for (i, l) in self.lines.iter().enumerate() {
            if l.start <= c {
                best = i;
            }
        }
        best
    }

    /// The caret at character `c`: x, top and height of its line.
    pub fn caret(&self, c: usize) -> (f32, f32, f32) {
        let l = &self.lines[self.line_of(c)];
        let k = c.clamp(l.start, l.end) - l.start;
        (l.xs[k], l.top, l.height)
    }

    /// The character gap nearest to (x, y).
    pub fn hit(&self, x: f32, y: f32) -> usize {
        let l = self
            .lines
            .iter()
            .find(|l| y < l.top + l.height)
            .unwrap_or_else(|| self.lines.last().expect("at least one line"));
        if y < 0.0 {
            return self.lines[0].start;
        }
        let mut best = (f32::MAX, l.start);
        for (k, &gx) in l.xs.iter().enumerate() {
            let d = (gx - x).abs();
            if d < best.0 {
                best = (d, l.start + k);
            }
        }
        // A wrapped line's last gap is the next line's first: stay on this one.
        best.1
    }

    /// The caret one line up (`dir` -1) or down (+1) at the same x, or None
    /// past the first or last line.
    pub fn vertical(&self, c: usize, dir: i32) -> Option<usize> {
        let i = self.line_of(c) as i32 + dir;
        let l = self.lines.get(usize::try_from(i).ok()?)?;
        let (x, _, _) = self.caret(c);
        Some(self.hit(x, l.top + l.height / 2.0))
    }

    /// Start or end of the line the caret is on, as shown.
    pub fn line_edge(&self, c: usize, end: bool) -> usize {
        let l = &self.lines[self.line_of(c)];
        if end {
            l.end
        } else {
            l.start
        }
    }

    /// Rectangles (x, y, w, h) covering characters `a..b`.
    pub fn rects(&self, a: usize, b: usize) -> Vec<[f32; 4]> {
        let mut out = Vec::new();
        for l in &self.lines {
            if b < l.start || a > l.end || (a == b) {
                continue;
            }
            let (s, e) = (a.max(l.start), b.min(l.end));
            if s > e || (s == e && b <= l.end) {
                continue;
            }
            // From right to left, the start is on the right.
            let ends = (l.xs[s - l.start], l.xs[e - l.start]);
            let (x0, mut x1) = (ends.0.min(ends.1), ends.0.max(ends.1));
            if b > l.end {
                // The selection goes on past this line: show its newline.
                x1 += 4.0;
            }
            out.push([x0, l.top, (x1 - x0).max(1.0), l.height]);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Key, ModifiersState};

    fn press(
        text: &mut String,
        sel: &mut Sel,
        k: Key,
        typed: Option<&str>,
        m: ModifiersState,
    ) -> Outcome {
        let p = KeyPress {
            key: &k,
            text: typed,
            modifiers: m,
        };
        key(text, sel, &p, 0, true)
    }

    #[test]
    fn edits_at_the_caret() {
        let mut t = String::from("hello world");
        let mut s = Sel::at(5);
        let none = ModifiersState::empty();
        press(&mut t, &mut s, Key::Character(",".into()), Some(","), none);
        assert_eq!((t.as_str(), s), ("hello, world", Sel::at(6)));
        press(
            &mut t,
            &mut s,
            Key::Named(NamedKey::ArrowLeft),
            None,
            ModifiersState::SHIFT,
        );
        press(
            &mut t,
            &mut s,
            Key::Named(NamedKey::ArrowLeft),
            None,
            ModifiersState::SHIFT,
        );
        assert_eq!(selected(&t, &s), "o,");
        press(&mut t, &mut s, Key::Character("!".into()), Some("!"), none);
        assert_eq!(t, "hell! world");
        press(
            &mut t,
            &mut s,
            Key::Named(NamedKey::Backspace),
            None,
            ModifiersState::CONTROL,
        );
        assert_eq!(t, " world");
        press(&mut t, &mut s, Key::Named(NamedKey::End), None, none);
        press(&mut t, &mut s, Key::Named(NamedKey::Enter), None, none);
        press(&mut t, &mut s, Key::Character("é".into()), Some("é"), none);
        assert_eq!(t, " world\né");
        press(&mut t, &mut s, Key::Named(NamedKey::ArrowUp), None, none);
        assert_eq!(s, Sel::at(1));
        press(
            &mut t,
            &mut s,
            Key::Named(NamedKey::Delete),
            None,
            ModifiersState::CONTROL,
        );
        assert_eq!(t, " \né", "Ctrl+Delete takes the word");
    }

    #[test]
    fn insert_respects_max_and_lines() {
        let mut t = String::from("ab");
        let mut s = Sel::at(1);
        insert(&mut t, &mut s, "x\ny\nz", 4, false);
        assert_eq!((t.as_str(), s), ("ax b", Sel::at(3)));
        assert_eq!(
            word_at("foo bar_baz qux", 6),
            Sel {
                caret: 11,
                anchor: 4
            }
        );
    }

    #[test]
    fn geometry_finds_carets() {
        let g = Geometry {
            lines: vec![
                Line {
                    top: 0.0,
                    height: 10.0,
                    start: 0,
                    end: 3,
                    xs: vec![0.0, 5.0, 10.0, 15.0],
                },
                Line {
                    top: 10.0,
                    height: 10.0,
                    start: 3,
                    end: 5,
                    xs: vec![0.0, 5.0, 10.0],
                },
            ],
        };
        assert_eq!(
            g.caret(3),
            (0.0, 10.0, 10.0),
            "a wrap puts the caret on the next line"
        );
        assert_eq!(g.hit(6.0, 15.0), 4);
        assert_eq!(g.vertical(4, -1), Some(1));
        assert_eq!(g.vertical(4, 1), None);
        assert_eq!(g.rects(1, 4).len(), 2);
    }

    fn at(text: &str, caret: usize, named: NamedKey) -> (String, usize) {
        let (mut t, mut s) = (text.to_string(), Sel::at(caret));
        let none = ModifiersState::empty();
        press(&mut t, &mut s, Key::Named(named), None, none);
        (t, s.caret)
    }

    #[test]
    fn what_reads_as_one_letter_is_one() {
        use NamedKey::*;
        // An accent of its own, a family, a flag and a skin tone.
        for one in ["e\u{301}", "👨\u{200d}👩\u{200d}👧", "🇳🇵", "👍🏽"] {
            let n = one.chars().count();
            let text = format!("a{one}b");
            assert_eq!(at(&text, 1, ArrowRight).1, 1 + n, "{one}");
            assert_eq!(at(&text, 1 + n, ArrowLeft).1, 1, "{one}");
            assert_eq!(at(&text, 1 + n, Backspace), ("ab".into(), 1), "{one}");
            assert_eq!(at(&text, 1, Delete), ("ab".into(), 1), "{one}");
        }
        assert_eq!(at("ab", 0, ArrowLeft).1, 0);
        assert_eq!(at("ab", 2, ArrowRight).1, 2);
    }

    #[test]
    fn a_pasted_line_separator_is_a_line_break() {
        let (mut t, mut s) = (String::new(), Sel::default());
        insert(&mut t, &mut s, "a\u{2029}b\u{2028}c", 0, true);
        assert_eq!(t, "a\nb\nc");
        let (mut t, mut s) = (String::new(), Sel::default());
        insert(&mut t, &mut s, "a\u{2029}b", 0, false);
        assert_eq!(t, "a b");
    }
}
