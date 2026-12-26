//! What moves and clips which boxes: `<scroll>` areas, `overflow-hidden`
//! boxes and overlays, in any nesting. Hit testing and drawing both go by it,
//! so what is clicked is what is seen.

use super::*;
use crate::render::Extra;
use crate::{BoxInstance, How, Layer, Rect, TextLabel};

impl How {
    /// Which way what it goes by scrolls, if that matters.
    fn sideways(self) -> Option<bool> {
        match self {
            How::Sticky { left, .. } => Some(left.is_some()),
            _ => None,
        }
    }

    /// Whether it keeps its place while the rest scrolls up and down, or
    /// `sideways`.
    pub(super) fn holds(self, sideways: bool) -> bool {
        self != How::Moved && self.sideways().is_none_or(|w| w == sideways)
    }
}

/// A box that clips the boxes after it, up to `end`.
pub(super) struct Region {
    index: usize,
    end: usize,
    kind: Kind,
    /// Overlays written inside it: a dialog is not moved or clipped by it, a
    /// menu follows its anchor but isn't clipped.
    layers: Vec<&'static Layer>,
}

/// What [`Region`]s moved in the last frame, besides scrolling.
pub(super) struct Shift {
    region: usize,
    boxes: (usize, usize),
    by: [f32; 2],
}

enum Kind {
    /// `<scroll>` area `k`.
    Area(usize),
    /// `overflow-hidden`, and the list it is in.
    Clip(Option<usize>, (usize, usize)),
    /// `Meta::stays` entry `k`, and the area it is in.
    Stay(usize, Option<usize>),
}

/// What a region does to a box or label inside it.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    Clips,
    Moves,
    Nothing,
}

impl Region {
    /// All of a UI's, inner ones first.
    pub fn all(meta: &'static Meta) -> Vec<Region> {
        let new = |index: usize, end: usize, kind| Region {
            index,
            end,
            kind,
            layers: meta
                .layers
                .iter()
                .filter(|l| index < l.boxes.0 && l.boxes.0 < end)
                .collect(),
        };
        let areas = meta.scrolls.iter().enumerate();
        let clips = meta.clips.iter();
        let mut all: Vec<Region> = areas
            .map(|(k, a)| new(a.index, a.boxes.1, Kind::Area(k)))
            .chain(clips.map(|c| new(c.index, c.end, Kind::Clip(c.list, c.texts))))
            .collect();
        // One that is also an area moves after what it scrolls.
        for (k, s) in meta.stays.iter().enumerate() {
            let layer = meta.layers.iter().rev().find(|l| l.has_box(s.index));
            let around = meta.scrolls.iter().enumerate().filter(|(_, a)| {
                let within = a.index < s.index && s.index < a.boxes.1;
                let along = s.how.sideways().is_none_or(|w| w == a.sideways);
                within && along && layer.is_none_or(|l| l.has_box(a.index))
            });
            let area = around.max_by_key(|(_, a)| a.index).map(|(k, _)| k);
            all.push(new(s.index, s.boxes.1, Kind::Stay(k, area)));
        }
        all.sort_by_key(|r| std::cmp::Reverse(r.index));
        all
    }

    fn hold(&self, inside: impl Fn(&Layer) -> bool) -> Hold {
        self.layers
            .iter()
            .filter(|l| inside(l))
            .fold(Hold::Clips, |hold, l| {
                match l.anchored && hold != Hold::Nothing {
                    true => Hold::Moves,
                    false => Hold::Nothing,
                }
            })
    }

    fn hold_box(&self, i: usize) -> Hold {
        if self.layers.is_empty() {
            return Hold::Clips;
        }
        if self.layers.iter().any(|l| l.boxes.0 == i) {
            return Hold::Nothing; // a backdrop covers the window
        }
        self.hold(|l| l.has_box(i))
    }

    fn hold_text(&self, i: usize) -> Hold {
        self.hold(|l| l.has_text(i))
    }

