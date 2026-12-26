//! The menu of a menu's item: `<overlay submenu>`. It opens when the pointer
//! rests on the item, with a click, or with the right arrow, and the menus
//! around it stay in use. On the way from the item to its menu the pointer
//! may cross other items.

use super::*;
use crate::Layer;
use std::time::Duration;
use winit::keyboard::NamedKey;

/// How long the pointer rests on an item before its menu opens, or before
/// another item's closes.
const REST: Duration = Duration::from_millis(180);
/// And how long while it was on its way to the open one.
const AIMED: Duration = Duration::from_millis(400);

/// Submenu `layer`, for the item that is box `host`.
type Opens = (usize, usize);

/// What the pointer waits for.
#[derive(Default)]
pub(super) struct Waiting {
    /// The submenu that is to be open, or `None` for no other, and when.
    next: Option<(Option<Opens>, Instant)>,
    /// The pointer goes towards the open one.
    aims: bool,
}

/// Whether `p` is in the triangle `a`, `b`, `c`.
fn within(p: (f32, f32), [a, b, c]: [(f32, f32); 3]) -> bool {
    let side = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let all = [side(a, b), side(b, c), side(c, a)];
    all.iter().all(|s| *s >= 0.0) || all.iter().all(|s| *s <= 0.0)
}

