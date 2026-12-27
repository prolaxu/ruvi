//! Fingers: a tap is a click, a swipe scrolls and goes on by itself, a long
//! press is a right click, and `@drag` elements follow the finger. The first
//! finger counts; others are ignored until it is up.

use super::*;
use std::time::Duration;

/// How far a finger moves before it is no tap any more, in logical pixels.
pub(super) const SLOP: f32 = 10.0;
/// How long a finger is held still to be a right click.
pub(crate) const LONG_PRESS: Duration = Duration::from_millis(500);
/// The fastest it throws the page, in pixels a second: one that is reported
/// twice in no time seems to go faster.
const FASTEST: f32 = 8000.0;
/// A finger that rested this long before it left doesn't throw the page.
const REST: Duration = Duration::from_millis(80);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Down,
    Moved,
    Up,
    /// The system took it, for a gesture of its own.
    Lost,
}

pub(super) struct Finger {
    id: u64,
    from: (f32, f32),
    at: (f32, f32),
    since: Instant,
    /// When it last moved, and how fast, in pixels a second.
    last: Instant,
    speed: f32,
    does: Does,
}

#[derive(Clone, Copy, PartialEq)]
enum Does {
    /// Still a tap. On a text box the press comes when it is up, so that a
    /// swipe that starts there doesn't bring up the keyboard.
    Tap {
        late: bool,
        asked: bool,
    },
    Drag,
    /// The `<scroll>` area, or the page.
    Scroll {
        area: Option<usize>,
        sideways: bool,
    },
    /// A `@pan` or `@swipe`.
    Gesture,
    /// Nothing any more: it moved where nothing scrolls, or was held.
    Nothing,
}

