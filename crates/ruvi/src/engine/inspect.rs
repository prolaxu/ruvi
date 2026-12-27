//! What the dev tools ask a running UI: its elements and where they are,
//! which one is at a point, and how far things are scrolled.

use super::*;
use crate::color::to_hex;
use crate::dev::{Info, Layout, Origin, Value};
use crate::{BoxInstance, Rect};

/// What `ruvi dev` asked to see over the UI.
#[derive(Default)]
pub(super) struct Dev {
    /// The element outlined, by its origin; 0 for none.
    outlined: usize,
    /// The one the tools point at, instead.
    peeked: Option<usize>,
    /// A line around everything.
    all: bool,
    /// Mark what changes, and what the last frame had, to compare with.
    changes: bool,
    boxes: Vec<BoxInstance>,
    texts: Vec<TextLabel>,
    /// Something is marked, and the next frame only takes that away.
    marked: bool,
    quiet: bool,
    /// The element last described for the log.
    named: std::cell::Cell<usize>,
}

/// The most boxes drawn for each of those.
const MOST: usize = 2_000;

/// The colors browsers have for these.
const INSIDE: [f32; 3] = [0.22, 0.74, 0.97];
const PADDING: [f32; 3] = [0.35, 0.80, 0.45];
const MARGIN: [f32; 3] = [0.98, 0.62, 0.25];
const GAP: [f32; 3] = [0.70, 0.45, 0.98];
const CHANGED: [f32; 3] = [0.98, 0.45, 0.20];
const DEPTHS: [[f32; 3]; 5] = [INSIDE, PADDING, MARGIN, GAP, [0.95, 0.40, 0.60]];

fn plain(r: Rect, [red, green, blue]: [f32; 3], fill: f32) -> BoxInstance {
    BoxInstance {
        rect: [r.x, r.y, r.w, r.h],
        bg_color_start: [red, green, blue, fill],
        bg_color_end: [red, green, blue, fill],
        ..Default::default()
    }
}

fn line(r: Rect, color: [f32; 3], width: f32) -> BoxInstance {
    let [red, green, blue] = color;
    BoxInstance {
        border_color: [red, green, blue, 1.0],
        extra: [width, 0.0, 0.0, 0.0],
        ..plain(r, color, 0.0)
    }
}

fn filled(r: Rect, color: [f32; 3], fill: f32) -> BoxInstance {
    BoxInstance {
        border_color: line(r, color, 1.5).border_color,
        extra: [1.5, 0.0, 0.0, 0.0],
        ..plain(r, color, fill)
    }
}

/// `r` with `[top, right, bottom, left]` more on its sides.
fn grown(r: Rect, [top, right, bottom, left]: [f32; 4]) -> Rect {
    let (w, h) = (r.w + left + right, r.h + top + bottom);
    Rect::new(r.x - left, r.y - top, w.max(0.0), h.max(0.0))
}

/// Fills what is between `outer` and `inner`, a strip a side.
fn ring(outer: Rect, inner: Rect, color: [f32; 3], out: &mut Vec<BoxInstance>) {
    let bottom = (inner.y + inner.h, outer.y + outer.h);
    let right = (inner.x + inner.w, outer.x + outer.w);
    let strips = [
        Rect::new(outer.x, outer.y, outer.w, inner.y - outer.y),
        Rect::new(outer.x, bottom.0, outer.w, bottom.1 - bottom.0),
        Rect::new(outer.x, inner.y, inner.x - outer.x, inner.h),
        Rect::new(right.0, inner.y, right.1 - right.0, inner.h),
    ];
    let strips = strips.into_iter().filter(|r| r.w > 0.0 && r.h > 0.0);
    out.extend(strips.map(|r| plain(r, color, 0.35)));
}

/// About where a label is: its width is only known when shaped.
fn about(t: &TextLabel) -> Rect {
    if t.y < -1.0e6 {
        return Rect::default();
    }
    let w = t.text.chars().count() as f32 * t.size * 0.55;
    let w = if t.wrap > 0.0 { w.min(t.wrap) } else { w };
    let r = Rect::new(t.x, t.y, w, t.size * 1.3);
    t.clip.map_or(r, |c| r.intersect(c))
}

/// Around `a` and `b`; nothing is around an empty one.
fn around(a: Rect, b: Rect) -> Rect {
    if a.w <= 0.0 || a.h <= 0.0 {
        return b;
    }
    if b.w <= 0.0 || b.h <= 0.0 {
        return a;
    }
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    let (r, s) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    Rect::new(x, y, r - x, s - y)
}

