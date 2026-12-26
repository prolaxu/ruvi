//! Page scrolling for content taller than the window: eased, clamped, with an
//! overlay scrollbar that shows while scrolling and then fades out.

use crate::{BoxInstance, TextLabel};

/// Seconds the scrollbar stays visible after the last scroll.
const BAR_SECONDS: f32 = 1.0;
const BAR_FADE: f32 = 0.3;
const EASE_SECONDS: f32 = 0.18;
/// How quickly a thrown page slows down: to a third in this many seconds.
const GLIDE_SECONDS: f32 = 0.4;
/// Slower than this, in pixels a second, it stops.
const SLOWEST: f32 = 20.0;
/// Space kept around an element scrolled into view.
const REVEAL_MARGIN: f32 = 24.0;

#[derive(Default)]
pub(crate) struct Scroll {
    /// What is shown now.
    pub offset: f32,
    /// What the last frame showed.
    pub drawn: f32,
    target: f32,
    max: f32,
    /// Before the last layout, it was at the end or on the way there.
    at_end: bool,
    view_h: f32,
    content_h: f32,
    bar_left: f32,
    /// How fast it goes on by itself after a swipe, in pixels a second.
    speed: f32,
    pub reduced: bool,
}

impl Scroll {
    pub fn new(reduced: bool) -> Self {
        Self {
            reduced,
            ..Self::default()
        }
    }

    pub fn set_extent(&mut self, view_h: f32, content_h: f32) {
        self.view_h = view_h;
        self.content_h = content_h;
        // At the end, it stays there.
        self.at_end = self.max > 0.0 && self.target >= self.max;
        self.max = (content_h - view_h).max(0.0);
        self.target = self.target.clamp(0.0, self.max);
        self.offset = self.offset.clamp(0.0, self.max);
    }

    /// What is shown moved down by `by`: goes with it. On the way to the
    /// start or the end, it still goes there.
    pub fn slide(&mut self, by: f32) {
        if by == 0.0 {
            return;
        }
        self.offset = (self.offset + by).clamp(0.0, self.max);
        self.target = match self.target {
            t if t <= 0.0 => 0.0,
            _ if self.at_end => self.max,
            t => (t + by).clamp(0.0, self.max),
        };
    }

    /// Its content got `by` longer. At the end, it goes to the new one. Else,
    /// with `above`, that was above what shows, which stays where it is;
    /// without `from_start` not if it is at the start. True if it moved.
    pub fn grew(&mut self, by: f32, [above, from_start]: [bool; 2]) -> bool {
        let was = (self.offset, self.target);
        let max = (self.content_h - by - self.view_h).max(0.0);
        if self.target >= max - 0.5 {
            self.target = self.max;
            // On its way only if there was something to see before.
            if above || max <= 0.0 {
                self.offset = (self.offset + by).clamp(0.0, self.max);
            }
            if max <= 0.0 {
                self.offset = self.max;
            }
        } else if above && (from_start || self.target > 0.0) {
            self.offset = (self.offset + by).clamp(0.0, self.max);
            self.target = (self.target + by).clamp(0.0, self.max);
        }
        (self.offset, self.target) != was
    }

    /// Where it is on its way to.
    pub fn drawn_to(&self) -> f32 {
        self.target
    }

    /// How much of the content shows.
    pub fn view(&self) -> f32 {
        self.view_h
    }

    pub fn max(&self) -> f32 {
        self.max
    }

    /// How far left and up it moves what is in it.
    pub fn moved(&self, sideways: bool) -> [f32; 2] {
        match sideways {
            true => [self.offset, 0.0],
            false => [0.0, self.offset],
        }
    }

    pub fn can_scroll(&self) -> bool {
        self.max > 0.0
    }

    pub fn scroll_by(&mut self, dy: f32) {
        self.scroll_to(self.target + dy);
    }

    pub fn scroll_to(&mut self, y: f32) {
        if !self.can_scroll() || y.is_nan() {
            return;
        }
        self.target = y.clamp(0.0, self.max);
        self.speed = 0.0;
        self.bar_left = BAR_SECONDS;
    }

    /// Goes with a finger, by `dy` at once.
    pub fn pull(&mut self, dy: f32) {
        if self.can_scroll() {
            self.jump_to(self.offset + dy);
            self.bar_left = BAR_SECONDS;
        }
    }

    /// Goes on by itself, slower and slower.
    pub fn throw(&mut self, speed: f32) {
        if self.can_scroll() && !self.reduced {
            self.speed = speed;
        }
    }

    /// Stops what [`Scroll::throw`] began. True if it was still going.
    pub fn stop(&mut self) -> bool {
        std::mem::take(&mut self.speed).abs() > SLOWEST
    }

