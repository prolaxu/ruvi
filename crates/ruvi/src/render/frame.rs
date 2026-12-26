//! One frame to draw, and the order its boxes are painted in.

use super::{BoxInstance, TextLabel};
use crate::Meta;

/// Everything on screen, in window coordinates. `boxes` and `texts` keep the
/// indexes the generated code gave them; what the runtime adds is apart.
#[derive(Default)]
pub(crate) struct Frame {
    pub boxes: Vec<BoxInstance>,
    pub texts: Vec<TextLabel>,
    /// Ripples, focus ring and area scrollbars, sorted by `after`.
    pub extras: Vec<Extra>,
    /// The caret and selection.
    pub marks: Vec<BoxInstance>,
    /// The label `marks` belong to.
    pub marks_in: Option<usize>,
    /// What the dev tools outline, above everything.
    pub outlines: Vec<BoxInstance>,
}

/// A box the runtime adds, painted right after box `after`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Extra {
    pub after: usize,
    /// Or after all that is painted together with that box.
    pub over: bool,
    pub instance: BoxInstance,
}

/// A step of painting a frame.
pub(crate) enum Paint<'a> {
    /// A box, with its index; `None` for what the runtime added.
    Box(Option<usize>, &'a BoxInstance),
    /// The labels of one of the [`Groups`].
    Labels(usize),
}

/// What is painted by itself, boxes first and then its labels: the page, each
/// overlay, and each element that is lifted over what comes after it.
pub(crate) struct Groups {
    all: Vec<Group>,
    /// How many of them are the page and the overlays; the rest are lifted.
    layers: usize,
    /// Which group each box and each label is in; the page if not here.
    box_in: Vec<u32>,
    text_in: Vec<u32>,
    /// When each group is painted.
    rank: Vec<u32>,
}

#[derive(Default)]
struct Group {
    boxes: (usize, usize),
    /// Those in it, in the order of their boxes.
    apart: Vec<usize>,
    /// Of those, the lifted ones, in the order they are painted.
    over: Vec<usize>,
}

impl Default for Groups {
    /// The page only.
    fn default() -> Self {
        let page = Group {
            boxes: (0, usize::MAX),
            ..Group::default()
        };
        Groups {
            all: vec![page],
            layers: 1,
            box_in: Vec::new(),
            text_in: Vec::new(),
            rank: vec![0],
        }
    }
}

impl Groups {
    pub fn of(meta: &Meta) -> Self {
        let mut found = vec![((0, usize::MAX), (0, usize::MAX), 0)];
        found.extend(meta.layers.iter().map(|l| (l.boxes, l.texts, 0)));
        let layers = found.len();
        for l in meta.lifts {
            let moved = |(a, b): (usize, usize), by: usize| (a + by, b + by);
            let shifts = meta.shifts(l.list).into_iter();
            found.extend(shifts.map(|(b, t)| (moved(l.boxes, b), moved(l.texts, t), l.z)));
        }
        // Around before inside.
        let mut order: Vec<usize> = (1..found.len()).collect();
        order.sort_by_key(|&g| (found[g].0 .0, std::cmp::Reverse(found[g].0 .1)));
        let end = |of: &dyn Fn(usize) -> usize| order.iter().map(|&g| of(g)).max().unwrap_or(0);
        let mut box_in = vec![0; end(&|g| found[g].0 .1)];
        let mut text_in = vec![0; end(&|g| found[g].1 .1)];
        let mut all: Vec<Group> = Vec::new();
        all.extend(found.iter().map(|(boxes, ..)| Group {
            boxes: *boxes,
            ..Group::default()
        }));
        for g in order {
            let ((a, z), (from, to), _) = found[g];
            let around = box_in.get(a).map_or(0, |&g| g as usize);
            all[around].apart.push(g);
            if g >= layers {
                all[around].over.push(g);
            }
            box_in[a..z].fill(g as u32);
            text_in[from..to].fill(g as u32);
        }
        let mut out = Groups {
            rank: vec![0; all.len()],
            all,
            layers,
            box_in,
            text_in,
        };
        for g in &mut out.all {
            g.over.sort_by_key(|&k| (found[k].2, found[k].0 .0));
        }
        let mut next = 0;
        (0..layers).for_each(|g| out.number(g, &mut next));
        out
    }

