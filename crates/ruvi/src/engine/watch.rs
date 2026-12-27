//! Tells handlers what happened to an element: `@scroll`, `@resize`,
//! `@visible`, `@mouseenter`, `@mouseleave`, `@focus`, `@blur` and
//! `@drag-files`. Looked at after each frame, and only if there are any.

use super::*;
use crate::{Notice, Watches};
use std::time::Duration;

/// Rounds of telling and laying out again in one frame.
const ROUNDS: usize = 4;
/// Frames in a row in which a handler changes what it is told about. After
/// so many, it waits for something else to happen: two sizes that each lead to
/// the other would go on for ever.
const FRAMES: u32 = 30;

#[derive(Default)]
pub(super) struct Watching {
    /// One for each watch, in every row of the list it is in.
    all: Vec<Told>,
    /// Whether one of them is a gesture.
    pub gestures: bool,
    /// And one a `@timer`.
    pub timers: bool,
    /// What `crate::loading::version` was, if one has to hear of that.
    loading: Option<u32>,
    /// Frames so far that ended with something still to tell.
    busy: u32,
    /// A handler had something scrolled, so what is seen is another part.
    moved: bool,
}

/// What a handler knows.
struct Told {
    watch: usize,
    /// Its box.
    index: usize,
    /// The list item it was.
    item: Option<usize>,
    /// Nothing yet.
    new: bool,
    last: Notice,
    /// `@timer`: since when it waits, and what for.
    since: Option<(Instant, String)>,
}

impl Watching {
    pub fn of(meta: &Meta) -> Self {
        let watches = meta.watches.iter().enumerate();
        let all = watches.flat_map(|(watch, w)| {
            let copies = meta.copies(w.index, w.list).into_iter();
            copies.map(move |index| Told {
                watch,
                index,
                item: None,
                new: true,
                last: Notice::default(),
                since: None,
            })
        });
        Watching {
            all: all.collect(),
            gestures: meta.watches.iter().any(|w| w.what.is_gesture()),
            timers: meta.watches.iter().any(|w| w.what == Watches::Timer),
            loading: (meta.watches.iter())
                .any(|w| w.what == Watches::Loading)
                .then_some(0),
            busy: 0,
            moved: false,
        }
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    /// Of the `k`th: which watch it is, and of which box.
    pub fn place(&self, k: usize) -> (usize, usize) {
        (self.all[k].watch, self.all[k].index)
    }
}

impl<V: View> Engine<V> {
    /// Whether something loads, or stopped, and a component is there to show it.
    pub(super) fn loading_changed(&mut self) -> bool {
        let now = crate::loading::version();
        match &mut self.watch.loading {
            Some(seen) => std::mem::replace(seen, now) != now,
            None => false,
        }
    }

    /// Runs the handlers of what changed in this frame, and brings the frame
    /// up to date with what they did. True while something moves because of
    /// that.
    pub(super) fn tell(&mut self, fonts: &mut dyn Fonts) -> bool {
        if self.watch.all.is_empty() {
            return false;
        }
        let mut moving = false;
        for _ in 0..ROUNDS {
            if !self.tell_once() {
                self.watch.busy = 0;
                return moving;
            }
            if std::mem::take(&mut self.watch.moved) {
                // What is seen now, before anything is done about it.
                moving |= self.fill_frame(0.0, fonts).0;
                self.tell_once();
            }
            self.redraw = false;
            self.sync();
            if std::mem::take(&mut self.redraw) {
                self.layout(fonts);
                self.reveal_asked();
                self.leave_hidden();
                moving |= self.fill_frame(0.0, fonts).0;
            }
            self.redraw |= moving;
        }
        self.watch.busy += 1;
        // Else until something else happens.
        self.redraw |= self.watch.busy < FRAMES;
        moving
    }