impl<V: View> Engine<V> {
    /// The innermost overlay that box `i` is in.
    pub(super) fn innermost_layer(&self, i: usize) -> Option<&'static Layer> {
        let mut layers = self.view.meta().layers.iter();
        layers.rfind(|l| l.has_box(i))
    }

    /// The overlay that takes all input: that on top, or the menu that the
    /// open submenus belong to.
    pub(super) fn menu_base(&self) -> Option<&'static Layer> {
        let mut l = self.top_layer()?;
        while l.submenu {
            let Some(around) = self.innermost_layer(l.host.0) else {
                break;
            };
            l = around;
        }
        Some(l)
    }

    /// Where the content of `l` is.
    fn shown(&self, l: &Layer) -> [f32; 4] {
        let first = self.view.boxes().get(l.boxes.0 + 1);
        first.map_or([0.0; 4], |b| b.rect)
    }

    /// The open menu at window point `at`: a submenu, or one around it.
    pub(super) fn menu_at(&self, at: (f32, f32)) -> Option<&'static Layer> {
        let mut l = self.top_layer()?;
        loop {
            if self.hit(l.boxes.0 + 1, at) {
                return Some(l);
            }
            l = self.innermost_layer(l.host.0).filter(|_| l.submenu)?;
        }
    }

    /// The submenus (`Meta::layers` indices) that are open.
    fn open_submenus(&self) -> impl Iterator<Item = usize> + '_ {
        let layers = self.view.meta().layers.iter().enumerate();
        let open = layers.filter(|(_, l)| l.submenu && self.is_open(l));
        open.map(|(k, _)| k)
    }

    /// The submenu of the item that is box `i`, if it has one.
    fn submenu_of(&self, i: usize) -> Option<usize> {
        let meta = self.view.meta();
        let mut layers = meta.layers.iter();
        let home = meta.home(i).0;
        layers.position(|l| l.submenu && l.host.0 == home)
    }

    /// Whether submenu `k` is open for the item that is box `host`.
    fn open_for(&self, (k, host): Opens) -> bool {
        let l = &self.view.meta().layers[k];
        self.is_open(l) && (!l.rows || self.view.open_row(k) == self.item_of(host))
    }

    /// The item with a submenu that is at the pointer, in menu `l`.
    fn opens_at(&self, l: &'static Layer) -> Option<Opens> {
        let meta = self.view.meta();
        meta.layers.iter().enumerate().find_map(|(k, s)| {
            if !s.submenu || self.innermost_layer(s.host.0) != Some(l) {
                return None;
            }
            let mut copies = meta.copies(s.host.0, s.list).into_iter();
            let host = copies.find(|&i| self.hit(i, self.cursor) && !self.is_off(i));
            host.map(|i| (k, i))
        })
    }

    /// The pointer goes to `at`: whether that is towards an open submenu.
    pub(super) fn aim_at_submenu(&mut self, at: (f32, f32)) {
        let from = self.cursor;
        let Some(l) = self.top_layer().filter(|l| l.submenu) else {
            return;
        };
        if from == at {
            return;
        }
        let [x, y, w, h] = self.shown(l);
        // Its nearer side, or what is above and below it.
        let near = if from.0 <= x + w / 2.0 { x } else { x + w };
        let beside = from.0 < x || from.0 > x + w;
        let corners = match beside {
            true => [(near, y), (near, y + h)],
            false if from.1 < y => [(x, y), (x + w, y)],
            false => [(x, y + h), (x + w, y + h)],
        };
        self.submenu.aims = within(at, [from, corners[0], corners[1]]);
        if self.submenu.aims {
            self.submenu.next = None;
        }
    }

    /// Opens the menu of the item that the pointer rests on, and closes that
    /// of another. Returns when to look again.
    pub(super) fn wait_submenu(&mut self, now: Instant) -> Option<Instant> {
        // A finger doesn't rest on anything.
        if self.finger.is_some() || self.pressing || self.cursor == NOWHERE {
            self.submenu = Waiting::default();
            return None;
        }
        let layers = self.view.meta().layers;
        if !layers.iter().any(|l| l.submenu) {
            return None;
        }
        // Beside the menus nothing changes.
        let menu = self.top_layer().and_then(|_| self.menu_at(self.cursor));
        let Some(menu) = menu else {
            self.submenu = Waiting::default();
            return None;
        };
        let want = self.opens_at(menu);
        let open = self.open_submenus();
        let mut open = open.filter(|&k| self.innermost_layer(layers[k].host.0) == Some(menu));
        let there = open.next();
        drop(open);
        let done = match want {
            Some(want) => self.open_for(want),
            None => there.is_none(),
        };
        if done {
            self.submenu = Waiting::default();
            return None;
        }
        let wait = if self.submenu.aims { AIMED } else { REST };
        let due = match self.submenu.next {
            Some((next, due)) if next == want => due,
            _ => now + wait,
        };
        self.submenu.next = Some((want, due));
        if now < due {
            return Some(due);
        }
        self.submenu = Waiting::default();
        if let Some(k) = there {
            self.close_layer(k);
        }
        if let Some((_, host)) = want {
            self.view.action(
                self.view.meta().box_ids[host].unwrap_or(""),
                self.item_of(host),
            );
            self.sync();
        }
        self.redraw = true;
        None
    }

    fn close_layer(&mut self, k: usize) {
        if self.view.close(k) {
            self.sync();
        }
        self.redraw = true;
    }

    /// A click in a menu closes the submenu of another item in it.
    pub(super) fn leave_submenu(&mut self) {
        if self.top_layer().is_none_or(|l| !l.submenu) {
            return;
        }
        let Some(menu) = self.menu_at(self.cursor) else {
            return;
        };
        let want = self.opens_at(menu);
        let layers = self.view.meta().layers;
        let open: Vec<usize> = self.open_submenus().collect();
        for k in open.into_iter().rev() {
            let l = &layers[k];
            let in_it = l.boxes.0 > menu.boxes.0 && l.boxes.1 <= menu.boxes.1;
            if in_it && !want.is_some_and(|w| w.0 == k && self.open_for(w)) {
                self.close_layer(k);
            }
        }
    }

    /// Layer `k` isn't open any more. A submenu closes with the menu around
    /// it, not to be open the next time.
    pub(super) fn closed_around(&mut self, k: usize) {
        if self.view.meta().layers[k].submenu && self.view.close(k) {
            self.sync();
        }
    }

    /// Submenu `k` opened: with the keyboard, its first item has the focus.
    pub(super) fn enter_submenu(&mut self, k: usize) {
        if !self.view.meta().layers[k].submenu || !self.motion.focus_visible {
            return;
        }
        if let Some(&first) = self.focusable().first() {
            self.give_focus(first);
        }
    }

    /// The right arrow, Enter and Space on an item open its menu and go
    /// there, and the left arrow goes back.
    pub(super) fn submenu_key(&mut self, key: NamedKey) -> bool {
        let layers = self.view.meta().layers;
        let Some(top) = self.top_layer() else {
            return false;
        };
        let focus = self.motion.focus.filter(|_| self.motion.focus_visible);
        let focus = focus.map(|k| self.view.meta().interactive[k].index);
        match key {
            NamedKey::ArrowLeft if top.submenu => {
                if let Some(k) = layers.iter().position(|l| l == top) {
                    self.motion.focus_visible = true;
                    self.close_layer(k);
                }
                true
            }
            NamedKey::ArrowRight | NamedKey::Enter | NamedKey::Space => {
                let Some(host) = focus.filter(|&i| !self.is_off(i) && self.reachable(i)) else {
                    return false;
                };
                let Some(k) = self.submenu_of(host) else {
                    return false;
                };
                if self.open_for((k, host)) {
                    self.enter_submenu(k);
                } else {
                    let id = self.view.meta().box_ids[host].unwrap_or("");
                    self.view.action(id, self.item_of(host));
                    self.sync();
                    self.redraw = true;
                }
                true
            }
            _ => false,
        }
    }
}
