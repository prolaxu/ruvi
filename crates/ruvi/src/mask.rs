//! Input masks: what a `v-model` box with `mask="##/##"` shows of its text,
//! and what typing, deleting and pasting do to it.
//!
//! The *data* are the characters that were typed: `1231`. The box shows them
//! in the mask: `12/31`. Its field in the store holds one or the other.

use crate::edit::{self, Outcome, Sel, Shape};
use crate::KeyPress;

/// Masks that have a name.
const NAMED: &[(&str, &str)] = &[
    ("date", "####-##-##"),
    ("datetime", "####-##-## ##:##"),
    ("time", "##:##"),
    ("fulltime", "##:##:##"),
    ("phone", "(###) ### - ####"),
    ("card", "#### #### #### ####"),
];

#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// The mask's own, like the `/`.
    Fixed(char),
    /// For a character of this kind.
    Slot(char),
}

/// What a box shows for some data.
struct Laid {
    shown: Vec<char>,
    /// Where each character of the data is in it.
    at: Vec<usize>,
    /// The caret stays between these.
    from: usize,
    to: usize,
}

pub struct Mask {
    places: Vec<Place>,
    fill: Option<char>,
    /// Filled from the right, like an amount of money.
    reverse: bool,
    /// The store holds the data, without what the mask adds.
    unmasked: bool,
}

/// `c` as it goes in a slot of this kind, if it does.
fn fits(kind: char, c: char) -> Option<char> {
    let one = |mut all: Box<dyn Iterator<Item = char>>| match (all.next(), all.next()) {
        (Some(one), None) => one,
        _ => c, // `ß` has no single capital
    };
    let ok = match kind {
        '#' => c.is_ascii_digit(),
        'S' | 'A' | 'a' => c.is_alphabetic(),
        _ => c.is_alphanumeric(),
    };
    ok.then(|| match kind {
        'A' | 'X' => one(Box::new(c.to_uppercase())),
        'a' | 'x' => one(Box::new(c.to_lowercase())),
        _ => c,
    })
}

/// `text` as a box with this mask shows it: `show("1231", "##/##", "_", ..)`.
/// `fill` is what stands in the places that are still empty, if anything.
pub fn show(text: &str, mask: &str, fill: &str, reverse: bool, unmasked: bool) -> String {
    match Mask::new(mask, fill, reverse, unmasked) {
        Some(m) => m.shown(text),
        None => text.to_string(),
    }
}

/// For a box with this mask; none if it is empty.
#[doc(hidden)]
pub fn __shape(mask: &str, fill: &str, reverse: bool, unmasked: bool) -> Option<Box<dyn Shape>> {
    let mask = Mask::new(mask, fill, reverse, unmasked)?;
    Some(Box::new(mask))
}

impl Mask {
    fn new(mask: &str, fill: &str, reverse: bool, unmasked: bool) -> Option<Self> {
        let named = NAMED.iter().find(|n| n.0 == mask);
        let mut rest = named.map_or(mask, |n| n.1).chars();
        let mut places = Vec::new();
        while let Some(c) = rest.next() {
            places.push(match c {
                '\\' => Place::Fixed(rest.next().unwrap_or('\\')),
                '#' | 'S' | 'N' | 'A' | 'a' | 'X' | 'x' => Place::Slot(c),
                _ => Place::Fixed(c),
            });
        }
        let slots = places.iter().any(|p| matches!(p, Place::Slot(_)));
        slots.then(|| Self {
            places,
            fill: fill.chars().next(),
            reverse,
            unmasked,
        })
    }

    fn slots(&self) -> Vec<char> {
        let kinds = self.places.iter().filter_map(|p| match p {
            Place::Slot(k) => Some(*k),
            Place::Fixed(_) => None,
        });
        kinds.collect()
    }

