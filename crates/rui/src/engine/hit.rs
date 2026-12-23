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

    fn target_box(&self, at: (f32, f32)) -> Option<usize> {
        let meta = self.view.meta();
        // Something always disabled has no id left, but still takes the click.
        let id_of = |i: usize| {
            let some = meta.box_ids.get(i).is_some_and(|id| id.is_some());
            (some || self.is_off(i)).then_some(i)
        };
        if let Some(l) = self.toast_at(at) {
            return (l.boxes.0 + 1..l.boxes.1)
                .rev()
                .filter(|&i| self.hit(i, at))
                .find_map(id_of);
        }
        let Some(l) = self.top_layer() else {
            return (0..self.view.boxes().len())
                .rev()
                .filter(|&i| self.hit(i, at) && self.reachable(i))
                .find_map(id_of);
        };
        let backdrop = l.boxes.0;
        let mut covered = false;
        (backdrop + 1..l.boxes.1)
            .rev()
            .filter(|&i| self.hit(i, at) && self.reachable(i))
            .inspect(|_| covered = true)
            .find_map(id_of)
            .or_else(|| {
                let through = !covered || l.auto_close;
                (through && self.hit(backdrop, at)).then(|| id_of(backdrop))?
            })
    }

    /// The topmost interactive element (`Meta::interactive` index) at window
    /// point `at`.
    pub(super) fn interactive_at(&self, at: (f32, f32)) -> Option<usize> {
        let items = self.view.meta().interactive;
        let toast = self.toast_at(at);
        let at = (0..items.len()).rev().find(|&k| {
            let i = items[k].index;
            !items[k].listens()
                && self.hit(i, at)
                && toast.map_or_else(|| self.reachable(i), |l| l.has_box(i))
        });
        at.filter(|&k| !self.is_off(items[k].index))
    }

    /// The list item box `index` shows, counting a virtual list's window.
    pub(super) fn item_of(&self, index: usize) -> Option<usize> {
        let (list, slot) = self.view.meta().slot_of(index)?;
        let l = &self.view.meta().lists[list];
        Some(match l.parent {
            // Rows of cells: the row is what the window counts.
            Some(rows) => slot + self.view.window(rows) * l.max,
            None => slot + self.view.window(list),
        })
    }

    /// Whether tooltip `l` shows: the pointer is over the box it is for.
    pub(super) fn tooltip_shown(&self, l: &Layer) -> bool {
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
