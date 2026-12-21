//! Interaction states and animation, driven by tables `rui-build` generates.
//!
//! Each frame the generated layout gives the *target* boxes. This module eases
//! the boxes shown on screen toward them (for elements with a `transition`),
//! and layers on hover and press states, click ripples and the keyboard focus
//! ring.

use crate::{BoxInstance, TextLabel};

/// Build-time facts about a UI that the runtime needs for interaction.
#[derive(Debug)]
pub struct Meta {
    /// `id` of each box, by box index.
    pub box_ids: &'static [Option<&'static str>],
    /// Transition time of each box in seconds; 0 snaps.
    pub transitions: &'static [f32],
    /// Boxes with hover or press styles, in document order.
    pub interactive: &'static [Interactive],
    /// sRGB color of the keyboard focus ring.
    pub focus_color: [f32; 4],
    /// Where each `<list>`'s slots are among the boxes.
    pub lists: &'static [ListMeta],
    /// Overlays: drawn above the page and hit first, in order.
    pub layers: &'static [Layer],
    /// `<img>` boxes.
    pub images: &'static [crate::ImageMeta],
    /// `<scroll>` areas.
    pub scrolls: &'static [ScrollArea],
}

/// A `<scroll>` box and the boxes and labels that scroll inside it.
#[derive(Debug)]
pub struct ScrollArea {
    pub index: usize,
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
}

/// An `<overlay>`'s boxes and labels. Its first box is the backdrop; while
/// that has a size the layer is open and takes every click.
#[derive(Debug)]
pub struct Layer {
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    /// Placed against the window, so page scrolling doesn't move it.
    pub fixed: bool,
    /// A tooltip: shown only while the pointer is over this box.
    pub hover: Option<usize>,
}

impl Layer {
    /// For a tooltip: whether the pointer at `(x, y)` (window coordinates,
    /// `scroll` down the page) is over its box. Always true for the rest.
    pub fn hovered(&self, boxes: &[crate::BoxInstance], (x, y): (f32, f32), scroll: f32) -> bool {
        match self.hover {
            None => true,
            Some(b) => boxes
                .get(b)
                .is_some_and(|b| b.bounds().contains(x, y + scroll)),
        }
    }
}

/// The boxes of a `<list>`: `max` slots of `stride` boxes from `first_box`.
#[derive(Debug)]
pub struct ListMeta {
    pub first_box: usize,
    pub stride: usize,
    pub max: usize,
    /// A virtual list: the distance from one row to the next. 0 otherwise.
    pub pitch: f32,
    /// A list inside another list's rows (nested `v-for`): the outer list.
    /// `first_box` is then in the outer list's first row, and each outer
    /// row has its own copy of this list.
    pub parent: Option<usize>,
}

impl Meta {
    /// The list row (slot) box `index` belongs to, if it is inside a
    /// `<list>` row. In a virtual list, add the window's first row.
    pub fn item_of(&self, index: usize) -> Option<usize> {
        self.slot_of(index).map(|(_, s)| s)
    }

    /// The list (by `lists` index) and slot box `index` is in: the
    /// innermost list. For a nested list the slot counts across the outer
    /// rows: outer row `o`, inner slot `j` is `o * max + j`.
    pub fn slot_of(&self, index: usize) -> Option<(usize, usize)> {
        let within = |l: &ListMeta, i: usize| {
            let end = l.first_box + l.stride * l.max;
            (l.stride > 0 && (l.first_box..end).contains(&i)).then(|| (i - l.first_box) / l.stride)
        };
        let mut found = None;
        for (k, l) in self.lists.iter().enumerate() {
            match l.parent {
                None => {
                    if found.is_none() {
                        found = within(l, index).map(|s| (k, s));
                    }
                }
                Some(p) => {
                    let o = &self.lists[p];
                    let Some(row) = within(o, index) else {
                        continue;
                    };
                    if let Some(j) = within(l, index - row * o.stride) {
                        return Some((k, row * l.max + j));
                    }
                }
            }
        }
        found
    }

