//! Drawers and sheets that go with a finger: `<overlay swipe>` out of the
//! window at the side it is at, and with `swipe-open` in from the edge. Only
//! the frame moves; nothing is laid out again.

use super::gestures::{DOWN, LEFT, RIGHT, UP};
use super::*;
use crate::{Layer, Side};

/// How near to the edge a finger begins that pulls a drawer in.
const EDGE: f32 = 20.0;
/// How far one is moved at least to stay there, unless it is thrown at least
/// this fast, in pixels a second.
const FAR: f32 = 75.0;
const FAST: f32 = 300.0;
/// How long it takes to go the rest of the way.
const SECONDS: f32 = 0.18;

pub(super) struct Slide {
    /// Its `Meta::layers` index.
    layer: usize,
    side: Side,
    /// It comes in from the edge.
    pulled: bool,
    /// How far the finger moved it, the way it goes.
    by: f32,
    slop: f32,
    /// How far it is from where it is open.
    away: f32,
    does: Does,
}

#[derive(Clone, Copy, PartialEq)]
enum Does {
    /// With the finger.
    Follows,
    /// On its way to being open.
    Opens,
    /// Or out of the window.
    Closes,
}

impl Side {
    /// The way out of the window.
    fn out(self) -> u8 {
        match self {
            Side::Left => LEFT,
            Side::Right => RIGHT,
            Side::Top => UP,
            Side::Bottom => DOWN,
        }
    }

    /// How much of a movement is that way.
    fn along(self, (x, y): (f32, f32)) -> f32 {
        match self {
            Side::Left => -x,
            Side::Right => x,
            Side::Top => -y,
            Side::Bottom => y,
        }
    }
}

impl<V: View> Engine<V> {
    /// A finger went `way` from `at`: whether it pulls a drawer in.
    pub(super) fn pull_in(&mut self, at: (f32, f32), way: u8) -> bool {
        // Only fingers: a mouse at the edge of the window has other plans.
        if !self.tips.touching || self.top_layer().is_some() {
            return false;
        }
        let from = match way {
            RIGHT if at.0 <= EDGE => Side::Left,
            LEFT if at.0 >= self.size.0 - EDGE => Side::Right,
            _ => return false,
        };
        let layers = self.view.meta().layers;
        let mut all = (0..layers.len()).filter(|&k| layers[k].side == Some(from));
        let Some(layer) = all.find(|&k| self.view.slides(k, false)) else {
            return false;
        };
        self.slides_now();
        self.slide = Some(Slide {
            layer,
            side: from,
            pulled: true,
            by: 0.0,
            slop: touch::SLOP,
            // As far as it goes, which is known once it is laid out.
            away: f32::MAX,
            does: Does::Follows,
        });
        self.view.pull(layer);
        self.sync();
        self.redraw = true;
        true
    }

    /// The press went `way`: whether that moves the drawer or sheet on top
    /// out. Not if the `<scroll>` area `area` in it can go that way.
    pub(super) fn push_out(&mut self, way: u8, slop: f32, area: Option<usize>) -> bool {
        let layers = self.view.meta().layers;
        let Some(top) = self.top_layer() else {
            return false;
        };
        // The other way it stays where it is, and that is no click either.
        let along = match way {
            LEFT | RIGHT => LEFT | RIGHT,
            _ => UP | DOWN,
        };
        let Some(side) = top.side.filter(|s| s.out() & along != 0) else {
            return false;
        };
        let Some(layer) = layers.iter().position(|l| l == top) else {
            return false;
        };
        let scrolls = self.view.meta().scrolls;
        // With the mouse, only what goes up and down: it is on a handle then,
        // and what is in a drawer is as before.
        let mouse = !self.tips.touching;
        if mouse && (self.selecting || matches!(side, Side::Left | Side::Right))
            || area.is_some_and(|k| top.has_box(scrolls[k].index))
            || !self.view.slides(layer, true)
        {
            return false;
        }
        self.slides_now();
        self.slide = Some(Slide {
            layer,
            side,
            pulled: false,
            by: 0.0,
            slop,
            away: 0.0,
            does: Does::Follows,
        });
        true
    }

