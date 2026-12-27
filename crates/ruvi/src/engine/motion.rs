//! Interaction states and animation, driven by tables `ruvi-build` generates.
//!
//! Each frame the generated layout gives the *target* boxes. This module eases
//! the boxes shown on screen toward them (for elements with a `transition`),
//! and layers on hover and press states, click ripples and the keyboard focus
//! ring.

use crate::render::Extra;
use crate::theme::Paint;
use crate::{BoxInstance, Effects, Meta, Rect, TextLabel};

const RIPPLE_SECONDS: f32 = 0.55;
const FOCUS_SECONDS: f32 = 0.12;
/// Press spring: stiff, slightly under-damped so a release springs back with a small overshoot.
const SPRING_K: f32 = 900.0;
const SPRING_DAMPING: f32 = 0.55;
/// A keyboard "tap" holds the press this long before releasing.
const TAP_SECONDS: f32 = 0.09;

#[derive(Clone, Copy, Default)]
struct Spring {
    x: f32,
    v: f32,
}

struct Ripple {
    interactive: usize,
    /// Where it started, as a fraction of the box.
    u: f32,
    v: f32,
    age: f32,
}

pub(crate) struct Motion {
    shown: Vec<BoxInstance>,
    /// They were put where they belong since the last step.
    snapped: bool,
    hover: Vec<f32>,
    press: Vec<Spring>,
    ripples: Vec<Ripple>,
    pub hovered: Option<usize>,
    pressed: Option<usize>,
    tap_left: f32,
    pub focus: Option<usize>,
    pub focus_visible: bool,
    /// The boxes of an element that is panned now: what moves in it goes with
    /// the finger, and only eases once that is gone.
    pub follows: std::ops::Range<usize>,
    focus_amount: f32,
    reduced: bool,
    /// `reduced` whatever the window says.
    forced: bool,
    ripple: bool,
}

impl Motion {
    pub fn new(meta: &Meta, reduced: bool) -> Self {
        let n = meta.interactive.len();
        Self {
            shown: Vec::new(),
            snapped: false,
            hover: vec![0.0; n],
            press: vec![Spring::default(); n],
            ripples: Vec::new(),
            hovered: None,
            pressed: None,
            tap_left: 0.0,
            focus: None,
            focus_visible: false,
            follows: 0..0,
            focus_amount: 0.0,
            reduced,
            forced: reduced,
            ripple: true,
        }
    }

    /// Animations on, whatever it was made with.
    pub fn animate(&mut self) {
        self.forced = false;
    }

    /// What the window allows from now on.
    pub fn allow(&mut self, e: Effects) {
        self.reduced = self.forced || !e.animation;
        self.ripple = e.ripple && !self.reduced;
        if !self.ripple {
            self.ripples.clear();
        }
    }

    /// Takes new target boxes from layout. `snap` skips transitions (first frame, resize).
    pub fn retarget(&mut self, target: &[BoxInstance], snap: bool) {
        if snap || self.shown.len() != target.len() {
            target.clone_into(&mut self.shown);
            self.snapped = true;
        }
    }

    /// Presses element `k` at (`u`, `v`): fractions of its box, where the
    /// ripple starts.
    pub fn press(&mut self, meta: &Meta, k: usize, (u, v): (f32, f32)) {
        self.pressed = Some(k);
        self.tap_left = 0.0;
        if meta.interactive[k].ripple.is_some() && self.ripple && !self.reduced {
            self.ripples.push(Ripple {
                interactive: k,
                u: u.clamp(0.0, 1.0),
                v: v.clamp(0.0, 1.0),
                age: 0.0,
            });
        }
    }

    /// No animations.
    /// For a test: moves as for people who didn't ask for less motion.
    pub fn move_freely(&mut self) {
        (self.forced, self.reduced) = (false, false);
    }

    pub fn reduced(&self) -> bool {
        self.reduced
    }