    /// Goes to `y` at once: no easing, no scrollbar.
    pub fn jump_to(&mut self, y: f32) {
        if y.is_nan() {
            return;
        }
        self.target = y.clamp(0.0, self.max);
        self.offset = self.target;
    }

    /// Is at once where it is on its way to.
    pub fn arrive(&mut self) {
        self.offset = self.target;
    }

    pub fn page(&self) -> f32 {
        (self.view_h - 2.0 * REVEAL_MARGIN).max(self.view_h * 0.5)
    }

    /// Scrolls just enough to show content between `top` and `bottom`.
    pub fn reveal(&mut self, top: f32, bottom: f32) {
        if top - REVEAL_MARGIN < self.target {
            self.scroll_to(top - REVEAL_MARGIN);
        } else if bottom + REVEAL_MARGIN > self.target + self.view_h {
            self.scroll_to(bottom + REVEAL_MARGIN - self.view_h);
        }
    }

    /// Advances easing and the scrollbar fade. Returns true while either moves.
    pub fn step(&mut self, dt: f32) -> bool {
        if self.speed != 0.0 {
            let on = self.offset + self.speed * dt;
            self.offset = on.clamp(0.0, self.max);
            self.target = self.offset;
            self.speed *= (-dt / GLIDE_SECONDS).exp();
            self.bar_left = BAR_SECONDS;
            if self.speed.abs() < SLOWEST || self.offset != on {
                self.speed = 0.0;
            }
            return true;
        }
        let gap = self.target - self.offset;
        if self.reduced || gap.abs() < 0.25 {
            self.offset = self.target;
        } else {
            self.offset += gap * (1.0 - (-dt * 3.0 / EASE_SECONDS).exp());
        }
        self.bar_left = (self.bar_left - dt).max(0.0);
        self.offset != self.target || self.bar_left > 0.0
    }

    /// The scrollbar of a `<scroll>` area drawn at `area`, if it can scroll.
    pub fn bar(&self, [ax, ay, aw, ah]: [f32; 4], sideways: bool) -> Option<BoxInstance> {
        if !self.can_scroll() {
            return None;
        }
        // Always a faint track thumb, brighter while scrolling.
        let alpha = 0.18 + 0.3 * (self.bar_left / BAR_FADE).min(1.0);
        let along = if sideways { aw } else { ah };
        let long = (along * along / self.content_h).max(24.0).min(along);
        let at = (along - long) * self.offset / self.max + 3.0;
        let long = (long - 6.0).max(4.0);
        let c = bar_color(alpha);
        Some(BoxInstance {
            rect: match sideways {
                true => [ax + at, ay + ah - 7.0, long, 4.0],
                false => [ax + aw - 7.0, ay + at, 4.0, long],
            },
            bg_color_start: c,
            bg_color_end: c,
            style: [2.0, 0.0, 0.0, 0.0],
            ..Default::default()
        })
    }

    /// Moves everything up by the scroll offset and adds the scrollbar.
    pub fn apply(
        &self,
        view_w: f32,
        boxes: &mut Vec<BoxInstance>,
        texts: &mut [TextLabel],
        layers: &[crate::Layer],
    ) {
        if self.offset != 0.0 {
            // Fixed overlays and every backdrop stay where they are.
            let fixed_box = |i: usize| {
                let mut layers = layers.iter();
                layers.any(|l| l.fixed && l.has_box(i) || l.boxes.0 == i)
            };
            let fixed_text = |i: usize| layers.iter().any(|l| l.fixed && l.has_text(i));
            for (i, b) in boxes.iter_mut().enumerate() {
                if fixed_box(i) {
                    continue;
                }
                b.rect[1] -= self.offset;
                if b.clip[2] > 0.0 {
                    b.clip[1] -= self.offset;
                }
            }
            for (i, t) in texts.iter_mut().enumerate() {
                if fixed_text(i) {
                    continue;
                }
                t.y -= self.offset;
                if let Some(c) = &mut t.clip {
                    c.y -= self.offset;
                }
            }
        }
        if self.can_scroll() && self.bar_left > 0.0 {
            let alpha = 0.45 * (self.bar_left / BAR_FADE).min(1.0);
            let h = (self.view_h * self.view_h / self.content_h).max(32.0);
            let y = (self.view_h - h) * self.offset / self.max;
            let c = bar_color(alpha);
            boxes.push(BoxInstance {
                rect: [view_w - 9.0, y + 3.0, 5.0, h - 6.0],
                bg_color_start: c,
                bg_color_end: c,
                style: [2.5, 0.0, 0.0, 0.0],
                ..Default::default()
            });
        }
    }
}