    /// Where its box is: itself, or its copy in the list row box `i` is in.
    /// `None`: it is not around `i`.
    fn around(&self, meta: &Meta, i: usize) -> Option<usize> {
        let within = |c: usize| c < i && i < c + (self.end - self.index);
        match self.kind {
            Kind::Clip(Some(list), _) => {
                let copies = meta.copies(self.index, Some(list));
                copies.into_iter().find(|&c| within(c))
            }
            _ => within(self.index).then_some(self.index),
        }
    }
}

/// Clips `b` to `rect`, and to what clips it already.
fn clip_box(b: &mut BoxInstance, rect: [f32; 4], radius: f32) {
    if b.clip[2] > 0.0 {
        let to = Rect::new(rect[0], rect[1], rect[2], rect[3]);
        let within = Rect::new(b.clip[0], b.clip[1], b.clip[2], b.clip[3]);
        // A box has one clip only. If the square one inside doesn't cut off
        // more of it than this one, this one's round corners count.
        if radius > 0.0 && b.extra[1] <= 0.0 && b.shadow_color[3] <= 0.0 {
            let own = Rect::new(b.rect[0], b.rect[1], b.rect[2], b.rect[3]);
            if own.intersect(within) == own.intersect(to) {
                b.clip = rect;
                b.extra[1] = radius;
                return;
            }
        }
        let c = within.intersect(to);
        b.clip = [c.x, c.y, c.w.max(0.01), c.h.max(0.01)];
    } else {
        b.clip = rect;
        b.extra[1] = radius;
    }
}

