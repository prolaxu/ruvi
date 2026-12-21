//! Support code for the layout functions `rui-build` generates. Not for direct use.
//!
//! The generated code holds the tree: one function per element with every
//! attribute baked in as a literal. These helpers are the parts shared by every
//! container: stacking children in a row or column, wrapping, distributing
//! free space and moving a finished subtree into place.
//!
//! Every element is laid out with its margin box at (0, 0) and then shifted to
//! its final position by its parent, using the subtree's box and text index
//! ranges, which are known at build time.

use crate::{BoxInstance, Rect, TextLabel};

/// What a generated layout function works on.
///
/// Inside a `<list>`, the row template's code is written for slot 0; `ob` and
/// `ot` offset its box and label indices to the slot being laid out, and
/// `slot` says which item it is. Outside lists all three are 0.
pub struct Cx<'a> {
    pub boxes: &'a mut [BoxInstance],
    pub texts: &'a mut [TextLabel],
    pub measure: &'a mut dyn FnMut(&str, f32, u16, f32) -> [f32; 2],
    pub ob: usize,
    pub ot: usize,
    pub slot: usize,
    /// In a nested list's row: the outer list's row.
    pub outer: usize,
    /// The window's width, for `md:`-style variants.
    pub window: f32,
    /// Content height of each `<scroll>` area.
    pub extents: Vec<f32>,
}

impl<'a> Cx<'a> {
    pub fn new(
        boxes: &'a mut [BoxInstance],
        texts: &'a mut [TextLabel],
        measure: &'a mut dyn FnMut(&str, f32, u16, f32) -> [f32; 2],
    ) -> Self {
        Self {
            boxes,
            texts,
            measure,
            ob: 0,
            ot: 0,
            slot: 0,
            outer: 0,
            window: 0.0,
            extents: Vec::new(),
        }
    }
}

impl Cx<'_> {
    /// Records the content height of scroll area `k`.
    pub fn extent(&mut self, k: usize, h: f32) {
        if self.extents.len() <= k {
            self.extents.resize(k + 1, 0.0);
        }
        self.extents[k] = h;
    }

    /// Real width of text label `i` (slot-relative) in its font.
    pub fn measure_text(&mut self, i: usize) -> f32 {
        let t = &self.texts[i + self.ot];
        if t.text.is_empty() {
            return 0.0;
        }
        (self.measure)(&t.text, t.size, t.weight, 0.0)[0]
    }

    /// Size of text label `i` laid out in `aw`: one line if it fits (or
    /// `wrap` is false), otherwise wrapped at `aw`. Sets the label's wrap.
    pub fn text_size(&mut self, i: usize, aw: f32, wrap: bool) -> [f32; 2] {
        let t = &self.texts[i + self.ot];
        if t.text.is_empty() {
            let h = t.size * 1.3;
            self.texts[i + self.ot].wrap = 0.0;
            return [0.0, h];
        }
        let one = (self.measure)(&t.text, t.size, t.weight, 0.0);
        let size = if wrap && aw > 1.0 && one[0] > aw + 0.5 {
            let s = (self.measure)(&t.text, t.size, t.weight, aw);
            self.texts[i + self.ot].wrap = aw;
            s
        } else {
            self.texts[i + self.ot].wrap = 0.0;
            one
        };
        [size[0], size[1].max(self.texts[i + self.ot].size * 1.3)]
    }

    /// Moves every box and label in the two (slot-relative) index ranges.
    pub fn shift(&mut self, boxes: (usize, usize), texts: (usize, usize), dx: f32, dy: f32) {
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        for b in &mut self.boxes[boxes.0 + self.ob..boxes.1 + self.ob] {
            b.rect[0] += dx;
            b.rect[1] += dy;
        }
        for t in &mut self.texts[texts.0 + self.ot..texts.1 + self.ot] {
            t.x += dx;
            t.y += dy;
        }
    }

    /// Hides a subtree (`show` was false): its boxes get no size and its labels
    /// move off-screen, like the spare slots of a list.
    pub fn hide(&mut self, boxes: (usize, usize), texts: (usize, usize)) {
        for b in &mut self.boxes[boxes.0 + self.ob..boxes.1 + self.ob] {
            b.rect = [0.0; 4];
        }
        for t in &mut self.texts[texts.0 + self.ot..texts.1 + self.ot] {
            t.x = 0.0;
            t.y = HIDDEN_Y;
            t.clip = Some(Rect::default());
        }
    }

    /// Clips label `text` to the current rect of box `b` (both slot-relative).
    pub fn clip_text(&mut self, text: usize, b: usize) {
        let r = self.boxes[b + self.ob].rect;
        self.texts[text + self.ot].clip = Some(Rect::new(r[0], r[1], r[2], r[3]));
    }
}

