//! Support code for the layout functions `ruvi-build` generates. Not for direct use.
//!
//! The generated code holds the tree: one function per element with every
//! attribute baked in as a literal. These helpers are the parts shared by every
//! container: stacking children in a row or column, wrapping, distributing
//! free space and moving a finished subtree into place.
//!
//! Every element is laid out with its margin box at (0, 0) and then shifted to
//! its final position by its parent, using the subtree's box and text index
//! ranges, which are known at build time.

use crate::{BoxInstance, Rect, TextLabel, LINE};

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
    /// In a nested list's row: the rows of the lists around it, outermost
    /// first.
    pub at: [usize; 8],
    /// The window's width, for `md:`-style variants.
    pub window: f32,
    /// The window's height, for `max-h-screen`.
    pub height: f32,
    /// Asking elements how wide their content is (for a `w-fit` container),
    /// not how much of the space offered they want.
    pub natural: bool,
    /// With `natural`: how wide the longest word is, the least it can wrap to.
    pub words: bool,
    /// In a grid: its cells, for the list in it to place its items in.
    cells: Option<Cells>,
    /// The row heights of the virtual lists whose rows differ.
    pub rows: Vec<crate::Rows>,
    /// Content height of each box that is a `<scroll>` area.
    pub extents: Vec<f32>,
    /// The children of every container being laid out, innermost last: one
    /// buffer for the whole pass, so containers don't allocate.
    kids: Vec<Kid>,
}

/// The cells of a grid.
#[derive(Clone, Copy)]
struct Cells {
    cols: usize,
    /// The width of one.
    w: f32,
    gap: f32,
    line_gap: f32,
    align: Align,
}

/// What a container knows of one child while placing it.
#[derive(Clone, Copy, Default)]
struct Kid {
    /// The width it wants; `None` if it is flexible.
    pref: Option<f32>,
    /// The width it gets when the line is too long for all of them.
    room: Option<f32>,
    size: [f32; 2],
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
            at: [0; 8],
            rows: Vec::new(),
            window: 0.0,
            height: 0.0,
            natural: false,
            words: false,
            cells: None,
            extents: Vec::new(),
            kids: Vec::with_capacity(64),
        }
    }
}