    pub fn release(&mut self) {
        if self.tap_left <= 0.0 {
            self.pressed = None;
        }
    }

    /// A press and release from the keyboard, rippling from the center.
    pub fn tap(&mut self, meta: &Meta, k: usize) {
        self.press(meta, k, (0.5, 0.5));
        self.tap_left = TAP_SECONDS;
    }

    /// Advances every animation by `dt` seconds. Returns true while anything is still moving.
    pub fn step(
        &mut self,
        dt: f32,
        target: &[BoxInstance],
        meta: &Meta,
        paint: Paint<'_>,
        turning: bool,
    ) -> bool {
        let mut moving = false;
        if self.shown.len() != target.len() {
            target.clone_into(&mut self.shown);
            self.snapped = true;
        }
        // In the colors of the theme, not on the way to them.
        let turning = std::mem::take(&mut self.snapped) | turning;

        // Transitions toward the layout's targets.
        for (i, (shown, goal)) in self.shown.iter_mut().zip(target).enumerate() {
            let themed;
            let goal = match paint.is_plain() {
                true => goal,
                false => {
                    themed = paint.boxed(goal);
                    &themed
                }
            };
            let t = meta.transitions.get(i).copied().unwrap_or(0.0);
            if t <= 0.0 || self.reduced {
                *shown = *goal;
                continue;
            }
            // Appearing and disappearing boxes (list slots) snap.
            let empty = |b: &BoxInstance| b.rect[2] <= 0.0 || b.rect[3] <= 0.0;
            if empty(shown) || empty(goal) {
                *shown = *goal;
                continue;
            }
            // Position and clip snap so a box never lags behind its labels;
            // size, colors and shadow ease.
            shown.rect[0] = goal.rect[0];
            shown.rect[1] = goal.rect[1];
            // Without a width it isn't one, but says where the box moves to.
            if goal.clip[2] > 0.0 || shown.clip[2] > 0.0 {
                shown.clip = goal.clip;
            }
            if goal.clip[2] <= 0.0 && self.follows.contains(&i) {
                shown.clip = goal.clip;
            }
            if turning {
                // The theme's colors ease by themselves, all at one pace.
                shown.bg_color_start = goal.bg_color_start;
                shown.bg_color_end = goal.bg_color_end;
                shown.shadow_color = goal.shadow_color;
                shown.border_color = goal.border_color;
            }
            let a = ease_factor(dt, t);
            let s: &mut [f32; 32] = bytemuck::cast_mut(shown);
            let g: &[f32; 32] = bytemuck::cast_ref(goal);
            let mut far = false;
            for (i, (x, y)) in s.iter_mut().zip(g).enumerate() {
                *x += (*y - *x) * a;
                far |= (*y - *x).abs() > SETTLE[i / 4];
            }
            if far {
                moving = true;
            } else {
                *shown = *goal;
            }
        }

        if self.tap_left > 0.0 {
            self.tap_left -= dt;
            if self.tap_left <= 0.0 {
                self.pressed = None;
            }
            moving = true;
        }

        for (k, it) in meta.interactive.iter().enumerate() {
            // Hover eases; press is a spring so releases bounce a little.
            let goal = if self.hovered == Some(k) { 1.0 } else { 0.0 };
            let h = &mut self.hover[k];
            if self.reduced || it.transition <= 0.0 {
                *h = goal;
            } else {
                *h += (goal - *h) * ease_factor(dt, it.transition);
                if (goal - *h).abs() < 0.002 {
                    *h = goal;
                } else {
                    moving = true;
                }
            }

            let goal = if self.pressed == Some(k) { 1.0 } else { 0.0 };
            let p = &mut self.press[k];
            if self.reduced || it.transition <= 0.0 {
                *p = Spring { x: goal, v: 0.0 };
                continue;
            }
            let c = 2.0 * SPRING_DAMPING * SPRING_K.sqrt();
            let steps = (dt / (1.0 / 240.0)).ceil().max(1.0);
            let h = dt / steps;
            for _ in 0..steps as usize {
                p.v += (SPRING_K * (goal - p.x) - c * p.v) * h;
                p.x += p.v * h;
            }
            if (goal - p.x).abs() < 0.001 && p.v.abs() < 0.01 {
                *p = Spring { x: goal, v: 0.0 };
            } else {
                moving = true;
            }
        }

        for r in &mut self.ripples {
            r.age += dt;
        }
        self.ripples.retain(|r| r.age < RIPPLE_SECONDS);
        moving |= !self.ripples.is_empty();

        let goal = if self.focus.is_some() && self.focus_visible {
            1.0
        } else {
            0.0
        };
        if self.reduced {
            self.focus_amount = goal;
        } else if self.focus_amount != goal {
            self.focus_amount += (goal - self.focus_amount) * ease_factor(dt, FOCUS_SECONDS);
            if (goal - self.focus_amount).abs() < 0.01 {
                self.focus_amount = goal;
            } else {
                moving = true;
            }
        }
        moving
    }

