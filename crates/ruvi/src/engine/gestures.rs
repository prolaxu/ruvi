//! `@pan`, `@swipe`, `@hold`, `@dblclick` and `@click.repeat`, by finger and by mouse. The
//! first few pixels decide what a press becomes: a gesture of the innermost
//! element that has one that way, or, for a finger, scrolling.

use super::*;
use crate::{Notice, Watches};
use std::time::Duration;

/// How far the mouse moves with the button down before that is a gesture, in
/// logical pixels. A finger's is `touch::SLOP`.
const SLOP: f32 = 6.0;
/// A swipe goes at least this far, and this fast at its end, in pixels a
/// second.
const FAR: f32 = 24.0;
const FAST: f32 = 200.0;
/// What rested this long before it was let go is no swipe.
const REST: Duration = Duration::from_millis(80);
/// `@dblclick`: how soon the second click comes, and how near.
const CLICKS_WITHIN: Duration = Duration::from_millis(400);
const CLICKS_APART: f32 = 8.0;
/// `@click.repeat`: when the second click comes, and those after it.
const REPEAT_AFTER: Duration = Duration::from_millis(500);
const REPEAT_EVERY: Duration = Duration::from_millis(80);

/// The ways a gesture goes, as `Watches::Pan` and `Watches::Swipe` have them.
pub(super) const LEFT: u8 = 1;
pub(super) const RIGHT: u8 = 2;
pub(super) const UP: u8 = 4;
pub(super) const DOWN: u8 = 8;

/// A handler, and the row it was in when the gesture began: rows can move
/// under a finger.
#[derive(Clone, Copy)]
struct On {
    watch: usize,
    index: usize,
    item: Option<usize>,
}

pub(super) struct Gesture {
    from: (f32, f32),
    at: (f32, f32),
    since: Instant,
    /// When it last moved, and how fast it goes, in pixels a second.
    last: Instant,
    speed: (f32, f32),
    does: Does,
}

enum Does {
    /// It hasn't moved yet.
    Waits {
        hold: Option<On>,
        repeat: Option<On>,
        /// When the next click comes, once there was one.
        next: Option<Instant>,
    },
    Moves {
        /// The element, for its `@swipe`s.
        on: On,
        pan: Option<On>,
        /// How far the pan was at the last step, once there was one.
        told: Option<(f32, f32)>,
        slop: f32,
    },
    /// A drawer or a sheet goes with the finger.
    Slides,
}

/// The way of a movement, and that as `$event.direction` has it.
fn way((x, y): (f32, f32)) -> (u8, &'static str) {
    match x.abs() > y.abs() {
        true if x < 0.0 => (LEFT, "left"),
        true => (RIGHT, "right"),
        false if y < 0.0 => (UP, "up"),
        false => (DOWN, "down"),
    }
}

impl Watches {
    /// Whether it is about what a pointer does with the element.
    pub(super) fn is_gesture(self) -> bool {
        use Watches::*;
        matches!(self, Pan(_) | Swipe(_) | Hold(_) | Double | Repeat)
    }

    /// Whether it is about moving that way.
    fn goes(self, way: u8) -> bool {
        matches!(self, Watches::Pan(w) | Watches::Swipe(w) if w & way != 0)
    }
}

impl<V: View> Engine<V> {
    /// A press where the pointer is, which may become a gesture.
    pub(super) fn begin_gesture(&mut self, now: Instant) {
        self.gesture = None;
        let slides = self.view.meta().layers.iter().any(|l| l.side.is_some());
        if !(self.watch.gestures || slides) || self.dragging.is_some() {
            return;
        }
        let hold = self.gesture_at(self.cursor, |w| matches!(w, Watches::Hold(_)));
        let repeat = self.gesture_at(self.cursor, |w| w == Watches::Repeat);
        self.gesture = Some(Gesture {
            from: self.cursor,
            at: self.cursor,
            since: now,
            last: now,
            speed: (0.0, 0.0),
            does: Does::Waits {
                hold,
                repeat,
                next: None,
            },
        });
    }