impl Cx<'_> {
    /// Room for `n` children; they start at the index returned. Whoever takes
    /// it gives it back with `self.kids.truncate(index)`.
    fn take_kids(&mut self, n: usize) -> usize {
        let base = self.kids.len();
        self.kids.resize(base + n, Kid::default());
        base
    }

    /// Records the content height of the scroll area that is box `b`
    /// (slot-relative).
    pub fn extent(&mut self, b: usize, h: f32) {
        let k = b + self.ob;
        if self.extents.len() <= k {
            self.extents.resize(k + 1, 0.0);
        }
        self.extents[k] = h;
    }

    /// Real width of text label `i` (slot-relative) in its font; of its
    /// longest word if it wraps and that is what is asked.
    pub fn measure_text(&mut self, i: usize, wrap: bool) -> f32 {
        let t = &self.texts[i + self.ot];
        if self.words && wrap {
            let words = t.text.split_whitespace();
            return words
                .map(|w| (self.measure)(w, t.size, t.weight, 0.0)[0])
                .fold(0.0, f32::max);
        }
        if t.text.is_empty() {
            return 0.0;
        }
        (self.measure)(&t.text, t.size, t.weight, 0.0)[0]
    }

    /// Size of text label `i` laid out in `aw`: one line if it fits (or
    /// `wrap` is false), otherwise wrapped at `aw`. Sets the label's wrap.
    ///
    /// Every label shown goes through here, so this also undoes the empty
    /// clip [`Cx::hide`] left; `clip_text` sets the clip of its box after.
    pub fn text_size(&mut self, i: usize, aw: f32, wrap: bool) -> [f32; 2] {
        self.texts[i + self.ot].clip = None;
        let t = &self.texts[i + self.ot];
        let look = t.look;
        // What is measured has plain lines; these may be further apart.
        let line = t.size * look.leading;
        let tall = |h: f32| {
            let n = (h / (t.size * LINE)).round().max(1.0);
            let most = if look.lines > 0 { look.lines as f32 } else { n };
            n.min(most) * line
        };
        if t.text.is_empty() {
            let h = line;
            self.texts[i + self.ot].wrap = 0.0;
            return [0.0, h];
        }
        let one = (self.measure)(&t.text, t.size, t.weight, 0.0);
        let size = if t.cut && one[0] > aw + 0.5 {
            self.texts[i + self.ot].wrap = -aw.max(1.0);
            [aw.max(0.0), line]
        } else if wrap && !t.cut && aw > 1.0 && one[0] > aw + 0.5 {
            let mut s = (self.measure)(&t.text, t.size, t.weight, aw);
            if look.align > 0 {
                // Its lines are placed in the width it wraps at.
                s[0] = aw;
            }
            s[1] = tall(s[1]);
            self.texts[i + self.ot].wrap = aw;
            s
        } else {
            let h = tall(one[1]);
            self.texts[i + self.ot].wrap = 0.0;
            [one[0], h]
        };
        [size[0], size[1].max(line)]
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

    /// Clips label `text` to box `b` as well (both slot-relative).
    pub fn clip_text_more(&mut self, text: usize, b: usize) {
        let r = self.boxes[b + self.ob].rect;
        let t = &mut self.texts[text + self.ot];
        let to = Rect::new(r[0], r[1], r[2], r[3]);
        t.clip = Some(t.clip.map_or(to, |c| c.intersect(to)));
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
    /// Side by side, going on in the next line where they don't fit.
    pub wrap: bool,
    /// In the cells of the grid it is in.
    pub grid: bool,
    /// The items take the height of their line.
    pub fill: bool,
    pub gap: f32,
    /// Between the lines of `wrap` and `grid`.
    pub line_gap: f32,
    /// Cross-axis alignment of the items.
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
    if let Some(cells) = cx.cells.take().filter(|_| l.grid) {
        return list_lines(v, cx, l, len, inner_w, Some(cells));
    }
    if l.row && l.wrap {
        return list_lines(v, cx, l, len, inner_w, None);
    }
    let (sb, st) = (l.boxes.1 - l.boxes.0, l.texts.1 - l.texts.0);
    let (ob, ot, slot) = (cx.ob, cx.ot, cx.slot);
    let at = |cx: &mut Cx, i: usize| {
        cx.ob = ob + i * sb;
        cx.ot = ot + i * st;
        cx.slot = i;
    };
    // Hidden items (`v-if`) take no share of a row, and no gap.
    let mut shown = 0usize;
    for i in 0..if l.row { len } else { 0 } {
        at(cx, i);
        shown += ((l.width)(v, cx, inner_w) != Some(0.0)) as usize;
    }
    let gaps = l.gap * shown.saturating_sub(1) as f32;
    let share = (inner_w - gaps).max(0.0) / shown.max(1) as f32;
    let base = cx.take_kids(if l.row { len } else { 0 });
    let (mut x, mut y, mut line_h) = (0.0f32, 0.0f32, 0.0f32);
    for i in 0..len {
        at(cx, i);
        if l.row {
            let w = (l.width)(v, cx, share).unwrap_or(share);
            let size = (l.item)(v, cx, w, None);
            cx.shift(l.boxes, l.texts, x, 0.0);
            if w != 0.0 {
                x += size[0] + l.gap;
            }
            line_h = line_h.max(size[1]);
            cx.kids[base + i].size = size;
        } else {
            let size = (l.item)(v, cx, inner_w, None);
            if size[1] > 0.0 && y > 0.0 {
                y += l.gap;
            }
            cx.shift(l.boxes, l.texts, cross(l.align, inner_w - size[0]), y);
            y += size[1];
        }
    }
    if l.row {
        let mut x = 0.0;
        for i in 0..len {
            let [w, h] = cx.kids[base + i].size;
            at(cx, i);
            if l.fill && h < line_h && w > 0.0 {
                // As tall as the line: laid out again in that height.
                let w = (l.width)(v, cx, share).unwrap_or(share);
                (l.item)(v, cx, w, Some(line_h));
                cx.shift(l.boxes, l.texts, x, 0.0);
            } else {
                cx.shift(l.boxes, l.texts, 0.0, cross(l.align, line_h - h));
            }
            if w > 0.0 {
                x += w + l.gap;
            }
        }
        y = line_h;
    }
    cx.kids.truncate(base);
    (cx.ob, cx.ot, cx.slot) = (ob, ot, slot);
    hide_slots(cx, l, len);
    [if l.row { (x - l.gap).max(0.0) } else { inner_w }, y]
}

/// A list whose items go on in the next line: in the cells of a grid, or
/// side by side as long as they fit.
fn list_lines<V>(
    v: &V,
    cx: &mut Cx,
    l: &List<V>,
    len: usize,
    inner_w: f32,
    cells: Option<Cells>,
) -> [f32; 2] {
    let (sb, st) = (l.boxes.1 - l.boxes.0, l.texts.1 - l.texts.0);
    let (ob, ot, slot) = (cx.ob, cx.ot, cx.slot);
    let at = |cx: &mut Cx, i: usize| {
        cx.ob = ob + i * sb;
        cx.ot = ot + i * st;
        cx.slot = i;
    };
    let (room, gap, line_gap, align) = match cells {
        Some(c) => (c.w, c.gap, c.line_gap, c.align),
        None => (inner_w, l.gap, l.line_gap, l.align),
    };
    let base = cx.take_kids(len);
    let (mut y, mut start, mut widest) = (0.0f32, 0usize, 0.0f32);
    while start < len {
        // One line: as many as fit, not counting hidden ones.
        let (mut x, mut line_h, mut n, mut end) = (0.0f32, 0.0f32, 0usize, start);
        while end < len {
            at(cx, end);
            let want = (l.width)(v, cx, room);
            let hidden = want == Some(0.0);
            let w = match cells {
                Some(_) => room,
                None => want.unwrap_or(room).min(room),
            };
            let full = match cells {
                Some(c) => n == c.cols,
                None => n > 0 && x + w > inner_w + 0.5,
            };
            if full && !hidden {
                break;
            }
            let size = (l.item)(v, cx, w, None);
            cx.kids[base + end] = Kid {
                pref: (!hidden).then_some(x),
                room: Some(w),
                size,
            };
            if !hidden {
                x += if cells.is_some() { w } else { size[0] } + gap;
                line_h = line_h.max(size[1]);
                n += 1;
            }
            end += 1;
        }
        for i in start..end {
            let Kid { pref, room, size } = cx.kids[base + i];
            let Some(x) = pref else { continue };
            at(cx, i);
            let mut dy = cross(align, line_h - size[1]);
            if l.fill && size[1] < line_h {
                (l.item)(v, cx, room.unwrap_or(size[0]), Some(line_h));
                dy = 0.0;
            }
            cx.shift(l.boxes, l.texts, x, y + dy);
            widest = widest.max(x + size[0]);
        }
        y += line_h;
        if n > 0 && end < len {
            y += line_gap;
        }
        start = end;
    }
    cx.kids.truncate(base);
    (cx.ob, cx.ot, cx.slot) = (ob, ot, slot);
    hide_slots(cx, l, len);
    [if cells.is_some() { inner_w } else { widest }, y]
}

/// Lays out the first `len` slots of a list whose items place themselves
/// (`left`, `top`) and hides the rest.
pub fn free_list<V>(
    v: &V,
    cx: &mut Cx,
    l: &List<V>,
    len: usize,
    inner_w: f32,
    inner_h: Option<f32>,
) {
    let len = len.min(l.max);
    let (sb, st) = (l.boxes.1 - l.boxes.0, l.texts.1 - l.texts.0);
    let (ob, ot, slot) = (cx.ob, cx.ot, cx.slot);
    for i in 0..len {
        cx.ob = ob + i * sb;
        cx.ot = ot + i * st;
        cx.slot = i;
        (l.item)(v, cx, inner_w, inner_h);
    }
    (cx.ob, cx.ot, cx.slot) = (ob, ot, slot);
    hide_slots(cx, l, len);
}

/// Hides the slots from `len` on: zero-size boxes catch no clicks and draw
/// nothing; labels move far off-screen.
fn hide_slots<V>(cx: &mut Cx, l: &List<V>, len: usize) {
    let (sb, st) = (l.boxes.1 - l.boxes.0, l.texts.1 - l.texts.0);
    let (ob, ot) = (cx.ob, cx.ot);
    for i in len..l.max {
        (cx.ob, cx.ot) = (ob + i * sb, ot + i * st);
        cx.hide(l.boxes, l.texts);
    }
    (cx.ob, cx.ot) = (ob, ot);
}

/// How wide the first `len` slots of a list are by their content: side by
/// side, or the widest. Called with `cx.natural` set.
pub fn list_width<V>(v: &V, cx: &mut Cx, l: &List<V>, len: usize, aw: f32) -> f32 {
    let (sb, st) = (l.boxes.1 - l.boxes.0, l.texts.1 - l.texts.0);
    let (ob, ot, slot) = (cx.ob, cx.ot, cx.slot);
    let len = len.min(l.max);
    let (mut sum, mut widest, mut shown) = (0.0f32, 0.0f32, 0usize);
    for i in 0..len {
        cx.ob = ob + i * sb;
        cx.ot = ot + i * st;
        cx.slot = i;
        let w = (l.width)(v, cx, aw).unwrap_or(0.0);
        shown += (w != 0.0) as usize;
        sum += w;
        widest = widest.max(w);
    }
    (cx.ob, cx.ot, cx.slot) = (ob, ot, slot);
    if l.row {
        sum + l.gap * shown.saturating_sub(1) as f32
    } else {
        widest
    }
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

/// The same for rows that differ in height, which `cx.rows[known]` keeps:
/// each is right after the one before it.
pub fn window_of<V>(
    v: &V,
    cx: &mut Cx,
    l: &List<V>,
    len: usize,
    first: usize,
    known: usize,
    inner_w: f32,
) -> [f32; 2] {
    let (sb, st) = (l.boxes.1 - l.boxes.0, l.texts.1 - l.texts.0);
    let (ob, ot, slot) = (cx.ob, cx.ot, cx.slot);
    let mut rows = std::mem::take(&mut cx.rows[known]);
    rows.fit(len, inner_w);
    let shown = len.saturating_sub(first).min(l.max);
    let at = |cx: &mut Cx, s: usize| {
        cx.ob = ob + s * sb;
        cx.ot = ot + s * st;
        cx.slot = first + s;
    };
    for s in 0..shown {
        at(cx, s);
        let size = (l.item)(v, cx, inner_w, None);
        rows.set(first + s, size[1] + l.gap);
    }
    let mut y = rows.top(first);
    for s in 0..shown {
        at(cx, s);
        cx.shift(l.boxes, l.texts, 0.0, y);
        y = rows.top(first + s + 1);
    }
    (cx.ob, cx.ot, cx.slot) = (ob, ot, slot);
    hide_slots(cx, l, shown);
    let h = (rows.top(len) - l.gap).max(0.0);
    cx.rows[known] = rows;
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
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    /// Under the anchor (a menu); above it when there is no room below.
    Anchor,
    AnchorTop,
    /// Beside it; on the other side when there is no room.
    AnchorLeft,
    AnchorRight,
    /// At the pointer, where it was right-clicked.
    Pointer,
    /// Under the caret of the text box being typed in.
    Caret,
}

/// The top-left corner of an overlay of `size` in a `win` window. Anchored
/// ones go `gap` pixels from `anchor` (`[x, y, w, h]`), with their `align`
/// side in line with its, on the other side of it when only that one has
/// room, and inside the window; `scrolled` is how far what `anchor` is in
/// has been scrolled.
pub fn place(
    p: Place,
    (align, gap): (Align, f32),
    size: [f32; 2],
    win: [f32; 2],
    anchor: [f32; 4],
    scrolled: f32,
) -> (f32, f32) {
    const M: f32 = 16.0;
    const EDGE: f32 = 8.0;
    let ([w, h], [ww, wh]) = (size, win);
    let mid_x = ((ww - w) / 2.0).max(0.0);
    let mid_y = ((wh - h) / 2.0).max(0.0);
    let left = M.min((ww - w).max(0.0));
    let right = (ww - w - M).max(0.0);
    let bottom = (wh - h - M).max(0.0);
    let (first, last) = (scrolled + EDGE, scrolled + wh - EDGE);
    let in_x = |x: f32| x.min(ww - w - EDGE).max(EDGE);
    let in_y = |y: f32| y.min(last - h).max(first);
    // Where something `size` long starts, beside one `of` long at `at`.
    let along = |at: f32, of: f32, size: f32| match align {
        Align::Start => at,
        Align::Center => at + (of - size) / 2.0,
        Align::End => at + of - size,
    };
    // Whether it goes before the anchor: where it is meant to, unless only
    // the other side has room.
    let before = |meant: bool, room: f32, other: f32, size: f32| match meant {
        true => room >= size || room >= other,
        false => other < size && room > other,
    };
    let above = |meant: bool| {
        let (over, under) = (anchor[1] - gap, anchor[1] + anchor[3] + gap);
        let y = match before(meant, over - first, last - under, h) {
            true => over - h,
            false => under,
        };
        (in_x(along(anchor[0], anchor[2], w)), in_y(y))
    };
    let beside = |meant: bool| {
        let (near, far) = (anchor[0] - gap, anchor[0] + anchor[2] + gap);
        let x = match before(meant, near - EDGE, ww - EDGE - far, w) {
            true => near - w,
            false => far,
        };
        (in_x(x), in_y(along(anchor[1], anchor[3], h)))
    };
    match p {
        Place::Center => (mid_x, mid_y),
        Place::Top => (mid_x, M),
        Place::Bottom => (mid_x, bottom),
        Place::Left => (0.0, 0.0),
        Place::Right => ((ww - w).max(0.0), 0.0),
        Place::TopLeft => (left, M),
        Place::TopRight => (right, M),
        Place::BottomLeft => (left, bottom),
        Place::BottomRight => (right, bottom),
        Place::Anchor | Place::Pointer | Place::Caret => above(false),
        Place::AnchorTop => above(true),
        Place::AnchorLeft => beside(true),
        Place::AnchorRight => beside(false),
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
    /// Half as much space at the ends as between.
    Around,
    /// As much space at the ends as between.
    Evenly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

/// A container's stacking rules.
pub struct Stack {
    /// The height is fixed: the container doesn't grow with what it holds.
    pub rigid: bool,
    pub row: bool,
    pub wrap: bool,
    pub gap: f32,
    /// Between the lines of a wrapping row or a grid.
    pub line_gap: f32,
    /// A grid with so many columns, all as wide; 0: not one.
    pub cols: usize,
    pub justify: Justify,
    pub align: Align,
    /// Top, right, bottom, left: children placed by themselves go by the
    /// whole box, padding too.
    pub padding: [f32; 4],
}

/// Lays out one element at the origin: `(state, cx, available width, available height)`
/// to its outer `[width, height]`.
pub type LayoutFn<V> = fn(&V, &mut Cx, f32, Option<f32>) -> [f32; 2];
/// The outer width an element wants, given the width available; `None` if it is flexible.
pub type WidthFn<V> = fn(&V, &mut Cx, f32) -> Option<f32>;

/// Whether an element can be narrower than it would like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shrink {
    /// Its width is given, or it holds nothing that wraps.
    No,
    /// As wide as its content (`w-fit`), and that can wrap.
    Content,
    /// A label that wraps: the first to give way.
    Text,
}

pub struct Child<V: 'static> {
    pub layout: LayoutFn<V>,
    pub width: WidthFn<V>,
    /// `height="fill"`: takes a share of the height left over.
    pub fill: bool,
    /// `left` or `top`: placed by itself, taking no room.
    pub free: bool,
    /// `self-center` and such: its own place across, whatever the others have.
    pub align: Option<Align>,
    /// `col-span-2`: how many cells of a grid it takes.
    pub span: usize,
    /// A `v-for` in a grid, whose items take the cells.
    pub cells: bool,
    /// What gives way when a row's children don't fit side by side.
    pub shrink: Shrink,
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
    let size = if s.cols > 0 {
        grid(v, cx, s, kids, inner_w)
    } else if s.row {
        row(v, cx, s, kids, inner_w, inner_h)
    } else {
        col(v, cx, s, kids, inner_w, inner_h)
    };
    // Placed by themselves, against all of the box: once its height is known.
    let [top, right, bottom, left] = s.padding;
    for k in kids.iter().filter(|k| k.free) {
        let h = inner_h.unwrap_or(size[1]).max(size[1]);
        (k.layout)(v, cx, inner_w + left + right, Some(h + top + bottom));
        cx.shift(k.boxes, k.texts, -left, -top);
    }
    size
}

/// Children in the cells of a grid, from left to right and then down. Those
/// without a height of their own take that of the tallest in their line.
fn grid<V>(v: &V, cx: &mut Cx, s: &Stack, kids: &[Child<V>], inner_w: f32) -> [f32; 2] {
    let gaps = s.gap * (s.cols - 1) as f32;
    let cell = ((inner_w - gaps) / s.cols as f32).max(0.0);
    let base = cx.take_kids(kids.len());
    let (mut y, mut first) = (0.0f32, true);
    let mut start = 0;
    while start < kids.len() {
        let k = &kids[start];
        if k.free {
            start += 1;
            continue;
        }
        let above = if first { 0.0 } else { s.line_gap };
        if k.cells {
            cx.cells = Some(Cells {
                cols: s.cols,
                w: cell,
                gap: s.gap,
                line_gap: s.line_gap,
                align: s.align,
            });
            let size = (k.layout)(v, cx, inner_w, None);
            cx.cells = None;
            if size[1] > 0.0 {
                cx.shift(k.boxes, k.texts, 0.0, y + above);
                y += above + size[1];
                first = false;
            }
            start += 1;
            continue;
        }
        let (mut at, mut line_h, mut end) = (0usize, 0.0f32, start);
        while end < kids.len() && !kids[end].cells {
            let k = &kids[end];
            let span = k.span.clamp(1, s.cols);
            let w = cell * span as f32 + s.gap * (span - 1) as f32;
            let hidden = k.free || (k.width)(v, cx, w) == Some(0.0);
            if !hidden && at + span > s.cols {
                break;
            }
            let mut kid = Kid::default();
            if !k.free {
                kid.size = (k.layout)(v, cx, w, None);
            }
            if !hidden {
                kid.pref = Some(at as f32 * (cell + s.gap));
                kid.room = Some(w);
                line_h = line_h.max(kid.size[1]);
                at += span;
            }
            cx.kids[base + end] = kid;
            end += 1;
        }
        for (i, k) in kids.iter().enumerate().take(end).skip(start) {
            let Kid { pref, room, size } = cx.kids[base + i];
            let Some(x) = pref else {
                continue;
            };
            let mut dy = cross(k.align.unwrap_or(s.align), line_h - size[1]);
            if k.fill && size[1] < line_h {
                (k.layout)(v, cx, room.unwrap_or(cell), Some(line_h));
                dy = 0.0;
            }
            cx.shift(k.boxes, k.texts, x, y + above + dy);
        }
        if at > 0 {
            y += above + line_h;
            first = false;
        }
        start = end;
    }
    cx.kids.truncate(base);
    [inner_w, y]
}

/// Content width of a container: its children side by side (row) or the
/// widest child (column), each as wide as its own content.
pub fn fit<V>(v: &V, cx: &mut Cx, s: &Stack, kids: &[Child<V>], aw: f32) -> f32 {
    let outer = std::mem::replace(&mut cx.natural, true);
    let (mut sum, mut widest, mut shown) = (0.0f32, 0.0f32, 0usize);
    for k in kids {
        // Hidden ones want no width and take no gap.
        let w = (k.width)(v, cx, aw).unwrap_or(k.min_width);
        shown += (w != 0.0) as usize;
        sum += w;
        widest = widest.max(w);
    }
    cx.natural = outer;
    if s.cols > 0 {
        return widest * s.cols as f32 + s.gap * (s.cols - 1) as f32;
    }
    // Wrapped, a row can be as narrow as its widest child.
    if s.row && !(s.wrap && cx.words) {
        sum + s.gap * shown.saturating_sub(1) as f32
    } else {
        widest
    }
}

/// Makes room in a line of a row that is `over` too wide: what can wrap
/// gets less than it wants, but no less than its longest word. Labels give
/// way first, then containers as wide as their content. Only when that isn't
/// enough do words break.
fn squeeze<V>(v: &V, cx: &mut Cx, line: &[Child<V>], base: usize, inner_w: f32, over: f32) {
    // What each kind wants, and the least it can do with.
    let (mut texts, mut contents) = ((0.0, 0.0), (0.0, 0.0));
    let modes = (cx.natural, cx.words);
    (cx.natural, cx.words) = (true, true);
    for (i, k) in line.iter().enumerate() {
        let Some(w) = cx.kids[base + i].pref.filter(|&w| w > 0.0) else {
            continue;
        };
        if k.shrink == Shrink::No {
            continue;
        }
        let least = (k.width)(v, cx, inner_w).map_or(0.0, |l| l.min(w));
        cx.kids[base + i].room = Some(least);
        let sum = match k.shrink {
            Shrink::Text => &mut texts,
            _ => &mut contents,
        };
        *sum = (sum.0 + w, sum.1 + least);
    }
    (cx.natural, cx.words) = modes;
    let spare = (texts.0 - texts.1, contents.0 - contents.1);
    // The share each kind gives of what it has to spare.
    let part = |over: f32, spare: f32| match spare > 0.0 {
        true => (over / spare).clamp(0.0, 1.0),
        false => 0.0,
    };
    let (text, content) = (part(over, spare.0), part(over - spare.0, spare.1));
    let missing = over - spare.0 - spare.1;
    let least = texts.1 + contents.1;
    let broken = match missing > 0.0 && least > 0.0 {
        true => (1.0 - missing / least).max(0.05),
        false => 1.0,
    };
    for (i, k) in line.iter().enumerate() {
        let kid = &mut cx.kids[base + i];
        if let (Some(w), Some(least)) = (kid.pref, kid.room) {
            let part = if k.shrink == Shrink::Text {
                text
            } else {
                content
            };
            kid.room = Some((w - (w - least) * part) * broken);
        }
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
        Justify::Around => (free / n.max(1) as f32 / 2.0, free / n.max(1) as f32),
        Justify::Evenly => (free / (n + 1) as f32, free / (n + 1) as f32),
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
    let n = kids.len();
    let base = cx.take_kids(n);
    for (i, k) in kids.iter().enumerate() {
        let pref = (k.width)(v, cx, inner_w);
        cx.kids[base + i].pref = pref;
    }

    let mut y = 0.0;
    let mut start = 0;
    while start < n {
        let end = if s.wrap {
            line_end(&cx.kids[base..base + n], kids, start, s.gap, inner_w)
        } else {
            n
        };
        let single = start == 0 && end == n;
        // Hidden children (`show` false) want no width and take no gap.
        let (mut shown, mut fixed, mut flex) = (0usize, 0.0, 0);
        for k in &cx.kids[base + start..base + end] {
            shown += (k.pref != Some(0.0)) as usize;
            match k.pref {
                Some(w) => fixed += w,
                None => flex += 1,
            }
        }
        let gaps = s.gap * shown.saturating_sub(1) as f32;
        // Flexible children that show text are left enough to read it.
        const READABLE: f32 = 48.0;
        let reads = (start..end)
            .filter(|&i| cx.kids[base + i].pref.is_none() && kids[i].texts.0 < kids[i].texts.1)
            .count();
        let over = fixed + gaps + READABLE * reads as f32 - inner_w;
        if over > 0.5 {
            squeeze(v, cx, &kids[start..end], base + start, inner_w, over);
            let line = cx.kids[base + start..base + end].iter();
            fixed = line.filter_map(|k| k.room.or(k.pref)).sum();
        }
        let share = if flex > 0 {
            ((inner_w - fixed - gaps) / flex as f32).max(0.0)
        } else {
            0.0
        };
        // What a child is laid out in: a flexible one, its share, never less
        // than its min-width unless the line itself is narrower; one that
        // sizes itself (px, %, fit), the whole line, as when it was asked its
        // width (so `50%` stays half the row, not half of half), or less if
        // the line is too long and it can wrap.
        let room = |cx: &Cx, i: usize| match cx.kids[base + i].pref {
            Some(_) => cx.kids[base + i].room.unwrap_or(inner_w),
            None => share.max(kids[i].min_width.min(inner_w)),
        };

        // Fixed-height children first; "fill" children then match the line.
        let mut line_h: f32 = 0.0;
        for i in (start..end).filter(|&i| !kids[i].fill && !kids[i].free) {
            let w = room(cx, i);
            let size = (kids[i].layout)(v, cx, w, if single { inner_h } else { None });
            cx.kids[base + i].size = size;
            line_h = line_h.max(size[1]);
        }
        if let (true, Some(h)) = (single, inner_h) {
            line_h = line_h.max(h);
        }
        for i in (start..end).filter(|&i| kids[i].fill && !kids[i].free) {
            let w = room(cx, i);
            let size = (kids[i].layout)(v, cx, w, Some(line_h));
            cx.kids[base + i].size = size;
            line_h = line_h.max(size[1]);
        }
        // One of them made the line taller: those before it follow.
        for i in (start..end).filter(|&i| kids[i].fill && !kids[i].free) {
            let Kid { pref, size, .. } = cx.kids[base + i];
            if pref != Some(0.0) && size[1] < line_h {
                let w = room(cx, i);
                cx.kids[base + i].size = (kids[i].layout)(v, cx, w, Some(line_h));
            }
        }

        let line = &cx.kids[base + start..base + end];
        let used = line.iter().map(|k| k.size[0]).sum::<f32>() + gaps;
        let (mut x, spread) = distribute(s.justify, inner_w - used, shown);
        let height = inner_h.filter(|_| s.rigid && single).unwrap_or(line_h);
        for (i, kid) in kids.iter().enumerate().take(end).skip(start) {
            if kid.free {
                continue;
            }
            let Kid { pref, size, .. } = cx.kids[base + i];
            let free = height - size[1];
            // A child taller than a fixed height sticks out evenly, as in CSS.
            let dy = y + match kid.align.unwrap_or(s.align) {
                Align::Center => free / 2.0,
                a => cross(a, free),
            };
            cx.shift(kid.boxes, kid.texts, x, dy);
            if pref != Some(0.0) {
                x += size[0] + s.gap + spread;
            }
        }
        y += line_h;
        if end < n {
            y += s.line_gap;
        }
        start = end;
    }
    cx.kids.truncate(base);
    [inner_w, y]
}

/// Where the line that starts at child `start` of a wrapping row ends.
fn line_end<V>(have: &[Kid], kids: &[Child<V>], start: usize, gap: f32, inner_w: f32) -> usize {
    let basis = |i: usize| have[i].pref.unwrap_or(kids[i].min_width);
    let mut used = basis(start);
    for (i, k) in have.iter().enumerate().skip(start + 1) {
        let extra = if k.pref != Some(0.0) { gap } else { 0.0 };
        if used + extra + basis(i) > inner_w {
            return i;
        }
        used += extra + basis(i);
    }
    have.len()
}

fn col<V>(
    v: &V,
    cx: &mut Cx,
    s: &Stack,
    kids: &[Child<V>],
    inner_w: f32,
    inner_h: Option<f32>,
) -> [f32; 2] {
    let base = cx.take_kids(kids.len());
    // Children with no height (an empty list, `show` false) take no gap, like
    // display: none. A hidden "fill" child is known by wanting no width.
    let (mut fixed, mut count, mut fills) = (0.0, 0usize, 0usize);
    for (i, k) in kids.iter().enumerate().filter(|(_, k)| !k.free) {
        if k.fill {
            let pref = (k.width)(v, cx, inner_w);
            cx.kids[base + i].pref = pref;
            let shown = (pref != Some(0.0)) as usize;
            count += shown;
            fills += shown;
        } else {
            let size = (k.layout)(v, cx, inner_w, None);
            cx.kids[base + i].size = size;
            fixed += size[1];
            count += (size[1] > 0.0) as usize;
        }
    }
    let gaps = s.gap * count.saturating_sub(1) as f32;
    let share = inner_h.map(|h| ((h - fixed - gaps) / fills.max(1) as f32).max(0.0));
    for (i, k) in kids.iter().enumerate().filter(|(_, k)| k.fill && !k.free) {
        let size = (k.layout)(v, cx, inner_w, share);
        cx.kids[base + i].size = size;
    }

    let used = cx.kids[base..].iter().map(|k| k.size[1]).sum::<f32>() + gaps;
    let (mut y, spread) = match inner_h {
        Some(h) => distribute(s.justify, h - used, count.max(1)),
        None => (0.0, 0.0),
    };
    let mut first = true;
    for (i, k) in kids.iter().enumerate().filter(|(_, k)| !k.free) {
        let Kid { pref, size, .. } = cx.kids[base + i];
        let visible = (k.fill && pref != Some(0.0)) || size[1] > 0.0;
        if visible && !std::mem::take(&mut first) {
            y += s.gap + spread;
        }
        let dx = cross(k.align.unwrap_or(s.align), inner_w - size[0]);
        cx.shift(k.boxes, k.texts, dx, y);
        if visible {
            y += size[1];
        }
    }
    cx.kids.truncate(base);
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
                align: None,
                span: 1,
                cells: false,
                layout: |v, cx, aw, ah| leaf_layout(v, cx, $i, aw, ah),
                width: |v, _, _| v[$i].w,
                fill: false,
                free: false,
                shrink: Shrink::No,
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
            line_gap: gap,
            cols: 0,
            padding: [0.0; 4],
            rigid: false,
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
            wrap: false,
            grid: false,
            fill: false,
            gap: 2.0,
            line_gap: 2.0,
            align: Align::Start,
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
            look: crate::Look::PLAIN,
            cut: false,
            highlight: None,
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
        l.align = Align::End;
        assert_eq!(list(&(), &mut cx, &l, 2, 102.0), [102.0, 20.0]);
        assert_eq!(cx.boxes[0].rect, [0.0, 10.0, 50.0, 10.0]);
        assert_eq!(cx.boxes[1].rect, [52.0, 0.0, 50.0, 20.0]);
    }
}
