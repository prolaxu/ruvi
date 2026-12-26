//! `<scroll>` areas (their offset, clipping and wheel) and virtual lists,
//! whose rows follow what is on screen.

use super::*;

impl<V: View> Engine<V> {
    /// Sizes each area's scrolling from the last layout.
    pub(super) fn set_area_extents(&mut self) {
        let meta = self.view.meta();
        for (k, a) in meta.scrolls.iter().enumerate() {
            let side = if a.sideways { 2 } else { 3 };
            let long = self.view.boxes().get(a.index).map_or(0.0, |b| b.rect[side]);
            self.areas[k].set_extent(long, self.view.extent(k));
        }
    }

    /// The scroll area under the pointer that can still move by `dy`, up and
    /// down or `sideways`.
    pub(super) fn area_for_wheel(&self, dy: f32, sideways: bool) -> Option<usize> {
        let meta = self.view.meta();
        let all = 0..meta.scrolls.len().min(self.areas.len());
        let on = |&k: &usize| {
            let a = &self.areas[k];
            let index = meta.scrolls[k].index;
            meta.scrolls[k].sideways == sideways
                && self.hit(index, self.cursor)
                && self.reachable(index)
                && a.can_scroll()
                && (dy > 0.0 && a.offset < a.max() || dy < 0.0 && a.offset > 0.0)
        };
        self.topmost(all, |k| meta.scrolls[k].index, on)
    }

    /// The area with this `id`.
    pub(super) fn area_named(&self, id: &str) -> Option<usize> {
        let meta = self.view.meta();
        let mut all = meta.scrolls.iter();
        all.position(|a| meta.box_ids[a.index] == Some(id))
    }

    /// The innermost area at a point of the window that scrolls up and down.
    pub(super) fn area_at(&self, at: (f32, f32)) -> Option<usize> {
        let scrolls = self.view.meta().scrolls;
        let on = |&k: &usize| {
            let a = &scrolls[k];
            !a.sideways && self.hit(a.index, at) && self.reachable(a.index)
        };
        self.topmost(0..scrolls.len(), |k| scrolls[k].index, on)
    }

