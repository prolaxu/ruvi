//! `<scroll>` areas (their offset, clipping and wheel) and virtual lists,
//! whose rows follow what is on screen.

use super::*;

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Runner<V, F> {
    /// Sizes each area's scrolling from the last layout.
    pub(super) fn set_area_extents(&mut self) {
        let meta = self.view.meta();
        if self.areas.len() != meta.scrolls.len() {
            self.areas = meta
                .scrolls
                .iter()
                .map(|_| {
                    let mut s = Scroll::default();
                    s.reduced = self.scroll.reduced;
                    s
                })
                .collect();
        }
        for (k, a) in meta.scrolls.iter().enumerate() {
            let h = self.view.boxes().get(a.index).map_or(0.0, |b| b.rect[3]);
            self.areas[k].set_extent(h, self.view.extent(k));
        }
    }

    /// Scrolls and clips each area's content in this frame.
    pub(super) fn apply_areas(&mut self) {
        let meta = self.view.meta();
        for (k, a) in meta.scrolls.iter().enumerate() {
            let Some(b) = self.frame_boxes.get(a.index) else {
                continue;
            };
            if b.rect[2] <= 0.0 || b.rect[3] <= 0.0 {
                continue;
            }
            let (rect, radius) = (b.rect, b.style[0]);
            self.areas[k].apply_area(
                rect,
                radius,
                &mut self.frame_boxes,
                &mut self.frame_texts,
                a.boxes,
                a.texts,
            );
        }
    }

    /// The scroll area under the pointer that can still move by `dy`.
    pub(super) fn area_for_wheel(&self, dy: f32) -> Option<usize> {
        let meta = self.view.meta();
        (0..meta.scrolls.len().min(self.areas.len()))
            .rev()
            .find(|&k| {
                let a = &self.areas[k];
                let inside = self
                    .frame_boxes
                    .get(meta.scrolls[k].index)
                    .is_some_and(|b| b.bounds().contains(self.cursor.0, self.cursor.1));
                inside
                    && a.can_scroll()
                    && (dy > 0.0 && a.offset < a.max() || dy < 0.0 && a.offset > 0.0)
            })
    }

    /// The area box `i` scrolls in.
    pub(super) fn area_of(&self, i: usize) -> Option<usize> {
        self.view
            .meta()
            .scrolls
            .iter()
            .position(|a| (a.boxes.0..a.boxes.1).contains(&i))
    }

    /// Moves each virtual list's window to the rows around what is on
    /// screen. Returns true if one moved (then lay out again, snapping).
    pub(super) fn update_windows(&mut self) -> bool {
        let meta = self.view.meta();
        let Some(r) = &self.renderer else {
            return false;
        };
        let (_, wh) = r.size();
        let mut moved = false;
        for (k, l) in meta.lists.iter().enumerate() {
            if l.pitch <= 0.0 || l.stride == 0 {
                continue;
            }
            let first = self.view.window(k);
            // Where the list starts: its first slot, less the rows above it.
            let Some(b) = self.view.boxes().get(l.first_box) else {
                continue;
            };
            if b.rect[2] <= 0.0 {
                // The window is past the end (the list got shorter).
                if first > 0 {
                    moved |= self.view.set_window(k, 0);
                }
                continue;
            }
            let top = b.rect[1] - first as f32 * l.pitch;
            // What is visible: the window, or the scroll area it is in.
            let (vis_top, vis_h) = match self.area_of(l.first_box) {
                Some(a) => {
                    let r = self.view.boxes()[meta.scrolls[a].index].rect;
                    (r[1] + self.areas.get(a).map_or(0.0, |s| s.offset), r[3])
                }
                None => (self.scroll.offset, wh),
            };
            let seen = ((vis_top - top) / l.pitch).floor().max(0.0) as usize;
            let rows = (vis_h / l.pitch).ceil() as usize + 1;
            // Keep a margin of rows above and below; move in steps of 8.
            let spare = l.max.saturating_sub(rows) / 2;
            let inside = seen >= first && seen + rows <= first + l.max;
            let edge =
                seen < first + spare / 2 && first > 0 || seen + rows > first + l.max - spare / 2;
            if !inside || edge {
                let want = seen.saturating_sub(spare) / 8 * 8;
                moved |= self.view.set_window(k, want);
            }
        }
        moved
    }
}
