//! The keyboard: Tab focus (kept inside an open dialog), Enter and Space,
//! Esc and scrolling keys.

use super::*;
use winit::keyboard::{Key, NamedKey};

impl<V: View> Engine<V> {
    /// Tab: the next (or previous) focusable element in document order.
    /// While a dialog or menu is open, only its own elements. A text box
    /// gets the keyboard as soon as it gets the focus.
    fn move_focus(&mut self, back: bool) -> bool {
        let focusable = self.focusable();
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

    /// What Tab goes through, or the items of the open menu.
    pub(super) fn focusable(&self) -> Vec<usize> {
        let meta = self.view.meta();
        let menu = self.open_menu();
        (0..meta.interactive.len())
            .filter(|&k| meta.interactive[k].id.is_some() && self.usable(k))
            .filter(|&k| menu.is_none_or(|l| l.has_box(meta.interactive[k].index)))
            .collect()
    }

    /// `typed` in an open menu: goes to the next item that starts with it and
    /// what was typed just before. False if none does.
    fn seek(&mut self, typed: &str) -> bool {
        if self.sought.0.is_empty() && typed == " " {
            return false; // it presses the item
        }
        let items = self.focusable();
        let at = items.iter().position(|k| Some(*k) == self.motion.focus);
        // More letters can still mean the item that has the focus.
        let find = |start: &str, from: usize| {
            let n = items.len();
            let mut next = (0..n).map(|d| items[(from + d) % n]);
            next.find(|&k| self.item_text(k).starts_with(start))
        };
        let typed = typed.to_lowercase();
        let all = self.sought.0.clone() + &typed;
        let after = at.map_or(0, |p| p + 1);
        let more = (all != typed)
            .then(|| find(&all, at.unwrap_or(0)))
            .flatten();
        let (text, found) = match more {
            Some(k) => (all, Some(k)),
            // The same letter again goes to the next one with it.
            None => (typed.clone(), find(&typed, after)),
        };
        let Some(k) = found else { return false };
        self.sought = (text, None);
        self.give_focus(k);
        true
    }

    /// What item `k` of a menu says, in lower case.
    fn item_text(&self, k: usize) -> String {
        let it = &self.view.meta().interactive[k];
        if let Some(name) = self.view.aria(it.index).and_then(|a| a.label) {
            return name.to_lowercase();
        }
        let texts = self.view.texts().get(it.texts.0..it.texts.1);
        // Not its icon.
        let words = texts.into_iter().flatten();
        let mut words = words.filter(|t| t.weight != 0 && crate::testing::visible(t));
        words
            .next()
            .map_or_else(String::new, |t| t.text.to_lowercase())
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
        self.shut_tips();
        let [x, y, w, h] = self.frame.boxes.get(it.index).map_or([0.0; 4], |b| b.rect);
        Some(Event::Click {
            x: x + w / 2.0,
            y: y + h / 2.0,
            target: it.id,
            item: self.item_of(it.index),
        })
    }

    /// An arrow key in the open menu: the next item, or where several are side
    /// by side, the one on that side. False if it means nothing here.
    fn menu_step(&mut self, key: NamedKey) -> bool {
        let items = self.focusable();
        let boxes = self.view.boxes();
        let place = |k: usize| boxes[self.view.meta().interactive[k].index].rect;
        let at = self.motion.focus.filter(|f| items.contains(f)).map(place);
        let level = |r: [f32; 4]| at.is_some_and(|a| (a[1] - r[1]).abs() < 2.0 && a != r);
        let beside = |k: &usize| level(place(*k));
        let sideways = matches!(key, NamedKey::ArrowLeft | NamedKey::ArrowRight);
        let back = matches!(key, NamedKey::ArrowLeft | NamedKey::ArrowUp);
        let grid = items.iter().any(beside) || {
            // The last line can have one only.
            let lines = items.windows(2);
            let mut lines = lines.map(|p| (place(p[0])[1] - place(p[1])[1]).abs() < 2.0);
            lines.any(|same| same)
        };
        if sideways || !grid {
            if sideways && !grid {
                return false;
            }
            self.move_focus(back);
            return true;
        }
        let Some([x, y, w, _]) = at else {
            self.move_focus(back);
            return true;
        };
        // The nearest in the next line that way.
        let far = |k: &usize| {
            let [bx, by, bw, _] = place(*k);
            let down = if back { y - by } else { by - y };
            (down > 2.0).then_some((down, (bx + bw / 2.0 - x - w / 2.0).abs()))
        };
        let near = items.iter().filter_map(|k| Some((far(k)?, *k)));
        let to = near.min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        match to {
            Some((_, k)) => self.give_focus(k),
            None => {
                self.move_focus(back);
            }
        }
        true
    }

    /// The menu on top, if one is open: arrows move in it.
    fn open_menu(&self) -> Option<&'static crate::Layer> {
        let layers = self.view.meta().layers.iter().rev();
        let mut open = layers.filter(|l| l.hover.is_none() && self.is_open(l));
        // A list of suggestions leaves the page usable, but takes the arrows.
        let role = |l: &crate::Layer| self.view.aria(l.boxes.0).and_then(|a| a.role);
        open.next()
            .filter(|l| l.auto_close || role(l) == Some(crate::aria::Role::Menu))
    }

