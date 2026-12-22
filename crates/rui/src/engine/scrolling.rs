//! `<scroll>` areas (their offset, clipping and wheel) and virtual lists,
//! whose rows follow what is on screen.

use super::*;

impl<V: View> Engine<V> {
    /// Sizes each area's scrolling from the last layout.
    pub(super) fn set_area_extents(&mut self) {
        let meta = self.view.meta();
        for (k, a) in meta.scrolls.iter().enumerate() {
            let h = self.view.boxes().get(a.index).map_or(0.0, |b| b.rect[3]);
            self.areas[k].set_extent(h, self.view.extent(k));
        }
    }

    /// The scroll area under the pointer that can still move by `dy`.
    pub(super) fn area_for_wheel(&self, dy: f32) -> Option<usize> {
        let meta = self.view.meta();
        (0..meta.scrolls.len().min(self.areas.len()))
            .rev()
            .find(|&k| {
                let a = &self.areas[k];
                let index = meta.scrolls[k].index;
                self.hit(index, self.cursor)
                    && self.reachable(index)
                    && a.can_scroll()
                    && (dy > 0.0 && a.offset < a.max() || dy < 0.0 && a.offset > 0.0)
            })
    }

    /// What Page Up, Page Down, Home and End scroll: the area the focus is
    /// in, else the page, else the biggest area on screen, which is the page
    /// in an app whose bars stay in place.
    pub(super) fn scroll_for_keys(&mut self) -> Option<&mut Scroll> {
        let meta = self.view.meta();
        let focus = self.motion.focus.map(|k| meta.interactive[k].index);
        let around = focus.and_then(|i| {
            let mut areas = self.areas_of(i);
            areas.find(|&k| self.areas[k].can_scroll())
        });
        let area = match around {
            None if self.scroll.can_scroll() && self.top_layer().map_or(true, |l| !l.fixed) => {
                return Some(&mut self.scroll)
            }
            None => self.main_area(),
            found => found,
        };
        area.map(|k| &mut self.areas[k])
    }

    /// The biggest `<scroll>` area that can scroll now.
    fn main_area(&self) -> Option<usize> {
        let meta = self.view.meta();
        let size = |k: usize| {
            let b = self.view.boxes().get(meta.scrolls[k].index);
            b.map_or(0.0, |b| b.rect[2] * b.rect[3])
        };
        (0..self.areas.len())
            .filter(|&k| self.areas[k].can_scroll() && self.reachable(meta.scrolls[k].index))
            .max_by(|&a, &b| size(a).total_cmp(&size(b)))
    }

    /// Moves each virtual list's window to the rows around what is on
    /// screen. Returns true if one moved (then lay out again, snapping).
    pub(super) fn update_windows(&mut self) -> bool {
        let meta = self.view.meta();
        let (_, wh) = self.size;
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
            let (vis_top, vis_h) = match self.areas_of(l.first_box).next() {
                Some(a) => {
                    let r = self.view.boxes()[meta.scrolls[a].index].rect;
                    (r[1] + self.areas.get(a).map_or(0.0, |s| s.offset), r[3])
                }
                None if self.is_fixed(l.first_box) => (0.0, wh),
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

    /// Scrolls just enough to show box `i`, laid out at `rect`: the areas it
    /// is in, and the page.
    pub fn reveal_box(&mut self, i: usize, [_, y, _, h]: [f32; 4]) {
        self.reveal(y, y + h, self.areas_of(i).collect(), self.is_fixed(i));
    }

    /// Scrolls just enough to show label `i`.
    pub fn reveal_text(&mut self, i: usize) {
        let meta = self.view.meta();
        let Some(t) = self.view.texts().get(i) else {
            return;
        };
        let (top, bottom) = (t.y, t.y + t.size * 1.3);
        // The innermost overlay it is in, and the areas inside that.
        let layer = meta.layers.iter().rev().find(|l| l.has_text(i));
        let mut areas: Vec<usize> = (0..meta.scrolls.len())
            .filter(|&k| {
                let a = &meta.scrolls[k];
                (a.texts.0..a.texts.1).contains(&i) && layer.map_or(true, |l| l.has_box(a.index))
            })
            .collect();
        areas.sort_by_key(|&k| std::cmp::Reverse(meta.scrolls[k].index));
        self.reveal(top, bottom, areas, layer.is_some_and(|l| l.fixed));
    }

    /// `areas`: innermost first.
    fn reveal(&mut self, top: f32, bottom: f32, areas: Vec<usize>, fixed: bool) {
        let (mut top, mut bottom) = (top, bottom);
        for a in areas {
            let r = self.view.boxes()[self.view.meta().scrolls[a].index].rect;
            self.areas[a].reveal(top - r[1], bottom - r[1]);
            (top, bottom) = (r[1], r[1] + r[3]);
        }
        if !fixed {
            self.scroll.reveal(top, bottom);
        }
        self.redraw = true;
    }
}
