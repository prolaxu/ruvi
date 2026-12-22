//! The keyboard: Tab focus (kept inside an open dialog), Enter and Space,
//! Esc and scrolling keys.

use super::*;
use winit::keyboard::{Key, NamedKey};

impl<V: View> Engine<V> {
    /// Tab: the next (or previous) focusable element in document order.
    /// While a dialog or menu is open, only its own elements. A text box
    /// gets the keyboard as soon as it gets the focus.
    fn move_focus(&mut self, back: bool) -> bool {
        let meta = self.view.meta();
        let focusable: Vec<usize> = (0..meta.interactive.len())
            .filter(|&k| meta.interactive[k].id.is_some() && self.usable(k))
            .collect();
        if focusable.is_empty() {
            return false;
        }
        let typing_in = self.view.editing().map(|e| e.id);
        let current = match typing_in {
            Some(id) => focusable
                .iter()
                .copied()
                .find(|&k| meta.interactive[k].id == Some(id)),
            None => self.motion.focus,
        };
        let pos = current.and_then(|f| focusable.iter().position(|&k| k == f));
        let n = focusable.len();
        let next = match (pos, back) {
            (None, false) => 0,
            (None, true) => n - 1,
            (Some(p), false) => (p + 1) % n,
            (Some(p), true) => (p + n - 1) % n,
        };
        let k = focusable[next];
        self.motion.focus = Some(k);
        self.motion.focus_visible = true;
        let it = &meta.interactive[k];
        if it.edit {
            if let Some(id) = it.id {
                self.view.action(id, self.item_of(it.index));
            }
        } else if typing_in.is_some() {
            // Leaving a text box for a button.
            self.view.action("", None);
        }
        self.view.sync();
        let index = it.index;
        if let Some(rect) = self.view.boxes().get(index).map(|b| b.rect) {
            self.reveal_box(index, rect);
        }
        self.redraw = true;
        true
    }

    /// Whether interactive element `k` is shown and can get input now: not a
    /// hidden list slot, in a closed overlay or under an open one, or a backdrop.
    fn usable(&self, k: usize) -> bool {
        let i = self.view.meta().interactive[k].index;
        let shown = |b: &crate::BoxInstance| b.rect[2] > 0.0 && b.rect[3] > 0.0;
        let backdrop = self.view.meta().layers.iter().any(|l| l.boxes.0 == i);
        self.view.boxes().get(i).is_some_and(shown) && self.reachable(i) && !backdrop
    }

    /// A key went down. Returns what the app gets: the key, if nothing here
    /// used it, or a click for Enter and Space on the focused element.
    pub fn key<'k>(
        &mut self,
        key: &'k Key,
        text: Option<&'k str>,
        fonts: &mut dyn Fonts,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Event<'k>> {
        let press = crate::KeyPress {
            key,
            text,
            modifiers: self.modifiers,
        };
        let editing = self.view.editing().is_some();
        let plain_tab = key == &Key::Named(NamedKey::Tab)
            && !self.modifiers.control_key()
            && !self.modifiers.alt_key();
        if editing && plain_tab && self.move_focus(self.modifiers.shift_key()) {
            return None;
        }
        if editing && self.edit_key(&press, fonts, clipboard) {
            self.sync();
            self.redraw = true;
            return None;
        }
        if self.view.key(&press) {
            self.sync();
            self.redraw |= editing;
            return None;
        }
        let plain = !self.modifiers.control_key()
            && !self.modifiers.alt_key()
            && !self.modifiers.super_key();
        match key {
            Key::Named(NamedKey::Tab) if plain && self.move_focus(self.modifiers.shift_key()) => {
                return None;
            }
            Key::Named(
                k @ (NamedKey::PageUp | NamedKey::PageDown | NamedKey::Home | NamedKey::End),
            ) if plain && self.scroll.can_scroll() => {
                let page = self.scroll.page();
                match k {
                    NamedKey::PageUp => self.scroll.scroll_by(-page),
                    NamedKey::PageDown => self.scroll.scroll_by(page),
                    NamedKey::Home => self.scroll.scroll_to(0.0),
                    _ => self.scroll.scroll_to(f32::MAX),
                }
                self.redraw = true;
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) if plain && self.motion.focus_visible => {
                // Not if it is gone, like the button that closed its dialog.
                if let Some(k) = self.motion.focus.filter(|&k| self.usable(k)) {
                    let meta = self.view.meta();
                    let it = &meta.interactive[k];
                    self.motion.tap(meta, k);
                    self.redraw = true;
                    let [x, y, w, h] = self.frame.boxes[it.index].rect;
                    return Some(Event::Click {
                        x: x + w / 2.0,
                        y: y + h / 2.0,
                        target: it.id,
                        item: self.item_of(it.index),
                    });
                }
            }
            Key::Named(NamedKey::Escape) if self.motion.focus_visible => {
                // First Escape only hides the focus ring.
                self.motion.focus_visible = false;
                self.redraw = true;
                return None;
            }
            _ => {}
        }
        Some(Event::Key {
            key,
            text,
            modifiers: self.modifiers,
        })
    }
}
