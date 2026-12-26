//! Tooltips: `<overlay hover>`. One shows while the pointer is over its host,
//! while the keyboard is in it, and after a finger was held on it; after its
//! `delay`. A click, a key that types, Escape and scrolling take it away.

use super::*;
use crate::Layer;
use std::time::Duration;

/// How long one stays after the finger that held its host is lifted.
const LINGER: Duration = Duration::from_millis(1500);

#[derive(Clone, Default)]
struct Tip {
    /// The host it is to show for: in a list, that of one row.
    want: Option<usize>,
    /// The one it shows for.
    shown: Option<usize>,
    /// The one it doesn't show for any more, until the pointer or the
    /// keyboard leaves that.
    shut: Option<usize>,
    /// When `want` and `shown` began to differ.
    since: Option<Instant>,
    /// The state wants it to show.
    pinned: bool,
}

/// All of them.
pub(super) struct Tips {
    /// Tooltips by their place in `Meta::layers`.
    all: Vec<(usize, Tip)>,
    /// What had the keyboard the last time.
    focus: Option<usize>,
    /// The page scrolled under a pointer that hasn't moved since.
    pub still: bool,
    /// The pointer is a finger, which doesn't point at things.
    pub touching: bool,
    /// The tooltip whose host a finger was held on, that host, and until when
    /// it stays once that is lifted.
    pub held: Option<(usize, usize, Option<Instant>)>,
}

impl Tips {
    pub fn of(meta: &Meta) -> Self {
        let layers = meta.layers.iter().enumerate();
        let tips = layers.filter(|(_, l)| l.hover.is_some());
        Self {
            all: tips.map(|(k, _)| (k, Tip::default())).collect(),
            focus: None,
            still: false,
            touching: false,
            held: None,
        }
    }
}

impl<V: View> Engine<V> {
    /// The host of tooltip `l` that is at the pointer: a copy of it, in a list.
    fn tip_host(&self, l: &Layer, on: impl Fn(usize) -> bool) -> Option<usize> {
        let host = l.hover?;
        match l.list {
            None => on(host).then_some(host),
            Some(list) => {
                let mut copies = self.view.meta().copies(host, Some(list)).into_iter();
                copies.find(|&i| on(i))
            }
        }
    }

    /// Finds the hosts that the pointer and the keyboard are on.
    pub(super) fn look_for_tips(&mut self) {
        if self.tips.all.is_empty() {
            return;
        }
        let meta = self.view.meta();
        let focus = self.motion.focus.filter(|_| self.motion.focus_visible);
        let focus = focus.map(|k| meta.interactive[k].index);
        self.tips.focus = focus;
        let points = !self.tips.still && !self.tips.touching;
        for n in 0..self.tips.all.len() {
            let k = self.tips.all[n].0;
            let l = &meta.layers[k];
            let len = l.host.1 - l.host.0;
            self.tips.all[n].1.pinned = l.pins && self.view.pinned(k);
            let held = self.tips.held.filter(|h| h.0 == k).map(|h| h.1);
            let over = |i: usize| points && self.hit(i, self.cursor) && self.reachable(i);
            let in_it = |i: usize| {
                let f = focus.filter(|f| (i..i + len).contains(f));
                f.is_some_and(|f| self.reachable(f))
            };
            let want = held
                .or_else(|| self.tip_host(l, over))
                .or_else(|| focus.and_then(|_| self.tip_host(l, in_it)));
            let tip = &mut self.tips.all[n].1;
            if tip.shut.is_some() && tip.shut != want {
                tip.shut = None;
            }
            let want = want.filter(|_| tip.shut.is_none());
            let want = want.or(l.hover.filter(|_| tip.pinned));
            if want != tip.want {
                (tip.want, tip.since) = (want, None);
            }
        }
        self.show_tips(None);
    }

