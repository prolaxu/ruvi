//! The pointer: what is under it, hover, tooltips and dragging.

use super::*;

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Runner<V, F> {
    /// The topmost box with an id at window point (x, y).
    pub(super) fn target_at(&self, (x, y): (f32, f32)) -> Target {
        let y = y + self.scroll.offset;
        let boxes = self.view.boxes();
        let meta = self.view.meta();
        (0..boxes.len())
            .rev()
            .filter(|&i| self.box_hit(i, x, y))
            .find_map(|i| {
                meta.box_ids
                    .get(i)
                    .copied()
                    .flatten()
                    .map(|id| (id, self.item_of(i)))
            })
    }

    /// Whether box `i` is under page point (x, y) (layout coordinates):
    /// inside a scroll area, only where the area shows it.
    pub(super) fn box_hit(&self, i: usize, x: f32, y: f32) -> bool {
        let boxes = self.view.boxes();
        let Some(b) = boxes.get(i) else { return false };
        match self.area_of(i) {
            None => b.bounds().contains(x, y),
            Some(k) => {
                let area = boxes[self.view.meta().scrolls[k].index].bounds();
                let off = self.areas.get(k).map_or(0.0, |a| a.offset);
                area.contains(x, y) && b.bounds().contains(x, y + off)
            }
        }
    }

    /// The list item box `index` shows, counting a virtual list's window.
    pub(super) fn item_of(&self, index: usize) -> Option<usize> {
        let (list, slot) = self.view.meta().slot_of(index)?;
        Some(slot + self.view.window(list))
    }

    /// The topmost interactive element at window point (x, y).
    pub(super) fn interactive_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        let boxes = self.view.boxes();
        let meta = self.view.meta();
        // An open overlay (its backdrop has a size) takes every click.
        for l in meta.layers.iter().rev() {
            let open = boxes.get(l.boxes.0).is_some_and(|b| b.rect[2] > 0.0);
            if !open {
                continue;
            }
            let y = if l.fixed { y } else { y + self.scroll.offset };
            return (0..meta.interactive.len()).rev().find(|&k| {
                let i = meta.interactive[k].index;
                (l.boxes.0..l.boxes.1).contains(&i) && self.box_hit(i, x, y)
            });
        }
        let y = y + self.scroll.offset;
        (0..meta.interactive.len())
            .rev()
            .find(|&k| self.box_hit(meta.interactive[k].index, x, y))
    }

    /// Reports the pointer's place across the box being dragged.
    pub(super) fn drag_to(&mut self) {
        let Some(k) = self.dragging else { return };
        let meta = self.view.meta();
        let it = &meta.interactive[k];
        let Some(id) = it.id else { return };
        // Where it is drawn now: after page and area scrolling.
        let Some(b) = self.frame_boxes.get(it.index) else {
            return;
        };
        let y = self.cursor.1;
        let [bx, by, bw, bh] = b.rect;
        let fx = ((self.cursor.0 - bx) / bw.max(1.0)).clamp(0.0, 1.0);
        let fy = ((y - by) / bh.max(1.0)).clamp(0.0, 1.0);
        let item = self.item_of(it.index);
        if self.view.drag(id, fx, fy, item) {
            self.view.sync();
            if self.view.dirty() {
                self.request_redraw();
            }
        }
    }

    /// Tooltips the pointer is not over are not drawn.
    pub(super) fn hide_tooltips(&mut self) {
        let meta = self.view.meta();
        for l in meta.layers {
            if l.hovered(self.view.boxes(), self.cursor, self.scroll.offset) {
                continue;
            }
            for b in self
                .frame_boxes
                .get_mut(l.boxes.0..l.boxes.1)
                .into_iter()
                .flatten()
            {
                b.rect = [0.0; 4];
            }
            for t in self
                .frame_texts
                .get_mut(l.texts.0..l.texts.1)
                .into_iter()
                .flatten()
            {
                t.clip = Some(crate::Rect::default());
            }
        }
    }

    pub(super) fn update_hover(&mut self, event_loop: &ActiveEventLoop) {
        // Tooltips come and go with the pointer.
        let meta = self.view.meta();
        let tips = meta
            .layers
            .iter()
            .filter(|l| l.hover.is_some())
            .fold(0u64, |acc, l| {
                acc << 1 | u64::from(l.hovered(self.view.boxes(), self.cursor, self.scroll.offset))
            });
        if tips != self.tips {
            self.tips = tips;
            self.request_redraw();
        }
        let hovered = self.interactive_at(self.cursor);
        if hovered != self.motion.hovered {
            self.motion.hovered = hovered;
            self.request_redraw();
        }
        let meta = self.view.meta();
        let pointer = hovered.is_some_and(|k| meta.interactive[k].id.is_some());
        if pointer != self.pointer {
            self.pointer = pointer;
            if let Some(r) = &self.renderer {
                r.window().set_cursor(if pointer {
                    CursorIcon::Pointer
                } else {
                    CursorIcon::Default
                });
            }
        }
        let target = self.target_at(self.cursor);
        if target != self.hover {
            self.hover = target;
            self.dispatch(
                event_loop,
                Event::Hover {
                    target: target.map(|t| t.0),
                    item: target.and_then(|t| t.1),
                },
            );
        }
    }
}