    /// `all` one after the other in the slots; what doesn't fit is left out.
    fn fit(&self, all: impl IntoIterator<Item = char>) -> Vec<char> {
        let slots = self.slots();
        let mut data: Vec<char> = Vec::new();
        if !self.reverse {
            for c in all {
                match slots.get(data.len()) {
                    Some(k) => data.extend(fits(*k, c)),
                    None => break,
                }
            }
            return data;
        }
        // The last one is in the last slot. The first slot takes all that is
        // left over: an amount has no most digits.
        let all: Vec<char> = all.into_iter().collect();
        for c in all.into_iter().rev() {
            let k = slots.len().saturating_sub(data.len() + 1);
            data.extend(fits(slots[k], c));
        }
        while data.last().is_some_and(|c| Some(*c) == self.fill) {
            data.pop();
        }
        data.reverse();
        data
    }

    /// The data in `text` if that is written in the mask, all or its start.
    fn written(&self, text: &str) -> Option<Vec<char>> {
        let mut places = self.places.clone();
        let mut chars: Vec<char> = text.chars().collect();
        if self.reverse {
            places.reverse();
            chars.reverse();
        }
        let last = places.iter().rposition(|p| matches!(p, Place::Slot(_)))?;
        let mut data = Vec::new();
        let (mut k, mut i) = (0, 0);
        while let Some(&c) = chars.get(i) {
            i += 1;
            match places.get(k)? {
                Place::Fixed(f) if *f == c => k += 1,
                Place::Slot(kind) => {
                    match fits(*kind, c) {
                        Some(c) => data.push(c),
                        None if Some(c) == self.fill => {}
                        None => return None,
                    }
                    let more = self.reverse && k == last;
                    let next = || chars.get(i).is_some_and(|c| fits(*kind, *c).is_some());
                    if !(more && next()) {
                        k += 1;
                    }
                }
                Place::Fixed(_) => return None,
            }
        }
        if self.reverse {
            data.reverse();
        }
        Some(data)
    }

    /// The data in `text`, from the store.
    fn read(&self, text: &str) -> Vec<char> {
        match self.unmasked {
            true => self.fit(text.chars()),
            false => self.pasted(text),
        }
    }

    /// The data in `text` from anywhere: with or without the mask.
    fn pasted(&self, text: &str) -> Vec<char> {
        match self.written(text) {
            Some(data) => self.fit(data),
            None => self.fit(text.chars()),
        }
    }

    fn lay(&self, data: &[char], fill: Option<char>) -> Laid {
        match self.reverse {
            true => self.lay_back(data, fill),
            false => self.lay_on(data, fill),
        }
    }

    fn lay_on(&self, data: &[char], fill: Option<char>) -> Laid {
        let mut laid = Laid {
            shown: Vec::new(),
            at: Vec::new(),
            from: 0,
            to: 0,
        };
        if data.is_empty() && fill.is_none() {
            return laid;
        }
        let mut end = None;
        for p in &self.places {
            let n = laid.shown.len();
            match (p, data.get(laid.at.len())) {
                (Place::Fixed(c), _) => laid.shown.push(*c),
                (Place::Slot(_), Some(c)) => {
                    laid.at.push(n);
                    laid.shown.push(*c);
                }
                (Place::Slot(_), None) => {
                    end.get_or_insert(n);
                    match fill {
                        Some(f) => laid.shown.push(f),
                        None => break,
                    }
                }
            }
        }
        laid.to = end.unwrap_or(laid.shown.len());
        laid.from = laid.at.first().map_or(laid.to, |i| *i);
        laid
    }

