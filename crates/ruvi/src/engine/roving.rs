//! Arrow keys between the items of `role="tablist"`, `radiogroup` and
//! `toolbar`.

use super::*;
use crate::aria::Role;
use winit::keyboard::NamedKey;

impl<V: View> Engine<V> {
    /// Left and Right go to the item beside the focused one, Up and Down in a
    /// group whose items are above each other, Home and End to the first and
    /// last. False if the focus isn't in such a group, or the key is none of
    /// these.
    pub(super) fn rove(&mut self, key: NamedKey) -> bool {
        use NamedKey::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Home};
        let focus = self.motion.focus.filter(|_| self.motion.focus_visible);
        let Some(focus) = focus.filter(|&k| self.usable(k)) else {
            return false;
        };
        let meta = self.view.meta();
        let Some((from, end)) = self.group_of(meta.interactive[focus].index) else {
            return false;
        };
        let items: Vec<usize> = (0..meta.interactive.len())
            .filter(|&k| {
                let it = &meta.interactive[k];
                it.id.is_some() && (from + 1..end).contains(&it.index) && self.usable(k)
            })
            .collect();
        let Some(at) = items.iter().position(|&k| k == focus) else {
            return false;
        };
        let rect = |k: usize| self.view.boxes()[meta.interactive[k].index].rect;
        let upright = items.len() > 1 && {
            let (a, b) = (rect(items[0]), rect(items[1]));
            b[1] >= a[1] + a[3] && b[0] < a[0] + a[2]
        };
        let n = items.len();
        let to = match key {
            ArrowLeft if !upright => (at + n - 1) % n,
            ArrowRight if !upright => (at + 1) % n,
            ArrowUp if upright => (at + n - 1) % n,
            ArrowDown if upright => (at + 1) % n,
            Home => 0,
            End => n - 1,
            _ => return false,
        };
        self.give_focus(items[to]);
        true
    }

    /// The boxes of the innermost such group around box `i`.
    fn group_of(&self, i: usize) -> Option<(usize, usize)> {
        let meta = self.view.meta();
        let groups = meta.aria.iter().rev();
        groups
            .flat_map(|a| {
                let copies = meta.copies(a.index, a.list).into_iter();
                copies.map(|at| (at, at + a.boxes.1 - a.boxes.0))
            })
            .filter(|&(from, end)| from < i && i < end)
            .find(|&(from, _)| {
                let role = self.view.aria(from).and_then(|a| a.role);
                matches!(role, Some(Role::TabList | Role::RadioGroup | Role::Toolbar))
            })
    }
}