/// A `<list>`: one item template repeated for each item, up to a fixed capacity.
pub struct List<V: 'static> {
    /// Lays out slot 0's template; the offsets in `Cx` move it to other slots.
    pub item: LayoutFn<V>,
    pub width: WidthFn<V>,
    /// Items side by side instead of top to bottom.
    pub row: bool,
    pub gap: f32,
    /// Cross-axis alignment of items in a row list.
    pub align: Align,
    /// Number of slots.
    pub max: usize,
    /// Box and label ranges of slot 0; slot `i` is these plus `i` strides.
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
}

/// Lays out the first `len` slots of a list at the origin and hides the rest.
/// Returns the content size.
pub fn list<V>(v: &V, cx: &mut Cx, l: &List<V>, len: usize, inner_w: f32) -> [f32; 2] {
    let len = len.min(l.max);
    let (sb, st) = (l.boxes.1 - l.boxes.0, l.texts.1 - l.texts.0);
    let (ob, ot, slot) = (cx.ob, cx.ot, cx.slot);
    let at = |cx: &mut Cx, i: usize| {
        cx.ob = ob + i * sb;
        cx.ot = ot + i * st;
        cx.slot = i;
    };
    let gaps = l.gap * len.saturating_sub(1) as f32;
    let share = if len > 0 {
        (inner_w - gaps).max(0.0) / len as f32
    } else {
        0.0
    };
    let mut sizes = Vec::with_capacity(if l.row { len } else { 0 });
    let (mut x, mut y, mut line_h) = (0.0f32, 0.0f32, 0.0f32);
    for i in 0..len {
        at(cx, i);
        if l.row {
            let w = (l.width)(v, cx, share).unwrap_or(share);
            let size = (l.item)(v, cx, w, None);
            cx.shift(l.boxes, l.texts, x, 0.0);
            x += size[0] + l.gap;
            line_h = line_h.max(size[1]);
            sizes.push(size[1]);
        } else {
            let size = (l.item)(v, cx, inner_w, None);
            cx.shift(l.boxes, l.texts, 0.0, y);
            y += size[1] + if i + 1 < len { l.gap } else { 0.0 };
        }
    }
    if l.row {
        for (i, h) in sizes.into_iter().enumerate() {
            let dy = match l.align {
                Align::Start => 0.0,
                Align::Center => (line_h - h) / 2.0,
                Align::End => line_h - h,
            };
            at(cx, i);
            cx.shift(l.boxes, l.texts, 0.0, dy);
        }
        y = line_h;
    }
    // Hidden slots: zero-size boxes catch no clicks and draw nothing; labels move far off-screen.
    for i in len..l.max {
        at(cx, i);
        for b in &mut cx.boxes[l.boxes.0 + cx.ob..l.boxes.1 + cx.ob] {
            b.rect = [0.0; 4];
        }
        for t in &mut cx.texts[l.texts.0 + cx.ot..l.texts.1 + cx.ot] {
            t.y = HIDDEN_Y;
            t.clip = Some(Rect::default());
        }
    }
    (cx.ob, cx.ot, cx.slot) = (ob, ot, slot);
    [if l.row { (x - l.gap).max(0.0) } else { inner_w }, y]
}

