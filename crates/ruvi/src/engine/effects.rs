//! What changes with time or fades as a whole: `opacity`, `animate-spin`,
//! `animate-pulse` and the like, and overlays that close by themselves.

use super::*;
use crate::Animate;
use std::time::Duration;

/// Seconds of a full turn, and of one fade out and in.
const SPIN_SECONDS: f64 = 0.9;
const PULSE_SECONDS: f64 = 1.6;
const BEAT_SECONDS: f64 = 1.2;
const PING_SECONDS: f64 = 1.8;
/// How long after a letter typed in a menu the next one adds to it.
const SOUGHT: Duration = Duration::from_millis(800);
/// All of them start over together, so the clock can too.
const CYCLE: f64 = 144.0;

/// Whether some of the box shows: in the window, and in what cuts it off.
pub(super) fn on_screen(b: &crate::BoxInstance, window: crate::Rect) -> bool {
    let mut r = b.bounds().intersect(window);
    let [x, y, w, h] = b.clip;
    if w > 0.0 {
        r = r.intersect(crate::Rect::new(x, y, w, h));
    }
    r.w > 0.0 && r.h > 0.0
}

/// Draws the box `by` times as wide and high around its middle.
fn resize(b: &mut crate::BoxInstance, by: [f32; 2]) {
    let [x, y, w, h] = b.rect;
    let (nw, nh) = (w * by[0], h * by[1]);
    b.rect = [x + (w - nw) / 2.0, y + (h - nh) / 2.0, nw, nh];
    b.style[0] = b.style[0].min(nw.min(nh) / 2.0);
}

/// The time of an open overlay with a `timeout`.
#[derive(Clone, Copy)]
pub(super) struct Running {
    since: Instant,
    /// What `View::timeout` said.
    asked: [f32; 2],
    /// How much is left of it, from 1 to 0.
    left: f32,
}

impl<V: View> Engine<V> {
    /// Applies opacity and animation to this frame. Returns true while
    /// something on screen is animated.
    pub(super) fn apply_effects(&mut self, dt: f32) -> bool {
        self.clock = (self.clock + dt as f64) % CYCLE;
        let mut moving = false;
        let window = crate::Rect::new(0.0, 0.0, self.size.0, self.size.1);
        // Innermost first: each takes its own fade from its box, then leaves
        // on what is in it how much that is faded in all, for pictures.
        for e in self.view.meta().effects.iter().rev() {
            let Some(b) = self.frame.boxes.get_mut(e.index) else {
                continue;
            };
            // What the layout keeps the fade in is where an arc starts.
            let mut show = 1.0 - std::mem::take(&mut b.extra[2]).clamp(0.0, 1.0);
            if e.arc_from != 0.0 || e.arc_back {
                let back = if e.arc_back { b.extra[3] } else { 0.0 };
                b.extra[2] = (e.arc_from - back).rem_euclid(1.0);
            }
            if !on_screen(b, window) {
                continue;
            }
            let still = self.motion.reduced();
            // How far it is in an animation that takes so many seconds, 0 to 1.
            let clock = self.clock + CYCLE - f64::from(e.late);
            let part = |seconds: f64| (clock / seconds).fract();
            // 1 at its start, 0 half way.
            let wave =
                |seconds: f64| 0.5 + 0.5 * (part(seconds) * std::f64::consts::TAU).cos() as f32;
            match e.animate {
                Some(Animate::Spin) if !still => {
                    b.extra[2] = (b.extra[2] + part(SPIN_SECONDS) as f32).fract();
                    moving = true;
                }
                Some(Animate::Pulse) if !still => {
                    show *= 0.4 + 0.6 * wave(PULSE_SECONDS);
                    moving = true;
                }
                Some(Animate::Beat) if !still => {
                    let t = wave(BEAT_SECONDS);
                    resize(b, [0.4 + 0.6 * t; 2]);
                    show *= 0.4 + 0.6 * t;
                    moving = true;
                }
                Some(Animate::Stretch) if !still => {
                    resize(b, [1.0, 0.3 + 0.7 * wave(BEAT_SECONDS)]);
                    moving = true;
                }
                Some(Animate::Ping) if !still => {
                    let t = part(PING_SECONDS) as f32;
                    // Fast at first.
                    resize(b, [1.0 - (1.0 - t) * (1.0 - t); 2]);
                    show *= 1.0 - t;
                    moving = true;
                }
                Some(Animate::Timeout) => {
                    // The innermost it is in.
                    let mut layers = self.view.meta().layers.iter();
                    let k = layers.rposition(|l| l.has_box(e.index));
                    let left = k.and_then(|k| self.opened[k]).map_or(1.0, |r| r.left);
                    if let Some(b) = self.frame.boxes.get_mut(e.index) {
                        b.rect[2] *= left;
                    }
                }
                _ => {}
            }
            if show >= 1.0 {
                continue;
            }
            let boxes = self.frame.boxes.get_mut(e.boxes.0..e.boxes.1);
            for b in boxes.into_iter().flatten() {
                b.fade(show);
            }
            let texts = self.frame.texts.get_mut(e.texts.0..e.texts.1);
            for t in texts.into_iter().flatten() {
                t.color[3] *= show;
            }
        }
        moving
    }