    fn lay_back(&self, data: &[char], fill: Option<char>) -> Laid {
        let slot = |p: &Place| matches!(p, Place::Slot(_));
        let first = self.places.iter().position(slot).unwrap_or(0);
        let last = self.places.iter().rposition(slot).unwrap_or(0);
        let mut left = data.to_vec();
        let mut full = true;
        // From the right. `after`: how many come after the last slot.
        let (mut shown, mut at, mut after) = (Vec::new(), Vec::new(), 0);
        if !data.is_empty() || fill.is_some() {
            for (i, p) in self.places.iter().enumerate().rev() {
                match p {
                    Place::Fixed(c) => {
                        // Between the data, after them, and in front of all.
                        let has = !left.is_empty() || i > last || i < first && full;
                        if has || fill.is_some() {
                            shown.push(*c);
                        }
                        after += usize::from(i > last);
                    }
                    Place::Slot(_) => {
                        let n = if i == first { left.len() } else { 1 };
                        let mine = left.split_off(left.len().saturating_sub(n));
                        if mine.is_empty() {
                            full = false;
                            shown.extend(fill);
                        }
                        for c in mine.into_iter().rev() {
                            at.push(shown.len());
                            shown.push(c);
                        }
                    }
                }
            }
        }
        let len = shown.len();
        shown.reverse();
        let at: Vec<usize> = at.iter().rev().map(|i| len - 1 - i).collect();
        let to = len - after;
        Laid {
            from: at.first().copied().unwrap_or(to),
            shown,
            at,
            to,
        }
    }

    /// The caret with `d` characters of the data before it: right after
    /// them, or (`on`) where the next one goes.
    fn caret(&self, laid: &Laid, d: usize, on: bool) -> usize {
        match d {
            _ if d >= laid.at.len() => laid.to,
            0 => laid.at[0],
            _ if on && !self.reverse => laid.at[d],
            _ => laid.at[d - 1] + 1,
        }
    }

    /// Puts `data` in the store's `text`.
    fn write(&self, text: &mut String, data: &[char]) {
        *text = match (data.is_empty(), self.unmasked) {
            (true, _) => String::new(),
            (_, true) => data.iter().collect(),
            _ => {
                // A `0` that fills an amount is a part of it, a `_` isn't.
                let slots = self.slots();
                let part = |f: &char| self.reverse && fits(slots[0], *f).is_some();
                let laid = self.lay(data, self.fill.filter(part));
                laid.shown.into_iter().collect()
            }
        };
    }

    /// Replaces the data `a..b` with what fits of `s`.
    fn replace(&self, data: &[char], a: usize, b: usize, s: &str) -> Option<(Vec<char>, usize)> {
        // One that is typed is never the mask's own.
        let all = a == 0 && b == data.len() && s.chars().nth(1).is_some();
        let s: Vec<char> = match all {
            true => self.pasted(s),
            false => s.chars().collect(),
        };
        let after = &data[b..];
        if self.reverse {
            let slots = self.slots();
            let any = |c: &char| slots.iter().any(|k| fits(*k, *c).is_some());
            let new: Vec<char> = s.into_iter().filter(any).collect();
            let all = data[..a].iter().chain(&new).chain(after);
            let out = self.fit(all.copied());
            // None are lost, but for zeros in front.
            let d = out.len().checked_sub(after.len())?;
            return (!new.is_empty()).then_some((out, d));
        }
        let mut out = data[..a].to_vec();
        let slots = self.slots();
        for c in s {
            if let Some(k) = slots.get(out.len()) {
                out.extend(fits(*k, c));
            }
        }
        let d = out.len();
        if d == a {
            return None;
        }
        out.extend(after);
        Some((self.fit(out), d))
    }
}

impl Shape for Mask {
    fn shown(&self, text: &str) -> String {
        let laid = self.lay(&self.read(text), self.fill);
        laid.shown.into_iter().collect()
    }

    fn clamp(&self, text: &str, sel: &mut Sel) {
        let laid = self.lay(&self.read(text), self.fill);
        // A selection may have the empty places in it.
        let all = |i: usize| i.min(laid.shown.len());
        (sel.caret, sel.anchor) = match sel.is_empty() {
            true => {
                let at = sel.caret.clamp(laid.from.min(laid.to), laid.to);
                (at, at)
            }
            false => (all(sel.caret), all(sel.anchor)),
        };
    }

