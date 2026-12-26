//! What is at a point of the window. Every click, hover, drag and wheel goes
//! through here, so scrolling and overlays are accounted for in one place.

use super::*;
use crate::Layer;

impl<V: View> Engine<V> {
    /// Whether overlay `l` is open: its backdrop has a size then.
    pub(super) fn is_open(&self, l: &Layer) -> bool {
        let b = self.view.boxes().get(l.boxes.0);
        b.is_some_and(|b| b.rect[2] > 0.0)
    }

    /// The open overlay on top, which takes all input. Tooltips take none,
    /// and toasts only what is on them.
    pub(super) fn top_layer(&self) -> Option<&'static Layer> {
        let layers = self.view.meta().layers.iter().rev();
        layers
            .filter(|l| l.hover.is_none() && !l.passive)
            .find(|l| self.is_open(l))
    }

    /// The open toasts drawn above `top_layer`, topmost first.
    pub(super) fn toasts(&self) -> impl Iterator<Item = &'static Layer> + '_ {
        let under = self.top_layer().map_or(0, |l| l.boxes.0);
        let layers = self.view.meta().layers.iter().rev();
        layers.filter(move |l| l.passive && l.boxes.0 >= under && self.is_open(l))
    }

    /// The toast at window point `at`, which covers what is under it.
    pub(super) fn toast_at(&self, at: (f32, f32)) -> Option<&'static Layer> {
        self.toasts()
            .find(|l| (l.boxes.0 + 1..l.boxes.1).any(|i| self.hit(i, at)))
    }

    /// Whether input can get to box `i`: it is in the open overlay on top, or
    /// there is none, or it is in a toast; and it isn't part of a tooltip.
    pub(super) fn reachable(&self, i: usize) -> bool {
        (self.top_layer().is_none_or(|l| l.has_box(i)) || self.toasts().any(|l| l.has_box(i)))
            && !self
                .view
                .meta()
                .layers
                .iter()
                .any(|l| l.hover.is_some() && l.has_box(i))
    }

    /// Whether box `i` stays put when the page scrolls.
    pub(super) fn is_fixed(&self, i: usize) -> bool {
        self.view
            .meta()
            .layers
            .iter()
            .any(|l| l.fixed && l.has_box(i))
    }

    /// The topmost box with an id at window point `at`, which is what a click
    /// there reports. The content of an open overlay covers its backdrop, so a
    /// click on a dialog's empty space is not one on the backdrop (which
    /// closes it), except in an auto-close menu.
    pub(super) fn target_at(&self, at: (f32, f32)) -> Target {
        // A click on something disabled is on nothing, not on what is behind.
        let i = self.target_box(at).filter(|&i| !self.is_off(i))?;
        let id = self.view.meta().box_ids[i]?;
        Some((id, self.item_of(i)))
    }

    /// Whether box `i` is disabled.
    pub(super) fn is_off(&self, i: usize) -> bool {
        self.view.off().get(i) == Some(&true)
    }

    /// The last painted of `all` that is `on`; `box_of` is the box of each.
    pub(super) fn topmost(
        &self,
        all: std::ops::Range<usize>,
        box_of: impl Fn(usize) -> usize,
        on: impl Fn(&usize) -> bool,
    ) -> Option<usize> {
        match self.groups.plain() {
            true => all.rev().find(on),
            false => all.filter(on).max_by_key(|&k| self.groups.place(box_of(k))),
        }
    }

    /// The lifted element on top at `at` with a color of its own, which covers
    /// what is under it: its boxes.
    pub(super) fn cover_at(&self, at: (f32, f32)) -> Option<(usize, usize)> {
        let filled = |i: usize| {
            let b = self.view.boxes().get(i);
            b.is_some_and(|b| b.bg_color_start[3].max(b.bg_color_end[3]) > 0.0)
        };
        let lifted = self.groups.lifted();
        lifted
            .filter(|&(i, _)| filled(i) && self.hit(i, at) && self.reachable(i))
            .max_by_key(|&(i, _)| self.groups.place(i))
    }

    /// Whether nothing `cover` is painted over box `i`, unless that is around
    /// it: then what is on it is part of it.
    pub(super) fn uncovered(&self, i: usize, cover: Option<(usize, usize)>) -> bool {
        let Some((from, to)) = cover else {
            return true;
        };
        let around = || {
            let mut all = self.view.meta().interactive.iter();
            all.any(|it| it.index == i && it.boxes.0 <= from && to <= it.boxes.1)
        };
        (from..to).contains(&i) || self.groups.place(i) > self.groups.place(from) || around()
    }

    fn target_box(&self, at: (f32, f32)) -> Option<usize> {
        let meta = self.view.meta();
        // Something always disabled has no id left, but still takes the click.
        let named = |i: usize| {
            let some = meta.box_ids.get(i).is_some_and(|id| id.is_some());
            some || self.is_off(i)
        };
        let cover = self.cover_at(at);
        let on = |i: usize| self.hit(i, at) && self.uncovered(i, cover);
        if let Some(l) = self.toast_at(at) {
            let own = l.boxes.0 + 1..l.boxes.1;
            return self.topmost(own, |i| i, |&i| named(i) && on(i));
        }
        let Some(l) = self.top_layer() else {
            let all = 0..self.view.boxes().len();
            return self.topmost(all, |i| i, |&i| named(i) && on(i) && self.reachable(i));
        };
        let backdrop = l.boxes.0;
        let own = || backdrop + 1..l.boxes.1;
        let there = |i: usize| on(i) && self.reachable(i);
        let found = self.topmost(own(), |i| i, |&i| named(i) && there(i));
        found.or_else(|| {
            let through = l.auto_close || !own().any(there);
            (through && self.hit(backdrop, at) && named(backdrop)).then_some(backdrop)
        })
    }

    /// The topmost interactive element (`Meta::interactive` index) at window
    /// point `at`.
    pub(super) fn interactive_at(&self, at: (f32, f32)) -> Option<usize> {
        let items = self.view.meta().interactive;
        let toast = self.toast_at(at);
        let cover = self.cover_at(at);
        let on = |&k: &usize| {
            let i = items[k].index;
            !items[k].listens()
                && self.hit(i, at)
                && self.uncovered(i, cover)
                && toast.map_or_else(|| self.reachable(i), |l| l.has_box(i))
        };
        let at = self.topmost(0..items.len(), |k| items[k].index, on);
        at.filter(|&k| !self.is_off(items[k].index))
    }

    /// The shape the pointer has at `at`.
    pub(super) fn icon_at(&self, at: (f32, f32), hovered: Option<usize>) -> CursorIcon {
        let meta = self.view.meta();
        let hand = hovered.map(|k| &meta.interactive[k]);
        let hand = hand.filter(|it| it.id.is_some()).map(|it| it.index);
        let cover = match meta.cursors.is_empty() {
            true => None,
            false => self.cover_at(at),
        };
        // The innermost; copies in the rows of a list aren't in each other.
        let own = meta.cursors.iter().flat_map(|c| {
            let copies = meta.copies(c.boxes.0, c.list).into_iter();
            copies.map(|i| (i, c.icon))
        });
        let on = own.filter(|&(i, _)| {
            self.hit(i, at) && self.reachable(i) && self.uncovered(i, cover) && !self.is_off(i)
        });
        let own = on.max_by_key(|&(i, _)| self.groups.place(i));
        match (own, hand) {
            (Some((i, icon)), hand) if hand.is_none_or(|h| h <= i) => icon,
            (_, Some(_)) => CursorIcon::Pointer,
            _ => CursorIcon::Default,
        }
    }

    /// The list item box `index` shows, counting a virtual list's window.
    pub(super) fn item_of(&self, index: usize) -> Option<usize> {
        let meta = self.view.meta();
        let own = meta.slot_of(index);
        let own = own.map(|(list, n)| (meta.row(&self.view, list, n), meta.rows_in(list)));
        // In an overlay of a row, that row counts too.
        let mut layers = meta.layers.iter();
        match layers.rposition(|l| l.rows && l.has_box(index)) {
            None => own.map(|(n, _)| n),
            Some(k) => {
                let (n, of) = own.unwrap_or((0, 1));
                Some(self.view.open_row(k)? * of + n)
            }
        }
    }

    /// Tells the tooltips in the rows of lists which row the pointer is over
    /// the host of. Returns whether one shows another now.
    pub(super) fn point_out_rows(&mut self) -> bool {
        let meta = self.view.meta();
        let mut changed = false;
        for (k, l) in meta.layers.iter().enumerate() {
            let (Some(host), Some(list)) = (l.hover, l.list) else {
                continue;
            };
            let mut copies = meta.copies(host, Some(list)).into_iter();
            let over = copies.find(|&i| self.hit(i, self.cursor) && self.reachable(i));
            let row = over.and_then(|i| self.item_of(i));
            changed |= self.view.set_open_row(k, row);
        }
        changed
    }

    /// Whether tooltip `l` shows: the pointer is over the box it is for.
    pub(super) fn tooltip_shown(&self, l: &Layer) -> bool {
        if l.list.is_some() {
            let mut layers = self.view.meta().layers.iter();
            let k = layers.position(|x| x.boxes == l.boxes);
            return k.is_some_and(|k| self.view.open_row(k).is_some());
        }
        l.hover
            .is_some_and(|host| self.hit(host, self.cursor) && self.reachable(host))
    }

    /// Whether label `i` is not in a tooltip that is closed now.
    pub fn text_open(&self, i: usize) -> bool {
        let layers = self.view.meta().layers;
        layers
            .iter()
            .all(|l| l.hover.is_none() || !l.has_text(i) || self.tooltip_shown(l))
    }
}