    /// Builds what to draw this frame from the eased boxes and the layout's labels.
    pub fn compose(
        &self,
        texts: &[TextLabel],
        meta: &Meta,
        paint: Paint<'_>,
        out_boxes: &mut Vec<BoxInstance>,
        out_texts: &mut Vec<TextLabel>,
    ) {
        out_boxes.clear();
        out_boxes.extend_from_slice(&self.shown);
        if out_texts.len() == texts.len() {
            // Reuses each label's string buffer instead of allocating ~one per label per frame.
            out_texts.clone_from_slice(texts);
        } else {
            out_texts.clear();
            out_texts.extend_from_slice(texts);
        }
        if !paint.is_plain() {
            for t in out_texts.iter_mut() {
                t.color = paint.of(t.color);
            }
        }

        for (k, it) in meta.interactive.iter().enumerate() {
            let h = self.hover[k];
            let p = self.press[k].x;
            let Some(b) = out_boxes.get_mut(it.index) else {
                continue;
            };
            if let Some((a, z)) = it.hover_bg {
                b.bg_color_start = mix4(b.bg_color_start, paint.of(a), h);
                b.bg_color_end = mix4(b.bg_color_end, paint.of(z), h);
            }
            if let Some((a, z)) = it.press_bg {
                let p = p.clamp(0.0, 1.0);
                b.bg_color_start = mix4(b.bg_color_start, paint.of(a), p);
                b.bg_color_end = mix4(b.bg_color_end, paint.of(z), p);
            }
            if let Some(s) = it.hover_shadow {
                b.shadow_color = mix4(b.shadow_color, paint.of(s.color), h);
                b.style[1] += (s.blur - b.style[1]) * h;
                b.style[2] += (s.x - b.style[2]) * h;
                b.style[3] += (s.y - b.style[3]) * h;
            }
            if let Some(c) = it.hover_border {
                b.border_color = mix4(b.border_color, paint.of(c), h);
            }

            if h > 0.0 && (it.hover_text.is_some() || it.hover_opacity != 1.0) {
                let show = 1.0 + (it.hover_opacity - 1.0) * h;
                for t in &mut out_texts[it.texts.0..it.texts.1] {
                    if let Some(c) = it.hover_text {
                        t.color = mix4(t.color, paint.of(c), h);
                    }
                    t.color[3] *= show;
                }
                for b in &mut out_boxes[it.boxes.0..it.boxes.1] {
                    b.fade(show);
                }
            }

            let (scale, lift) = match self.reduced {
                true => (1.0, 0.0),
                false => (
                    (1.0 + (it.hover_scale - 1.0) * h) * (1.0 + (it.press_scale - 1.0) * p),
                    -it.hover_lift * h,
                ),
            };
            if scale != 1.0 || lift != 0.0 {
                let r = out_boxes[it.index].rect;
                let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
                let map = |x: f32, y: f32| (cx + (x - cx) * scale, cy + (y - cy) * scale + lift);
                for b in &mut out_boxes[it.boxes.0..it.boxes.1] {
                    let (x, y) = map(b.rect[0], b.rect[1]);
                    b.rect = [x, y, b.rect[2] * scale, b.rect[3] * scale];
                    b.style[0] *= scale;
                    b.style[1] *= scale;
                    if b.clip[2] > 0.0 {
                        let (x, y) = map(b.clip[0], b.clip[1]);
                        b.clip = [x, y, b.clip[2] * scale, b.clip[3] * scale];
                    }
                }
                for t in &mut out_texts[it.texts.0..it.texts.1] {
                    (t.x, t.y) = map(t.x, t.y);
                    t.scale *= scale;
                    if let Some(c) = &mut t.clip {
                        (c.x, c.y) = map(c.x, c.y);
                        c.w *= scale;
                        c.h *= scale;
                    }
                }
            }
        }
    }