    fn insert(&self, text: &mut String, sel: &mut Sel, s: &str, max: usize) -> bool {
        let data = self.read(text);
        let laid = self.lay(&data, self.fill);
        let (a, b) = sel.range();
        let before = |i: usize| laid.at.iter().filter(|p| **p < i).count();
        let (a, b) = (before(a), before(b));
        let (data, d) = match s.is_empty() {
            true if a == b => return false,
            true => {
                let rest = data[..a].iter().chain(&data[b..]).copied();
                (self.fit(rest), a)
            }
            false => match self.replace(&data, a, b, s) {
                Some(new) => new,
                None => return false,
            },
        };
        let laid = self.lay(&data, self.fill);
        if max > 0 && !s.is_empty() && laid.shown.len() > max {
            return false;
        }
        *sel = Sel::at(self.caret(&laid, d, !s.is_empty()));
        self.write(text, &data);
        true
    }

    fn key(&self, text: &mut String, sel: &mut Sel, press: &KeyPress, max: usize) -> Outcome {
        // What it does to a plain text tells what it is for.
        let shown = self.shown(text);
        let (mut plain, mut to) = (shown.clone(), *sel);
        let done = edit::key(&mut plain, &mut to, press, 0, false);
        if done != Outcome::Changed {
            *sel = to;
            self.clamp(text, sel);
            return done;
        }
        if let Some(typed) = press.typed() {
            return match self.insert(text, sel, typed, max) {
                true => Outcome::Changed,
                false => Outcome::Moved,
            };
        }
        let data = self.read(text);
        let laid = self.lay(&data, self.fill);
        let gone = shown.chars().count() - plain.chars().count();
        let back = to.caret < sel.caret;
        let (a, b) = match () {
            _ if plain.is_empty() => (0, laid.shown.len()),
            _ if !sel.is_empty() => sel.range(),
            _ if back => (to.caret, sel.caret),
            _ => (sel.caret, sel.caret + gone),
        };
        let before = |i: usize| laid.at.iter().filter(|p| **p < i).count();
        let (mut a, mut b) = (before(a), before(b));
        if a == b && sel.is_empty() {
            // Only the mask's own is there: it goes on to the data behind it.
            match back {
                true => a = a.saturating_sub(1),
                false => b = (b + 1).min(data.len()),
            }
        }
        if a == b {
            return Outcome::Moved;
        }
        let rest = data[..a].iter().chain(&data[b..]).copied();
        let data = self.fit(rest);
        let laid = self.lay(&data, self.fill);
        *sel = Sel::at(self.caret(&laid, a, false));
        self.write(text, &data);
        Outcome::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Key, ModifiersState, NamedKey};

    /// A box with a mask: its text, and where the caret is.
    struct Field {
        mask: Mask,
        text: String,
        sel: Sel,
    }

    impl Field {
        fn new(mask: &str, fill: &str, reverse: bool, unmasked: bool) -> Self {
            Self {
                mask: Mask::new(mask, fill, reverse, unmasked).expect("a mask"),
                text: String::new(),
                sel: Sel::default(),
            }
        }

        fn typed(&mut self, s: &str) -> &mut Self {
            for c in s.chars() {
                let c = c.to_string();
                let press = KeyPress {
                    key: &Key::Character(c.as_str().into()),
                    text: Some(&c),
                    modifiers: ModifiersState::empty(),
                };
                self.press_it(&press);
            }
            self
        }

        fn press(&mut self, key: NamedKey) -> &mut Self {
            self.with(key, ModifiersState::empty())
        }

        fn with(&mut self, key: NamedKey, modifiers: ModifiersState) -> &mut Self {
            self.press_it(&KeyPress {
                key: &Key::Named(key),
                text: None,
                modifiers,
            })
        }

        fn press_it(&mut self, press: &KeyPress) -> &mut Self {
            self.mask.clamp(&self.text, &mut self.sel);
            self.mask.key(&mut self.text, &mut self.sel, press, 0);
            self
        }

        fn paste(&mut self, s: &str) -> &mut Self {
            self.mask.clamp(&self.text, &mut self.sel);
            self.mask.insert(&mut self.text, &mut self.sel, s, 0);
            self
        }

        fn at(&mut self, caret: usize) -> &mut Self {
            self.sel = Sel::at(caret);
            self
        }

        fn select(&mut self, anchor: usize, caret: usize) -> &mut Self {
            self.sel = Sel { caret, anchor };
            self
        }

