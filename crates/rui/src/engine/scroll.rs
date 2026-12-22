//! Page scrolling for content taller than the window: eased, clamped, with an
//! overlay scrollbar that shows while scrolling and then fades out.

use crate::{BoxInstance, TextLabel};

/// Seconds the scrollbar stays visible after the last scroll.
const BAR_SECONDS: f32 = 1.0;
const BAR_FADE: f32 = 0.3;
const EASE_SECONDS: f32 = 0.18;
/// Space kept around an element scrolled into view.
const REVEAL_MARGIN: f32 = 24.0;

#[derive(Default)]
pub(crate) struct Scroll {
    /// What is shown now.
    pub offset: f32,
    target: f32,
    max: f32,
    view_h: f32,
    content_h: f32,
    bar_left: f32,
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
        self.max = (content_h - view_h).max(0.0);
        self.target = self.target.clamp(0.0, self.max);
        self.offset = self.offset.clamp(0.0, self.max);
    }

    pub fn max(&self) -> f32 {
        self.max
    }

    pub fn can_scroll(&self) -> bool {
        self.max > 0.0
    }

    pub fn scroll_by(&mut self, dy: f32) {
        self.scroll_to(self.target + dy);
    }

    pub fn scroll_to(&mut self, y: f32) {
        if !self.can_scroll() {
            return;
        }
        self.target = y.clamp(0.0, self.max);
        self.bar_left = BAR_SECONDS;
    }

    /// Goes to `y` at once: no easing, no scrollbar.
    pub fn jump_to(&mut self, y: f32) {
        self.target = y.clamp(0.0, self.max);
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
        let gap = self.target - self.offset;
        if self.reduced || gap.abs() < 0.25 {
            self.offset = self.target;
        } else {
            self.offset += gap * (1.0 - (-dt * 3.0 / EASE_SECONDS).exp());
        }
        self.bar_left = (self.bar_left - dt).max(0.0);
        self.offset != self.target || self.bar_left > 0.0
    }

    /// For a `<scroll>` area drawn at `area` (window coordinates, after the
    /// page scrolled): moves its content up by the offset, clips it to the
    /// area. Returns the area's scrollbar, if it can scroll.
    pub fn apply_area(
        &self,
        area: [f32; 4],
        radius: f32,
        boxes: &mut [BoxInstance],
        texts: &mut [TextLabel],
        content: &crate::ScrollArea,
    ) -> Option<BoxInstance> {
        let [ax, ay, aw, ah] = area;
        let clip = crate::Rect::new(ax, ay, aw, ah);
        let end = content.boxes.1.min(boxes.len());
        for b in &mut boxes[content.boxes.0.min(end)..end] {
            b.rect[1] -= self.offset;
            if b.clip[2] > 0.0 {
                b.clip[1] -= self.offset;
                let c =
                    crate::Rect::new(b.clip[0], b.clip[1], b.clip[2], b.clip[3]).intersect(clip);
                b.clip = [c.x, c.y, c.w.max(0.01), c.h.max(0.01)];
            } else {
                b.clip = area;
                b.extra[1] = radius;
            }
        }
        let end = content.texts.1.min(texts.len());
        for t in &mut texts[content.texts.0.min(end)..end] {
            t.y -= self.offset;
            t.clip = Some(match t.clip {
                Some(mut c) => {
                    c.y -= self.offset;
                    c.intersect(clip)
                }
                None => clip,
            });
        }
        if !self.can_scroll() {
            return None;
        }
        // Always a faint track thumb, brighter while scrolling.
        let alpha = 0.18 + 0.3 * (self.bar_left / BAR_FADE).min(1.0);
        let h = (ah * ah / self.content_h).max(24.0).min(ah);
        let y = ay + (ah - h) * self.offset / self.max;
        let c = [1.0, 1.0, 1.0, alpha];
        Some(BoxInstance {
            rect: [ax + aw - 7.0, y + 3.0, 4.0, (h - 6.0).max(4.0)],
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
            // Fixed overlays stay where they are.
            let fixed_box = |i: usize| layers.iter().any(|l| l.fixed && l.has_box(i));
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
            let c = [1.0, 1.0, 1.0, alpha];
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

#[cfg(test)]
mod tests {
    use super::*;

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