    /// What Page Up, Page Down, Home and End scroll: the area the focus is
    /// in, else the page, else the biggest area on screen, which is the page
    /// in an app whose bars stay in place.
    pub(super) fn scroll_for_keys(&mut self) -> Option<&mut Scroll> {
        let meta = self.view.meta();
        let focus = self.motion.focus.map(|k| meta.interactive[k].index);
        let around = focus.and_then(|i| {
            let mut areas = self.areas_of(i);
            areas.find(|&k| self.areas[k].can_scroll() && !meta.scrolls[k].sideways)
        });
        let area = match around {
            None if self.scroll.can_scroll() && self.top_layer().is_none_or(|l| !l.fixed) => {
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
            .filter(|&k| !meta.scrolls[k].sideways && self.areas[k].can_scroll())
            .filter(|&k| self.reachable(meta.scrolls[k].index))
            .max_by(|&a, &b| size(a).total_cmp(&size(b)))
    }

    /// Moves each virtual list's window to the rows around what is on
    /// screen. Returns true if one moved (then lay out again, snapping).
    pub(super) fn update_windows(&mut self) -> bool {
        let meta = self.view.meta();
        let mut moved = false;
        for (k, l) in meta.lists.iter().enumerate() {
            if l.pitch <= 0.0 && !l.uneven || l.stride == 0 {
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
            let (vis_top, vis_h) = self.seen_by(l.first_box);
            let (seen, rows) = match self.view.rows(k) {
                Some(all) => {
                    let top = vis_top - (b.rect[1] - all.top(first));
                    let seen = all.at(top);
                    (seen, all.at(top + vis_h) - seen + 1)
                }
                None => {
                    let top = b.rect[1] - first as f32 * l.pitch;
                    let seen = ((vis_top - top) / l.pitch).floor().max(0.0) as usize;
                    (seen, (vis_h / l.pitch).ceil() as usize + 1)
                }
            };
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

    /// What can be seen of what box `i` is in, the window or a scroll area:
    /// where that starts, as the layout counts, and how tall it is.
    fn seen_by(&self, i: usize) -> (f32, f32) {
        let (_, wh) = self.size;
        match self.scrolls_up(i) {
            Some(a) => {
                let r = self.view.boxes()[self.view.meta().scrolls[a].index].rect;
                (r[1] + self.areas.get(a).map_or(0.0, |s| s.offset), r[3])
            }
            None if self.is_fixed(i) => (0.0, wh),
            None => (self.scroll.offset, wh),
        }
    }

    /// The innermost area around box `i` that scrolls up and down.
    fn scrolls_up(&self, i: usize) -> Option<usize> {
        let scrolls = &self.view.meta().scrolls;
        self.areas_of(i).find(|&a| !scrolls[a].sideways)
    }

    /// For each uneven virtual list, the first row seen and where it starts
    /// in the list.
    pub(super) fn first_seen(&self) -> Vec<(usize, usize, f32)> {
        let lists = self.view.meta().lists.iter().enumerate();
        let uneven = lists.filter(|(_, l)| l.uneven && l.stride > 0);
        uneven
            .filter_map(|(k, l)| {
                let (rows, b) = (self.view.rows(k)?, self.view.boxes().get(l.first_box)?);
                let start = b.rect[1] - rows.top(self.view.window(k));
                let row = rows.at(self.seen_by(l.first_box).0 - start);
                (b.rect[2] > 0.0).then(|| (k, row, rows.top(row)))
            })
            .collect()
    }

    /// After a layout that found out how tall some rows are: keeps the rows
    /// that were seen in place, though those above are taller or shorter
    /// than they were taken to be.
    pub(super) fn keep_seen(&mut self, seen: Vec<(usize, usize, f32)>) {
        for (k, row, was) in seen {
            let Some(by) = self.view.rows(k).map(|r| r.top(row) - was) else {
                continue;
            };
            let first = self.view.meta().lists[k].first_box;
            match self.scrolls_up(first) {
                Some(a) => self.areas[a].slide(by),
                None if self.is_fixed(first) => {}
                None => self.scroll.slide(by),
            }
        }
    }

    /// Box `i` got `by` taller: [`Scroll::grew`] for what it scrolls in.
    pub(super) fn keep_place(&mut self, i: usize, by: f32, how: [bool; 2]) -> bool {
        match self.scrolls_up(i) {
            Some(a) => self.areas[a].grew(by, how),
            None => !self.is_fixed(i) && self.scroll.grew(by, how),
        }
    }

    /// Scrolls just enough to show box `i`, laid out at `rect`: the areas it
    /// is in, and the page.
    pub fn reveal_box(&mut self, i: usize, [x, y, w, h]: [f32; 4]) {
        // What stays when the rest scrolls is in view, whatever it is in.
        let held = [false, true].map(|sideways| self.held(i, sideways));
        let own = |k: &usize| {
            let a = &self.view.meta().scrolls[*k];
            held[usize::from(a.sideways)].is_none_or(|h| a.index >= h)
        };
        let areas = self.areas_of(i).filter(own).collect();
        let fixed = held[0].is_some() || self.is_fixed(i);
        self.reveal([x, x + w], [y, y + h], areas, fixed);
    }

    /// What [`crate::reveal`] and [`crate::scroll_to`] asked for, now that how long things are is
    /// known.
    pub(super) fn reveal_asked(&mut self) {
        match self.scroll_next.take() {
            Some((Some(k), y)) => self.areas[k].scroll_to(y),
            Some((None, y)) => self.scroll.scroll_to(y),
            None => {}
        }
        let Some((id, top, bottom)) = self.reveal_next.take() else {
            return;
        };
        if let Some(k) = self.area_named(&id) {
            self.areas[k].reveal(top, bottom);
        }
    }

    /// Scrolls just enough to show label `i`.
    pub fn reveal_text(&mut self, i: usize) {
        let Some(t) = self.view.texts().get(i) else {
            return;
        };
        let (x, y) = (t.x, t.y);
        let (end, bottom) = (x + t.size, y + t.size * 1.3);
        self.reveal_in_text(i, [x, end], [y, bottom]);
    }

    /// Scrolls just enough to show a part of label `i`: from `x[0]` to `x[1]`
    /// and `y[0]` to `y[1]`, where the layout put it.
    pub(super) fn reveal_in_text(&mut self, i: usize, x: [f32; 2], y: [f32; 2]) {
        let meta = self.view.meta();
        // The innermost overlay it is in, and the areas inside that.
        let layer = meta.layers.iter().rev().find(|l| l.has_text(i));
        let mut areas: Vec<usize> = (0..meta.scrolls.len())
            .filter(|&k| {
                let a = &meta.scrolls[k];
                (a.texts.0..a.texts.1).contains(&i) && layer.is_none_or(|l| l.has_box(a.index))
            })
            .collect();
        areas.sort_by_key(|&k| std::cmp::Reverse(meta.scrolls[k].index));
        let holds = |s: &crate::Stay| {
            let long = s.texts.1 - s.texts.0;
            let mut shifts = meta.shifts(s.list).into_iter();
            shifts.any(|(_, t)| (s.texts.0 + t..s.texts.0 + t + long).contains(&i))
        };
        let held = [false, true].map(|sideways| {
            let mut stays = meta.stays.iter();
            stays.find(|s| s.how.holds(sideways) && holds(s))
        });
        areas.retain(|&k| {
            let a = &meta.scrolls[k];
            held[usize::from(a.sideways)].is_none_or(|s| a.index >= s.index)
        });
        let fixed = held[0].is_some() || layer.is_some_and(|l| l.fixed);
        self.reveal(x, y, areas, fixed);
    }

    /// `areas`: innermost first.
    fn reveal(&mut self, x: [f32; 2], y: [f32; 2], areas: Vec<usize>, fixed: bool) {
        let ([mut left, mut right], [mut top, mut bottom]) = (x, y);
        for a in areas {
            let area = &self.view.meta().scrolls[a];
            let r = self.view.boxes()[area.index].rect;
            // Not under what is `sticky` there, if the rest has room for it.
            let under = self.covered(Some(a), [left, right], [top, bottom]);
            let room = self.areas[a].view() / 2.0;
            let under = if under < room { under } else { 0.0 };
            if area.sideways {
                self.areas[a].reveal(left - r[0] - under, right - r[0]);
                (left, right) = (r[0], r[0] + r[2]);
                continue;
            }
            self.areas[a].reveal(top - r[1] - under, bottom - r[1]);
            (top, bottom) = (r[1], r[1] + r[3]);
        }
        if !fixed {
            let under = self.covered(None, [left, right], [top, bottom]);
            let room = self.scroll.view() / 2.0;
            let under = if under < room { under } else { 0.0 };
            self.scroll.reveal(top - under, bottom);
        }
        self.redraw = true;
    }
}