    /// The press is `far` from where it began.
    pub(super) fn slide_by(&mut self, far: (f32, f32)) {
        if let Some(s) = &mut self.slide {
            let out = s.side.along(far);
            // From where it was told apart from a click, so that it doesn't
            // jump.
            let by = if s.pulled { -out } else { out };
            s.by = (by - s.slop).max(0.0);
            self.redraw = true;
        }
    }

    /// The finger or the button is up, and went at `speed`.
    pub(super) fn let_slide_go(&mut self, speed: (f32, f32)) {
        let Some(k) = self.slide.as_ref().map(|s| s.layer) else {
            return;
        };
        let size = self.way_out(&self.view.meta().layers[k]);
        let Some(s) = &mut self.slide else { return };
        let speed = s.side.along(speed);
        let far = s.by >= FAR.min(size / 2.0);
        let closes = match speed {
            v if v >= FAST => true,
            v if v <= -FAST => false,
            _ => far != s.pulled,
        };
        s.does = if closes { Does::Closes } else { Does::Opens };
        self.redraw = true;
    }

    /// How far overlay `l` goes until it is out of the window.
    fn way_out(&self, l: &Layer) -> f32 {
        let content = self.view.boxes().get(l.boxes.0 + 1);
        let [x, y, w, h] = content.map_or([0.0; 4], |b| b.rect);
        match l.side {
            Some(Side::Left) => x + w,
            Some(Side::Right) => self.size.0 - x,
            Some(Side::Top) => y + h,
            _ => self.size.1 - y,
        }
        .max(1.0)
    }

    /// Moves what goes with the finger, or by itself, in this frame. Returns
    /// true while it goes on.
    pub(super) fn apply_slide(&mut self, dt: f32) -> bool {
        let Some(mut s) = self.slide.take() else {
            return false;
        };
        let l = &self.view.meta().layers[s.layer];
        if !self.is_open(l) {
            return false; // closed by something else
        }
        let size = self.way_out(l);
        let mut goes_on = true;
        match s.does {
            Does::Follows => {
                let from = if s.pulled { size - s.by } else { s.by };
                s.away = from.clamp(0.0, size);
                goes_on = false;
            }
            Does::Opens | Does::Closes => {
                let to = if s.does == Does::Closes { size } else { 0.0 };
                s.away = s.away.min(size);
                s.away += (to - s.away) * motion::ease_factor(dt, SECONDS);
                if (to - s.away).abs() < 1.0 || self.motion.reduced() {
                    s.away = to;
                    if s.does == Does::Opens {
                        return false;
                    }
                    self.view.close(s.layer);
                    self.sync();
                    // If the app left it open, it comes back.
                    s.does = Does::Opens;
                }
            }
        }
        let (dx, dy) = match s.side {
            Side::Left => (-s.away, 0.0),
            Side::Right => (s.away, 0.0),
            Side::Top => (0.0, -s.away),
            Side::Bottom => (0.0, s.away),
        };
        let move_box = |b: &mut crate::BoxInstance| {
            b.rect[0] += dx;
            b.rect[1] += dy;
            if b.clip[2] > 0.0 {
                b.clip[0] += dx;
                b.clip[1] += dy;
            }
        };
        let (first, last) = l.boxes;
        if let Some(b) = self.frame.boxes.get_mut(first) {
            b.fade(1.0 - s.away / size);
        }
        let boxes = self.frame.boxes.get_mut(first + 1..last);
        boxes.into_iter().flatten().for_each(move_box);
        for e in &mut self.frame.extras {
            if (first + 1..last).contains(&e.after) {
                move_box(&mut e.instance);
            }
        }
        let texts = self.frame.texts.get_mut(l.texts.0..l.texts.1);
        for t in texts.into_iter().flatten() {
            t.x += dx;
            t.y += dy;
            if let Some(c) = &mut t.clip {
                c.x += dx;
                c.y += dy;
            }
        }
        self.slide = Some(s);
        goes_on
    }
}
