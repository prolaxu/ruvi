//! Text fields: placing the caret by mouse, editing keys with the clipboard,
//! and drawing the caret and selection.

use super::*;

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Runner<V, F> {
    /// A press on text box `k`: focus it and put the caret under the
    /// pointer (Shift extends the selection; a double-click takes a word).
    pub(super) fn press_text(&mut self, k: usize) {
        let meta = self.view.meta();
        let it = &meta.interactive[k];
        if let Some(id) = it.id {
            let item = self.item_of(it.index);
            self.view.action(id, item);
        }
        self.selecting = true;
        let now = Instant::now();
        let double = self.last_press.is_some_and(|(t, (x, y))| {
            now - t < Duration::from_millis(400)
                && (x - self.cursor.0).abs() < 4.0
                && (y - self.cursor.1).abs() < 4.0
        });
        self.last_press = Some((now, self.cursor));
        let hit = self.text_hit();
        let shift = self.modifiers.shift_key();
        if let (Some(c), Some(e)) = (hit, self.view.editing()) {
            if double {
                *e.sel = crate::edit::word_at(e.text, c);
            } else {
                e.sel.caret = c;
                if !shift {
                    e.sel.anchor = c;
                }
            }
        }
    }

    /// The character gap under the pointer in the focused text box's label.
    pub(super) fn text_hit(&mut self) -> Option<usize> {
        let label = self.view.editing()?.label?;
        let t = self.frame_texts.get(label)?.clone();
        let g = self.renderer.as_mut()?.text_geometry(&t);
        Some(g.hit(self.cursor.0 - t.x, self.cursor.1 - t.y))
    }

    /// Keys the text box needs the layout or the system for: copy, cut and
    /// paste, and Up/Down/Home/End along wrapped lines. The rest go to the
    /// generated `key`.
    pub(super) fn edit_key(&mut self, key: &crate::KeyPress) -> bool {
        use crate::edit;
        let copy = key.ctrl_char('c') || key.ctrl_char('x');
        if copy {
            let Some(e) = self.view.editing() else {
                return false;
            };
            let text = edit::selected(e.text, e.sel).to_string();
            if text.is_empty() {
                return true;
            }
            if self.clipboard.is_none() {
                self.clipboard = arboard::Clipboard::new().ok();
            }
            if let Some(c) = &mut self.clipboard {
                let _ = c.set_text(text);
            }
            if key.ctrl_char('x') {
                if let Some(e) = self.view.editing() {
                    edit::insert(e.text, e.sel, "", e.max, e.multiline);
                }
                self.view.edited();
            }
            return true;
        }
        if key.ctrl_char('v') {
            if self.clipboard.is_none() {
                self.clipboard = arboard::Clipboard::new().ok();
            }
            let pasted = self.clipboard.as_mut().and_then(|c| c.get_text().ok());
            let changed = match (pasted, self.view.editing()) {
                (Some(p), Some(e)) => edit::insert(e.text, e.sel, &p, e.max, e.multiline),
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
        let Some(t) = self.frame_texts.get(label).cloned() else {
            return false;
        };
        if !multiline && (vertical || t.wrap == 0.0) {
            return false;
        }
        let Some(r) = self.renderer.as_mut() else {
            return false;
        };
        let g = r.text_geometry(&t);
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

    /// Draws the focused text box's caret and selection, and scrolls a
    /// one-line text that is wider than its box to keep the caret in view.
    pub(super) fn place_caret(&mut self) {
        let found = self
            .view
            .editing()
            .and_then(|e| Some((e.label?, *e.sel, e.multiline)));
        let Some(r) = self.renderer.as_mut() else {
            return;
        };
        let Some((l, sel, multiline)) = found.filter(|f| f.0 < self.frame_texts.len()) else {
            if self.marks {
                r.set_marks(Vec::new(), false);
                self.marks = false;
            }
            self.hscroll = (None, 0.0);
            return;
        };
        if self.hscroll.0 != Some(l) {
            self.hscroll = (Some(l), 0.0);
        }
        let g = r.text_geometry(&self.frame_texts[l]);
        let t = &mut self.frame_texts[l];
        let (cx, cy, ch) = g.caret(sel.caret);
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
        let clip = t.clip.map_or([0.0; 4], |c| [c.x, c.y, c.w, c.h]);
        let mark = |rect: [f32; 4], color: [f32; 4], radius: f32| BoxInstance {
            rect,
            bg_color_start: color,
            bg_color_end: color,
            style: [radius, 0.0, 0.0, 0.0],
            clip,
            ..Default::default()
        };
        let mut marks = Vec::new();
        let (a, b) = sel.range();
        let mut tint = t.color;
        tint[3] *= 0.28;
        for [x, y, w, h] in g.rects(a, b) {
            marks.push(mark([t.x + x, t.y + y, w, h], tint, 2.0));
        }
        let lh = ch * 0.82;
        marks.push(mark(
            [t.x + cx - 0.75, t.y + cy + (ch - lh) / 2.0, 1.5, lh],
            t.color,
            0.75,
        ));
        let top = self
            .view
            .meta()
            .layers
            .iter()
            .any(|ly| (ly.texts.0..ly.texts.1).contains(&l));
        r.set_marks(marks, top);
        self.marks = true;
    }
}