    fn tell_once(&mut self) -> bool {
        let meta = self.view.meta();
        let mut any = false;
        for k in 0..self.watch.all.len() {
            let keyboard = match meta.watches[self.watch.all[k].watch] {
                ref w if matches!(w.what, Watches::Focus | Watches::Blur) => {
                    let index = self.watch.all[k].index;
                    self.has_keyboard(index..index + w.end - w.index)
                }
                _ => false,
            };
            let t = &self.watch.all[k];
            let (w, index) = (&meta.watches[t.watch], t.index);
            let now = match w.what {
                Watches::Scroll => self.scrolling_of(index, &t.last),
                Watches::Resize => self.size_of(index, &t.last, t.new),
                Watches::Visible => self.seen_of(index, &t.last),
                // Told when it happens.
                Watches::DropFiles
                | Watches::Wheel
                | Watches::Pan(_)
                | Watches::Swipe(_)
                | Watches::Hold(_)
                | Watches::Double
                | Watches::Repeat
                | Watches::Timer => None,
                Watches::Loading => {
                    let turn = crate::loading::version() as f32;
                    (turn != t.last.turn).then(|| Notice {
                        turn,
                        ..Notice::default()
                    })
                }
                Watches::DragFiles => {
                    let visible = self.dropping.held && self.can_drop_on(index);
                    (visible != t.last.visible).then(|| Notice {
                        visible,
                        ..Notice::default()
                    })
                }
                Watches::Enter | Watches::Leave | Watches::Focus | Watches::Blur => {
                    let visible = match w.what {
                        Watches::Enter | Watches::Leave => self.points_at(index),
                        _ => keyboard,
                    };
                    let comes = matches!(w.what, Watches::Enter | Watches::Focus);
                    if visible != t.last.visible && visible != comes {
                        // For the other one of the two to say.
                        self.watch.all[k].last.visible = visible;
                        continue;
                    }
                    (visible != t.last.visible).then(|| Notice {
                        visible,
                        ..Notice::default()
                    })
                }
            };
            // Another item took the row, in a virtual list that scrolls. What
            // was in it isn't seen any more.
            let item = match w.list {
                Some(_) => self.item_of(index),
                None => None,
            };
            let other = item != t.item && !t.new;
            let gone = other && w.what == Watches::Visible && t.last.visible;
            let ev = match (now, gone) {
                (_, true) => Notice::default(),
                (Some(ev), _) => ev,
                (None, _) if other && w.what == Watches::Resize => t.last,
                (None, _) => {
                    self.watch.all[k].item = item;
                    continue;
                }
            };
            let t = &mut self.watch.all[k];
            let of = if gone { t.item } else { item };
            (t.last, t.item, t.new) = (ev, item, false);
            self.view.notice(w.id, &ev, of);
            if let Some((by, how)) = crate::asks::take_grew() {
                self.watch.moved |= self.keep_place(index, by, how);
            }
            any = true;
        }
        any
    }

    /// Runs each `@timer` whose time is over. Returns when to look again.
    pub(super) fn wait_watches(&mut self, now: Instant) -> Option<Instant> {
        if !self.watch.timers {
            return None;
        }
        let meta = self.view.meta();
        let still = self.motion.reduced();
        let mut next: Option<Instant> = None;
        for k in 0..self.watch.all.len() {
            let t = &self.watch.all[k];
            let (w, index) = (&meta.watches[t.watch], t.index);
            if w.what != Watches::Timer {
                continue;
            }
            let item = w.list.and_then(|_| self.item_of(index));
            let ask = |view: &mut V| {
                let ev = Notice {
                    asks: true,
                    ..Notice::default()
                };
                view.notice(w.id, &ev, item);
                let text = crate::asks::take_wait()?;
                let seconds: f32 = text.split(' ').next()?.parse().ok()?;
                // So long that it never ends, or no number.
                let fits = seconds > 0.0 && seconds < 1e9;
                fits.then_some((Duration::from_secs_f32(seconds), text))
            };
            let on = self.in_view(index).then(|| ask(&mut self.view)).flatten();
            let t = &mut self.watch.all[k];
            if t.item != item {
                (t.item, t.since) = (item, None);
            }
            let Some((wait, text)) = on else {
                t.since = None;
                continue;
            };
            let since = match &t.since {
                Some((since, of)) if *of == text => *since,
                _ => {
                    t.since = Some((now, text));
                    now
                }
            };
            let mut end = since + wait;
            if end <= now {
                t.since = None;
                let ev = Notice {
                    passed: (now - since).as_secs_f32(),
                    still,
                    ..Notice::default()
                };
                self.view.notice(w.id, &ev, item);
                self.sync();
                self.redraw = true;
                // It may wait for something else now.
                let Some((wait, text)) = ask(&mut self.view) else {
                    continue;
                };
                self.watch.all[k].since = Some((now, text));
                end = now + wait;
            }
            next = Some(next.map_or(end, |n| n.min(end)));
        }
        next
    }

    /// Whether the pointer is on box `i`, or on something in it. A finger
    /// isn't: it only touches what it presses.
    fn points_at(&self, i: usize) -> bool {
        self.finger.is_none()
            && self.hit(i, self.cursor)
            && self.toast_at(self.cursor).is_none()
            && self.reachable(i)
            && self.uncovered(i, self.cover_at(self.cursor))
    }