    /// Shows and hides those whose time has come. Without `now`, those that
    /// don't wait. Returns when to look again.
    fn show_tips(&mut self, now: Option<Instant>) -> Option<Instant> {
        let meta = self.view.meta();
        let mut next: Option<Instant> = None;
        let any = self.tips.all.iter().any(|(_, t)| t.shown.is_some());
        for n in 0..self.tips.all.len() {
            let (k, tip) = &mut self.tips.all[n];
            let k = *k;
            if tip.want == tip.shown {
                tip.since = None;
                if let Some(i) = tip.shown.filter(|_| meta.layers[k].list.is_some()) {
                    // A virtual list may have another row there now.
                    let row = self.item_of(i);
                    let moved = self.view.set_open_row(k, row);
                    self.replace |= moved;
                    self.redraw |= moved;
                }
                continue;
            }
            let (show, hide) = meta.layers[k].delay;
            let held = self.tips.held.is_some_and(|h| h.0 == k);
            let wait = match tip.want {
                // From one to the next there is no waiting.
                Some(_) if any || held => 0,
                Some(_) => show,
                None if tip.shut.is_some() => 0,
                None => hide,
            };
            if wait > 0 {
                let Some(now) = now else { continue };
                let due = *tip.since.get_or_insert(now) + Duration::from_millis(wait.into());
                if now < due {
                    next = Some(next.map_or(due, |n| n.min(due)));
                    continue;
                }
            }
            (tip.shown, tip.since) = (tip.want, None);
            let shown = tip.shown;
            if meta.layers[k].list.is_some() {
                let row = shown.and_then(|i| self.item_of(i));
                self.view.set_open_row(k, row);
            }
            // It goes where there is room now.
            (self.replace, self.redraw) = (true, true);
        }
        next
    }

    /// Returns when to look again.
    pub(super) fn wait_tips(&mut self, now: Instant) -> Option<Instant> {
        if self.tips.all.is_empty() {
            return None;
        }
        let mut next = None;
        if let Some((_, _, end)) = &mut self.tips.held {
            if !self.tips.touching {
                let end = *end.get_or_insert(now + LINGER);
                if end <= now {
                    self.tips.held = None;
                    self.look_for_tips();
                } else {
                    next = Some(end);
                }
            }
        }
        let focus = self.motion.focus.filter(|_| self.motion.focus_visible);
        let focus = focus.map(|k| self.view.meta().interactive[k].index);
        let layers = self.view.meta().layers;
        let mut all = self.tips.all.iter();
        let pin = all.any(|(k, t)| layers[*k].pins && self.view.pinned(*k) != t.pinned);
        if focus != self.tips.focus || pin {
            self.look_for_tips();
        }
        let due = self.show_tips(Some(now));
        next.into_iter().chain(due).min()
    }

    /// Those that show go away, and don't come back before the pointer or the
    /// keyboard has left their host.
    pub(super) fn shut_tips(&mut self) {
        self.tips.held = None;
        for (_, tip) in self.tips.all.iter_mut().filter(|(_, t)| !t.pinned) {
            tip.shut = tip.want.or(tip.shut).or(tip.shown);
            tip.want = None;
        }
        self.show_tips(None);
    }

    /// The page scrolls: what comes under a pointer that doesn't move shows
    /// nothing.
    pub(super) fn scroll_tips(&mut self) {
        if !self.tips.all.is_empty() {
            self.tips.still = true;
            self.shut_tips();
        }
    }

    /// A finger was held for a while. Shows the tooltip of what it is on.
    pub(super) fn hold_tip(&mut self) -> bool {
        if self.waits() {
            return false;
        }
        let layers = self.view.meta().layers;
        let on = |i: usize| self.hit(i, self.cursor) && self.reachable(i);
        // The innermost.
        let mut all = self.tips.all.iter().rev();
        let held = all.find_map(|&(k, _)| Some((k, self.tip_host(&layers[k], on)?)));
        let Some((k, host)) = held else {
            return false;
        };
        for (_, tip) in &mut self.tips.all {
            tip.shut = None;
        }
        self.tips.held = Some((k, host, None));
        self.look_for_tips();
        true
    }

    /// Whether tooltip `l` shows.
    pub(super) fn tooltip_shown(&self, l: &Layer) -> bool {
        let mut all = self.tips.all.iter();
        all.any(|(k, t)| t.shown.is_some() && self.view.meta().layers[*k].boxes == l.boxes)
    }

    /// Tooltips that don't show are not drawn.
    pub(super) fn hide_tooltips(&mut self) {
        for (k, tip) in &self.tips.all {
            if tip.shown.is_some() {
                continue;
            }
            let l = &self.view.meta().layers[*k];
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
}