impl<V: View> Engine<V> {
    /// Scrolls and clips what is in each area and `overflow-hidden` box of
    /// this frame. Inner ones first: an outer one then moves what they made.
    pub(super) fn apply_regions(&mut self) {
        let meta = self.view.meta();
        let (boxes, texts) = (&mut self.frame.boxes, &mut self.frame.texts);
        let mut bars: Vec<Extra> = Vec::new();
        self.shifts.clear();
        for (nth, r) in self.regions.iter().enumerate() {
            if let Kind::Stay(k, area) = r.kind {
                let stay = &meta.stays[k];
                let view = Around::of(meta, &self.areas, area, boxes, self.size);
                for (d, dt) in meta.shifts(stay.list) {
                    let Some(m) = Move::of(meta, stay, d, &view, boxes) else {
                        continue;
                    };
                    let at = r.index + d;
                    let end = (r.end + d).min(boxes.len());
                    if m.by != [0.0; 2] {
                        self.shifts.push(Shift {
                            region: nth,
                            boxes: (at, end),
                            by: m.by,
                        });
                    } else if m.scale == 1.0 {
                        continue;
                    }
                    for (i, b) in boxes.iter_mut().enumerate().take(end).skip(at) {
                        if r.hold_box(i) != Hold::Nothing {
                            m.boxed(b);
                        }
                    }
                    for e in &mut bars {
                        if (at..end).contains(&e.after) {
                            m.boxed(&mut e.instance);
                        }
                    }
                    let (first, last) = (stay.texts.0 + dt, stay.texts.1 + dt);
                    for (i, t) in texts.iter_mut().enumerate().take(last).skip(first) {
                        if r.hold_text(i) != Hold::Nothing {
                            m.text(t);
                        }
                    }
                }
                continue;
            }
            let Kind::Area(k) = r.kind else {
                let Kind::Clip(list, (first, last)) = r.kind else {
                    continue;
                };
                for (d, dt) in meta.shifts(list) {
                    let at = r.index + d;
                    let Some(b) = boxes.get(at) else { continue };
                    let ([x, y, w, h], line) = (b.rect, b.extra[0]);
                    if w <= 0.0 || h <= 0.0 {
                        continue;
                    }
                    // Inside its border, as in CSS.
                    let rect = [x + line, y + line, w - 2.0 * line, h - 2.0 * line];
                    // All its corners are cut off, or none.
                    let radius = match b.corners() {
                        None => (b.style[0] - line).max(0.0),
                        Some(_) => 0.0,
                    };
                    for i in at + 1..(at + r.end - r.index).min(boxes.len()) {
                        if r.hold_box(i) == Hold::Clips {
                            clip_box(&mut boxes[i], rect, radius);
                        }
                    }
                    let clip = Rect::new(rect[0], rect[1], rect[2], rect[3]);
                    let within = texts.iter_mut().enumerate();
                    for (i, t) in within.take(last + dt).skip(first + dt) {
                        if last > first && r.hold_text(i) == Hold::Clips {
                            t.clip = Some(t.clip.map_or(clip, |c| c.intersect(clip)));
                        }
                    }
                    for e in &mut bars {
                        if (at..at + r.end - r.index).contains(&e.after) {
                            clip_box(&mut e.instance, rect, radius);
                        }
                    }
                }
                continue;
            };
            let Some(b) = boxes.get(r.index) else {
                continue;
            };
            let (rect, radius) = (b.rect, b.style[0]);
            if rect[2] <= 0.0 || rect[3] <= 0.0 {
                continue;
            }
            let sideways = meta.scrolls[k].sideways;
            let [bx, by] = self.areas[k].moved(sideways);
            let cut = !meta.scrolls[k].hugs || self.areas[k].can_scroll();
            let hold = |b: &mut BoxInstance, hold: Hold| {
                if hold == Hold::Nothing {
                    return;
                }
                b.rect[0] -= bx;
                b.rect[1] -= by;
                b.clip[0] -= bx;
                b.clip[1] -= by;
                if hold == Hold::Clips && cut {
                    clip_box(b, rect, radius);
                }
            };
            let end = r.end.min(boxes.len());
            for (i, b) in boxes.iter_mut().enumerate().take(end).skip(r.index + 1) {
                hold(b, r.hold_box(i));
            }
            for e in &mut bars {
                if (r.index + 1..end).contains(&e.after) {
                    hold(&mut e.instance, r.hold_box(e.after));
                    // The scrollbar of something wider than this stays in view.
                    let [x, _, w, h] = &mut e.instance.rect;
                    if sideways && h > w {
                        *x = x.min(rect[0] + rect[2] - 7.0);
                    }
                }
            }
            let clip = Rect::new(rect[0], rect[1], rect[2], rect[3]);
            let (first, last) = meta.scrolls[k].texts;
            for (i, t) in texts.iter_mut().enumerate().take(last).skip(first) {
                let hold = r.hold_text(i);
                if hold == Hold::Nothing {
                    continue;
                }
                t.x -= bx;
                t.y -= by;
                if let Some(c) = &mut t.clip {
                    c.x -= bx;
                    c.y -= by;
                }
                if hold == Hold::Clips && cut {
                    t.clip = Some(t.clip.map_or(clip, |c| c.intersect(clip)));
                }
            }
            if let Some(instance) = self.areas[k].bar(rect, sideways) {
                // Above the area's own content.
                let own = |&i: &usize| i == r.index || r.hold_box(i) == Hold::Clips;
                let over = !self.groups.plain();
                let after = match over {
                    true => r.index,
                    false => (r.index..end).rev().find(own).unwrap_or(r.index),
                };
                bars.push(Extra {
                    after,
                    over,
                    instance,
                });
            }
        }
        self.frame.extras.extend(bars);
    }

    /// How far left and up box `i` is drawn from where the layout put it.
    fn scrolled(&self, i: usize) -> [f32; 2] {
        let page = if self.is_fixed(i) {
            0.0
        } else {
            self.scroll.offset
        };
        let shifts = self.shifts.iter().filter(|s| {
            let r = &self.regions[s.region];
            s.boxes.0 <= i && i < s.boxes.1 && r.hold(|l| l.has_box(i)) != Hold::Nothing
        });
        let stays = shifts.fold([0.0, page], |a, s| [a[0] - s.by[0], a[1] - s.by[1]]);
        self.regions
            .iter()
            .filter_map(|r| {
                let Kind::Area(k) = r.kind else { return None };
                let within = r.index < i && i < r.end;
                (within && r.hold(|l| l.has_box(i)) != Hold::Nothing)
                    .then(|| self.areas[k].moved(self.view.meta().scrolls[k].sideways))
            })
            .fold(stays, |a, b| [a[0] + b[0], a[1] + b[1]])
    }