    /// Click ripples and the keyboard focus ring, around `boxes` as they are
    /// drawn (after scrolling). They are kept out of the box list, whose
    /// indexes everything else goes by.
    pub fn decorate(
        &self,
        meta: &Meta,
        paint: Paint<'_>,
        boxes: &[BoxInstance],
        out: &mut Vec<Extra>,
    ) {
        for r in &self.ripples {
            let it = &meta.interactive[r.interactive];
            let (Some(color), Some(host)) = (it.ripple, boxes.get(it.index)) else {
                continue;
            };
            let color = paint.of(color);
            let [x, y, w, h] = host.rect;
            let (px, py) = (x + r.u * w, y + r.v * h);
            let far = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)]
                .iter()
                .map(|(cx, cy)| ((cx - px).powi(2) + (cy - py).powi(2)).sqrt())
                .fold(0.0, f32::max);
            let t = (r.age / RIPPLE_SECONDS).clamp(0.0, 1.0);
            let grow = 1.0 - (1.0 - (t / 0.75).min(1.0)).powi(3);
            let radius = (far * grow).max(1.0);
            let alpha = color[3] * (1.0 - t).powf(1.5);
            let c = [color[0], color[1], color[2], alpha];
            // Inside its box, and where a <scroll> area shows that box.
            let clip = if host.clip[2] > 0.0 {
                let [cx, cy, cw, ch] = host.clip;
                let c = host.bounds().intersect(Rect::new(cx, cy, cw, ch));
                [c.x, c.y, c.w.max(0.01), c.h.max(0.01)]
            } else {
                host.rect
            };
            // Right above its box, under the box's children.
            out.push(Extra {
                after: it.index,
                over: false,
                instance: BoxInstance {
                    rect: [px - radius, py - radius, radius * 2.0, radius * 2.0],
                    bg_color_start: c,
                    bg_color_end: c,
                    style: [radius, 0.0, 0.0, 0.0],
                    clip,
                    extra: [0.0, host.style[0], 0.0, 0.0],
                    ..Default::default()
                },
            });
        }

        let Some(it) = self.focus.map(|k| &meta.interactive[k]) else {
            return;
        };
        let Some(host) = boxes.get(it.index) else {
            return;
        };
        let hidden = host.rect[2] <= 0.0 || host.rect[3] <= 0.0;
        if self.focus_amount <= 0.0 || hidden {
            return;
        }
        let host = frame_of(
            host,
            &boxes[it.index..it.boxes.1.clamp(it.index, boxes.len())],
        );
        let grow = 3.0 + 2.0 * (1.0 - self.focus_amount);
        let mut c = paint.of(meta.focus_color);
        c[3] *= self.focus_amount;
        let [x, y, w, h] = host.rect;
        // Above the element and everything in it.
        out.push(Extra {
            after: it.boxes.1.max(it.index + 1) - 1,
            over: false,
            instance: BoxInstance {
                rect: [x - grow, y - grow, w + grow * 2.0, h + grow * 2.0],
                style: [host.style[0] + grow, 0.0, 0.0, 0.0],
                border_color: c,
                clip: host.clip,
                extra: [2.0, host.extra[1], 0.0, 0.0],
                ..Default::default()
            },
        });
    }
}