/// A virtual list: `l.max` slots show rows `first..` of `len`, each placed
/// where it is in the whole list (rows are `pitch` apart), so the list is as
/// tall as all its rows while only the shown ones are laid out. `cx.slot`
/// is the row's index in the list.
#[allow(clippy::too_many_arguments)]
pub fn window<V>(
    v: &V,
    cx: &mut Cx,
    l: &List<V>,
    len: usize,
    first: usize,
    pitch: f32,
    inner_w: f32,
) -> [f32; 2] {
    let (sb, st) = (l.boxes.1 - l.boxes.0, l.texts.1 - l.texts.0);
    let (ob, ot, slot) = (cx.ob, cx.ot, cx.slot);
    for s in 0..l.max {
        cx.ob = ob + s * sb;
        cx.ot = ot + s * st;
        cx.slot = first + s;
        if first + s < len {
            (l.item)(v, cx, inner_w, None);
            cx.shift(l.boxes, l.texts, 0.0, (first + s) as f32 * pitch);
        } else {
            for b in &mut cx.boxes[l.boxes.0 + cx.ob..l.boxes.1 + cx.ob] {
                b.rect = [0.0; 4];
            }
            for t in &mut cx.texts[l.texts.0 + cx.ot..l.texts.1 + cx.ot] {
                t.y = HIDDEN_Y;
                t.clip = Some(Rect::default());
            }
        }
    }
    (cx.ob, cx.ot, cx.slot) = (ob, ot, slot);
    let h = if len == 0 {
        0.0
    } else {
        len as f32 * pitch - (pitch - row_height(pitch, l.gap))
    };
    [inner_w, h]
}

/// A row's height from its pitch (height + gap).
fn row_height(pitch: f32, gap: f32) -> f32 {
    (pitch - gap).max(0.0)
}

/// Where an `<overlay>` goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Center,
    Top,
    Bottom,
    /// A drawer: full height, at the left edge.
    Left,
    Right,
    TopRight,
    BottomRight,
    /// Under the anchor (a menu); above it when there is no room below.
    Anchor,
    AnchorTop,
}

/// The top-left corner of an overlay of `size` in a `win` window. Anchored
/// ones go against `anchor` (`[x, y, w, h]`), kept inside the window.
pub fn place(p: Place, size: [f32; 2], win: [f32; 2], anchor: [f32; 4]) -> (f32, f32) {
    const M: f32 = 16.0;
    let ([w, h], [ww, wh]) = (size, win);
    let mid_x = ((ww - w) / 2.0).max(0.0);
    let mid_y = ((wh - h) / 2.0).max(0.0);
    let right = (ww - w - M).max(0.0);
    let bottom = (wh - h - M).max(0.0);
    let ax = anchor[0].min(ww - w - 8.0).max(8.0);
    match p {
        Place::Center => (mid_x, mid_y),
        Place::Top => (mid_x, M),
        Place::Bottom => (mid_x, bottom),
        Place::Left => (0.0, 0.0),
        Place::Right => ((ww - w).max(0.0), 0.0),
        Place::TopRight => (right, M),
        Place::BottomRight => (right, bottom),
        Place::Anchor => (ax, anchor[1] + anchor[3] + 6.0),
        Place::AnchorTop => (ax, (anchor[1] - h - 6.0).max(0.0)),
    }
}

/// Where labels of hidden list slots are parked.
pub const HIDDEN_Y: f32 = -1.0e9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Justify {
    Start,
    Center,
    End,
    Between,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

/// A container's stacking rules.
pub struct Stack {
    pub row: bool,
    pub wrap: bool,
    pub gap: f32,
    pub justify: Justify,
    pub align: Align,
}

/// Lays out one element at the origin: `(state, cx, available width, available height)`
/// to its outer `[width, height]`.
pub type LayoutFn<V> = fn(&V, &mut Cx, f32, Option<f32>) -> [f32; 2];
/// The outer width an element wants, given the width available; `None` if it is flexible.
pub type WidthFn<V> = fn(&V, &mut Cx, f32) -> Option<f32>;

pub struct Child<V: 'static> {
    pub layout: LayoutFn<V>,
    pub width: WidthFn<V>,
    /// `height="fill"`: takes a share of the height left over.
    pub fill: bool,
    /// Smallest outer width, for flexible children in a wrapping row.
    pub min_width: f32,
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
}

/// Lays out `kids` inside a content box of `inner_w` by `inner_h` (when known)
/// whose top-left is the origin. Returns the content size.
pub fn stack<V>(
    v: &V,
    cx: &mut Cx,
    s: &Stack,
    kids: &[Child<V>],
    inner_w: f32,
    inner_h: Option<f32>,
) -> [f32; 2] {
    if kids.is_empty() {
        return [0.0, 0.0];
    }
    if s.row {
        row(v, cx, s, kids, inner_w, inner_h)
    } else {
        col(v, cx, s, kids, inner_w, inner_h)
    }
}