    /// Whether what box `i` is in can still be scrolled so that it moves
    /// `way`.
    fn goes_on(&self, i: usize, way: u8) -> bool {
        let sideways = way & (LEFT | RIGHT) != 0;
        let scrolls = self.view.meta().scrolls;
        let more = |s: &Scroll| match way {
            LEFT | UP => s.offset < s.max() - 0.5,
            _ => s.offset > 0.5,
        };
        let areas = self.areas_of(i);
        let mut areas = areas.filter(|&k| scrolls[k].sideways == sideways);
        areas.any(|k| more(&self.areas[k]))
            || !sideways && !self.is_fixed(i) && self.scroll.can_scroll() && more(&self.scroll)
    }

    /// The innermost element at `at` with a gesture that `is` it.
    fn gesture_at(&self, at: (f32, f32), is: impl Fn(Watches) -> bool) -> Option<On> {
        self.gesture_on(at, |w, _| is(w))
    }

    /// The same, for what also depends on the element.
    fn gesture_on(&self, at: (f32, f32), is: impl Fn(Watches, usize) -> bool) -> Option<On> {
        let meta = self.view.meta();
        let toast = self.toast_at(at);
        let cover = self.cover_at(at);
        let all = (0..self.watch.len()).map(|k| self.watch.place(k));
        let on = all.filter(|&(w, i)| {
            is(meta.watches[w].what, i)
                && self.hit(i, at)
                && !self.is_off(i)
                && self.uncovered(i, cover)
                && toast.map_or_else(|| self.reachable(i), |l| l.has_box(i))
        });
        let (watch, index) = on.max_by_key(|&(_, i)| self.groups.place(i))?;
        Some(On {
            watch,
            index,
            item: self.item_of(index),
        })
    }

    /// Tells the handler of `on`, if it is still there.
    fn tell_gesture(&mut self, on: On, ev: Notice) {
        let id = self.view.meta().watches[on.watch].id;
        crate::asks::hold(self.modifiers);
        self.view.notice(id, &ev, on.item);
        self.sync();
        self.redraw = true;
    }

    /// Whether the press may become a `@hold`, or clicks again and again.
    pub(super) fn waits(&self) -> bool {
        let does = self.gesture.as_ref().map(|g| &g.does);
        matches!(
            does,
            Some(Does::Waits { hold, repeat, .. }) if hold.is_some() || repeat.is_some()
        )
    }

    /// Whether the press clicks again and again already.
    pub(super) fn repeats(&self) -> bool {
        let does = self.gesture.as_ref().map(|g| &g.does);
        matches!(does, Some(Does::Waits { next: Some(_), .. }))
    }

    /// The press moved `far` from where it began: whether it is a gesture
    /// from now on. Not if the `<scroll>` area `area`, which could go that way
    /// too, is in the element with the gesture.
    pub(super) fn claim_gesture(
        &mut self,
        far: (f32, f32),
        slop: f32,
        area: Option<usize>,
    ) -> bool {
        let Some(g) = &self.gesture else { return false };
        let (from, (way, _)) = (g.from, way(far));
        if self.pull_in(from, way) {
            return true;
        }
        let at_edge = |w: Watches, i: usize| match w {
            Watches::Pan(ways) if ways & Watches::EDGE != 0 => !self.goes_on(i, way),
            _ => true,
        };
        let on = self.gesture_on(from, |w, i| w.goes(way) && at_edge(w, i));
        let Some(on) = on else {
            return self.push_out(way, slop, area);
        };
        let meta = self.view.meta();
        let place = |i: usize| self.groups.place(i);
        if area.is_some_and(|k| place(meta.scrolls[k].index) > place(on.index)) {
            return false;
        }
        let mut same = (0..self.watch.len()).map(|k| self.watch.place(k));
        let pan = same.find(|&(w, i)| {
            let what = meta.watches[w].what;
            i == on.index && matches!(what, Watches::Pan(_)) && what.goes(way)
        });
        let pan = pan.map(|(watch, _)| On { watch, ..on });
        if let Some(g) = &mut self.gesture {
            g.does = Does::Moves {
                on,
                pan,
                told: None,
                slop,
            };
        }
        true
    }