    /// Whether box `i` is drawn at window point (x, y), after all scrolling,
    /// and not cut off there.
    pub(super) fn hit(&self, i: usize, (x, y): (f32, f32)) -> bool {
        let meta = self.view.meta();
        let Some(b) = self.view.boxes().get(i) else {
            return false;
        };
        if b.rect[2] <= 0.0 {
            return false;
        }
        if meta.layers.iter().any(|l| l.boxes.0 == i) {
            return b.bounds().contains(x, y);
        }
        let [dx, dy] = self.scrolled(i);
        b.bounds().contains(x + dx, y + dy)
            && self.regions.iter().all(|r| {
                matches!(r.kind, Kind::Stay(..))
                    || r.end <= r.index + 1
                    || r.hold_box(i) != Hold::Clips
                    || r.around(meta, i).is_none_or(|c| self.hit(c, (x, y)))
            })
    }

    /// The `<scroll>` areas around box `i` in its own overlay (or the page),
    /// innermost first.
    pub(super) fn areas_of(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.regions.iter().filter_map(move |r| match r.kind {
            Kind::Area(k) if r.index < i && i < r.end && r.hold_box(i) == Hold::Clips => Some(k),
            _ => None,
        })
    }

    /// The outermost element around box `i`, or itself, that stays when what
    /// it is in scrolls up and down, or `sideways`: its first box.
    pub(super) fn held(&self, i: usize, sideways: bool) -> Option<usize> {
        let meta = self.view.meta();
        let stays = meta.stays.iter().filter(|s| s.how.holds(sideways));
        let around = stays.filter_map(|s| {
            let copies = meta.copies(s.index, s.list).into_iter();
            let long = s.boxes.1 - s.boxes.0;
            copies.into_iter().find(|&c| c <= i && i < c + long)
        });
        around.min()
    }

    /// How much of the start of `area`, or of the window, is under something
    /// `sticky`, for what is at `x` and `y` in the layout.
    pub(super) fn covered(&self, area: Option<usize>, x: [f32; 2], y: [f32; 2]) -> f32 {
        let meta = self.view.meta();
        let boxes = self.view.boxes();
        let sideways = area.is_some_and(|k| meta.scrolls[k].sideways);
        let mut most = 0.0_f32;
        for r in &self.regions {
            let Kind::Stay(k, in_area) = r.kind else {
                continue;
            };
            let How::Sticky {
                left, top, within, ..
            } = meta.stays[k].how
            else {
                continue;
            };
            let Some(from) = (if sideways { left } else { top }) else {
                continue;
            };
            if in_area != area {
                continue;
            }
            for c in meta.copies(r.index, meta.stays[k].list) {
                let Some(b) = boxes.get(c).filter(|b| b.rect[2] > 0.0) else {
                    continue;
                };
                // Only what is beside it, in the same part.
                let part = within.and_then(|(i, list)| {
                    let copies = meta.copies(i, list).into_iter();
                    boxes.get(copies.filter(|&w| w < c).max()?)
                });
                let beside = part.is_none_or(|p| {
                    let [px, py, pw, ph] = p.rect;
                    x[0] >= px && x[0] < px + pw && y[0] >= py && y[0] < py + ph
                });
                let own = b.rect[0] <= x[0] && x[1] <= b.rect[0] + b.rect[2];
                if beside && !(own && y[0] >= b.rect[1] && y[1] <= b.rect[1] + b.rect[3]) {
                    let ask = b.clip[usize::from(!sideways)];
                    most = most.max(from + ask + b.rect[if sideways { 2 } else { 3 }]);
                }
            }
        }
        most
    }

    /// Tells the layout how far the anchor of each menu and tooltip has
    /// scrolled, for the side of it that has room.
    pub(super) fn set_scrolled(&mut self) {
        for (k, l) in self.view.meta().layers.iter().enumerate() {
            if l.anchored {
                let by = self.scrolled(l.boxes.0);
                self.view.set_scrolled(k, by);
            }
        }
    }
}

/// What an area, or the window, shows: where that is in this frame, and how
/// far what is in it has yet to be scrolled.
struct Around {
    at: [f32; 2],
    height: f32,
    by: [f32; 2],
}