        /// What it shows, with a `|` at the caret.
        fn see(&self) -> String {
            let mut shown = self.mask.shown(&self.text);
            let at = shown.char_indices().nth(self.sel.caret);
            shown.insert(at.map_or(shown.len(), |c| c.0), '|');
            shown
        }
    }

    use NamedKey::{ArrowLeft, Backspace, Delete, End, Home};

    #[test]
    fn typing_adds_what_the_mask_has() {
        let mut f = Field::new("##/##/####", "", false, false);
        assert_eq!(f.typed("1").see(), "1|");
        assert_eq!(f.typed("2").see(), "12/|");
        assert_eq!(f.typed("x/ ").see(), "12/|", "nothing that doesn't fit");
        assert_eq!(f.typed("31").see(), "12/31/|");
        assert_eq!(
            f.typed("20269").see(),
            "12/31/2026|",
            "and no more than fit"
        );
        assert_eq!(f.text, "12/31/2026");
        // In the middle the rest moves on.
        f.at(0).typed("0");
        assert_eq!(
            (f.see().as_str(), f.text.as_str()),
            ("0|1/23/1202", "01/23/1202")
        );
    }

    #[test]
    fn deleting_goes_over_what_the_mask_has() {
        let mut f = Field::new("##/##", "", false, false);
        f.typed("123");
        assert_eq!(f.press(Backspace).see(), "12/|");
        assert_eq!(f.press(Backspace).see(), "1|");
        assert_eq!(f.press(Backspace).see(), "|");
        assert_eq!(f.text, "");
        assert_eq!(f.press(Backspace).see(), "|");
        f.typed("1234").at(3).press(Backspace);
        assert_eq!(f.see(), "1|3/4");
        f.typed("2").at(2).press(Delete);
        assert_eq!(f.see(), "12|/4");
        f.press(Home).press(Delete);
        assert_eq!(f.see(), "|24/");
        // What is selected, also with a part of the mask in it.
        f.typed("1").press(End).typed("3");
        assert_eq!(f.see(), "12/43|");
        assert_eq!(f.select(1, 4).press(Backspace).see(), "1|3/");
        assert_eq!(
            f.press(End).typed("45").select(4, 1).typed("9").see(),
            "19/|5"
        );
        assert_eq!(f.select(0, 5).typed("x").text, "19/5", "it stays");
        assert_eq!(
            f.press_it(&KeyPress {
                key: &Key::Character("u".into()),
                text: None,
                modifiers: ModifiersState::CONTROL,
            })
            .text,
            ""
        );
    }

    #[test]
    fn pasting_with_and_without_the_mask() {
        let mut f = Field::new("phone", "", false, false);
        for text in [
            "1234567890",
            "(123) 456 - 7890",
            "123.456.7890",
            "123-456-78901",
        ] {
            f.press(End).select(0, 99).paste(text);
            assert_eq!(f.text, "(123) 456 - 7890", "{text}");
        }
        f.select(0, 99).paste("none");
        assert_eq!(f.text, "(123) 456 - 7890", "nothing in it fits");
        f.at(1).paste("00");
        assert_eq!(f.see(), "(00|1) 234 - 5678");
        // Digits of the mask's own.
        let mut f = Field::new("+1 ###", "", false, false);
        assert_eq!(f.paste("+1 234").text, "+1 234");
        assert_eq!(f.select(0, 9).paste("234").text, "+1 234");
        assert_eq!(f.select(0, 9).typed("1").see(), "+1 1|");
    }

    #[test]
    fn places_that_are_filled_are_only_shown() {
        let mut f = Field::new("##/##", "_", false, false);
        f.at(5);
        assert_eq!(
            f.press(End).see(),
            "|__/__",
            "the caret waits where the next goes"
        );
        assert_eq!(f.typed("12").see(), "12/|__");
        assert_eq!(f.text, "12/");
        assert_eq!(
            f.typed("3").press(Backspace).press(Backspace).see(),
            "1|_/__"
        );
        let f = Field::new("(##)", "?", false, false);
        assert_eq!(f.mask.shown(""), "(??)");
        assert_eq!(show("1", "(##)", "?", false, false), "(1?)");
        assert_eq!(show("1", "", "?", false, false), "1");
    }