    /// The pointer or the finger is at `at` now. Returns whether that is part
    /// of a gesture.
    pub(super) fn move_gesture(&mut self, at: (f32, f32), now: Instant) -> bool {
        let Some(g) = &mut self.gesture else {
            return false;
        };
        let was = std::mem::replace(&mut g.at, at);
        let took = now.saturating_duration_since(g.last).as_secs_f32();
        if took > 0.0005 {
            let follow = |v: &mut f32, by: f32| *v += (by / took - *v) * 0.6;
            follow(&mut g.speed.0, at.0 - was.0);
            follow(&mut g.speed.1, at.1 - was.1);
            g.last = now;
        }
        if let Does::Waits { next, .. } = &g.does {
            if next.is_some() {
                return false; // it goes on clicking
            }
            let far = (at.0 - g.from.0, at.1 - g.from.1);
            if far.0.hypot(far.1) < SLOP {
                return false;
            }
            if !self.claim_gesture(far, SLOP, None) {
                // It still is a click, and one that repeats.
                if let Some(Gesture {
                    does: Does::Waits { hold, .. },
                    ..
                }) = &mut self.gesture
                {
                    *hold = None;
                }
                return false;
            }
            // Nothing is pressed any more.
            self.motion.release();
            (self.press_target, self.selecting) = (None, false);
        }
        match self.gesture.as_ref().map(|g| (&g.does, g.from)) {
            Some((Does::Slides, from)) => self.slide_by((at.0 - from.0, at.1 - from.1)),
            _ => self.tell_pan(false),
        }
        true
    }

    /// The boxes of the element that is panned now, if one is.
    pub(super) fn panned(&self) -> std::ops::Range<usize> {
        let does = self.gesture.as_ref().map(|g| &g.does);
        let Some(Does::Moves { pan: Some(on), .. }) = does else {
            return 0..0;
        };
        let w = &self.view.meta().watches[on.watch];
        on.index..on.index + w.end - w.index
    }

    /// The press moves a drawer or a sheet from now on.
    pub(super) fn slides_now(&mut self) {
        if let Some(g) = &mut self.gesture {
            g.does = Does::Slides;
        }
    }

    /// Runs the `@pan` handler, if there is one.
    pub(super) fn tell_pan(&mut self, end: bool) {
        let Some(g) = &mut self.gesture else { return };
        let Does::Moves {
            pan: Some(on),
            told,
            slop,
            ..
        } = &mut g.does
        else {
            return;
        };
        let on = *on;
        let Watches::Pan(ways) = self.view.meta().watches[on.watch].what else {
            return;
        };
        // From where it was told apart from a click, so that it doesn't jump.
        let along = |to: f32, less: u8, more: u8, slop: f32| {
            let low = if ways & less != 0 { f32::MIN } else { 0.0 };
            let high = if ways & more != 0 { f32::MAX } else { 0.0 };
            ((to.abs() - slop).max(0.0) * to.signum()).clamp(low, high)
        };
        let (dx, dy) = (g.at.0 - g.from.0, g.at.1 - g.from.1);
        let sideways = dx.abs() > dy.abs();
        let slops = if sideways { (*slop, 0.0) } else { (0.0, *slop) };
        let x = along(dx, LEFT, RIGHT, slops.0);
        let y = along(dy, UP, DOWN, slops.1);
        let was = told.replace((x, y));
        let start = was.is_none();
        let was = was.unwrap_or_default();
        let ev = Notice {
            x,
            y,
            dx: x - was.0,
            dy: y - was.1,
            start,
            end,
            way: way((dx, dy)).1,
            ..Notice::default()
        };
        self.tell_gesture(on, ev);
    }