    /// Keeps up with the dialogs and menus that open and close: one that
    /// closes gives the focus back to what had it before.
    pub(super) fn track_modals(&mut self) {
        let layers = self.view.meta().layers.iter().enumerate();
        let open: Vec<usize> = layers
            .filter(|(_, l)| l.hover.is_none() && !l.passive && self.is_open(l))
            .map(|(k, _)| k)
            .collect();
        let mut back = None;
        while let Some(&(k, before)) = self.modals.last() {
            if open.contains(&k) {
                break;
            }
            self.modals.pop();
            self.closed_around(k);
            back = before.or(back);
            if self.motion.focus.is_none_or(|f| !self.usable(f)) {
                self.motion.focus = before.filter(|&f| self.usable(f));
                self.type_again();
            }
        }
        for k in open {
            if !self.modals.iter().any(|m| m.0 == k) {
                // A dialog that a menu's item opened goes back to where the
                // menu came from.
                let had = back.take().or_else(|| self.typing_in());
                self.modals.push((k, had.or(self.motion.focus)));
                self.enter(k);
                self.enter_submenu(k);
            }
        }
    }

    /// Runs the `@open` and `@closed` of overlays that opened or closed, and
    /// shows what they did in this same frame.
    pub(super) fn tell_turned(&mut self, fonts: &mut dyn Fonts) {
        // One can open the next, but not for ever.
        for _ in 0..4 {
            let mut any = false;
            for n in 0..self.turned.len() {
                let (k, was) = self.turned[n];
                let l = &self.view.meta().layers[k];
                let open = match l.hover {
                    Some(_) => self.tooltip_shown(l),
                    None => self.is_open(l),
                };
                let now = match l.rows {
                    true => self.view.open_row(k).filter(|_| open),
                    false => open.then_some(0),
                };
                if now == was {
                    continue;
                }
                self.turned[n].1 = now;
                for (row, open) in [(was, false), (now, true)] {
                    if row.is_some() {
                        self.view.turned(k, open, row.filter(|_| l.rows));
                        any = true;
                    }
                }
            }
            if !any {
                return;
            }
            self.sync();
            self.layout(fonts);
        }
    }

    /// Overlay `k` opened: the keyboard goes to it, from what is under it.
    fn enter(&mut self, k: usize) {
        self.sought.0.clear();
        let meta = self.view.meta();
        let l = &meta.layers[k];
        let areas = || {
            let all = meta.scrolls.iter().enumerate();
            all.filter(|(_, a)| l.has_box(a.index)).map(|(n, _)| n)
        };
        // Not where it was scrolled to the last time.
        areas().for_each(|a| self.areas[a].jump_to(0.0));
        let mut controls = meta.interactive.iter();
        if let Some(b) = l.focus {
            let field = controls.position(|it| it.index == b);
            if let Some(f) = field.filter(|&f| self.usable(f)) {
                let it = &meta.interactive[f];
                self.motion.focus = Some(f);
                self.view
                    .action(it.id.unwrap_or(""), self.item_of(it.index));
                self.sync();
                (self.redraw, self.follow) = (true, true);
                return;
            }
        }
        let typing = self.typing_in();
        if l.auto_close {
            // At the picked one of a list, unless it is one of suggestions.
            let picked = |it: &crate::Interactive| {
                it.id.is_some()
                    && l.has_box(it.index)
                    && self
                        .view
                        .aria(it.index)
                        .is_some_and(|a| a.selected == Some(true))
            };
            let picked = controls.position(picked).filter(|&f| self.usable(f));
            if let Some(f) = picked.filter(|_| typing.is_none()) {
                self.motion.focus = Some(f);
                let i = meta.interactive[f].index;
                self.reveal_box(i, self.view.boxes()[i].rect);
                areas().for_each(|a| self.areas[a].arrive());
            }
        } else if typing.is_some_and(|f| !l.has_box(meta.interactive[f].index)) {
            self.view.action("", None);
            self.sync();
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
        // Or that of the overlay on top, like the arrows in a calendar, but
        // nothing around the overlay.
        let over = self.top_layer().filter(|_| at.is_none());
        let from = over.map_or(0, |l| l.boxes.0);
        let at = at.or(over.map(|l| l.boxes.0 + 1));
        let around = meta.interactive.iter().rev().filter_map(|it| {
            let i = at?;
            let id = it.keys?;
            (it.boxes.0 <= i && i < it.boxes.1 && it.index >= from).then_some((id, it.index))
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
        if key == &Key::Named(NamedKey::Escape) || self.view.editing().is_some() {
            self.shut_tips();
        }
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
            .map(|e| ((e.id, e.item), e.text.clone(), *e.sel, e.readonly));
        let Some((id, text, sel, readonly)) = before else {
            return self.key_down(press, fonts, clipboard);
        };
        self.undo.meet(id, &text, sel);
        if let Some(back) = undoes(&press) {
            if readonly {
                return None;
            }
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
            Key::Named(k) if plain && !editing && self.submenu_key(*k) => return None,
            Key::Named(NamedKey::Tab) if plain && self.move_focus(self.modifiers.shift_key()) => {
                return None;
            }
            Key::Named(
                k @ (NamedKey::ArrowDown
                | NamedKey::ArrowUp
                | NamedKey::ArrowLeft
                | NamedKey::ArrowRight),
            ) if plain && self.open_menu().is_some() && self.menu_step(*k) => return None,
            Key::Named(k @ (NamedKey::Home | NamedKey::End))
                if plain && self.open_menu().is_some() =>
            {
                let items = self.focusable();
                let to = match k {
                    NamedKey::Home => items.first(),
                    _ => items.last(),
                };
                if let Some(&k) = to {
                    self.give_focus(k);
                }
                return None;
            }
            _ if self.open_menu().is_some()
                && !editing
                && press.typed().is_some_and(|t| self.seek(t)) =>
            {
                return None;
            }
            Key::Named(k) if plain && !editing && self.open_menu().is_none() && self.rove(*k) => {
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