    fn number(&mut self, g: usize, next: &mut u32) {
        self.rank[g] = *next;
        *next += 1;
        for k in self.all[g].over.clone() {
            self.number(k, next);
        }
    }

    /// Nothing is lifted: boxes are painted in the order they are in.
    pub fn plain(&self) -> bool {
        self.all.len() == self.layers
    }

    /// The group that box `i` is painted with.
    pub fn of_box(&self, i: usize) -> usize {
        self.box_in.get(i).map_or(0, |&g| g as usize)
    }

    pub fn of_text(&self, i: usize) -> usize {
        self.text_in.get(i).map_or(0, |&g| g as usize)
    }

    /// Boxes with a greater one are painted later.
    pub fn place(&self, i: usize) -> (u32, usize) {
        (self.rank.get(self.of_box(i)).copied().unwrap_or(0), i)
    }

    /// The boxes of each lifted element.
    pub fn lifted(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.all.iter().skip(self.layers).map(|g| g.boxes)
    }
}

impl Frame {
    /// Everything, bottom to top: the page and its labels, then each overlay
    /// and its labels. In each, what is lifted comes after the rest.
    pub fn paint<'a>(&'a self, groups: &Groups, put: &mut dyn FnMut(Paint<'a>)) {
        let marks = self.marks_in.map(|l| groups.of_text(l)).unwrap_or(0);
        (0..groups.layers).for_each(|g| self.paint_group(groups, g, marks, put));
        self.outlines.iter().for_each(|m| put(Paint::Box(None, m)));
    }

    fn paint_group<'a>(
        &'a self,
        groups: &Groups,
        g: usize,
        marks: usize,
        put: &mut dyn FnMut(Paint<'a>),
    ) {
        let group = &groups.all[g];
        let mut from = group.boxes.0;
        for &k in &group.apart {
            let (a, z) = groups.all[k].boxes;
            self.paint_range(from..a, put);
            from = z;
        }
        self.paint_range(from..group.boxes.1.min(self.boxes.len()), put);
        if marks == g {
            self.marks.iter().for_each(|m| put(Paint::Box(None, m)));
        }
        put(Paint::Labels(g));
        for &k in &group.over {
            self.paint_group(groups, k, marks, put);
        }
        let last = self.extras.iter();
        let last = last.filter(|e| e.over && groups.of_box(e.after) == g);
        last.for_each(|e| put(Paint::Box(None, &e.instance)));
    }

