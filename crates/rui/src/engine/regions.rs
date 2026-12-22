//! What moves and clips which boxes: `<scroll>` areas, `overflow-hidden`
//! boxes and overlays, in any nesting. Hit testing and drawing both go by it,
//! so what is clicked is what is seen.

use super::*;
use crate::render::Extra;
use crate::{BoxInstance, Layer, Rect};

/// A box that clips the boxes after it, up to `end`.
pub(super) struct Region {
    index: usize,
    end: usize,
    kind: Kind,
    /// Overlays written inside it: a dialog is not moved or clipped by it, a
    /// menu follows its anchor but isn't clipped.
    layers: Vec<&'static Layer>,
}

enum Kind {
    /// `<scroll>` area `k`.
    Area(usize),
    /// `overflow-hidden`, and the list it is in.
    Clip(Option<usize>),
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
            .chain(clips.map(|c| new(c.index, c.end, Kind::Clip(c.list))))
            .collect();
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
            Kind::Clip(Some(list)) => {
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
        let c = Rect::new(b.clip[0], b.clip[1], b.clip[2], b.clip[3]).intersect(to);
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
        for r in &self.regions {
            let Kind::Area(k) = r.kind else {
                let Kind::Clip(list) = r.kind else { continue };
                for at in meta.copies(r.index, list) {
                    let Some(b) = boxes.get(at) else { continue };
                    let ([x, y, w, h], line) = (b.rect, b.extra[0]);
                    if w <= 0.0 || h <= 0.0 {
                        continue;
                    }
                    // Inside its border, as in CSS.
                    let rect = [x + line, y + line, w - 2.0 * line, h - 2.0 * line];
                    let radius = (b.style[0] - line).max(0.0);
                    for i in at + 1..(at + r.end - r.index).min(boxes.len()) {
                        if r.hold_box(i) == Hold::Clips {
                            clip_box(&mut boxes[i], rect, radius);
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
                let after = (r.index..end).rev().find(own).unwrap_or(r.index);
                bars.push(Extra { after, instance });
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
        self.regions
            .iter()
            .filter_map(|r| {
                let Kind::Area(k) = r.kind else { return None };
                let within = r.index < i && i < r.end;
                (within && r.hold(|l| l.has_box(i)) != Hold::Nothing)
                    .then(|| self.areas[k].moved(self.view.meta().scrolls[k].sideways))
            })
            .fold([0.0, page], |a, b| [a[0] + b[0], a[1] + b[1]])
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
                r.end <= r.index + 1
                    || r.hold_box(i) != Hold::Clips
                    || r.around(meta, i).map_or(true, |c| self.hit(c, (x, y)))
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

    /// Tells the layout how far the anchor of each menu and tooltip has
    /// scrolled, for the side of it that has room.
    pub(super) fn set_scrolled(&mut self) {
        for (k, l) in self.view.meta().layers.iter().enumerate() {
            if l.anchored {
                let [_, y] = self.scrolled(l.boxes.0);
                self.view.set_scrolled(k, y);
            }
        }
    }
}