    /// Whether the keyboard is on one of these boxes: what a click left the
    /// focus on doesn't count, as it shows no ring either.
    fn has_keyboard(&mut self, boxes: std::ops::Range<usize>) -> bool {
        let focus = self.motion.focus.filter(|_| self.motion.focus_visible);
        let on = self.typing_in().or(focus);
        // One that is disabled meanwhile has lost it.
        on.is_some_and(|k| boxes.contains(&self.view.meta().interactive[k].index) && self.usable(k))
    }

    /// Whether a handler has to hear that the pointer is somewhere else.
    pub(super) fn pointer_told(&self) -> bool {
        let meta = self.view.meta();
        self.watch.all.iter().all(|t| {
            let what = meta.watches[t.watch].what;
            !matches!(what, Watches::Enter | Watches::Leave)
                || self.points_at(t.index) == t.last.visible
        })
    }

    /// Where what box `i` is in, or is, is scrolled to, and how far it can be;
    /// `None` if that is what `last` said.
    fn scrolling_of(&self, i: usize, last: &Notice) -> Option<Notice> {
        let scrolls = self.view.meta().scrolls;
        let own = scrolls.iter().position(|a| a.index == i);
        let area = own.or_else(|| self.areas_of(i).next());
        let (s, sideways) = match area {
            Some(k) => (&self.areas[k], scrolls[k].sideways),
            None => (&self.scroll, false),
        };
        let [x, y] = s.moved(sideways);
        let (dx, dy) = (x - last.x, y - last.y);
        let by = dx + dy;
        // The end of the way there counts, however short it is.
        let moved = by.abs() >= 0.5 || by != 0.0 && s.offset == s.drawn_to();
        let (size, max) = (s.view(), s.max());
        let edge = area.map_or([0.0; 2], |k| {
            let r = self.frame.boxes[scrolls[k].index].rect;
            [r[0], r[1]]
        });
        let r = self.frame.boxes[i].rect;
        let at = if sideways {
            r[0] - edge[0]
        } else {
            r[1] - edge[1]
        };
        let other = (size - last.size).abs() > 0.5 || (max - last.max).abs() > 0.5;
        if size <= 0.0 || !moved && !other {
            return None;
        }
        let down = if moved { by > 0.0 } else { last.down };
        // Where it was when it began to go this way.
        let turned = down != last.down;
        let turn = if turned { last.x + last.y } else { last.turn };
        Some(Notice {
            x,
            y,
            dx,
            dy,
            down,
            turn,
            size,
            max,
            at,
            ..Notice::default()
        })
    }

    /// How big box `i` is, if that isn't what it was. One that is hidden has
    /// no size, and nothing to tell.
    fn size_of(&self, i: usize, last: &Notice, new: bool) -> Option<Notice> {
        let [_, _, w, h] = self.view.boxes().get(i)?.rect;
        let shown = w > 0.0 || h > 0.0;
        let other = new || (w - last.w).abs() > 0.5 || (h - last.h).abs() > 0.5;
        (shown && other).then(|| Notice {
            w,
            h,
            ..Notice::default()
        })
    }

    /// Whether some of box `i` can be seen, if that changed.
    fn seen_of(&self, i: usize, last: &Notice) -> Option<Notice> {
        self.frame.boxes.get(i)?;
        let visible = self.in_view(i);
        (visible != last.visible).then(|| Notice {
            visible,
            ..Notice::default()
        })
    }

    /// Whether some of box `i` can be seen.
    pub(super) fn in_view(&self, i: usize) -> bool {
        let Some(b) = self.frame.boxes.get(i) else {
            return false;
        };
        let within = |[x, y, w, h]: [f32; 4], [ax, ay, aw, ah]: [f32; 4]| {
            // Without a height it only marks a place, like the end of a list,
            // and is at the very edge then.
            let meets = |a: f32, l: f32, b: f32, m: f32| match l > 0.0 {
                true => a < b + m && b < a + l,
                false => (b - 0.5..=b + m + 0.5).contains(&a),
            };
            meets(x, w, ax, aw) && meets(y, h, ay, ah)
        };
        let window = [0.0, 0.0, self.size.0, self.size.1];
        (b.rect[2] > 0.0 || b.rect[3] > 0.0)
            && within(b.rect, window)
            && (b.clip[2] <= 0.0 || within(b.rect, b.clip))
            && self.view.boxes()[i].rect[2] > 0.0
    }
}