impl<V: View> Engine<V> {
    fn text_rects(&self, fonts: &mut dyn Fonts) -> Vec<Rect> {
        let all = self.frame.texts.iter().enumerate();
        all.map(|(i, t)| {
            if t.y < -1.0e6 || t.text.is_empty() || !self.text_open(i) {
                return Rect::default();
            }
            let [w, h] = fonts.measure(&t.text, t.size, t.weight, t.wrap);
            let left = t.look.indent(t.wrap, w);
            let r = Rect::new(t.x + left, t.y, w, h * t.look.leading / crate::LINE);
            t.clip.map_or(r, |c| r.intersect(c))
        })
        .collect()
    }

    /// Where each element is in the window, by its origin (from 1): around
    /// all it draws, and around all its copies in a list.
    fn element_rects(&self, fonts: &mut dyn Fonts) -> Vec<Rect> {
        let Some(info) = self.view.dev() else {
            return Vec::new();
        };
        let mut out = vec![Rect::default(); info.origins.len() + 1];
        let mut own = vec![false; out.len()];
        let boxes = self.frame.boxes.iter().map(BoxInstance::bounds);
        for (r, &n) in boxes.zip(info.boxes) {
            out[n] = around(out[n], r);
            own[n] = true;
        }
        for (r, &n) in self.text_rects(fonts).into_iter().zip(info.texts) {
            out[n] = around(out[n], r);
        }
        // What only lays things out is around its children, which come later.
        for n in (1..out.len()).rev() {
            let o = &info.origins[n - 1];
            if !own[n] && o.lays_out() && out[n].w > 0.0 {
                out[n] = grown(out[n], self.layout_of(o).map_or([0.0; 4], |l| l.padding));
            }
            if o.tag != "overlay" && o.parent > 0 && !own[o.parent] {
                out[o.parent] = around(out[o.parent], out[n]);
            }
        }
        out
    }

