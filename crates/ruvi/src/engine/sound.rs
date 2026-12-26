//! What has to hold after any input, for the stress test.

use super::*;

impl<V: View> Engine<V> {
    /// Animations on, which tests do without.
    pub fn animate(&mut self) {
        self.motion.animate();
    }

    /// What is wrong with what is shown, if anything is.
    pub fn unsound(&mut self) -> Option<String> {
        let finite = |all: &[f32]| all.iter().all(|v| v.is_finite());
        for (i, b) in self.frame.boxes.iter().enumerate() {
            if !finite(&b.rect) || !finite(&b.clip) || !finite(&b.style) || !finite(&b.extra) {
                return Some(format!("box {i} is at {:?}, cut to {:?}", b.rect, b.clip));
            }
        }
        for (i, t) in self.frame.texts.iter().enumerate() {
            if !finite(&[t.x, t.y, t.size, t.wrap, t.scale]) {
                return Some(format!("label {i} is at {}, {}: {:?}", t.x, t.y, t.text));
            }
        }
        for s in std::iter::once(&self.scroll).chain(&self.areas) {
            if !(0.0..=s.max()).contains(&s.offset) {
                return Some(format!("scrolled to {} of {}", s.offset, s.max()));
            }
        }
        let items = self.view.meta().interactive;
        let there = |k: Option<usize>| {
            k.is_none_or(|k| {
                items
                    .get(k)
                    .is_some_and(|it| it.index < self.frame.boxes.len())
            })
        };
        if !there(self.motion.hovered) || !there(self.motion.focus) || !there(self.dragging) {
            return Some("the hover, the focus or a drag is on nothing".into());
        }
        // What is drawn as hovered is under the pointer.
        if !self.hover_dirty && !self.redraw {
            let now = self.interactive_at(self.cursor);
            if self.motion.hovered != now {
                let was = self.motion.hovered;
                return Some(format!("{was:?} looks hovered, the pointer is on {now:?}"));
            }
        }
        if let Some(e) = self.view.editing() {
            let len = e.shown().chars().count();
            if e.sel.caret > len || e.sel.anchor > len {
                return Some(format!("{:?} in a text of {len}", e.sel));
            }
        }
        None
    }

    /// Whether something on screen never stops moving, like a spinner.
    pub fn lively(&self) -> bool {
        let window = crate::Rect::new(0.0, 0.0, self.size.0, self.size.1);
        let mut all = self.view.meta().effects.iter();
        all.any(|e| {
            let b = self.frame.boxes.get(e.index);
            let r = b.map(|b| b.bounds().intersect(window));
            e.animate.is_some() && r.is_some_and(|r| r.w > 0.0 && r.h > 0.0)
        })
    }
}