/// What the focus ring goes around: `host`, or what looks like it. A text field
/// with a line for hints below it draws nothing itself; its frame is in it, as
/// wide and at the same top.
fn frame_of<'a>(host: &'a BoxInstance, inside: &'a [BoxInstance]) -> &'a BoxInstance {
    let seen = |b: &BoxInstance| {
        let border = b.extra[0] > 0.0 && b.border_color[3] > 0.0;
        border || b.bg_color_start[3] > 0.0 || b.bg_color_end[3] > 0.0
    };
    if seen(host) {
        return host;
    }
    let near = |a: f32, b: f32| (a - b).abs() < 1.0;
    let mut same = inside.iter().filter(|b| {
        (0..3).all(|i| near(b.rect[i], host.rect[i])) && b.rect[3] <= host.rect[3] + 1.0
    });
    same.find(|b| b.rect[3] > 0.0 && seen(b)).unwrap_or(host)
}

/// How close each `BoxInstance` field (4 floats each) must get before a
/// transition snaps and stops: rect, colors x3, style, border color, clip, extra.
/// Sub-pixel and sub-1/255 differences don't show, so frames stop as soon as they settle.
const SETTLE: [f32; 8] = [0.4, 0.004, 0.004, 0.004, 0.2, 0.004, 0.4, 0.05];

/// Fraction of the remaining distance to cover in `dt` for an ease lasting about `seconds`.
pub(super) fn ease_factor(dt: f32, seconds: f32) -> f32 {
    1.0 - (-dt * 3.0 / seconds.max(1e-3)).exp()
}