    /// Box `index` (in the first row of `list`, if any) and its copies in
    /// every row.
    pub fn copies(&self, index: usize, list: Option<usize>) -> Vec<usize> {
        let Some(l) = list.and_then(|l| self.lists.get(l)) else {
            return vec![index];
        };
        let inner = (0..l.max).map(|j| index + j * l.stride);
        match l.parent.and_then(|p| self.lists.get(p)) {
            None => inner.collect(),
            Some(o) => (0..o.max)
                .flat_map(|r| inner.clone().map(move |i| i + r * o.stride))
                .collect(),
        }
    }
}

/// A drop shadow: offset, blur and sRGB color.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub color: [f32; 4],
}

/// How one box reacts to the pointer and keyboard.
#[derive(Clone, Debug)]
pub struct Interactive {
    /// Clicks report this; boxes with an id are also reachable with Tab.
    pub id: Option<&'static str>,
    /// Index of the box itself.
    pub index: usize,
    /// Box and label index ranges of its subtree (itself included), which
    /// scale and lift with it.
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    pub hover_bg: Option<([f32; 4], [f32; 4])>,
    pub press_bg: Option<([f32; 4], [f32; 4])>,
    pub hover_shadow: Option<Shadow>,
    pub hover_border: Option<[f32; 4]>,
    pub hover_scale: f32,
    pub press_scale: f32,
    /// Pixels the subtree rises while hovered.
    pub hover_lift: f32,
    /// Ripple color, or `None` for no ripple.
    pub ripple: Option<[f32; 4]>,
    /// Seconds for hover changes.
    pub transition: f32,
    /// It has `@drag`: pressing it captures the pointer, and every move
    /// reports where the pointer is across it.
    pub drag: bool,
    /// A `v-model` text box: pressing it places the caret.
    pub edit: bool,
}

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
    hover: Vec<f32>,
    press: Vec<Spring>,
    ripples: Vec<Ripple>,
    pub hovered: Option<usize>,
    pressed: Option<usize>,
    tap_left: f32,
    pub focus: Option<usize>,
    pub focus_visible: bool,
    focus_amount: f32,
    reduced: bool,
}

impl Motion {
    pub fn new(meta: &Meta) -> Self {
        let n = meta.interactive.len();
        Self {
            shown: Vec::new(),
            hover: vec![0.0; n],
            press: vec![Spring::default(); n],
            ripples: Vec::new(),
            hovered: None,
            pressed: None,
            tap_left: 0.0,
            focus: None,
            focus_visible: false,
            focus_amount: 0.0,
            reduced: std::env::var_os("RUI_REDUCED_MOTION").is_some_and(|v| v != "0"),
        }
    }

    /// Takes new target boxes from layout. `snap` skips transitions (first frame, resize).
    pub fn retarget(&mut self, target: &[BoxInstance], snap: bool) {
        if snap || self.shown.len() != target.len() {
            self.shown = target.to_vec();
        }
    }

    pub fn press(&mut self, meta: &Meta, k: usize, x: f32, y: f32) {
        self.pressed = Some(k);
        self.tap_left = 0.0;
        if meta.interactive[k].ripple.is_some() && !self.reduced {
            let r = self.shown[meta.interactive[k].index].rect;
            let u = ((x - r[0]) / r[2].max(1.0)).clamp(0.0, 1.0);
            let v = ((y - r[1]) / r[3].max(1.0)).clamp(0.0, 1.0);
            self.ripples.push(Ripple {
                interactive: k,
                u,
                v,
                age: 0.0,
            });
        }
    }

    pub fn release(&mut self) {
        if self.tap_left <= 0.0 {
            self.pressed = None;
        }
    }

