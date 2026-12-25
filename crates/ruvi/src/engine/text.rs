//! Text fields: editing keys that need the clipboard or the lines on screen,
//! and drawing the caret and selection.

use super::*;
use crate::{edit, BoxInstance, KeyPress, NamedKey};

impl<V: View> Engine<V> {
    /// Keys the text box needs the layout or the system for: copy, cut and
    /// paste, and Up/Down/Home/End along wrapped lines. The rest go to the
    /// generated `key`.
    pub(super) fn edit_key(
        &mut self,
        key: &KeyPress,
        fonts: &mut dyn Fonts,
        clipboard: &mut dyn Clipboard,
    ) -> bool {
        // The keys from before Ctrl+C, X and V work too.
        let (insert, delete) = (key.is(NamedKey::Insert), key.is(NamedKey::Delete));
        let (ctrl, shift) = (key.ctrl(), key.shift());
        let cut = key.ctrl_char('x') || delete && shift && !ctrl;
        if cut || key.ctrl_char('c') || insert && ctrl && !shift {
            let Some(e) = self.view.editing() else {
                return false;
            };
            let text = edit::selected(e.text, e.sel).to_string();
            if text.is_empty() {
                return true;
            }
            clipboard.set(text);
            if cut && self.view.editing().is_some_and(|mut e| e.insert("")) {
                self.view.edited();
            }
            return true;
        }
        if key.ctrl_char('v') || insert && shift && !ctrl {
            let changed = match (clipboard.get(), self.view.editing()) {
                (Some(p), Some(mut e)) => e.insert(&p),
                _ => false,
            };
            if changed {
                self.view.edited();
            }
            return true;
        }
        let vertical = key.is(NamedKey::ArrowUp) || key.is(NamedKey::ArrowDown);
        let edge = (key.is(NamedKey::Home) || key.is(NamedKey::End)) && !key.ctrl();
        if !vertical && !edge {
            return false;
        }
        let Some(e) = self.view.editing() else {
            return false;
        };
        let (Some(label), multiline) = (e.label, e.multiline) else {
            return false;
        };
        let Some(t) = self.frame.texts.get(label) else {
            return false;
        };
        if !multiline && (vertical || t.wrap == 0.0) {
            return false;
        }
        let g = fonts.geometry(t);
        let Some(e) = self.view.editing() else {
            return false;
        };
        let len = e.text.chars().count();
        let c = e.sel.caret;
        let to = if vertical {
            let up = key.is(NamedKey::ArrowUp);
            g.vertical(c, if up { -1 } else { 1 })
                .unwrap_or(if up { 0 } else { len })
        } else {
            g.line_edge(c, key.is(NamedKey::End))
        };
        e.sel.caret = to;
        if !key.shift() {
            e.sel.anchor = to;
        }
        true
    }

    /// An input method finished `text`: types it.
    pub fn ime_commit(&mut self, text: &str) {
        self.preedit.clear();
        let changed = match self.view.editing() {
            Some(mut e) => {
                self.undo.meet((e.id, e.item), e.text, *e.sel);
                let changed = e.insert(text);
                self.undo.keep(e.text, *e.sel, true);
                changed
            }
            None => false,
        };
        self.follow = true;
        if changed {
            self.view.edited();
        }
        self.sync();
        self.redraw = true;
    }

    /// An input method is composing `text`: shown at the caret until it is
    /// finished, but not part of the value.
    pub fn ime_preedit(&mut self, text: &str) {
        let fixed = self.view.editing().is_some_and(|e| e.readonly);
        self.preedit = if fixed { "" } else { text }.to_string();
        self.redraw = true;
    }

    /// Where the caret is in the window while a text box has the keyboard:
    /// an input method shows its choices there.
    pub fn caret(&mut self) -> Option<[f32; 4]> {
        self.view.editing()?;
        self.frame.marks.last().map(|m| m.rect)
    }

