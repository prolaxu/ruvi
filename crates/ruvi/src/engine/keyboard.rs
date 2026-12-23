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
        let menu = self.open_menu();
        let focusable: Vec<usize> = (0..meta.interactive.len())
            .filter(|&k| meta.interactive[k].id.is_some() && self.usable(k))
            .filter(|&k| menu.is_none_or(|l| l.has_box(meta.interactive[k].index)))
            .collect();
        if focusable.is_empty() {
            return false;
        }
        let typing = self.view.editing().is_some();
        let current = match typing {
            true => self.typing_in(),
            false => self.motion.focus,
        };
        let pos = current.and_then(|f| focusable.iter().position(|&k| k == f));
        let n = focusable.len();
        let next = match (pos, back) {
            (None, false) => 0,
            (None, true) => n - 1,
            (Some(p), false) => (p + 1) % n,
            (Some(p), true) => (p + n - 1) % n,
        };
        self.give_focus(focusable[next]);
        true
    }

    /// Puts the focus on interactive element `k` and scrolls to it.
    pub(super) fn give_focus(&mut self, k: usize) {
        let typing = self.view.editing().is_some();
        self.motion.focus = Some(k);
        self.motion.focus_visible = true;
        let it = &self.view.meta().interactive[k];
        if it.edit {
            if let Some(id) = it.id {
                self.view.action(id, self.item_of(it.index));
            }
        } else if typing {
            // Leaving a text box for a button.
            self.view.action("", None);
        }
        self.view.sync();
        let index = it.index;
        if let Some(rect) = self.view.boxes().get(index).map(|b| b.rect) {
            self.reveal_box(index, rect);
        }
        self.redraw = true;
    }

    /// Clicks interactive element `k` without the pointer.
    pub(super) fn press(&mut self, k: usize) -> Option<Event<'static>> {
        let meta = self.view.meta();
        let it = &meta.interactive[k];
        self.motion.tap(meta, k);
        self.redraw = true;
        let [x, y, w, h] = self.frame.boxes[it.index].rect;
        Some(Event::Click {
            x: x + w / 2.0,
            y: y + h / 2.0,
            target: it.id,
            item: self.item_of(it.index),
        })
    }

    /// The menu on top, if one is open: arrows move in it.
    fn open_menu(&self) -> Option<&'static crate::Layer> {
        let layers = self.view.meta().layers.iter().rev();
        let mut open = layers.filter(|l| l.hover.is_none() && self.is_open(l));
        // A list of suggestions leaves the page usable, but takes the arrows.
        open.next().filter(|l| l.auto_close)
    }

    /// Keeps up with the dialogs and menus that open and close: one that
    /// closes gives the focus back to what had it before.
    pub(super) fn track_modals(&mut self) {
        let layers = self.view.meta().layers.iter().enumerate();
        let open: Vec<usize> = layers
            .filter(|(_, l)| l.hover.is_none() && !l.passive && self.is_open(l))
            .map(|(k, _)| k)
            .collect();
        while let Some(&(k, before)) = self.modals.last() {
            if open.contains(&k) {
                break;
            }
            self.modals.pop();
            if self.motion.focus.is_none_or(|f| !self.usable(f)) {
                self.motion.focus = before.filter(|&f| self.usable(f));
                self.type_again();
            }
        }
        for k in open {
            if !self.modals.iter().any(|m| m.0 == k) {
                self.modals.push((k, self.motion.focus));
            }
        }
    }

    /// Back in a text box, from its list of suggestions: it takes typing.
    fn type_again(&mut self) {
        let meta = self.view.meta();
        let Some(it) = self.motion.focus.map(|f| &meta.interactive[f]) else {
            return;
        };
        if let Some(id) = it.id.filter(|_| it.edit && self.view.editing().is_none()) {
            self.view.action(id, self.item_of(it.index));
            self.sync();
        }
    }

    /// Gives a key to the `@keydown` handlers around the focused element,
    /// innermost first.
    /// `early`: only those that come before typing.
    pub(super) fn keydown(&mut self, key: &Key, early: bool) -> bool {
        let meta = self.view.meta();
        if meta.interactive.iter().all(|it| it.keys.is_none()) {
            return false;
        }
        let Some(name) = name_of(key, self.modifiers) else {
            return false;
        };
        let name = if early {
            format!("capture:{name}")
        } else {
            name
        };
        // A text box that types may not have been clicked.
        let at = self
            .typing_in()
            .or(self.motion.focus)
            .filter(|&k| self.usable(k));
        // With the focus nowhere, the page's outermost element hears keys.
        let at = at.map(|k| meta.interactive[k].index);
        let at = at.or_else(|| self.reachable(0).then_some(0));
        let around = meta.interactive.iter().rev().filter_map(|it| {
            let i = at?;
            let id = it.keys?;
            (it.boxes.0 <= i && i < it.boxes.1).then_some((id, it.index))
        });
        for (id, index) in around {
            if self.view.keydown(id, &name, self.item_of(index)) {
                self.sync();
                self.redraw = true;
                return true;
            }
        }
        false
    }

    /// Whether interactive element `k` is shown and can get input now: not a
    /// hidden list slot, in a closed overlay or under an open one, or a backdrop.
    pub(super) fn usable(&self, k: usize) -> bool {
        let i = self.view.meta().interactive[k].index;
        let shown = |b: &crate::BoxInstance| b.rect[2] > 0.0 && b.rect[3] > 0.0;
        let backdrop = self.view.meta().layers.iter().any(|l| l.boxes.0 == i);
        self.view.boxes().get(i).is_some_and(shown)
            && self.reachable(i)
            && !backdrop
            && !self.is_off(i)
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
        if self.keydown(key, true) {
            return None;
        }
        let before = self
            .view
            .editing()
            .map(|e| ((e.id, e.item), e.text.clone(), *e.sel));
        let Some((id, text, sel)) = before else {
            return self.key_down(press, fonts, clipboard);
        };
        self.undo.meet(id, &text, sel);
        if let Some(back) = undoes(&press) {
            if let (Some((was, at)), Some(e)) = (self.undo.step(back), self.view.editing()) {
                (*e.text, *e.sel) = (was, at);
                self.view.edited();
            }
            self.sync();
            (self.redraw, self.follow) = (true, true);
            return None;
        }
        let out = self.key_down(press, fonts, clipboard);
        if let Some(e) = self.view.editing().filter(|e| (e.id, e.item) == id) {
            self.undo.keep(e.text, *e.sel, press.typed().is_some());
        }
        self.follow = true;
        out
    }

    fn key_down<'k>(
        &mut self,
        press: crate::KeyPress<'k>,
        fonts: &mut dyn Fonts,
        clipboard: &mut dyn Clipboard,
    ) -> Option<Event<'k>> {
        let (key, text) = (press.key, press.text);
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
        if self.keydown(key, false) {
            return None;
        }
        let plain = !self.modifiers.control_key()
            && !self.modifiers.alt_key()
            && !self.modifiers.super_key();
        match key {
            Key::Named(NamedKey::Tab) if plain && self.move_focus(self.modifiers.shift_key()) => {
                return None;
            }
            Key::Named(k @ (NamedKey::ArrowDown | NamedKey::ArrowUp))
                if plain && self.open_menu().is_some() =>
            {
                self.move_focus(*k == NamedKey::ArrowUp);
                return None;
            }
            Key::Named(
                k @ (NamedKey::PageUp | NamedKey::PageDown | NamedKey::Home | NamedKey::End),
            ) if plain => {
                if let Some(s) = self.scroll_for_keys() {
                    let page = s.page();
                    match k {
                        NamedKey::PageUp => s.scroll_by(-page),
                        NamedKey::PageDown => s.scroll_by(page),
                        NamedKey::Home => s.scroll_to(0.0),
                        _ => s.scroll_to(f32::MAX),
                    }
                    self.redraw = true;
                }
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) if plain && self.motion.focus_visible => {
                // Not if it is gone, like the button that closed its dialog.
                if let Some(k) = self.motion.focus.filter(|&k| self.usable(k)) {
                    return self.press(k);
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

/// Ctrl+Z is a step back, Ctrl+Shift+Z and Ctrl+Y one forward.
fn undoes(key: &crate::KeyPress) -> Option<bool> {
    if key.ctrl_char('y') {
        return Some(false);
    }
    key.ctrl_char('z').then_some(!key.shift())
}

/// A key as `@keydown` names it: `left`, `ctrl.s`, `shift.enter`.
fn name_of(key: &Key, m: ModifiersState) -> Option<String> {
    let (base, shift) = match key {
        Key::Named(k) => {
            let name = match k {
                NamedKey::ArrowLeft => "left",
                NamedKey::ArrowRight => "right",
                NamedKey::ArrowUp => "up",
                NamedKey::ArrowDown => "down",
                NamedKey::Home => "home",
                NamedKey::End => "end",
                NamedKey::PageUp => "page-up",
                NamedKey::PageDown => "page-down",
                NamedKey::Enter => "enter",
                NamedKey::Space => "space",
                NamedKey::Escape => "esc",
                NamedKey::Delete => "delete",
                NamedKey::Backspace => "backspace",
                NamedKey::Insert => "insert",
                NamedKey::Tab => "tab",
                _ => return None,
            };
            (name.to_string(), m.shift_key())
        }
        // The character already says whether Shift was held.
        Key::Character(c) => (c.to_lowercase(), false),
        _ => return None,
    };
    let mut out = String::new();
    for (held, name) in [
        (m.control_key(), "ctrl."),
        (m.alt_key(), "alt."),
        (shift, "shift."),
    ] {
        if held {
            out.push_str(name);
        }
    }
    Some(out + &base)
}
