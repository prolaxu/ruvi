//! Undo and redo in the text box that has the keyboard.

use crate::Sel;

/// The most steps kept.
const STEPS: usize = 200;

type State = (String, Sel);

/// The texts one box had. It starts again in another box.
#[derive(Default)]
pub(super) struct Undo {
    /// The box, and in a list its row.
    of: Option<(&'static str, Option<usize>)>,
    past: Vec<State>,
    future: Vec<State>,
    now: State,
    /// Letters are being typed: more of them are the same step.
    typing: bool,
}

impl Undo {
    /// Before a key: box `id` has this text. What changed it since the last
    /// key, like a button, is a step too.
    pub fn meet(&mut self, id: (&'static str, Option<usize>), text: &str, sel: Sel) {
        if self.of != Some(id) {
            *self = Undo {
                of: Some(id),
                now: (text.to_string(), sel),
                ..Undo::default()
            };
        } else if self.now.0 != text {
            self.keep(text, sel, false);
        }
        self.now.1 = sel;
    }

    /// After a key: the text is this now. `typed`: the key was a character.
    pub fn keep(&mut self, text: &str, sel: Sel, typed: bool) {
        if self.now.0 == text {
            self.typing &= self.now.1 == sel;
            return;
        }
        // A word is a step, not each of its letters.
        let word = !text.ends_with(char::is_whitespace);
        if !(typed && self.typing) {
            self.past.push(self.now.clone());
            let extra = self.past.len().saturating_sub(STEPS);
            self.past.drain(..extra);
        }
        self.typing = typed && word;
        self.future.clear();
        self.now = (text.to_string(), sel);
    }

    /// One step `back`, or forward: what the box had there.
    pub fn step(&mut self, back: bool) -> Option<State> {
        self.typing = false;
        let (from, to) = match back {
            true => (&mut self.past, &mut self.future),
            false => (&mut self.future, &mut self.past),
        };
        let state = from.pop()?;
        to.push(std::mem::replace(&mut self.now, state.clone()));
        Some(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_back_a_word_at_a_time() {
        let mut u = Undo::default();
        u.meet(("a", None), "", Sel::at(0));
        let mut text = String::new();
        for c in "ab cd".chars() {
            u.meet(("a", None), &text, Sel::at(text.len()));
            text.push(c);
            u.keep(&text, Sel::at(text.len()), true);
        }
        assert_eq!(u.step(true).map(|s| s.0).as_deref(), Some("ab "));
        assert_eq!(u.step(true).map(|s| s.0).as_deref(), Some(""));
        assert_eq!(u.step(true), None);
        assert_eq!(u.step(false).map(|s| s.0).as_deref(), Some("ab "));
        // Something else changed it: that can be undone too, and nothing redone.
        u.meet(("a", None), "XX", Sel::at(2));
        assert_eq!(u.step(false), None);
        assert_eq!(u.step(true).map(|s| s.0).as_deref(), Some("ab "));
        // Another box starts empty, also the same one in another row.
        u.meet(("a", Some(1)), "other", Sel::at(0));
        assert_eq!(u.step(true), None);
    }
}