    /// A press and release from the keyboard, rippling from the center.
    pub fn tap(&mut self, meta: &Meta, k: usize) {
        let r = self.shown[meta.interactive[k].index].rect;
        self.press(meta, k, r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        self.tap_left = TAP_SECONDS;
    }

    /// Advances every animation by `dt` seconds. Returns true while anything is still moving.
    pub fn step(&mut self, dt: f32, target: &[BoxInstance], meta: &Meta) -> bool {
        let mut moving = false;
        if self.shown.len() != target.len() {
            self.shown = target.to_vec();
        }

        // Transitions toward the layout's targets.
        for (i, (shown, goal)) in self.shown.iter_mut().zip(target).enumerate() {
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
            shown.clip = goal.clip;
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
            if self.reduced {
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

        for (k, it) in meta.interactive.iter().enumerate() {
            let h = self.hover[k];
            let p = self.press[k].x;
            let Some(b) = out_boxes.get_mut(it.index) else {
                continue;
            };
            if let Some((a, z)) = it.hover_bg {
                b.bg_color_start = mix4(b.bg_color_start, a, h);
                b.bg_color_end = mix4(b.bg_color_end, z, h);
            }
            if let Some((a, z)) = it.press_bg {
                let p = p.clamp(0.0, 1.0);
                b.bg_color_start = mix4(b.bg_color_start, a, p);
                b.bg_color_end = mix4(b.bg_color_end, z, p);
            }
            if let Some(s) = it.hover_shadow {
                b.shadow_color = mix4(b.shadow_color, s.color, h);
                b.style[1] += (s.blur - b.style[1]) * h;
                b.style[2] += (s.x - b.style[2]) * h;
                b.style[3] += (s.y - b.style[3]) * h;
            }
            if let Some(c) = it.hover_border {
                b.border_color = mix4(b.border_color, c, h);
            }

            let scale = (1.0 + (it.hover_scale - 1.0) * h) * (1.0 + (it.press_scale - 1.0) * p);
            let lift = -it.hover_lift * h;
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

        // Ripples go right above the box they belong to, under its children.
        let mut inserts: Vec<(usize, BoxInstance)> = Vec::new();
        for r in &self.ripples {
            let it = &meta.interactive[r.interactive];
            let Some(color) = it.ripple else { continue };
            let host = out_boxes[it.index];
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
            inserts.push((
                it.index + 1,
                BoxInstance {
                    rect: [px - radius, py - radius, radius * 2.0, radius * 2.0],
                    bg_color_start: c,
                    bg_color_end: c,
                    style: [radius, 0.0, 0.0, 0.0],
                    clip: host.rect,
                    extra: [0.0, host.style[0], 0.0, 0.0],
                    ..Default::default()
                },
            ));
        }
        inserts.sort_by_key(|i| std::cmp::Reverse(i.0));
        for (at, b) in inserts {
            out_boxes.insert(at.min(out_boxes.len()), b);
        }

        if let Some(k) = self.focus {
            if self.focus_amount > 0.0 {
                let it = &meta.interactive[k];
                // The host is unaffected by ripple inserts above it, so look it up by position.
                let host = self.focused_rect(meta, out_boxes, k);
                let grow = 3.0 + 2.0 * (1.0 - self.focus_amount);
                let mut c = meta.focus_color;
                c[3] *= self.focus_amount;
                out_boxes.push(BoxInstance {
                    rect: [
                        host[0] - grow,
                        host[1] - grow,
                        host[2] + grow * 2.0,
                        host[3] + grow * 2.0,
                    ],
                    style: [
                        self.shown.get(it.index).map_or(0.0, |b| b.style[0]) + grow,
                        0.0,
                        0.0,
                        0.0,
                    ],
                    border_color: c,
                    extra: [2.0, 0.0, 0.0, 0.0],
                    ..Default::default()
                });
            }
        }
    }

    fn focused_rect(&self, meta: &Meta, out: &[BoxInstance], k: usize) -> [f32; 4] {
        let index = meta.interactive[k].index;
        let before = self
            .ripples
            .iter()
            .filter(|r| meta.interactive[r.interactive].index < index)
            .count();
        out.get(index + before).map_or([0.0; 4], |b| b.rect)
    }
}

/// Fraction of the remaining distance to cover in `dt` for an ease lasting about `seconds`.
/// How close each `BoxInstance` field (4 floats each) must get before a
/// transition snaps and stops: rect, colors x3, style, border color, clip, extra.
/// Sub-pixel and sub-1/255 differences don't show, so frames stop as soon as they settle.
const SETTLE: [f32; 8] = [0.4, 0.004, 0.004, 0.004, 0.2, 0.004, 0.4, 0.05];

fn ease_factor(dt: f32, seconds: f32) -> f32 {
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

    static ITEMS: [Interactive; 1] = [Interactive {
        id: Some("go"),
        index: 0,
        boxes: (0, 2),
        texts: (0, 1),
        hover_bg: Some(([1.0; 4], [1.0; 4])),
        press_bg: None,
        hover_shadow: None,
        hover_border: None,
        hover_scale: 1.0,
        press_scale: 0.9,
        hover_lift: 4.0,
        ripple: Some([1.0, 1.0, 1.0, 0.5]),
        transition: 0.15,
        drag: false,
        edit: false,
    }];
    static META: Meta = Meta {
        box_ids: &[Some("go"), None],
        transitions: &[0.0, 0.3],
        interactive: &ITEMS,
        focus_color: [0.0, 0.0, 1.0, 1.0],
        lists: &[],
        layers: &[],
        images: &[],
        scrolls: &[],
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
        }]
    }

    fn motion() -> Motion {
        let mut m = Motion::new(&META);
        m.reduced = false;
        m.retarget(&boxes(), true);
        m
    }

    fn settle(m: &mut Motion, target: &[BoxInstance]) -> usize {
        (0..600)
            .take_while(|_| m.step(1.0 / 60.0, target, &META))
            .count()
    }

    fn compose(m: &Motion) -> (Vec<BoxInstance>, Vec<TextLabel>) {
        let (mut b, mut t) = (Vec::new(), Vec::new());
        m.compose(&label(), &META, &mut b, &mut t);
        (b, t)
    }

    #[test]
    fn hover_eases_in_and_lifts_the_subtree() {
        let mut m = motion();
        m.hovered = Some(0);
        m.step(1.0 / 60.0, &boxes(), &META);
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
        m.press(&META, 0, 20.0, 20.0);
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
            m.step(1.0 / 60.0, &boxes(), &META);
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
        m.press(&META, 0, 25.0, 20.0);
        m.release();
        m.step(0.1, &boxes(), &META);
        let (b, _) = compose(&m);
        assert_eq!(b.len(), 3);
        let ripple = b[1];
        assert_eq!(ripple.clip, b[0].rect);
        assert!(ripple.bg_color_start[3] > 0.0 && ripple.bg_color_start[3] < 0.5);
        assert!(settle(&mut m, &boxes()) < 60);
        assert_eq!(compose(&m).0.len(), 2, "gone once finished");
    }

    #[test]
    fn transitions_ease_box_changes_and_snap_on_resize() {
        let mut m = motion();
        let mut target = boxes();
        target[1].rect[2] = 80.0;
        m.retarget(&target, false);
        m.step(1.0 / 60.0, &target, &META);
        let w = compose(&m).0[1].rect[2];
        assert!(w > 20.0 && w < 80.0, "box 1 has a transition: {w}");
        settle(&mut m, &target);
        assert_eq!(compose(&m).0[1].rect[2], 80.0);

        target[1].rect[2] = 10.0;
        m.retarget(&target, true);
        assert_eq!(compose(&m).0[1].rect[2], 10.0);
    }

    #[test]
    fn focus_ring_draws_around_the_focused_box() {
        let mut m = motion();
        m.focus = Some(0);
        m.focus_visible = true;
        settle(&mut m, &boxes());
        let (b, _) = compose(&m);
        let ring = b.last().unwrap();
        assert_eq!(ring.rect, [-3.0, -3.0, 106.0, 46.0]);
        assert_eq!(ring.extra[0], 2.0);
        assert_eq!(ring.border_color, [0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn reduced_motion_snaps() {
        let mut m = motion();
        m.reduced = true;
        m.hovered = Some(0);
        m.press(&META, 0, 1.0, 1.0);
        assert!(!m.step(1.0 / 60.0, &boxes(), &META));
        assert_eq!(compose(&m).0.len(), 2, "no ripple");
    }
}