    /// How `o` lays out what is in it in a window as wide as this one.
    fn layout_of(&self, o: &'static Origin) -> Option<&'static Layout> {
        let (w, h) = self.size;
        let holds = |from: f32| match from >= crate::layout::LANDSCAPE {
            true => w > h && w >= from - crate::layout::LANDSCAPE,
            false => w >= from,
        };
        o.layout.iter().rev().find(|l| holds(l.from))
    }

    /// Every element, parents first: what it is, where it was written, where
    /// it is and how it looks.
    pub fn elements(&self, fonts: &mut dyn Fonts) -> Value {
        let Some(info) = self.view.dev() else {
            return Value::Null;
        };
        let rects = self.element_rects(fonts);
        // The first box and label of each, and how many of it show.
        let mut boxes = vec![None; rects.len()];
        let mut texts = vec![None; rects.len()];
        let mut times = vec![0usize; rects.len()];
        for (i, (&n, b)) in info.boxes.iter().zip(&self.frame.boxes).enumerate() {
            boxes[n].get_or_insert(i);
            times[n] += usize::from(b.rect[2] > 0.0 && b.rect[3] > 0.0);
        }
        for (i, (&n, t)) in info.texts.iter().zip(&self.frame.texts).enumerate() {
            texts[n].get_or_insert(i);
            times[n] += usize::from(t.y > -1.0e6 && !t.text.is_empty());
        }
        let nodes = info.origins.iter().enumerate().map(|(i, o)| {
            let n = i + 1;
            let r = rects[n];
            let mut node = vec![
                ("n".into(), n.into()),
                ("up".into(), o.parent.into()),
                ("tag".into(), o.tag.into()),
                ("file".into(), o.file.into()),
                ("line".into(), o.line.into()),
                ("col".into(), o.col.into()),
                ("rect".into(), vec![r.x, r.y, r.w, r.h].into()),
            ];
            if times[n] > 1 {
                node.push(("times".into(), times[n].into()));
            }
            let mut looks = Vec::new();
            if let Some(b) = boxes[n].and_then(|i| self.frame.boxes.get(i)) {
                if b.bg_color_start[3] > 0.0 {
                    looks.push(format!("bg {}", self.named(b.bg_color_start)));
                }
                if b.extra[0] > 0.0 && b.border_color[3] > 0.0 {
                    looks.push(format!(
                        "border {} {}",
                        b.extra[0],
                        self.named(b.border_color)
                    ));
                }
                if b.style[0] > 0.0 {
                    looks.push(format!("radius {}", b.style[0]));
                }
                if b.shadow_color[3] > 0.0 && b.style[1] > 0.0 {
                    looks.push(format!(
                        "shadow {} {}",
                        b.style[1],
                        self.named(b.shadow_color)
                    ));
                }
            }
            if let Some(t) = texts[n].and_then(|i| self.frame.texts.get(i)) {
                if t.weight == 0 {
                    looks.push(format!("icon {} {}", t.size, self.named(t.color)));
                } else {
                    node.push(("text".into(), crate::clip(&t.text, 60).into()));
                    // `mono`, or the app's own name for the font.
                    let adds = match t.weight / crate::NAMED {
                        0 if t.weight % crate::ITALIC >= crate::MONO => crate::MONO,
                        n => n * crate::NAMED,
                    };
                    let mut fonts = self.view.meta().theme.fonts.iter();
                    let font = match adds {
                        0 => String::new(),
                        crate::MONO => "mono ".into(),
                        _ => fonts
                            .find(|f| f.adds == adds)
                            .map_or(String::new(), |f| format!("{} ", f.name)),
                    };
                    let weight = t.weight % crate::MONO;
                    looks.push(format!(
                        "text {} {font}{weight} {}",
                        t.size,
                        self.named(t.color)
                    ));
                }
            }
            node.push(("looks".into(), looks.join("  ·  ").into()));
            if let Some(l) = self.layout_of(o) {
                node.push(("layout".into(), l.save()));
            }
            Value::Map(node)
        });
        Value::List(nodes.collect())
    }

    /// The element at window point `at`: the innermost that draws there.
    pub fn element_at(&self, at: (f32, f32), fonts: &mut dyn Fonts) -> usize {
        let Some(info) = self.view.dev() else {
            return 0;
        };
        let layers = self.view.meta().layers;
        // The topmost overlay with something there, or the page.
        let top = layers.iter().rposition(|l| {
            self.is_open(l)
                && (l.hover.is_none() || self.tooltip_shown(l))
                && (l.boxes.0 + 1..l.boxes.1).any(|i| self.hit(i, at))
        });
        let here = |has: &dyn Fn(&crate::Layer) -> bool| layers.iter().rposition(has) == top;
        let texts = self.text_rects(fonts);
        let text = (0..texts.len())
            .rev()
            .find(|&i| texts[i].contains(at.0, at.1) && here(&|l| l.has_text(i)));
        if let Some(i) = text {
            return info.texts[i];
        }
        (0..self.view.boxes().len())
            .rev()
            .find(|&i| {
                let backdrop = layers.iter().any(|l| l.boxes.0 == i);
                !backdrop && here(&|l| l.has_box(i)) && self.hit(i, at)
            })
            .map_or(0, |i| info.boxes[i])
    }

    /// `<btn> "Save"`: the element at `at` as the app wrote it, for a log.
    pub fn described(&self, at: (f32, f32), fonts: &mut dyn Fonts) -> String {
        let n = self.element_at(at, fonts);
        let Some(info) = self.view.dev() else {
            return String::new();
        };
        let used = info.in_app(n);
        self.dev.named.set(used);
        let Some(o) = info.origin(used) else {
            return "the page".into();
        };
        // Its first text.
        let inside = |mut k: usize| {
            while k > used {
                k = info.origins[k - 1].parent;
            }
            k == used
        };
        let mut texts = info.texts.iter().zip(&self.frame.texts);
        let said = texts.find(|(&k, t)| t.weight != 0 && t.y > -1.0e6 && inside(k));
        match said {
            Some((_, t)) => format!("<{}> {:?}", o.tag, crate::clip(&t.text, 30)),
            None => format!("<{}>", o.tag),
        }
    }

    /// The element [`Engine::described`] was last asked about, once.
    pub fn take_named(&self) -> usize {
        self.dev.named.take()
    }

    /// The labels showing `text` (or any), top to bottom.
    pub fn labels(&self, text: Option<&str>) -> Vec<usize> {
        let all = self.view.texts();
        let mut shown: Vec<usize> = (0..all.len())
            .filter(|&i| text.is_none_or(|t| all[i].text == t))
            .filter(|&i| crate::testing::visible(&all[i]) && self.text_open(i))
            .collect();
        shown.sort_by(|&a, &b| {
            let (a, b) = (&all[a], &all[b]);
            a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x))
        });
        shown
    }

    /// The line of a test that clicks what is at `at` with `click`, by a
    /// label of the control there.
    pub fn click_in_a_test(&self, at: (f32, f32), click: &str) -> String {
        let all = self.view.texts();
        let label = self.interactive_at(at).and_then(|k| {
            let it = &self.view.meta().interactive[k];
            let own = |&i: &usize| (it.texts.0..it.texts.1).contains(&i);
            let icon = |i: usize| all[i].weight == 0;
            self.labels(None)
                .into_iter()
                .filter(own)
                .find(|&i| !icon(i))
        });
        let Some(i) = label else {
            return format!("s.click_at({:.1}, {:.1});", at.0, at.1);
        };
        let text = all[i].text.as_ref();
        match self.labels(Some(text)).iter().position(|&k| k == i) {
            Some(n) if n > 0 && click == "click" => format!("s.click_nth({text:?}, {n});"),
            _ => format!("s.{click}({text:?});"),
        }
    }

    pub fn cursor(&self) -> (f32, f32) {
        self.cursor
    }

    /// Outlines element `n` in every frame from now on; 0 for none.
    pub fn outline(&mut self, n: usize) {
        self.redraw |= n != self.dev.outlined || self.dev.peeked.is_some();
        (self.dev.outlined, self.dev.peeked) = (n, None);
    }

    /// Outlines element `n` instead, while the dev tools point at it; 0 goes
    /// back to the one that was.
    pub fn peek(&mut self, n: usize) {
        let new = (n > 0).then_some(n);
        self.redraw |= new != self.dev.peeked;
        self.dev.peeked = new;
    }

    /// Outlines everything that takes room.
    pub fn show_outlines(&mut self, on: bool) {
        self.redraw |= on != self.dev.all;
        self.dev.all = on;
    }

    /// Marks what changed in each frame, until the next one.
    pub fn show_changes(&mut self, on: bool) {
        self.redraw |= on != self.dev.changes || self.dev.marked;
        self.dev = Dev {
            changes: on,
            outlined: self.dev.outlined,
            peeked: self.dev.peeked,
            all: self.dev.all,
            ..Dev::default()
        };
    }

    /// The marks of what changed have been seen: takes them away. Returns
    /// whether there were any.
    pub fn clear_changes(&mut self) -> bool {
        let marked = std::mem::take(&mut self.dev.marked);
        self.dev.quiet |= marked;
        self.redraw |= marked;
        marked
    }

    pub(super) fn draw_outlines(&mut self) {
        self.frame.outlines.clear();
        let Some(info) = self.view.dev() else { return };
        if self.dev.all {
            self.outline_all(info);
        }
        if self.dev.changes {
            self.mark_changes();
        }
        let n = self.dev.peeked.unwrap_or(self.dev.outlined);
        if n > 0 {
            self.outline_one(info, n);
        }
    }

    /// A color, and the token that it is.
    fn named(&self, c: crate::color::Color) -> String {
        match self.colors().name_of(c) {
            Some(name) => format!("{} ${name}", to_hex(c)),
            None => to_hex(c),
        }
    }

    /// A thin line around every box, each depth in another color.
    fn outline_all(&mut self, info: &'static Info) {
        let mut depth = vec![0usize; info.origins.len() + 1];
        for (i, o) in info.origins.iter().enumerate() {
            depth[i + 1] = depth[o.parent] + 1;
        }
        let (w, h) = self.size;
        let window = Rect::new(0.0, 0.0, w, h);
        let boxes = self.frame.boxes.iter().zip(info.boxes);
        let lines = boxes.filter_map(|(b, &n)| {
            let r = b.bounds().intersect(window);
            let color = DEPTHS[depth[n] % DEPTHS.len()];
            (r.w > 0.0 && r.h > 0.0).then(|| line(b.bounds(), color, 1.0))
        });
        self.frame.outlines.extend(lines.take(MOST));
    }

    /// Marks the boxes and labels that aren't as they were in the last frame.
    fn mark_changes(&mut self) {
        let dev = &mut self.dev;
        let first = dev.boxes.is_empty() && dev.texts.is_empty();
        // The frame that takes the marks away changes nothing.
        if !first && !std::mem::take(&mut dev.quiet) {
            let boxes = self.frame.boxes.iter().zip(&dev.boxes);
            let boxes = boxes.filter(|(a, b)| a != b).map(|(a, _)| a.bounds());
            let texts = self.frame.texts.iter().zip(&dev.texts);
            let texts = texts.filter(|(a, b)| a != b).map(|(a, _)| about(a));
            let shown = boxes.chain(texts).filter(|r| r.w > 0.0 && r.h > 0.0);
            let before = self.frame.outlines.len();
            let marks = shown.map(|r| filled(r, CHANGED, 0.14));
            self.frame.outlines.extend(marks.take(MOST));
            dev.marked |= self.frame.outlines.len() > before;
        }
        dev.boxes.clone_from(&self.frame.boxes);
        dev.texts.clone_from(&self.frame.texts);
    }

    /// Element `n` as browsers show one: what is in it, its padding, its
    /// margin and the gaps between its children.
    fn outline_one(&mut self, info: &'static Info, n: usize) {
        let inside = |mut k: usize| {
            while k > n {
                k = info.origins[k - 1].parent;
            }
            k == n
        };
        let Some(origin) = info.origin(n) else { return };
        let layout = self.layout_of(origin);
        // Its own boxes, one a row in a list; or around what it holds.
        let boxes = self.frame.boxes.iter().zip(info.boxes);
        let own = boxes.clone().filter(|(_, &k)| k == n);
        let mut rects: Vec<Rect> = own.map(|(b, _)| b.bounds()).collect();
        if rects.is_empty() {
            let texts = self.frame.texts.iter().zip(info.texts);
            let labels = texts.filter(|(t, &k)| t.y > -1.0e6 && inside(k));
            let all = boxes.clone().filter(|(_, &k)| inside(k));
            let all = all.map(|(b, _)| b.bounds());
            let all = all.chain(labels.map(|(t, _)| about(t)));
            let mut r = all.fold(Rect::default(), around);
            if let Some(l) = layout.filter(|_| origin.lays_out() && r.w > 0.0) {
                r = grown(r, l.padding);
            }
            rects.push(r);
        }
        rects.retain(|r| r.w > 0.0 && r.h > 0.0);
        rects.truncate(MOST);
        let out = &mut self.frame.outlines;
        for &r in &rects {
            let Some(l) = layout else {
                out.push(filled(r, INSIDE, 0.18));
                continue;
            };
            let inner = grown(r, l.padding.map(|v| -v));
            ring(grown(r, l.margin), r, MARGIN, out);
            ring(r, inner, PADDING, out);
            if inner.w > 0.0 && inner.h > 0.0 {
                out.push(filled(inner, INSIDE, 0.18));
            }
            out.push(line(r, INSIDE, 1.5));
        }
        // The gaps, between the children that draw something.
        let Some(l) = layout.filter(|l| l.gap[0] > 0.0 && rects.len() == 1) else {
            return;
        };
        let mut children: Vec<Rect> = boxes
            .filter(|(_, &k)| k != n && info.origin(k).is_some_and(|o| o.parent == n))
            .map(|(b, _)| b.bounds())
            .filter(|r| r.w > 0.0 && r.h > 0.0)
            .collect();
        children.truncate(MOST);
        let across = l.flow == "row";
        for (a, b) in children.iter().zip(children.iter().skip(1)) {
            let gap = match across {
                true => Rect::new(a.x + a.w, a.y, b.x - a.x - a.w, a.h.max(b.h)),
                false => Rect::new(a.x, a.y + a.h, a.w.max(b.w), b.y - a.y - a.h),
            };
            let thick = if across { gap.w } else { gap.h };
            if (thick - l.gap[0]).abs() < 1.0 {
                out.push(plain(gap, GAP, 0.4));
            }
        }
    }

    /// Where the user is in the UI: scrolling and focus.
    pub fn save_place(&self) -> Value {
        let focus = self.motion.focus.and_then(|k| {
            let it = &self.view.meta().interactive[k];
            Some((it.id?, self.item_of(it.index)))
        });
        let areas: Vec<f32> = self.areas.iter().map(|a| a.offset).collect();
        let mut out = vec![
            ("page".to_string(), self.scroll.offset.into()),
            ("areas".to_string(), areas.into()),
            ("size".to_string(), vec![self.size.0, self.size.1].into()),
        ];
        if let Some((id, item)) = focus {
            out.push(("focus".into(), id.into()));
            out.push(("item".into(), item.map_or(Value::Null, Value::from)));
        }
        Value::Map(out)
    }

    /// Goes back to where [`Engine::save_place`] was.
    pub fn load_place(&mut self, from: &Value, fonts: &mut dyn Fonts) {
        if let Some(id) = from.get("focus").and_then(Value::as_str) {
            let item = from.get("item").and_then(Value::as_f64).map(|n| n as usize);
            let meta = self.view.meta();
            let same =
                |it: &crate::Interactive| it.id == Some(id) && self.item_of(it.index) == item;
            self.motion.focus = meta.interactive.iter().position(same);
            if self.motion.focus.is_some_and(|k| meta.interactive[k].edit) {
                self.view.action(id, item);
                self.view.sync();
            }
        }
        self.resized = true;
        self.layout(fonts); // to know how far things scroll
        self.scroll.jump_to(from.num("page") as f32);
        let to = from.get("areas").map_or(&[][..], Value::items);
        for (a, y) in self.areas.iter_mut().zip(to) {
            a.jump_to(y.as_f64().unwrap_or(0.0) as f32);
        }
        self.replace = true;
        self.redraw = true;
    }
}