fn mix4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Paint = Paint::PLAIN;
    use crate::Interactive;

    static ITEMS: [Interactive; 1] = [Interactive {
        multiline: false,
        value: None,
        id: Some("go"),
        index: 0,
        boxes: (0, 2),
        texts: (0, 1),
        hover_bg: Some(([1.0; 4], [1.0; 4])),
        press_bg: None,
        hover_shadow: None,
        hover_border: None,
        hover_text: None,
        hover_opacity: 1.0,
        hover_scale: 1.0,
        press_scale: 0.9,
        hover_lift: 4.0,
        ripple: Some([1.0, 1.0, 1.0, 0.5]),
        transition: 0.15,
        drag: false,
        drag_back: 0,
        edit: false,
        keys: None,
        context: None,
    }];
    static META: Meta = Meta {
        theme: &crate::theme::Theme::NONE,
        aria: &[],
        box_ids: &[Some("go"), None],
        transitions: &[0.0, 0.3],
        interactive: &ITEMS,
        focus_color: [0.0, 0.0, 1.0, 1.0],
        lists: &[],
        layers: &[],
        images: &[],
        scrolls: &[],
        clips: &[],
        raised: &[],
        stays: &[],
        lifts: &[],
        cursors: &[],
        watches: &[],
        effects: &[],
    };

    fn boxes() -> Vec<BoxInstance> {
        let mut a = BoxInstance {
            rect: [0.0, 0.0, 100.0, 40.0],
            ..Default::default()
        };
        a.bg_color_start = [0.0, 0.0, 0.0, 1.0];
        a.bg_color_end = a.bg_color_start;
        let b = BoxInstance {
            rect: [10.0, 10.0, 20.0, 20.0],
            ..Default::default()
        };
        vec![a, b]
    }

    fn label() -> Vec<TextLabel> {
        vec![TextLabel {
            text: "Go".into(),
            x: 10.0,
            y: 10.0,
            size: 14.0,
            weight: 400,
            color: [1.0; 4],
            clip: None,
            scale: 1.0,
            wrap: 0.0,
            look: crate::Look::PLAIN,
            cut: false,
            highlight: None,
        }]
    }

    fn motion() -> Motion {
        let mut m = Motion::new(&META, false);
        m.retarget(&boxes(), true);
        m
    }

    fn settle(m: &mut Motion, target: &[BoxInstance]) -> usize {
        (0..600)
            .take_while(|_| m.step(1.0 / 60.0, target, &META, PLAIN, false))
            .count()
    }

    fn compose(m: &Motion) -> (Vec<BoxInstance>, Vec<TextLabel>) {
        let (mut b, mut t) = (Vec::new(), Vec::new());
        m.compose(&label(), &META, PLAIN, &mut b, &mut t);
        (b, t)
    }

    fn decorate(m: &Motion) -> Vec<Extra> {
        let mut out = Vec::new();
        m.decorate(&META, PLAIN, &compose(m).0, &mut out);
        out
    }

    #[test]
    fn hover_eases_in_and_lifts_the_subtree() {
        let mut m = motion();
        m.hovered = Some(0);
        m.step(1.0 / 60.0, &boxes(), &META, PLAIN, false);
        let (b, _) = compose(&m);
        let partly = b[0].bg_color_start[0];
        assert!(partly > 0.0 && partly < 1.0, "eases, not jumps: {partly}");
        assert!(
            settle(&mut m, &boxes()) < 60,
            "hover settles within a second"
        );
        let (b, t) = compose(&m);
        assert_eq!(b[0].bg_color_start, [1.0; 4]);
        assert_eq!(b[0].rect[1], -4.0);
        assert_eq!(b[1].rect[1], 6.0, "children lift with it");
        assert_eq!(t[0].y, 6.0, "and so do labels");
    }

    #[test]
    fn press_shrinks_and_springs_back_with_overshoot() {
        let mut m = motion();
        m.press(&META, 0, (0.2, 0.5));
        settle(&mut m, &boxes());
        let (b, t) = compose(&m);
        assert!(
            (b[0].rect[2] - 90.0).abs() < 0.5,
            "pressed to 90%: {:?}",
            b[0].rect
        );
        assert!((t[0].scale - 0.9).abs() < 0.01);

        m.release();
        let mut widest: f32 = 0.0;
        for _ in 0..120 {
            m.step(1.0 / 60.0, &boxes(), &META, PLAIN, false);
            widest = widest.max(compose(&m).0[0].rect[2]);
        }
        assert!(widest > 100.0, "overshoots on release: {widest}");
        assert!(
            (compose(&m).0[0].rect[2] - 100.0).abs() < 0.01,
            "and comes to rest"
        );
    }

    #[test]
    fn ripple_sits_above_its_box_clipped_to_it_then_fades() {
        let mut m = motion();
        m.press(&META, 0, (0.25, 0.5));
        m.release();
        m.step(0.1, &boxes(), &META, PLAIN, false);
        let (b, _) = compose(&m);
        assert_eq!(b.len(), 2, "the box list keeps its indexes");
        let extras = decorate(&m);
        assert_eq!((extras.len(), extras[0].after), (1, 0));
        let ripple = extras[0].instance;
        assert_eq!(ripple.clip, b[0].rect);
        assert!(ripple.bg_color_start[3] > 0.0 && ripple.bg_color_start[3] < 0.5);
        assert!(settle(&mut m, &boxes()) < 60);
        assert!(decorate(&m).is_empty(), "gone once finished");
    }

    #[test]
    fn transitions_ease_box_changes_and_snap_on_resize() {
        let mut m = motion();
        let mut target = boxes();
        target[1].rect[2] = 80.0;
        m.retarget(&target, false);
        m.step(1.0 / 60.0, &target, &META, PLAIN, false);
        let w = compose(&m).0[1].rect[2];
        assert!(w > 20.0 && w < 80.0, "box 1 has a transition: {w}");
        settle(&mut m, &target);
        assert_eq!(compose(&m).0[1].rect[2], 80.0);

        target[1].rect[2] = 10.0;
        m.retarget(&target, true);
        assert_eq!(compose(&m).0[1].rect[2], 10.0);
    }

    #[test]
    fn the_window_can_turn_effects_off_and_on() {
        let mut m = motion();
        let on = Effects::default();
        m.press(&META, 0, (0.5, 0.5));
        m.allow(Effects {
            ripple: false,
            ..on
        });
        assert!(decorate(&m).is_empty(), "the ripple under way too");
        m.step(0.5, &boxes(), &META, PLAIN, false);
        assert!(compose(&m).0[0].rect[2] < 95.0, "it still gives way");
        m.allow(Effects {
            animation: false,
            ..on
        });
        m.step(0.001, &boxes(), &META, PLAIN, false);
        assert_eq!(compose(&m).0[0].rect[2], 100.0, "nothing moves");
        m.allow(on);
        m.press(&META, 0, (0.5, 0.5));
        m.step(0.1, &boxes(), &META, PLAIN, false);
        assert!(!decorate(&m).is_empty());
    }

    #[test]
    fn focus_ring_draws_around_the_focused_box() {
        let mut m = motion();
        m.focus = Some(0);
        m.focus_visible = true;
        settle(&mut m, &boxes());
        let extras = decorate(&m);
        assert_eq!(extras[0].after, 1, "above the element's children");
        let ring = extras[0].instance;
        assert_eq!(ring.rect, [-3.0, -3.0, 106.0, 46.0]);
        assert_eq!(ring.extra[0], 2.0);
        assert_eq!(ring.border_color, [0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn the_focus_ring_goes_around_what_is_seen() {
        let at = |rect, border: f32| BoxInstance {
            rect,
            border_color: [1.0; 4],
            extra: [border, 0.0, 0.0, 0.0],
            ..Default::default()
        };
        let plain = at([0.0, 0.0, 200.0, 70.0], 0.0);
        let frame = at([0.0, 0.0, 200.0, 50.0], 1.0);
        let button = at([170.0, 10.0, 24.0, 24.0], 1.0);
        let of = |host: &BoxInstance, inside: &[BoxInstance]| frame_of(host, inside).rect[3];
        assert_eq!(of(&plain, &[plain, frame, button]), 50.0);
        assert_eq!(of(&plain, &[plain, button]), 70.0, "not a part of it");
        let own = at([0.0, 0.0, 200.0, 70.0], 1.0);
        assert_eq!(of(&own, &[own, frame]), 70.0, "it has a frame itself");
    }

    #[test]
    fn a_new_place_comes_in_the_themes_colors() {
        // The first token is marked with 1 or with 0, whichever it is.
        let red = |n: u32| {
            [
                f32::from_bits(1.0f32.to_bits() & !crate::theme::BITS | n),
                0.0,
                0.0,
                1.0,
            ]
        };
        let green = [0.0, 1.0, 0.0, 1.0];
        let token = |mark| crate::theme::Token {
            name: "a",
            mark,
            dark: mark,
            light: green,
            mix: 0.0,
        };
        let paint = |n| Paint::new(vec![token(red(n))].leak(), vec![green].leak());
        let n = (0..2).find(|&n| paint(n).of(red(n)) == green);
        let n = n.expect("it is found");
        let mut m = motion();
        let mut target = boxes();
        target[1].bg_color_start = red(n);
        m.retarget(&target, true);
        m.step(0.0, &target, &META, paint(n), false);
        assert_eq!(compose(&m).0[1].bg_color_start, green, "not on its way");
    }

    #[test]
    fn reduced_motion_snaps() {
        let mut m = motion();
        m.reduced = true;
        m.hovered = Some(0);
        m.press(&META, 0, (0.0, 0.0));
        assert!(!m.step(1.0 / 60.0, &boxes(), &META, PLAIN, false));
        assert!(decorate(&m).is_empty(), "no ripple");
    }
}
