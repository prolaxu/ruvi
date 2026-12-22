//! The keyboard: Tab focus (kept inside an open dialog), Enter and Space,
//! Esc and scrolling keys.

use super::*;

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Runner<V, F> {
    /// Tab and Shift+Tab move focus between interactive elements with an id.
    /// Tab: the next (or previous) focusable element in document order.
    /// While a dialog or menu is open, only its own elements. A text box
    /// gets the keyboard as soon as it gets the focus.
    pub(super) fn move_focus(&mut self, back: bool) -> bool {
        let meta = self.view.meta();
        let boxes = self.view.boxes();
        let trap =
            meta.layers.iter().rev().find(|l| {
                l.hover.is_none() && boxes.get(l.boxes.0).is_some_and(|b| b.rect[2] > 0.0)
            });
        // Skip hidden list slots and closed overlays, which have no size.
        let focusable: Vec<usize> = (0..meta.interactive.len())
            .filter(|&k| meta.interactive[k].id.is_some())
            .filter(|&k| {
                let i = meta.interactive[k].index;
                trap.map_or(true, |l| (l.boxes.0..l.boxes.1).contains(&i))
                    && boxes
                        .get(i)
                        .is_some_and(|b| b.rect[2] > 0.0 && b.rect[3] > 0.0)
            })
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
        let fixed = meta
            .layers
            .iter()
            .any(|l| l.fixed && (l.boxes.0..l.boxes.1).contains(&it.index));
        let index = it.index;
        if let Some(a) = self.area_of(index) {
            let boxes = self.view.boxes();
            let (b, area) = (boxes[index].rect, boxes[meta.scrolls[a].index].rect);
            if let Some(s) = self.areas.get_mut(a) {
                s.reveal(b[1] - area[1], b[1] + b[3] - area[1]);
            }
            if !fixed {
                self.scroll.reveal(area[1], area[1] + area[3]);
            }
        } else if let Some(b) = self.view.boxes().get(index).filter(|_| !fixed) {
            self.scroll.reveal(b.rect[1], b.rect[1] + b.rect[3]);
        }
        self.request_redraw();
        true
    }

    pub(super) fn key(&mut self, event_loop: &ActiveEventLoop, key: &Key, text: Option<&str>) {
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
            return;
        }
        if editing && self.edit_key(&press) {
            self.view.sync();
            self.request_redraw();
            return;
        }
        if self.view.key(&press) {
            self.view.sync();
            if editing || self.view.dirty() {
                self.request_redraw();
            }
            return;
        }
        let plain = !self.modifiers.control_key()
            && !self.modifiers.alt_key()
            && !self.modifiers.super_key();
        match key {
            Key::Named(NamedKey::Tab) if plain && self.move_focus(self.modifiers.shift_key()) => {
                return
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
                self.request_redraw();
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) if plain && self.motion.focus_visible => {
                if let Some(k) = self.motion.focus {
                    let meta = self.view.meta();
                    let it = &meta.interactive[k];
                    self.motion.tap(meta, k);
                    self.request_redraw();
                    let r = self.view.boxes()[it.index].rect;
                    let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 - self.scroll.offset);
                    let item = self.item_of(it.index);
                    self.dispatch(
                        event_loop,
                        Event::Click {
                            x,
                            y,
                            target: it.id,
                            item,
                        },
                    );
                    return;
                }
            }
            Key::Named(NamedKey::Escape) if self.motion.focus_visible => {
                // First Escape only hides the focus ring.
                self.motion.focus_visible = false;
                self.request_redraw();
                return;
            }
            _ => {}
        }
        let modifiers = self.modifiers;
        self.dispatch(
            event_loop,
            Event::Key {
                key,
                text,
                modifiers,
            },
        );
    }
}