impl<V: View> Engine<V> {
    pub fn touch(
        &mut self,
        phase: Phase,
        id: u64,
        at: (f32, f32),
        now: Instant,
        fonts: &mut dyn Fonts,
    ) -> Option<Event<'static>> {
        if phase == Phase::Down {
            crate::platform::touched();
            if self.finger.is_some() {
                return None;
            }
            return self.finger_down(id, at, now, fonts);
        }
        let mut f = self.finger.take_if(|f| f.id == id)?;
        match phase {
            Phase::Lost => {
                self.end_gesture(now, true);
                self.unpress();
                self.lift();
                None
            }
            Phase::Up => {
                let out = match f.does {
                    Does::Tap { late, .. } => {
                        if late {
                            self.press_down(now, fonts);
                        }
                        self.pointer_released(now)
                    }
                    Does::Drag => self.pointer_released(now),
                    Does::Gesture => {
                        self.end_gesture(now, false);
                        None
                    }
                    Does::Scroll { area, .. } => {
                        if now.saturating_duration_since(f.last) < REST {
                            self.scroller(area).throw(f.speed);
                            self.redraw = true;
                        }
                        None
                    }
                    Does::Nothing => None,
                };
                self.lift();
                out
            }
            _ => {
                let out = self.finger_moved(&mut f, at, now, fonts);
                self.finger = Some(f);
                out
            }
        }
    }

    fn finger_down(
        &mut self,
        id: u64,
        at: (f32, f32),
        now: Instant,
        fonts: &mut dyn Fonts,
    ) -> Option<Event<'static>> {
        self.tips.touching = true;
        self.tips.held = None;
        self.cursor = at;
        // On something that moves by itself, it only stops that.
        let mut does = None;
        for area in (0..self.areas.len()).map(Some).chain([None]) {
            let on = area.is_none_or(|k| self.hit(self.view.meta().scrolls[k].index, at));
            if on && self.scroller(area).stop() {
                let sideways = area.is_some_and(|k| self.view.meta().scrolls[k].sideways);
                does.get_or_insert(Does::Scroll { area, sideways });
            }
        }
        let mut out = None;
        let does = does.unwrap_or_else(|| {
            out = self.pointer_moved(at, now, fonts);
            let on = self.interactive_at(at);
            let it = on.map(|k| &self.view.meta().interactive[k]);
            let (edit, drag) = it.map_or((false, false), |i| (i.edit, i.drag));
            if !edit {
                self.press_down(now, fonts);
            }
            self.begin_gesture(now);
            match drag {
                true => Does::Drag,
                false => Does::Tap {
                    late: edit,
                    asked: false,
                },
            }
        });
        self.finger = Some(Finger {
            id,
            from: at,
            at,
            since: now,
            last: now,
            speed: 0.0,
            does,
        });
        out
    }

    fn finger_moved(
        &mut self,
        f: &mut Finger,
        at: (f32, f32),
        now: Instant,
        fonts: &mut dyn Fonts,
    ) -> Option<Event<'static>> {
        let was = std::mem::replace(&mut f.at, at);
        if f.does == Does::Drag {
            return self.pointer_moved(at, now, fonts);
        }
        if f.does == Does::Gesture {
            self.move_gesture(at, now);
            return None;
        }
        // The page goes with the finger, so it scrolls the other way.
        let mut by = (was.0 - at.0, was.1 - at.1);
        if let Does::Tap { .. } = f.does {
            let far = (f.from.0 - at.0, f.from.1 - at.1);
            if far.0.hypot(far.1) < SLOP {
                return None;
            }
            if self.repeats() {
                self.cursor = at;
                return None;
            }
            self.unpress();
            let sideways = far.0.abs() > far.1.abs();
            let along = if sideways { far.0 } else { far.1 };
            // What is under where it began.
            self.cursor = f.from;
            let area = self.area_for_wheel(along, sideways);
            let page =
                !sideways && self.scroll.can_scroll() && self.top_layer().is_none_or(|l| !l.fixed);
            if self.claim_gesture((-far.0, -far.1), SLOP, area) {
                f.does = Does::Gesture;
                self.lift();
                self.move_gesture(at, now);
                return None;
            }
            self.gesture = None;
            self.scroll_tips();
            f.does = match area.is_some() || page {
                true => Does::Scroll { area, sideways },
                false => Does::Nothing,
            };
            by = far;
            self.lift();
        }
        if let Does::Scroll { area, sideways } = f.does {
            let by = if sideways { by.0 } else { by.1 };
            let took = now.saturating_duration_since(f.last).as_secs_f32();
            // Some screens report twice in no time.
            if took > 0.0005 {
                f.speed += (by / took - f.speed) * 0.6;
                f.speed = f.speed.clamp(-FASTEST, FASTEST);
                f.last = now;
            }
            self.scroller(area).pull(by);
            self.redraw = true;
        }
        None
    }

    /// What a finger held still does after a while. Returns when to look
    /// again.
    pub(super) fn hold(&mut self, now: Instant) -> Option<Instant> {
        let f = self.finger.as_mut()?;
        let Does::Tap { asked: false, late } = f.does else {
            return None;
        };
        let due = f.since + LONG_PRESS;
        if now < due {
            return Some(due);
        }
        // Without a menu there it stays a tap, however long it takes.
        f.does = Does::Tap { late, asked: true };
        self.cursor = f.at;
        self.hover_dirty = true;
        if self.context_pressed() || self.hold_tip() {
            self.gesture = None;
            self.held_still();
        }
        None
    }

    fn scroller(&mut self, area: Option<usize>) -> &mut Scroll {
        match area {
            Some(k) => &mut self.areas[k],
            None => &mut self.scroll,
        }
    }

    /// The press was a `@hold`.
    pub(super) fn held_still(&mut self) {
        self.unpress();
        if let Some(f) = &mut self.finger {
            f.does = Does::Nothing;
        }
    }

    /// The system has the pointer from here on, to move the window.
    pub fn let_go(&mut self) {
        self.end_gesture(Instant::now(), true);
        self.unpress();
        if self.finger.take().is_some() {
            self.lift();
        }
    }

    /// The press comes to nothing: no click.
    fn unpress(&mut self) {
        self.drag_to(false, true);
        self.dragging = None;
        self.selecting = false;
        self.pressing = false;
        self.press_target = None;
        self.motion.release();
        self.redraw = true;
    }

    /// No finger is on the window, so nothing is under it: no hover, no
    /// tooltip.
    fn lift(&mut self) {
        self.pointer_left();
        self.tips.touching = false;
    }
}