    #[test]
    fn from_the_right_like_an_amount() {
        let mut f = Field::new("#.##", "0", true, false);
        assert_eq!(f.press(Home).see(), "0.00|");
        assert_eq!(f.typed("1").see(), "0.01|");
        assert_eq!(f.text, "0.01");
        assert_eq!(f.typed("23456").see(), "1234.56|");
        assert_eq!(f.press(Backspace).see(), "123.45|");
        assert_eq!(f.at(2).typed("9").see(), "129|3.45");
        assert_eq!(
            f.press(Backspace).press(ArrowLeft).press(Backspace).see(),
            "|23.45"
        );
        assert_eq!(f.select(0, 9).press(Delete).see(), "0.00|");
        assert_eq!(f.typed("0").see(), "0.00|");
        assert_eq!(f.text, "");
        assert_eq!(f.paste("12.5x").see(), "1.25|");
        // Without zeros, and with something around it.
        let mut f = Field::new("$ #.## net", "", true, false);
        assert_eq!(f.typed("1").see(), "1| net");
        assert_eq!(f.typed("23").see(), "$ 1.23| net");
        assert_eq!(f.typed("4").text, "$ 12.34 net");
        assert_eq!(f.press(Backspace).see(), "$ 1.23| net");
    }

    #[test]
    fn the_store_can_hold_only_what_was_typed() {
        let mut f = Field::new("phone", "_", false, true);
        f.typed("1234");
        assert_eq!(
            (f.text.as_str(), f.see().as_str()),
            ("1234", "(123) 4|__ - ____")
        );
        f.press(Backspace).press(Backspace);
        assert_eq!(
            (f.text.as_str(), f.see().as_str()),
            ("12", "(12|_) ___ - ____")
        );
        let mut f = Field::new("#.##", "0", true, true);
        f.typed("125");
        assert_eq!((f.text.as_str(), f.see().as_str()), ("125", "1.25|"));
    }

    #[test]
    fn letters_and_marks() {
        let mut f = Field::new("AA-aa-XX-xx-\\#", "", false, false);
        f.typed("1abCDe2F3");
        assert_eq!(f.text, "AB-cd-E2-f3-#");
        assert_eq!(show("ab12", "AA-##", "", false, false), "AB-12");
        assert_eq!(show("éß", "AS", "", false, false), "Éß");
        assert!(
            Mask::new("--", "", false, false).is_none(),
            "no place for anything"
        );
        assert_eq!(show("20260102", "date", "", false, false), "2026-01-02");
    }

    #[test]
    fn nothing_breaks_it() {
        // Every mask with every key, from every caret.
        let masks = ["##/##", "(###) A#", "#.##", "$ #.## x", "S", "\\##N"];
        let mut n = 7u32;
        let mut next = |of: u32| {
            n = n.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (n >> 16) % of
        };
        for mask in masks {
            for fill in ["", "_", "0"] {
                for kind in 0..4 {
                    let mut f = Field::new(mask, fill, kind & 1 == 1, kind & 2 == 2);
                    for _ in 0..400 {
                        match next(9) {
                            0 => f.press(Backspace),
                            1 => f.press(Delete),
                            2 => f.with(Backspace, ModifiersState::CONTROL),
                            3 => f.at(next(12) as usize),
                            4 => f.select(next(12) as usize, next(12) as usize),
                            5 => f.paste("a1 (2) 3é"),
                            _ => f.typed(["1", "0", "a", "/"][next(4) as usize]),
                        };
                        f.mask.clamp(&f.text, &mut f.sel);
                        let shown = f.mask.shown(&f.text);
                        assert!(f.sel.caret <= shown.chars().count());
                        // What is stored shows the same when it is read again.
                        let mut again = String::new();
                        f.mask.write(&mut again, &f.mask.read(&f.text));
                        assert_eq!(again, f.text, "{mask:?} {fill:?} {kind}");
                    }
                }
            }
        }
    }
}