    /// Puts what is being composed in the label of the focused text box, for
    /// this frame. Returns the characters it takes up.
    fn show_preedit(&mut self, label: usize, at: usize) -> usize {
        if self.preedit.is_empty() {
            return 0;
        }
        let empty = self.frame.texts[label].text.is_empty();
        let t = &mut self.frame.texts[label];
        let byte = t.text.char_indices().nth(at).map_or(t.text.len(), |c| c.0);
        t.text.to_mut().insert_str(byte, &self.preedit);
        if empty {
            // The placeholder is where it goes.
            let y = t.y;
            let hit =
                |it: &&crate::Interactive| it.edit && (it.texts.0..it.texts.1).contains(&label);
            let field = self.view.meta().interactive.iter().find(hit);
            for i in field.map_or(0..0, |it| it.texts.0..it.texts.1) {
                let other = &mut self.frame.texts[i];
                if i != label && (other.y - y).abs() < 1.0 {
                    other.clip = Some(crate::Rect::default());
                }
            }
        }
        self.preedit.chars().count()
    }

    /// Draws the focused text box's caret and selection, and scrolls a
    /// one-line text that is wider than its box to keep the caret in view.
    /// True if something is placed at the caret and it moved.
    pub(super) fn place_caret(&mut self, fonts: &mut dyn Fonts) -> bool {
        self.frame.marks.clear();
        let found = self
            .view
            .editing()
            .and_then(|e| Some((e.label?, *e.sel, e.multiline)));
        let Some((l, sel, multiline)) = found.filter(|f| f.0 < self.frame.texts.len()) else {
            self.hscroll = (None, 0.0);
            self.preedit.clear();
            return false;
        };
        if self.frame.texts[l].y < -1.0e6 {
            return false;
        }
        let composing = self.show_preedit(l, sel.caret);
        if self.hscroll.0 != Some(l) {
            self.hscroll = (Some(l), 0.0);
        }
        let g = fonts.geometry(&self.frame.texts[l]);
        let t = &mut self.frame.texts[l];
        let (cx, cy, ch) = g.caret(sel.caret + composing);
        if !multiline && t.wrap == 0.0 {
            if let Some(clip) = t.clip {
                // As much room after the text as before it.
                let left = t.x;
                let right = clip.x + clip.w - (t.x - clip.x).max(2.0);
                let mut s = self.hscroll.1;
                let at = t.x + cx - s;
                if at > right {
                    s += at - right;
                } else if at < left {
                    s -= left - at;
                }
                self.hscroll.1 = s.max(0.0);
                t.x -= self.hscroll.1;
            }
        }
        if std::mem::take(&mut self.follow) {
            if let Some(laid) = self.view.texts().get(l) {
                let (x, y) = (laid.x + cx, laid.y + cy);
                self.reveal_in_text(l, [x, x + 2.0], [y, y + ch]);
            }
        }
        let t = &self.frame.texts[l];
        let clip = t.clip.map_or([0.0; 4], |c| [c.x, c.y, c.w, c.h]);
        let mark = |rect: [f32; 4], color: [f32; 4], radius: f32| BoxInstance {
            rect,
            bg_color_start: color,
            bg_color_end: color,
            style: [radius, 0.0, 0.0, 0.0],
            clip,
            ..Default::default()
        };
        let (a, b) = sel.range();
        let mut tint = t.color;
        tint[3] *= 0.28;
        for [x, y, w, h] in g.rects(a, b) {
            self.frame
                .marks
                .push(mark([t.x + x, t.y + y, w, h], tint, 2.0));
        }
        let lh = ch * 0.82;
        self.frame.marks.push(mark(
            [t.x + cx - 0.75, t.y + cy + (ch - lh) / 2.0, 1.5, lh],
            t.color,
            0.75,
        ));
        self.frame.marks_in = self
            .view
            .meta()
            .layers
            .iter()
            .rposition(|ly| ly.has_text(l));
        let t = &self.frame.texts[l];
        let at = [t.x + cx, t.y + cy, 0.0, ch].map(f32::round);
        self.view.set_caret(at)
    }
}