    /// Moves and animates, which the engine of a test doesn't.
    pub(crate) fn move_freely(&mut self) {
        self.motion.move_freely();
    }

    /// Closes the overlays whose `timeout` is over, and runs a `@change` that
    /// waited long enough. Returns when to look again. The time stops while
    /// the pointer is on an overlay.
    pub fn timers(&mut self, now: Instant) -> Option<Instant> {
        self.files_landed();
        let mut next = self.hold(now);
        let (sent, again) = crate::background::due(now);
        if sent {
            // Other windows hear of it by the bell.
            self.background();
            self.redraw = true;
        }
        if let Some(again) = again {
            next = Some(next.map_or(again, |n| n.min(again)));
        }
        if let Some(again) = self.wait_tips(now) {
            next = Some(next.map_or(again, |n| n.min(again)));
        }
        if let Some(again) = self.wait_submenu(now) {
            next = Some(next.map_or(again, |n| n.min(again)));
        }
        if let Some(again) = self.wait_gesture(now) {
            next = Some(next.map_or(again, |n| n.min(again)));
        }
        if let Some(again) = self.wait_watches(now) {
            next = Some(next.map_or(again, |n| n.min(again)));
        }
        if let Some((wait, again)) = self.view.late(false) {
            let since = self.edited.filter(|_| !again).unwrap_or(now);
            self.edited = Some(since);
            let end = since + Duration::from_secs_f32(wait);
            if end <= now {
                self.view.late(true);
                self.sync();
                self.redraw = true;
            } else {
                next = Some(next.map_or(end, |n| n.min(end)));
            }
        }
        if !self.sought.0.is_empty() {
            // Letters typed in a menu belong together for a moment only.
            let end = *self.sought.1.get_or_insert(now) + SOUGHT;
            match end <= now {
                true => self.sought.0.clear(),
                false => next = Some(next.map_or(end, |n| n.min(end))),
            }
        }
        for (k, l) in self.view.meta().layers.iter().enumerate() {
            if l.timeout == 0.0 {
                continue;
            }
            let open = self.is_open(l);
            let asked = match l.timeout < 0.0 {
                true if open => self.view.timeout(k),
                _ => [l.timeout, 0.0],
            };
            // State can hold any number, also none.
            let secs = if asked[0] > 0.0 { asked[0] } else { 0.0 };
            let asked = [secs.min(1.0e6), asked[1]];
            if !open || asked[0] == 0.0 {
                self.opened[k] = None;
                continue;
            }
            // Not while the pointer or the keyboard is on it.
            let focus = self.motion.focus.filter(|_| self.motion.focus_visible);
            let focus = focus.map(|f| self.view.meta().interactive[f].index);
            let held = (l.boxes.0 + 1..l.boxes.1).any(|i| self.hit(i, self.cursor))
                || focus.is_some_and(|i| l.has_box(i));
            let new = Running {
                since: now,
                asked,
                left: 1.0,
            };
            let was = self.opened[k].filter(|r| r.asked == asked && !held);
            let run = was.unwrap_or(new);
            let gone = now.saturating_duration_since(run.since).as_secs_f32();
            let left = (1.0 - gone / asked[0]).max(0.0);
            if left <= 0.0 {
                self.opened[k] = None;
                if self.view.close(k) {
                    self.sync();
                }
                continue;
            }
            let mut effects = self.view.meta().effects.iter();
            if effects.any(|e| e.animate == Some(Animate::Timeout) && l.has_box(e.index)) {
                // The line in it gets shorter in every frame.
                self.redraw |= self.opened[k].is_none_or(|r| r.left != left);
            }
            self.opened[k] = Some(Running { left, ..run });
            let end = run.since + Duration::from_secs_f32(asked[0]);
            next = Some(next.map_or(end, |n| n.min(end)));
        }
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BoxInstance, Effect, Meta, TextLabel};