    /// The button or the finger is up; `lost`: the system took it. Returns
    /// whether there was a gesture, and so no click.
    pub(super) fn end_gesture(&mut self, now: Instant, lost: bool) -> bool {
        self.tell_pan(true);
        let Some(g) = self.gesture.take() else {
            return false;
        };
        let on = match g.does {
            Does::Waits { next: Some(_), .. } => return true,
            Does::Waits { .. } => {
                if !lost {
                    self.click_twice(now);
                }
                return false;
            }
            Does::Slides => {
                let rested = now.saturating_duration_since(g.last) >= REST;
                let speed = if lost || rested { (0.0, 0.0) } else { g.speed };
                self.let_slide_go(speed);
                return true;
            }
            Does::Moves { on, .. } => on,
        };
        let (x, y) = (g.at.0 - g.from.0, g.at.1 - g.from.1);
        let (way, direction) = way((x, y));
        let (far, speed) = match way {
            LEFT => (-x, -g.speed.0),
            RIGHT => (x, g.speed.0),
            UP => (-y, -g.speed.1),
            _ => (y, g.speed.1),
        };
        let rested = now.saturating_duration_since(g.last) >= REST;
        if lost || rested || far < FAR || speed < FAST {
            return true;
        }
        let meta = self.view.meta();
        let mut same = (0..self.watch.len()).map(|k| self.watch.place(k));
        let swipe = same.find(|&(w, i)| {
            let what = meta.watches[w].what;
            i == on.index && matches!(what, Watches::Swipe(_)) && what.goes(way)
        });
        if let Some((watch, _)) = swipe {
            let ev = Notice {
                x,
                y,
                way: direction,
                ..Notice::default()
            };
            self.tell_gesture(On { watch, ..on }, ev);
        }
        true
    }

    /// A click: the second one in a short time is a `@dblclick`, unless it is
    /// on a button in the element.
    fn click_twice(&mut self, now: Instant) {
        let Some(on) = self.gesture_at(self.cursor, |w| w == Watches::Double) else {
            self.tapped = None;
            return;
        };
        let items = self.view.meta().interactive;
        let control = self.interactive_at(self.cursor).map(|k| &items[k]);
        let inside = |i: usize| self.groups.place(i) > self.groups.place(on.index);
        if control.is_some_and(|it| it.id.is_some() && inside(it.index)) {
            self.tapped = None;
            return;
        }
        let (at, i) = (self.cursor, on.index);
        let again = self.tapped.take_if(|(t, (x, y), index)| {
            let near = (*x - at.0).hypot(*y - at.1) < CLICKS_APART;
            near && *index == i && now.saturating_duration_since(*t) < CLICKS_WITHIN
        });
        if again.is_none() {
            self.tapped = Some((now, at, i));
            return;
        }
        let ev = Notice {
            x: at.0,
            y: at.1,
            ..Notice::default()
        };
        self.tell_gesture(on, ev);
    }

    /// `@hold` and `@click.repeat`, whose time comes while nothing moves.
    /// Returns when to look again.
    pub(super) fn wait_gesture(&mut self, now: Instant) -> Option<Instant> {
        let g = self.gesture.as_ref()?;
        let (at, since) = (g.at, g.since);
        let Does::Waits { hold, repeat, next } = g.does else {
            return None;
        };
        let watches = self.view.meta().watches;
        let due = hold.and_then(|on| match watches[on.watch].what {
            Watches::Hold(ms) => Some((on, since + Duration::from_millis(ms.into()))),
            _ => None,
        });
        if let Some((on, _)) = due.filter(|(_, due)| *due <= now) {
            self.gesture = None;
            self.view.set_pointer([at.0, at.1]);
            self.replace = true;
            self.held_still();
            self.tell_gesture(on, Notice::default());
            return None;
        }
        let mut again = next.unwrap_or(since + REPEAT_AFTER);
        if let Some(on) = repeat.filter(|_| again <= now) {
            again = now + REPEAT_EVERY;
            // Only while the pointer is on it, and it can be clicked.
            let same = self.gesture_at(self.cursor, |w| w == Watches::Repeat);
            let same = same.filter(|s| s.watch == on.watch && s.index == on.index);
            if same.is_some_and(|s| s.item == on.item) {
                self.clicked = self.cursor;
                self.tell_gesture(on, Notice::default());
            }
            if let Some(Gesture {
                does: Does::Waits { next, .. },
                ..
            }) = &mut self.gesture
            {
                *next = Some(again);
            }
        }
        let due = due.map(|(_, due)| due);
        due.into_iter().chain(repeat.map(|_| again)).min()
    }
}