/// Content width of a `width="fit"` container: its children side by side
/// (row) or the widest child (column). Flexible children count at their minimum.
pub fn fit<V>(v: &V, cx: &mut Cx, s: &Stack, kids: &[Child<V>], aw: f32) -> f32 {
    let widths = kids
        .iter()
        .map(|k| (k.width)(v, cx, aw).unwrap_or(k.min_width));
    if s.row {
        widths.sum::<f32>() + s.gap * kids.len().saturating_sub(1) as f32
    } else {
        widths.fold(0.0, f32::max)
    }
}

/// Offset of the first child and the extra space between children.
fn distribute(justify: Justify, free: f32, n: usize) -> (f32, f32) {
    let free = free.max(0.0);
    match justify {
        Justify::Start => (0.0, 0.0),
        Justify::Center => (free / 2.0, 0.0),
        Justify::End => (free, 0.0),
        Justify::Between if n > 1 => (0.0, free / (n - 1) as f32),
        Justify::Between => (0.0, 0.0),
    }
}

fn cross(align: Align, free: f32) -> f32 {
    match align {
        Align::Start => 0.0,
        Align::Center => (free / 2.0).max(0.0),
        Align::End => free.max(0.0),
    }
}

fn row<V>(
    v: &V,
    cx: &mut Cx,
    s: &Stack,
    kids: &[Child<V>],
    inner_w: f32,
    inner_h: Option<f32>,
) -> [f32; 2] {
    let prefs: Vec<Option<f32>> = kids.iter().map(|k| (k.width)(v, cx, inner_w)).collect();
    // Hidden children (`show` false) want no width and take no gap.
    let shown = |i: usize| prefs[i] != Some(0.0);

    // Break into lines: everything on one line unless wrapping.
    let mut lines: Vec<std::ops::Range<usize>> = Vec::new();
    let mut start = 0;
    let mut used = 0.0;
    for (i, k) in kids.iter().enumerate() {
        let basis = prefs[i].unwrap_or(k.min_width);
        let extra = if i > start && shown(i) { s.gap } else { 0.0 };
        if s.wrap && i > start && used + extra + basis > inner_w {
            lines.push(start..i);
            start = i;
            used = basis;
        } else {
            used += extra + basis;
        }
    }
    lines.push(start..kids.len());

    let single = lines.len() == 1;
    let mut y = 0.0;
    let mut sizes = vec![[0.0f32; 2]; kids.len()];
    for (li, line) in lines.iter().enumerate() {
        let n = line.clone().filter(|&i| shown(i)).count();
        let gaps = s.gap * n.saturating_sub(1) as f32;
        let fixed: f32 = line.clone().filter_map(|i| prefs[i]).sum();
        let flex = line.clone().filter(|&i| prefs[i].is_none()).count();
        let share = if flex > 0 {
            ((inner_w - fixed - gaps) / flex as f32).max(0.0)
        } else {
            0.0
        };
        // A flexible child never gets less than its min-width, unless the line itself is narrower.
        let width_of = |i: usize| prefs[i].unwrap_or(share.max(kids[i].min_width.min(inner_w)));
        // What a child is laid out in: a flexible one, its share; one that
        // sizes itself (px, %, fit), the whole line, as when it was asked its
        // width (so `50%` stays half the row, not half of half).
        let room = |i: usize| {
            if prefs[i].is_some() {
                inner_w
            } else {
                width_of(i)
            }
        };

        // Fixed-height children first; "fill" children then match the line.
        let mut line_h: f32 = 0.0;
        for i in line.clone().filter(|&i| !kids[i].fill) {
            sizes[i] = (kids[i].layout)(v, cx, room(i), if single { inner_h } else { None });
            line_h = line_h.max(sizes[i][1]);
        }
        if single {
            if let Some(h) = inner_h {
                line_h = line_h.max(h);
            }
        }
        for i in line.clone().filter(|&i| kids[i].fill) {
            sizes[i] = (kids[i].layout)(v, cx, room(i), Some(line_h));
            line_h = line_h.max(sizes[i][1]);
        }

        let used: f32 = line.clone().map(|i| sizes[i][0]).sum::<f32>() + gaps;
        let (mut x, spread) = distribute(s.justify, inner_w - used, n);
        for i in line.clone() {
            let dy = y + cross(s.align, line_h - sizes[i][1]);
            cx.shift(kids[i].boxes, kids[i].texts, x, dy);
            if shown(i) {
                x += sizes[i][0] + s.gap + spread;
            }
        }
        y += line_h;
        if li + 1 < lines.len() {
            y += s.gap;
        }
    }
    [inner_w, y]
}