/// Light on a dark app, and dark on a light one.
fn bar_color(alpha: f32) -> [f32; 4] {
    match crate::theme::is_dark() {
        true => [1.0, 1.0, 1.0, alpha],
        false => [0.0, 0.0, 0.0, alpha],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thrown_page_goes_on_and_stops() {
        let mut s = Scroll::new(false);
        s.set_extent(500.0, 5000.0);
        s.pull(100.0);
        assert_eq!(s.offset, 100.0, "with the finger, at once");
        s.throw(1000.0);
        let mut frames = 0;
        while s.speed != 0.0 {
            s.step(1.0 / 60.0);
            frames += 1;
            assert!(frames < 300, "it stops by itself");
        }
        assert!((400.0..600.0).contains(&s.offset), "{}", s.offset);
        s.throw(1000.0);
        assert!(s.stop() && !s.stop(), "a finger stops it");
        // At the end there is nowhere to go.
        s.throw(1.0e6);
        s.step(1.0 / 60.0);
        assert_eq!((s.offset, s.speed), (4500.0, 0.0));
        let mut calm = Scroll::new(true);
        calm.set_extent(500.0, 5000.0);
        calm.throw(1000.0);
        assert!(!calm.stop(), "not with reduced motion");
    }

    fn scroll() -> Scroll {
        let mut s = Scroll::default();
        s.set_extent(500.0, 1500.0);
        s
    }

    #[test]
    fn clamps_and_eases() {
        let mut s = scroll();
        s.scroll_by(-100.0);
        assert!(!s.step(0.0) || s.offset == 0.0);
        s.scroll_by(5000.0);
        s.step(1.0 / 60.0);
        assert!(s.offset > 0.0 && s.offset < 1000.0, "eases: {}", s.offset);
        for _ in 0..120 {
            s.step(1.0 / 60.0);
        }
        assert_eq!(s.offset, 1000.0, "clamped to content - window");
    }

    #[test]
    fn what_shows_stays_when_more_comes_above() {
        let mut s = Scroll::new(false);
        s.set_extent(500.0, 700.0);
        assert!(s.grew(700.0, [false, true]));
        assert_eq!((s.offset, s.target), (200.0, 200.0), "starts at the end");
        s.set_extent(500.0, 1000.0);
        assert!(s.grew(300.0, [true, true]));
        assert_eq!((s.offset, s.target), (500.0, 500.0));
        s.scroll_to(100.0);
        s.arrive();
        s.set_extent(500.0, 1200.0);
        assert!(s.grew(200.0, [true, true]));
        assert_eq!((s.offset, s.target), (300.0, 300.0));
        s.set_extent(500.0, 1300.0);
        assert!(!s.grew(100.0, [false, true]), "below, out of view");
        // At the end it follows, at its pace.
        s.jump_to(800.0);
        s.set_extent(500.0, 1400.0);
        assert!(s.grew(100.0, [false, true]));
        assert_eq!((s.offset, s.target), (800.0, 900.0));
        // A spinner is seen at the start.
        let mut top = scroll();
        assert!(!top.grew(40.0, [true, false]));
        assert!(top.grew(40.0, [true, true]));
        // Shorter by a spinner that went.
        s.jump_to(400.0);
        s.set_extent(500.0, 1360.0);
        assert!(s.grew(-40.0, [true, true]));
        assert_eq!(s.offset, 360.0);
    }

    #[test]
    fn reveal_scrolls_only_as_needed() {
        let mut s = scroll();
        s.reveal(100.0, 140.0);
        assert_eq!(s.target, 0.0, "already visible");
        s.reveal(900.0, 950.0);
        assert_eq!(s.target, 950.0 + REVEAL_MARGIN - 500.0);
        s.reveal(20.0, 60.0);
        assert_eq!(s.target, 0.0);
    }

    #[test]
    fn a_place_that_is_no_number_is_ignored() {
        let mut s = scroll();
        s.scroll_to(f32::NAN);
        s.jump_to(f32::NAN);
        s.scroll_by(100.0);
        assert_eq!(s.target, 100.0);
    }

    #[test]
    fn short_content_does_not_scroll() {
        let mut s = Scroll::default();
        s.set_extent(500.0, 400.0);
        s.scroll_by(100.0);
        assert!(!s.step(0.016));
        let mut boxes = Vec::new();
        s.apply(800.0, &mut boxes, &mut [], &[]);
        assert!(boxes.is_empty(), "no scrollbar");
    }

    #[test]
    fn apply_shifts_content_and_shows_a_bar() {
        let mut s = scroll();
        s.reduced = true;
        s.scroll_to(200.0);
        s.step(0.0);
        let mut boxes = vec![BoxInstance {
            rect: [0.0, 300.0, 10.0, 10.0],
            ..Default::default()
        }];
        s.apply(800.0, &mut boxes, &mut [], &[]);
        assert_eq!(boxes[0].rect[1], 100.0);
        assert_eq!(boxes.len(), 2);
        assert_eq!(boxes[1].rect[0], 791.0);
    }
}
