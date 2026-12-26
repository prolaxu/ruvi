//! The pointer: hover, tooltips, presses, dragging and the wheel.

use super::*;
use crate::edit;
use std::time::Duration;

impl<V: View> Engine<V> {
    /// The pointer moved to window point `at`.
    pub fn pointer_moved(
        &mut self,
        at: (f32, f32),
        fonts: &mut dyn Fonts,
    ) -> Option<Event<'static>> {
        self.cursor = at;
        self.outside = false;
        self.find_lost();
        self.drag_to(false, false);
        if self.selecting && self.pressing {
            if let Some(c) = self.text_hit(fonts) {
                if let Some(e) = self.view.editing() {
                    e.sel.caret = c;
                }
                self.redraw = true;
            }
        }
        self.update_hover()
    }

    /// The pointer left the window.
    pub fn pointer_left(&mut self) -> Option<Event<'static>> {
        if self.pressing {
            // A drag stays where it is until the button is up.
            self.outside = true;
            return None;
        }
        self.cursor = NOWHERE;
        self.update_hover()
    }

    /// The main button went down.
    pub fn pointer_pressed(&mut self, now: Instant, fonts: &mut dyn Fonts) {
        self.redraw = true;
        self.pressing = true;
        self.press_target = self.target_at(self.cursor);
        self.motion.focus_visible = false;
        let Some(k) = self.interactive_at(self.cursor) else {
            return;
        };
        let meta = self.view.meta();
        let it = &meta.interactive[k];
        self.motion.press(meta, k, self.across(it.index));
        if it.id.is_some() {
            self.motion.focus = Some(k);
        }
        if it.drag {
            self.dragging = Some(k);
            self.drag_from = self.cursor;
            self.drag_to(true, false);
        }
        if it.edit {
            self.press_text(k, now, fonts);
        }
    }

    /// The main button went up: a click, if it is still where it went down.
    pub fn pointer_released(&mut self) -> Option<Event<'static>> {
        self.redraw = true;
        self.drag_to(false, true);
        self.dragging = None;
        self.selecting = false;
        self.motion.release();
        if !std::mem::take(&mut self.pressing) {
            return None;
        }
        if std::mem::take(&mut self.outside) {
            return self.pointer_left();
        }
        let target = self.target_at(self.cursor);
        if target != self.press_target {
            return None;
        }
        let (x, y) = self.cursor;
        Some(Event::Click {
            x,
            y,
            target: target.map(|t| t.0),
            item: target.and_then(|t| t.1),
        })
    }

    /// The right button went down: runs the `@contextmenu` of what is there,
    /// the innermost that has one. Returns true if something did.
    pub fn context_pressed(&mut self) -> bool {
        let meta = self.view.meta();
        let toast = self.toast_at(self.cursor);
        let items = meta.interactive;
        let on = |&k: &usize| {
            let it = &items[k];
            it.context.is_some()
                && self.hit(it.index, self.cursor)
                && toast.map_or_else(|| self.reachable(it.index), |l| l.has_box(it.index))
        };
        let found = self.topmost(0..items.len(), |k| items[k].index, on);
        let found = found.map(|k| &items[k]);
        let Some((id, index)) = found.and_then(|it| Some((it.context?, it.index))) else {
            return false;
        };
        self.view.set_pointer([self.cursor.0, self.cursor.1]);
        self.replace = true;
        let ran = self.view.context(id, self.item_of(index));
        self.sync();
        ran
    }

    /// The wheel turned sideways, or with Shift held.
    pub fn wheel_sideways(&mut self, dx: f32) {
        let area = self.area_for_wheel(dx, true);
        if self.wheel_used((dx, 0.0), area) {
            return;
        }
        if let Some(k) = area {
            self.areas[k].scroll_by(dx);
            self.redraw = true;
        }
    }

    /// The wheel turned by `dy` logical pixels: scrolls the area under the
    /// pointer, or the page unless a dialog is over it.
    pub fn wheel(&mut self, dy: f32) {
        let area = self.area_for_wheel(dy, false);
        if self.wheel_used((0.0, dy), area) {
            return;
        }
        if let Some(k) = area {
            self.areas[k].scroll_by(dy);
        } else if self.top_layer().is_none_or(|l| !l.fixed) && self.scroll.can_scroll() {
            self.scroll.scroll_by(dy);
        } else {
            return;
        }
        self.redraw = true;
    }

    /// Gives the wheel to the innermost `@wheel` under the pointer that has a
    /// use for it, unless `area`, which would scroll, is in there.
    fn wheel_used(&mut self, (x, y): (f32, f32), area: Option<usize>) -> bool {
        if self.watch.len() == 0 || (x, y) == (0.0, 0.0) {
            return false;
        }
        let meta = self.view.meta();
        let area = area.map(|k| self.groups.place(meta.scrolls[k].index));
        let mut on: Vec<_> = (0..self.watch.len())
            .map(|k| self.watch.place(k))
            .filter(|&(w, i)| {
                meta.watches[w].what == crate::Watches::Wheel
                    && self.hit(i, self.cursor)
                    && self.reachable(i)
                    && !self.is_off(i)
                    && area.is_none_or(|a| self.groups.place(i) >= a)
            })
            .collect();
        on.sort_by_key(|&(_, i)| std::cmp::Reverse(self.groups.place(i)));
        let focus = self.typing_in().or(self.motion.focus);
        let focus = focus.map(|k| meta.interactive[k].index);
        for (w, i) in on {
            let w = &meta.watches[w];
            let ev = crate::Notice {
                x,
                y,
                visible: focus.is_some_and(|f| (i..i + w.end - w.index).contains(&f)),
                ..Default::default()
            };
            if self.view.notice(w.id, &ev, self.item_of(i)) {
                self.sync();
                self.redraw = true;
                return true;
            }
        }
        false
    }

    /// Checks again what is under a still cursor, if content moved.
    pub fn hover_after_frame(&mut self) -> Option<Event<'static>> {
        std::mem::take(&mut self.hover_dirty).then(|| self.update_hover())?
    }

    /// Where the pointer is across box `index` as drawn, 0 to 1 each way.
    fn across(&self, index: usize) -> (f32, f32) {
        let [x, y, w, h] = self.frame.boxes.get(index).map_or([0.0; 4], |b| b.rect);
        (
            ((self.cursor.0 - x) / w.max(1.0)).clamp(0.0, 1.0),
            ((self.cursor.1 - y) / h.max(1.0)).clamp(0.0, 1.0),
        )
    }

    /// Reports the pointer's place across the box being dragged, or its parent.
    pub(super) fn drag_to(&mut self, start: bool, end: bool) {
        let Some(k) = self.dragging else { return };
        let it = &self.view.meta().interactive[k];
        let Some(id) = it.id else { return };
        let (x, y) = self.across(it.index - it.drag_back);
        let from = std::mem::replace(&mut self.drag_from, self.cursor);
        let ev = crate::Drag {
            x,
            y,
            dx: self.cursor.0 - from.0,
            dy: self.cursor.1 - from.1,
            start,
            end,
            set: false,
        };
        if self.view.drag(id, ev, self.item_of(it.index)) {
            self.sync();
        }
    }

    /// Tooltips the pointer is not over are not drawn.
    pub(super) fn hide_tooltips(&mut self) {
        for l in self.view.meta().layers {
            if l.hover.is_none() || self.tooltip_shown(l) {
                continue;
            }
            let boxes = self.frame.boxes.get_mut(l.boxes.0..l.boxes.1);
            for b in boxes.into_iter().flatten() {
                b.rect = [0.0; 4];
            }
            let texts = self.frame.texts.get_mut(l.texts.0..l.texts.1);
            for t in texts.into_iter().flatten() {
                t.clip = Some(crate::Rect::default());
            }
        }
    }

    fn update_hover(&mut self) -> Option<Event<'static>> {
        let meta = self.view.meta();
        // Tooltips come and go with the pointer.
        if self.point_out_rows() {
            (self.replace, self.redraw) = (true, true);
        }
        let tips = meta
            .layers
            .iter()
            .filter(|l| l.hover.is_some())
            .fold(0u64, |all, l| {
                // There can be more than 64.
                all.wrapping_mul(31) + 1 + u64::from(self.tooltip_shown(l))
            });
        let hovered = self.interactive_at(self.cursor);
        // One that opens goes where there is room now.
        self.replace |= tips != self.tips;
        self.redraw |= tips != self.tips || hovered != self.motion.hovered;
        self.tips = tips;
        self.motion.hovered = hovered;
        if self.dragging.is_none() {
            self.icon = self.icon_at(self.cursor, hovered);
        }
        self.redraw |= !self.pointer_told();
        let target = self.target_at(self.cursor);
        if target == self.hover {
            return None;
        }
        self.hover = target;
        Some(Event::Hover {
            target: target.map(|t| t.0),
            item: target.and_then(|t| t.1),
        })
    }

    /// A press on text box `k`: focus it and put the caret under the
    /// pointer (Shift extends the selection; a double-click takes a word).
    fn press_text(&mut self, k: usize, now: Instant, fonts: &mut dyn Fonts) {
        let it = &self.view.meta().interactive[k];
        if let Some(id) = it.id {
            self.view.action(id, self.item_of(it.index));
        }
        self.selecting = true;
        let double = self.last_press.is_some_and(|(t, (x, y))| {
            now - t < Duration::from_millis(400)
                && (x - self.cursor.0).abs() < 4.0
                && (y - self.cursor.1).abs() < 4.0
        });
        self.last_press = Some((now, self.cursor));
        let hit = self.text_hit(fonts);
        let shift = self.modifiers.shift_key();
        if let (Some(c), Some(e)) = (hit, self.view.editing()) {
            if double {
                let word = edit::word_at(&e.shown(), c);
                *e.sel = word;
            } else {
                e.sel.caret = c;
                if !shift {
                    e.sel.anchor = c;
                }
            }
        }
    }

    /// The character gap under the pointer in the focused text box's label.
    fn text_hit(&mut self, fonts: &mut dyn Fonts) -> Option<usize> {
        let label = self.view.editing()?.label?;
        let t = self.frame.texts.get(label)?;
        let g = fonts.geometry(t);
        Some(g.hit(self.cursor.0 - t.x, self.cursor.1 - t.y))
    }
}