    /// The boxes in `range`, each followed by its extras.
    fn paint_range<'a>(&'a self, range: std::ops::Range<usize>, put: &mut dyn FnMut(Paint<'a>)) {
        let mut extras = &self.extras[self.extras.partition_point(|e| e.after < range.start)..];
        for i in range {
            let Some(b) = self.boxes.get(i) else { break };
            // Most boxes have none.
            if extras.first().is_none_or(|e| e.after != i) {
                put(Paint::Box(Some(i), b));
                continue;
            }
            let (own, rest) = extras.split_at(extras.partition_point(|e| e.after == i));
            extras = rest;
            put(Paint::Box(Some(i), b));
            let own = own.iter().filter(|e| !e.over);
            own.for_each(|e| put(Paint::Box(None, &e.instance)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Layer, Lift};

    const EMPTY: Meta = Meta {
        theme: &crate::theme::Theme::NONE,
        aria: &[],
        box_ids: &[],
        transitions: &[],
        interactive: &[],
        lists: &[],
        focus_color: [1.0; 4],
        layers: &[],
        scrolls: &[],
        clips: &[],
        raised: &[],
        images: &[],
        effects: &[],
        stays: &[],
        lifts: &[],
        cursors: &[],
        watches: &[],
    };

    fn layer(boxes: (usize, usize), texts: (usize, usize)) -> Layer {
        Layer {
            host: (0, 0),
            boxes,
            texts,
            fixed: true,
            anchored: false,
            hover: None,
            rows: false,
            list: None,
            passive: false,
            auto_close: false,
            submenu: false,
            delay: (0, 0),
            timeout: 0.0,
            focus: None,
            tells: false,
            side: None,
            pins: false,
        }
    }

    fn lift(boxes: (usize, usize), texts: (usize, usize), z: u16) -> Lift {
        Lift {
            boxes,
            texts,
            list: None,
            z,
        }
    }

    /// Boxes, extras and labels in painting order: an extra is its tag,
    /// negative; labels are 1000 and more, by their group.
    fn order(frame: &Frame, meta: &Meta) -> Vec<i32> {
        let mut out = Vec::new();
        frame.paint(&Groups::of(meta), &mut |p| {
            out.push(match p {
                Paint::Box(Some(i), _) => i as i32,
                Paint::Box(None, b) => -(b.rect[0] as i32),
                Paint::Labels(g) => 1000 + g as i32,
            })
        });
        out
    }

    fn tagged(tag: f32) -> BoxInstance {
        BoxInstance {
            rect: [tag, 0.0, 1.0, 1.0],
            ..Default::default()
        }
    }

    fn extra(after: usize, tag: f32) -> Extra {
        Extra {
            after,
            over: false,
            instance: tagged(tag),
        }
    }

    #[test]
    fn overlays_and_extras_paint_in_order() {
        let mut f = Frame {
            boxes: vec![BoxInstance::default(); 7],
            extras: vec![extra(0, 10.0), extra(3, 13.0), extra(6, 16.0)],
            marks: vec![tagged(99.0)],
            ..Default::default()
        };
        // Boxes 2..6 are a dialog, and 4..6 a menu inside it.
        let meta = Meta {
            layers: vec![layer((2, 6), (0, 0)), layer((4, 6), (1, 3))].leak(),
            ..EMPTY
        };
        assert_eq!(
            order(&f, &meta),
            [0, -10, 1, 6, -16, -99, 1000, 2, 3, -13, 1001, 4, 5, 1002],
            "the menu once, above the dialog and its labels"
        );

        f.marks_in = Some(1);
        assert_eq!(order(&f, &meta)[11..], [5, -99, 1002]);
    }

    #[test]
    fn what_is_lifted_paints_after_the_rest() {
        let bar = Extra {
            over: true,
            ..extra(0, 50.0)
        };
        let f = Frame {
            boxes: vec![BoxInstance::default(); 8],
            extras: vec![bar, extra(1, 11.0)],
            ..Default::default()
        };
        // 1..4 with 2..3 in it, 5 above both, and 6..8 is a dialog.
        let meta = Meta {
            layers: vec![layer((6, 8), (0, 0))].leak(),
            lifts: vec![
                lift((1, 4), (0, 2), 0),
                lift((2, 3), (1, 2), 0),
                lift((5, 6), (0, 0), 9),
                lift((7, 8), (0, 0), 0),
            ]
            .leak(),
            ..EMPTY
        };
        assert_eq!(
            order(&f, &meta),
            [0, 4, 1000, 1, -11, 3, 1002, 2, 1003, 5, 1004, -50, 6, 1001, 7, 1005]
        );
        let g = Groups::of(&meta);
        assert_eq!([0, 1, 9].map(|t| g.of_text(t)), [2, 3, 0]);
        assert!(g.place(2) > g.place(4) && g.place(5) > g.place(2) && g.place(6) > g.place(5));
        assert!(!g.plain() && Groups::of(&EMPTY).plain());
    }
}