    /// Two boxes: one that turns, and one that pulses, off screen.
    struct Page([BoxInstance; 2]);

    static META: Meta = Meta {
        theme: &crate::theme::Theme::NONE,
        aria: &[],
        box_ids: &[None, None],
        transitions: &[0.0, 0.0],
        interactive: &[],
        lists: &[],
        focus_color: [1.0; 4],
        layers: &[],
        scrolls: &[],
        clips: &[],
        raised: &[],
        stays: &[],
        lifts: &[],
        cursors: &[],
        watches: &[],
        images: &[],
        effects: &[
            Effect {
                index: 0,
                boxes: (0, 1),
                texts: (0, 0),
                animate: Some(Animate::Spin),
                late: 0.0,
                arc_from: 0.0,
                arc_back: false,
            },
            Effect {
                index: 1,
                boxes: (1, 2),
                texts: (0, 0),
                animate: Some(Animate::Pulse),
                late: 0.0,
                arc_from: 0.0,
                arc_back: false,
            },
        ],
    };

    impl View for Page {
        fn layout(
            &mut self,
            _: f32,
            height: f32,
            _: &mut dyn FnMut(&str, f32, u32, f32) -> [f32; 2],
        ) -> f32 {
            height
        }
        fn boxes(&self) -> &[BoxInstance] {
            &self.0
        }
        fn texts(&self) -> &[TextLabel] {
            &[]
        }
        fn meta(&self) -> &'static Meta {
            &META
        }
        fn dirty(&self) -> bool {
            false
        }
        fn sync(&mut self) -> bool {
            false
        }
        fn action(&mut self, _: &str, _: Option<usize>) -> bool {
            false
        }
    }

    fn page(reduced: bool, y: f32) -> Engine<Page> {
        let at = |y| BoxInstance {
            rect: [0.0, y, 10.0, 10.0],
            bg_color_start: [1.0; 4],
            extra: [2.0, 0.0, 0.0, 0.25],
            ..Default::default()
        };
        let mut e = Engine::new(Page([at(y), at(900.0)]), (100.0, 100.0), reduced);
        e.frame(0.0, &mut crate::testing::Estimate);
        e
    }

    #[test]
    fn only_what_shows_is_animated() {
        let mut e = page(false, 0.0);
        assert!(e.frame(0.09, &mut crate::testing::Estimate));
        let turned = e.frame.boxes[0].extra[2];
        assert!((turned - 0.1).abs() < 1e-3, "a tenth of a turn: {turned}");
        assert_eq!(e.frame.boxes[1].bg_color_start[3], 1.0);
        // Nothing to draw again for what is out of the window.
        let mut e = page(false, 500.0);
        assert!(!e.frame(0.09, &mut crate::testing::Estimate));
    }

    #[test]
    fn reduced_motion_keeps_still() {
        let mut e = page(true, 0.0);
        assert!(!e.frame(0.09, &mut crate::testing::Estimate));
        assert_eq!(e.frame.boxes[0].extra[2], 0.0);
    }
}
