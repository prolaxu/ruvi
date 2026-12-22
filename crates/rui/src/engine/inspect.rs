//! What the dev tools ask a running UI: its elements and where they are,
//! which one is at a point, and how far things are scrolled.

use super::*;
use crate::color::to_hex;
use crate::dev::Value;
use crate::{BoxInstance, Rect};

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
            let left = if t.center {
                ((t.wrap - w) / 2.0).max(0.0)
            } else {
                0.0
            };
            let r = Rect::new(t.x + left, t.y, w, h);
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
        let boxes = self.frame.boxes.iter().map(BoxInstance::bounds);
        for (r, &n) in boxes.zip(info.boxes) {
            out[n] = around(out[n], r);
        }
        for (r, &n) in self.text_rects(fonts).into_iter().zip(info.texts) {
            out[n] = around(out[n], r);
        }
        // What only lays things out is around its children, which come later.
        for n in (1..out.len()).rev() {
            let o = &info.origins[n - 1];
            if o.tag != "overlay" && o.parent > 0 {
                let own = info.boxes.contains(&o.parent);
                if !own {
                    out[o.parent] = around(out[o.parent], out[n]);
                }
            }
        }
        out
    }

    /// Every element, parents first: what it is, where it was written, where
    /// it is and how it looks.
    pub fn elements(&self, fonts: &mut dyn Fonts) -> Value {
        let Some(info) = self.view.dev() else {
            return Value::Null;
        };
        let rects = self.element_rects(fonts);
        let first = |of: &[usize], n: usize| of.iter().position(|&o| o == n);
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
            let mut looks = Vec::new();
            if let Some(b) = first(info.boxes, n).and_then(|i| self.frame.boxes.get(i)) {
                if b.bg_color_start[3] > 0.0 {
                    looks.push(format!("bg {}", to_hex(b.bg_color_start)));
                }
                if b.extra[0] > 0.0 && b.border_color[3] > 0.0 {
                    looks.push(format!("border {} {}", b.extra[0], to_hex(b.border_color)));
                }
                if b.style[0] > 0.0 {
                    looks.push(format!("radius {}", b.style[0]));
                }
            }
            if let Some(t) = first(info.texts, n).and_then(|i| self.frame.texts.get(i)) {
                if t.weight == 0 {
                    looks.push(format!("icon {} {}", t.size, to_hex(t.color)));
                } else {
                    node.push(("text".into(), crate::clip(&t.text, 60).into()));
                    let mono = if t.weight >= crate::MONO { "mono " } else { "" };
                    let weight = t.weight % crate::MONO;
                    looks.push(format!(
                        "text {} {mono}{weight} {}",
                        t.size,
                        to_hex(t.color)
                    ));
                }
            }
            node.push(("looks".into(), looks.join("  ·  ").into()));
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

    /// The labels showing `text` (or any), top to bottom.
    pub fn labels(&self, text: Option<&str>) -> Vec<usize> {
        let all = self.view.texts();
        let mut shown: Vec<usize> = (0..all.len())
            .filter(|&i| text.map_or(true, |t| all[i].text == t))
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
        let new: Vec<usize> = (n > 0).then_some(n).into_iter().collect();
        self.redraw |= new != self.outlined;
        self.outlined = new;
    }

    pub(super) fn draw_outlines(&mut self) {
        self.frame.outlines.clear();
        let (Some(&n), Some(info)) = (self.outlined.first(), self.view.dev()) else {
            return;
        };
        let inside = |mut k: usize| {
            while k > n {
                k = info.origins[k - 1].parent;
            }
            k == n
        };
        // Its own boxes, one a row in a list; or around what it holds.
        let boxes = self.frame.boxes.iter().zip(info.boxes);
        let own = boxes.clone().filter(|(_, &k)| k == n);
        let mut rects: Vec<Rect> = own.map(|(b, _)| b.bounds()).collect();
        if rects.is_empty() {
            let texts = self.frame.texts.iter().zip(info.texts);
            let labels = texts.filter(|(t, &k)| t.y > -1.0e6 && inside(k));
            // A label's width is only known when shaped; about is enough.
            let labels = labels.map(|(t, _)| {
                let w = t.text.chars().count() as f32 * t.size * 0.55;
                let w = if t.wrap > 0.0 { w.min(t.wrap) } else { w };
                let r = Rect::new(t.x, t.y, w, t.size * 1.3);
                t.clip.map_or(r, |c| r.intersect(c))
            });
            let all = boxes.filter(|(_, &k)| inside(k)).map(|(b, _)| b.bounds());
            rects.push(all.chain(labels).fold(Rect::default(), around));
        }
        const LINE: [f32; 4] = [0.22, 0.74, 0.97, 1.0];
        const FILL: [f32; 4] = [0.22, 0.74, 0.97, 0.18];
        let shown = rects.into_iter().filter(|r| r.w > 0.0 && r.h > 0.0);
        self.frame.outlines.extend(shown.map(|r| BoxInstance {
            rect: [r.x, r.y, r.w, r.h],
            bg_color_start: FILL,
            bg_color_end: FILL,
            border_color: LINE,
            extra: [1.5, 0.0, 0.0, 0.0],
            ..Default::default()
        }));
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