fn col<V>(
    v: &V,
    cx: &mut Cx,
    s: &Stack,
    kids: &[Child<V>],
    inner_w: f32,
    inner_h: Option<f32>,
) -> [f32; 2] {
    let n = kids.len();
    let mut sizes = vec![[0.0f32; 2]; n];
    let mut fixed = 0.0;
    for (i, k) in kids.iter().enumerate().filter(|(_, k)| !k.fill) {
        sizes[i] = (k.layout)(v, cx, inner_w, None);
        fixed += sizes[i][1];
    }
    // Children with no height (an empty list, `show` false) take no gap, like
    // display: none. A hidden "fill" child is known by wanting no width.
    let hidden_fill: Vec<bool> = kids
        .iter()
        .map(|k| k.fill && (k.width)(v, cx, inner_w) == Some(0.0))
        .collect();
    let shown =
        |sizes: &[[f32; 2]], i: usize| (kids[i].fill && !hidden_fill[i]) || sizes[i][1] > 0.0;
    let count = (0..n).filter(|&i| shown(&sizes, i)).count();
    let gaps = s.gap * count.saturating_sub(1) as f32;
    let fills = (0..n).filter(|&i| kids[i].fill && !hidden_fill[i]).count();
    let share = inner_h.map(|h| ((h - fixed - gaps) / fills.max(1) as f32).max(0.0));
    for (i, k) in kids.iter().enumerate().filter(|(_, k)| k.fill) {
        sizes[i] = (k.layout)(v, cx, inner_w, share);
    }

    let used: f32 = sizes.iter().map(|s| s[1]).sum::<f32>() + gaps;
    let (mut y, spread) = match inner_h {
        Some(h) => distribute(s.justify, h - used, count.max(1)),
        None => (0.0, 0.0),
    };
    let mut first = true;
    for (i, k) in kids.iter().enumerate() {
        let visible = shown(&sizes, i);
        if visible && !std::mem::take(&mut first) {
            y += s.gap + spread;
        }
        let dx = cross(s.align, inner_w - sizes[i][0]);
        cx.shift(k.boxes, k.texts, dx, y);
        if visible {
            y += sizes[i][1];
        }
    }
    [inner_w, used]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed-size leaf box `i`: `[w or available, h]`.
    struct Leaf {
        w: Option<f32>,
        h: f32,
        fill: bool,
    }

    fn leaf_layout(v: &[Leaf], cx: &mut Cx, i: usize, aw: f32, ah: Option<f32>) -> [f32; 2] {
        let l = &v[i];
        let w = l.w.unwrap_or(aw);
        let h = if l.fill { ah.unwrap_or(l.h) } else { l.h };
        cx.boxes[i].rect = [0.0, 0.0, w, h];
        [w, h]
    }

    macro_rules! kid {
        ($i:literal) => {
            Child::<Vec<Leaf>> {
                layout: |v, cx, aw, ah| leaf_layout(v, cx, $i, aw, ah),
                width: |v, _, _| v[$i].w,
                fill: false,
                min_width: 0.0,
                boxes: ($i, $i + 1),
                texts: (0, 0),
            }
        };
    }

    fn run(
        leaves: Vec<Leaf>,
        kids: &[Child<Vec<Leaf>>],
        s: Stack,
        w: f32,
        h: Option<f32>,
    ) -> (Vec<[f32; 4]>, [f32; 2]) {
        let mut boxes = vec![BoxInstance::default(); leaves.len()];
        let mut texts = Vec::new();
        let mut measure = |_: &str, _: f32, _: u16, _: f32| [0.0, 0.0];
        let mut cx = Cx::new(&mut boxes, &mut texts, &mut measure);
        let size = stack(&leaves, &mut cx, &s, kids, w, h);
        (boxes.iter().map(|b| b.rect).collect(), size)
    }

    fn leaf(w: Option<f32>, h: f32) -> Leaf {
        Leaf { w, h, fill: false }
    }

    fn stack_of(row: bool, wrap: bool, gap: f32, justify: Justify, align: Align) -> Stack {
        Stack {
            row,
            wrap,
            gap,
            justify,
            align,
        }
    }

    #[test]
    fn row_shares_space_between_flexible_children() {
        let kids = [kid!(0), kid!(1), kid!(2)];
        let leaves = vec![leaf(Some(100.0), 10.0), leaf(None, 20.0), leaf(None, 10.0)];
        let (r, size) = run(
            leaves,
            &kids,
            stack_of(true, false, 10.0, Justify::Start, Align::Center),
            400.0,
            None,
        );
        assert_eq!(r[0], [0.0, 5.0, 100.0, 10.0]);
        assert_eq!(r[1], [110.0, 0.0, 140.0, 20.0]);
        assert_eq!(r[2], [260.0, 5.0, 140.0, 10.0]);
        assert_eq!(size, [400.0, 20.0]);
    }

    #[test]
    fn row_wraps_and_justifies() {
        let kids = [kid!(0), kid!(1), kid!(2)];
        let leaves = vec![
            leaf(Some(100.0), 10.0),
            leaf(Some(100.0), 10.0),
            leaf(Some(100.0), 30.0),
        ];
        let (r, size) = run(
            leaves,
            &kids,
            stack_of(true, true, 10.0, Justify::Between, Align::Start),
            250.0,
            None,
        );
        assert_eq!(r[0], [0.0, 0.0, 100.0, 10.0]);
        assert_eq!(r[1], [150.0, 0.0, 100.0, 10.0], "pushed to the right edge");
        assert_eq!(
            r[2],
            [0.0, 20.0, 100.0, 30.0],
            "wrapped below the first line plus the gap"
        );
        assert_eq!(size, [250.0, 50.0]);
    }

    #[test]
    fn wrapping_uses_min_width_for_flexible_children() {
        let mut k0 = kid!(0);
        k0.min_width = 150.0;
        let mut k1 = kid!(1);
        k1.min_width = 150.0;
        let leaves = vec![leaf(None, 10.0), leaf(None, 10.0)];
        let (r, _) = run(
            leaves,
            &[k0, k1],
            stack_of(true, true, 10.0, Justify::Start, Align::Start),
            300.0,
            None,
        );
        assert_eq!(
            r[0],
            [0.0, 0.0, 300.0, 10.0],
            "alone on its line, so it takes the whole width"
        );
        assert_eq!(r[1], [0.0, 20.0, 300.0, 10.0]);
    }

    #[test]
    fn column_fills_and_centers() {
        let mut k1 = kid!(1);
        k1.fill = true;
        let kids = [kid!(0), k1, kid!(2)];
        let leaves = vec![
            leaf(Some(50.0), 20.0),
            Leaf {
                fill: true,
                ..leaf(None, 0.0)
            },
            leaf(Some(80.0), 20.0),
        ];
        let (r, size) = run(
            leaves,
            &kids,
            stack_of(false, false, 5.0, Justify::Start, Align::Center),
            200.0,
            Some(150.0),
        );
        assert_eq!(r[0], [75.0, 0.0, 50.0, 20.0]);
        assert_eq!(r[1], [0.0, 25.0, 200.0, 100.0], "150 - 20 - 20 - 2 gaps");
        assert_eq!(r[2], [60.0, 130.0, 80.0, 20.0]);
        assert_eq!(size, [200.0, 150.0]);
    }

    #[test]
    fn column_justify_end_and_fit_width() {
        let kids = [kid!(0), kid!(1)];
        let leaves = vec![leaf(Some(50.0), 20.0), leaf(Some(80.0), 20.0)];
        let (r, _) = run(
            leaves,
            &kids,
            stack_of(false, false, 0.0, Justify::End, Align::End),
            100.0,
            Some(100.0),
        );
        assert_eq!(r[0], [50.0, 60.0, 50.0, 20.0]);
        assert_eq!(r[1], [20.0, 80.0, 80.0, 20.0]);

        let leaves = vec![leaf(Some(50.0), 20.0), leaf(Some(80.0), 20.0)];
        let mut boxes = vec![BoxInstance::default(); 2];
        let mut measure = |_: &str, _: f32, _: u16, _: f32| [0.0, 0.0];
        let mut cx = Cx::new(&mut boxes, &mut [], &mut measure);
        let row = stack_of(true, false, 10.0, Justify::Start, Align::Start);
        let col = stack_of(false, false, 10.0, Justify::Start, Align::Start);
        assert_eq!(fit(&leaves, &mut cx, &row, &kids, 500.0), 140.0);
        assert_eq!(fit(&leaves, &mut cx, &col, &kids, 500.0), 80.0);
    }

    #[test]
    fn min_width_never_overflows_a_narrow_line() {
        let mut k0 = kid!(0);
        k0.min_width = 400.0;
        let (r, _) = run(
            vec![leaf(None, 10.0)],
            &[k0],
            stack_of(true, true, 0.0, Justify::Start, Align::Start),
            300.0,
            None,
        );
        assert_eq!(r[0][2], 300.0);
    }

    #[test]
    fn empty_children_take_no_gap_in_a_column() {
        let kids = [kid!(0), kid!(1), kid!(2), kid!(3)];
        let leaves = vec![
            leaf(None, 10.0),
            leaf(None, 0.0),
            leaf(None, 0.0),
            leaf(None, 10.0),
        ];
        let s = stack_of(false, false, 8.0, Justify::Start, Align::Start);
        let (r, size) = run(leaves, &kids, s, 100.0, None);
        assert_eq!(r[3][1], 18.0);
        assert_eq!(size, [100.0, 28.0]);
    }

    #[test]
    fn list_lays_out_items_and_hides_spare_slots() {
        // Slot template: one box of height 30 and one label.
        fn item(_: &(), cx: &mut Cx, aw: f32, _: Option<f32>) -> [f32; 2] {
            let h = 10.0 * (cx.slot + 1) as f32;
            cx.boxes[cx.ob].rect = [0.0, 0.0, aw, h];
            cx.texts[cx.ot].x = 5.0;
            cx.texts[cx.ot].y = 5.0;
            [aw, h]
        }
        fn width(_: &(), _: &mut Cx, _: f32) -> Option<f32> {
            None
        }
        let mut l = List {
            item,
            width,
            row: false,
            gap: 2.0,
            align: Align::End,
            max: 4,
            boxes: (0, 1),
            texts: (0, 1),
        };
        let label = TextLabel {
            text: "x".into(),
            x: 0.0,
            y: 0.0,
            size: 10.0,
            weight: 400,
            color: [1.0; 4],
            clip: None,
            scale: 1.0,
            wrap: 0.0,
        };
        let mut boxes = vec![
            BoxInstance {
                rect: [1.0; 4],
                ..Default::default()
            };
            4
        ];
        let mut texts = vec![label; 4];
        let mut measure = |_: &str, _: f32, _: u16, _: f32| [0.0, 0.0];
        let mut cx = Cx::new(&mut boxes, &mut texts, &mut measure);
        assert_eq!(list(&(), &mut cx, &l, 2, 100.0), [100.0, 32.0]);
        assert_eq!((cx.ob, cx.ot, cx.slot), (0, 0, 0), "offsets restored");
        assert_eq!(cx.boxes[0].rect, [0.0, 0.0, 100.0, 10.0]);
        assert_eq!(cx.boxes[1].rect, [0.0, 12.0, 100.0, 20.0]);
        assert_eq!(cx.boxes[2].rect, [0.0; 4], "spare slots are hidden");
        assert_eq!(cx.texts[1].y, 17.0);
        assert_eq!(cx.texts[3].y, HIDDEN_Y);

        // A row list shares the width and aligns items to the bottom.
        l.row = true;
        assert_eq!(list(&(), &mut cx, &l, 2, 102.0), [102.0, 20.0]);
        assert_eq!(cx.boxes[0].rect, [0.0, 10.0, 50.0, 10.0]);
        assert_eq!(cx.boxes[1].rect, [52.0, 0.0, 50.0, 20.0]);
    }
}