impl Around {
    fn of(
        meta: &Meta,
        areas: &[Scroll],
        area: Option<usize>,
        boxes: &[BoxInstance],
        size: (f32, f32),
    ) -> Self {
        let area = area.and_then(|k| Some((k, boxes.get(meta.scrolls[k].index)?.rect)));
        match area {
            Some((k, [x, y, _, height])) => Around {
                at: [x, y],
                height,
                by: areas[k].moved(meta.scrolls[k].sideways),
            },
            // The page has been scrolled already.
            None => Around {
                at: [0.0; 2],
                height: size.1,
                by: [0.0; 2],
            },
        }
    }
}

/// How an element that is `sticky`, `fixed` or moved is drawn: so much further
/// right and down, and `scale` times as big around its middle.
struct Move {
    by: [f32; 2],
    scale: f32,
    middle: [f32; 2],
}

impl Move {
    /// Of the copy of `stay` whose boxes are `shift` further on; `None` if it
    /// doesn't show.
    fn of(
        meta: &Meta,
        stay: &crate::Stay,
        shift: usize,
        view: &Around,
        boxes: &[BoxInstance],
    ) -> Option<Self> {
        let b = boxes.get(stay.index + shift)?;
        let [x, y, w, h] = b.rect;
        if w <= 0.0 && h <= 0.0 {
            return None;
        }
        let mut by = match stay.how {
            How::Moved => [0.0; 2],
            How::Fixed => [
                view.at[0] + view.by[0] + b.clip[0] - x,
                view.at[1] + view.by[1] + b.clip[1] - y,
            ],
            How::Sticky {
                left,
                top,
                bottom,
                within,
                asks,
            } => {
                let more = if asks {
                    [b.clip[0], b.clip[1]]
                } else {
                    [0.0; 2]
                };
                // Not further than the end of what it is in.
                let around = within.and_then(|(i, list)| {
                    let copies = meta.copies(i, list).into_iter();
                    let i = copies.filter(|&c| c < stay.index + shift).max()?;
                    boxes.get(i).map(|b| b.rect)
                });
                let up = around.map_or(f32::MAX, |r| (y - r[1]).max(0.0));
                let down = around.map_or(f32::MAX, |r| (r[1] + r[3] - y - h).max(0.0));
                let right = around.map_or(f32::MAX, |r| (r[0] + r[2] - x - w).max(0.0));
                let side = view.at[0] + view.by[0] + more[0];
                let side = left.map_or(0.0, |l| side + l - x);
                let seen = view.at[1] + view.by[1];
                let from = top.map_or(0.0, |t| seen + more[1] + t - y);
                let to = bottom.map_or(0.0, |b| y + h - (seen + view.height - b));
                [
                    side.clamp(0.0, right),
                    from.clamp(0.0, down) - to.clamp(0.0, up),
                ]
            }
        };
        let mut scale = 1.0;
        if stay.moves {
            by = [by[0] + b.clip[0], by[1] + b.clip[1]];
            scale = (1.0 + b.clip[3] / 100.0).max(0.0);
        }
        Some(Move {
            by,
            scale,
            middle: [x + w / 2.0, y + h / 2.0],
        })
    }

    fn point(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let one = |v: f32, m: f32, by: f32| m + (v - m) * self.scale + by;
        [
            one(x, self.middle[0], self.by[0]),
            one(y, self.middle[1], self.by[1]),
        ]
    }

    fn rect(&self, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        let [x, y] = self.point([x, y]);
        [x, y, w * self.scale, h * self.scale]
    }

    fn boxed(&self, b: &mut BoxInstance) {
        b.rect = self.rect(b.rect);
        if b.clip[2] > 0.0 {
            b.clip = self.rect(b.clip);
        }
        if self.scale != 1.0 {
            b.style = b.style.map(|v| v * self.scale);
        }
    }

    fn text(&self, t: &mut TextLabel) {
        [t.x, t.y] = self.point([t.x, t.y]);
        t.scale *= self.scale;
        if let Some(c) = &mut t.clip {
            let [x, y, w, h] = self.rect([c.x, c.y, c.w, c.h]);
            *c = Rect::new(x, y, w, h);
        }
    }
}
