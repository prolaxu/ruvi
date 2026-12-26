//! Looks for problems in what is on screen: text that is cut off or hard to
//! read, controls nobody can reach, rows that are missing.
//!
//! It goes by the last frame, so what it reports is what the user has.

use super::*;
use crate::dev::{Info, Issue, Level, Value};
use crate::{Interactive, Layer, Rect};

/// Less than this doesn't show.
const SLACK: f32 = 1.5;
/// The smallest thing that is easy to click (WCAG 2.5.8).
const TARGET: f32 = 24.0;
/// Contrast for normal text, and for big text and icons (WCAG 1.4.3).
const CONTRAST: (f32, f32) = (4.5, 3.0);
/// Below this, text is hard to read for everybody.
const UNREADABLE: f32 = 2.0;

/// Gathers issues; the same one in many rows is one issue.
struct Found {
    info: Option<&'static Info>,
    all: Vec<Issue>,
}

impl Found {
    fn add(&mut self, level: Level, kind: &'static str, origin: usize, rect: Rect, what: String) {
        let same = |i: &&mut Issue| i.kind == kind && i.origin == origin && origin != 0;
        if let Some(i) = self.all.iter_mut().find(same) {
            i.times += 1;
            return;
        }
        let at = self.info.and_then(|i| i.origin(i.in_app(origin)));
        let place = at.map(|o| format!("{}:{}:{}", o.file, o.line, o.col));
        self.all.push(Issue {
            level,
            kind,
            message: what,
            origin,
            place: place.unwrap_or_default(),
            rect: (rect != Rect::default()).then_some(rect),
            times: 1,
        });
    }
}

/// A label on screen.
struct Shown {
    index: usize,
    /// What it covers, before anything cuts it off.
    rect: Rect,
    /// The part of `rect` that shows.
    seen: Rect,
}

impl<V: View> Engine<V> {
    /// The problems in what is shown now, the worst first. Call it after
    /// [`Engine::frame`].
    pub fn issues(&mut self, fonts: &mut dyn Fonts) -> Vec<Issue> {
        let mut out = Found {
            info: self.view.dev(),
            all: Vec::new(),
        };
        self.broken_state(&mut out);
        self.missing_rows(&mut out);
        self.missing_images(&mut out);
        let texts = self.shown_texts(fonts);
        self.text_issues(&texts, &mut out);
        self.control_issues(&texts, &mut out);
        out.all.sort_by_key(|i| i.level);
        out.all
    }

    /// Only what is broken: sizes and numbers that are none. Much faster than
    /// [`Engine::issues`], which looks at every text and what is behind it.
    pub fn broken(&mut self) -> Vec<Issue> {
        let mut out = Found {
            info: self.view.dev(),
            all: Vec::new(),
        };
        self.broken_state(&mut out);
        out.all
    }

    fn origin_of(&self, i: usize, text: bool) -> usize {
        let of = self
            .view
            .dev()
            .map(|d| if text { d.texts } else { d.boxes });
        of.and_then(|o| o.get(i)).copied().unwrap_or(0)
    }

    /// Fields that differ from themselves (NaN) redraw the UI for ever.
    fn broken_state(&mut self, out: &mut Found) {
        self.redraw |= self.view.sync();
        if self.view.sync() {
            let mut nans = Vec::new();
            find_nans(&self.view.dev_save(), "", &mut nans);
            let of = match nans.is_empty() {
                true => String::new(),
                false => format!(": {}", nans.join(", ")),
            };
            let what = format!(
                "the state never settles, so the UI is laid out again and again; a number in it is NaN{of}"
            );
            out.add(Level::Error, "nan", 0, Rect::default(), what);
        }
        for (i, b) in self.view.boxes().iter().enumerate() {
            let [x, y, w, h] = b.rect;
            if !(x + y + w + h).is_finite() || w < 0.0 || h < 0.0 {
                let what = format!("its size came out as {w} x {h}");
                let origin = self.origin_of(i, false);
                out.add(Level::Error, "size", origin, Rect::default(), what);
            }
        }
    }

    /// Lists longer than what they show.
    fn missing_rows(&self, out: &mut Found) {
        self.view.dev_lists(&mut |name, len, max, origin| {
            if len > max {
                let what = crate::util::rows_missing(name, len, max);
                out.add(Level::Error, "rows", origin, Rect::default(), what);
            }
        });
    }

    fn missing_images(&self, out: &mut Found) {
        self.images(|i, src, _| {
            let crate::ImageSrc::Path(path) = src else {
                return;
            };
            if path.is_empty() {
                return; // none chosen
            }
            if let Err(e) = std::fs::File::open(&*path) {
                let origin = self.origin_of(i, false);
                let rect = self.frame.boxes[i].bounds();
                let what = format!("the picture {path:?} can't be opened: {e}");
                out.add(Level::Error, "image", origin, rect, what);
            }
        });
    }

    /// Whether one of two boxes is `sticky` over the other, which can be
    /// scrolled out from under it.
    fn stuck_over(&self, a: usize, b: usize) -> bool {
        let meta = self.view.meta();
        let mut stays = meta.stays.iter();
        stays.any(|s| {
            let long = s.boxes.1 - s.boxes.0;
            let copies = meta.copies(s.index, s.list).into_iter();
            let inside = |c: usize, i: usize| c <= i && i < c + long;
            matches!(s.how, crate::How::Sticky { .. })
                && copies.into_iter().any(|c| inside(c, a) != inside(c, b))
        })
    }

    /// Whether something solid that is drawn over the rest, like what is
    /// `sticky`, has one of two labels and hides the other at `rect`.
    fn over_solid(&self, a: usize, b: usize, rect: Rect) -> bool {
        let meta = self.view.meta();
        meta.lifts.iter().any(|l| {
            meta.shifts(l.list).into_iter().any(|(d, dt)| {
                let inside = |i: usize| (l.texts.0 + dt..l.texts.1 + dt).contains(&i);
                let boxes = self.frame.boxes.get(l.boxes.0 + d..l.boxes.1 + d);
                let hides = |b: &crate::BoxInstance| {
                    let shown = b.bounds().intersect(rect);
                    b.bg_color_start[3] > 0.9 && shown.w >= rect.w - 1.0 && shown.h >= rect.h - 1.0
                };
                inside(a) != inside(b) && boxes.is_some_and(|all| all.iter().any(hides))
            })
        })
    }

    /// The labels that show, at least in part.
    fn shown_texts(&self, fonts: &mut dyn Fonts) -> Vec<Shown> {
        let all = self.frame.texts.iter().enumerate();
        all.filter(|(i, t)| t.y > -1.0e6 && !t.text.trim().is_empty() && self.text_open(*i))
            .filter_map(|(index, t)| {
                let [w, h] = fonts.measure(&t.text, t.size, t.weight, t.wrap);
                let left = t.look.indent(t.wrap, w);
                let mut h = h * t.look.leading / crate::LINE;
                if t.look.lines > 0 {
                    h = h.min(t.size * t.look.leading * t.look.lines as f32);
                }
                let rect = Rect::new(t.x + left, t.y, w, h);
                let seen = t.clip.map_or(rect, |c| rect.intersect(c));
                // All of it is cut off: hidden on purpose, or scrolled away.
                (seen.w > 0.5 && seen.h > 0.5).then_some(Shown { index, rect, seen })
            })
            .collect()
    }

    fn text_issues(&self, texts: &[Shown], out: &mut Found) {
        let meta = self.view.meta();
        let laid = self.view.texts();
        for s in texts {
            let t = &self.frame.texts[s.index];
            let origin = self.origin_of(s.index, true);
            let said = quoted(&t.text);
            if t.text
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| w == "NaN" || w == "inf")
            {
                let what = format!("shows {said}: a division by zero?");
                out.add(Level::Warning, "nan-text", origin, s.seen, what);
            }
            // A text box scrolls to its caret; the rest is meant to be cut off.
            let edits = meta.interactive.iter().filter(|it| it.edit);
            let typed = edits
                .clone()
                .any(|it| (it.texts.0..it.texts.1).contains(&s.index));
            if !typed {
                self.cut_off(s, &laid[s.index], &said, origin, out);
            }
            self.contrast(s, origin, &said, out);
        }
        // Labels over each other.
        for (k, a) in texts.iter().enumerate() {
            for b in &texts[k + 1..] {
                // Glyphs don't fill their line.
                let core = |s: &Shown| {
                    let trim = s.rect.h.min(self.frame.texts[s.index].size * 1.3) * 0.2;
                    let r = Rect::new(s.rect.x, s.rect.y + trim, s.rect.w, s.rect.h - 2.0 * trim);
                    r.intersect(s.seen)
                };
                let over = core(a).intersect(core(b));
                // The rest takes long, and most are nowhere near each other.
                if over.w <= 2.0 || over.h <= 2.0 {
                    continue;
                }
                let (la, lb) = (self.layer_of_text(a.index), self.layer_of_text(b.index));
                let hidden = meta.raised.iter().any(|r| {
                    let inside = |i: usize| (r.texts.0..r.texts.1).contains(&i);
                    let solid = self.frame.boxes[r.boxes.0].bg_color_start[3] > 0.9;
                    solid && inside(b.index) && !inside(a.index)
                });
                if la == lb && !hidden && !self.over_solid(a.index, b.index, over) {
                    let (ta, tb) = (&self.frame.texts[a.index], &self.frame.texts[b.index]);
                    let what = format!("{} is drawn over {}", quoted(&tb.text), quoted(&ta.text));
                    let origin = self.origin_of(b.index, true);
                    out.add(Level::Error, "text-overlap", origin, over, what);
                }
            }
        }
    }

    fn cut_off(&self, s: &Shown, laid: &TextLabel, said: &str, origin: usize, out: &mut Found) {
        let (w, _) = self.size;
        let r = s.rect;
        let around = self.view.meta().scrolls.iter();
        let around = || {
            let has = |a: &&crate::ScrollArea| (a.texts.0..a.texts.1).contains(&s.index);
            around.clone().filter(has)
        };
        if !around().any(|a| a.sideways) && (r.x + r.w > w + SLACK || r.x < -SLACK) {
            let what = format!("{said} runs out of the window, which is {w} wide");
            out.add(Level::Error, "off-window", origin, s.seen, what);
            return;
        }
        // What its boxes cut off, not where its <scroll> area is scrolled to:
        // so by its place in the layout.
        let Some(c) = laid.clip else { return };
        // Where a box around the area cuts off, the text can be scrolled into
        // view: only boxes in the area count.
        let clips = self.view.meta().clips;
        let scrolls = |sideways: bool, edge: fn(&[f32; 4]) -> f32| {
            let at = edge(&[c.x, c.y, c.w, c.h]);
            around().filter(|a| a.sideways == sideways).any(|a| {
                let mut outer = clips
                    .iter()
                    .filter(|k| k.index < a.index && a.index < k.end);
                outer.any(|k| {
                    let b = self.view.boxes().get(k.index);
                    b.is_some_and(|b| (edge(&b.rect) - at).abs() < SLACK)
                })
            })
        };
        let dx = laid.x - self.frame.texts[s.index].x;
        let (left, right) = (c.x - (r.x + dx), r.x + dx + r.w - (c.x + c.w));
        let below = laid.y + r.h - (c.y + c.h);
        let above = c.y - laid.y;
        let cut = |by: f32, least: f32, sideways: bool, edge: fn(&[f32; 4]) -> f32| match by {
            by if by > least && !scrolls(sideways, edge) => by,
            _ => 0.0,
        };
        // A line is higher than its glyphs.
        let line = laid.size * 0.3;
        let across = cut(left, SLACK, true, |r| r[0]).max(cut(right, SLACK, true, |r| r[0] + r[2]));
        let down = cut(above, line, false, |r| r[1]).max(cut(below, line, false, |r| r[1] + r[3]));
        if across > 0.0 {
            let by = across;
            let what = format!("{said} is cut off: {by:.0} px of it don't fit in its box");
            out.add(Level::Warning, "cut-off", origin, s.seen, what);
        } else if down > 0.0 {
            let by = down;
            let what = format!("{said} is cut off: its box is {by:.0} px too low for it");
            out.add(Level::Warning, "cut-off", origin, s.seen, what);
        }
    }

    fn layer_of(&self, has: impl Fn(&Layer) -> bool) -> Option<usize> {
        self.view.meta().layers.iter().rposition(has)
    }

    fn layer_of_text(&self, i: usize) -> Option<usize> {
        self.layer_of(|l| l.has_text(i))
    }

    fn layer_of_box(&self, i: usize) -> Option<usize> {
        self.layer_of(|l| l.has_box(i))
    }

    /// The color behind label `i` at a point: every box under it, blended.
    /// `None` over a picture.
    fn behind(&self, i: usize, at: (f32, f32)) -> Option<[f32; 3]> {
        let meta = self.view.meta();
        let top = self.layer_of_text(i);
        let bg = self
            .view
            .dev()
            .map_or([0.0, 0.0, 0.0, 1.0], |d| d.background);
        let bg = self.colors().of(bg);
        let mut color = [bg[0], bg[1], bg[2]];
        // The page, then each overlay, as they are painted.
        let layers = std::iter::once(None).chain((0..meta.layers.len()).map(Some));
        for layer in layers.take_while(|l| *l <= top) {
            for (k, b) in self.frame.boxes.iter().enumerate() {
                // Its layer takes longer to find than where it is.
                if !b.bounds().contains(at.0, at.1) || self.layer_of_box(k) != layer {
                    continue;
                }
                let clip = Rect::new(b.clip[0], b.clip[1], b.clip[2], b.clip[3]);
                if clip.w > 0.0 && !clip.contains(at.0, at.1) {
                    continue;
                }
                let list = |im: &crate::ImageMeta| meta.copies(im.index, im.list).contains(&k);
                if meta.images.iter().any(list) {
                    return None;
                }
                let down = (at.1 - b.rect[1]) / b.rect[3];
                let (from, to) = (b.bg_color_start, b.bg_color_end);
                let mix = |c: usize| from[c] + (to[c] - from[c]) * down;
                for (c, out) in color.iter_mut().enumerate() {
                    *out += (mix(c) - *out) * mix(3);
                }
            }
        }
        Some(color)
    }

    fn contrast(&self, s: &Shown, origin: usize, said: &str, out: &mut Found) {
        let meta = self.view.meta();
        let t = &self.frame.texts[s.index];
        // Something faded is disabled, or on its way in or out.
        let own = self.colors().of(self.view.texts()[s.index].color);
        let faded = t.color[3] < own[3] - 0.01;
        let off = self.view.off();
        let disabled = meta.interactive.iter().any(|it| {
            off.get(it.index) == Some(&true) && (it.texts.0..it.texts.1).contains(&s.index)
        });
        if faded || disabled {
            return;
        }
        let at = (s.seen.x + s.seen.w / 2.0, s.seen.y + s.seen.h / 2.0);
        let Some(back) = self.behind(s.index, at) else {
            return;
        };
        let [r, g, b, a] = t.color;
        let front = [r, g, b];
        let front: [f32; 3] = std::array::from_fn(|c| back[c] + (front[c] - back[c]) * a);
        let solid = |[r, g, b]: [f32; 3]| [r, g, b, 1.0];
        let ratio = crate::color::contrast(solid(front), solid(back));
        let big =
            t.weight == 0 || t.size >= 24.0 || (t.size >= 18.6 && t.weight % crate::MONO >= 700);
        let need = if big { CONTRAST.1 } else { CONTRAST.0 };
        if ratio + 0.05 < need {
            let level = match ratio < UNREADABLE {
                true => Level::Warning,
                false => Level::Hint,
            };
            let said = if t.weight == 0 { "the icon" } else { said };
            let what = format!(
                "{said} is hard to read: {} on {} has a contrast of {ratio:.1}, and {need} is the least",
                hex(front),
                hex(back),
            );
            out.add(level, "contrast", origin, s.seen, what);
        }
    }

    /// The controls the user could use now, and what is wrong with them.
    fn control_issues(&self, texts: &[Shown], out: &mut Found) {
        let meta = self.view.meta();
        let (w, h) = self.size;
        let seen = |i: usize| {
            let b = &self.frame.boxes[i];
            let clip = Rect::new(b.clip[0], b.clip[1], b.clip[2], b.clip[3]);
            match clip.w > 0.0 {
                true => b.bounds().intersect(clip),
                false => b.bounds(),
            }
        };
        let backdrop = |i: usize| meta.layers.iter().any(|l| l.boxes.0 == i);
        let usable: Vec<(&Interactive, Rect)> = meta
            .interactive
            .iter()
            .filter(|it| !it.listens() && it.id.is_some())
            .filter(|it| self.reachable(it.index) && !self.is_off(it.index) && !backdrop(it.index))
            .map(|it| (it, seen(it.index)))
            .filter(|(_, r)| r.w > 0.5 && r.h > 0.5)
            .collect();
        for (k, (it, r)) in usable.iter().enumerate() {
            let origin = self.origin_of(it.index, false);
            let name = self.name_of(it, texts);
            let said = name.clone().unwrap_or_else(|| "this control".into());
            let full = self.frame.boxes[it.index].bounds();
            let sideways = meta
                .scrolls
                .iter()
                .any(|a| a.sideways && (a.boxes.0..a.boxes.1).contains(&it.index));
            if !sideways && (r.x + r.w > w + SLACK || r.x < -SLACK) {
                let what = format!("{said} runs out of the window, which is {w} wide");
                out.add(Level::Error, "off-window", origin, *r, what);
            } else if self.is_fixed(it.index)
                && !meta
                    .scrolls
                    .iter()
                    .any(|a| (a.boxes.0..a.boxes.1).contains(&it.index))
                && (r.y + r.h > h + SLACK || r.y < -SLACK)
            {
                let what = format!("{said} is outside the window, which is {h} high, and can't be scrolled to; put it in a <scroll class=\"max-h-…\">");
                out.add(Level::Error, "off-window", origin, *r, what);
            }
            if full.w.min(full.h) < TARGET && !it.drag && !it.edit {
                let what = format!(
                    "{said} is hard to hit: {:.0} x {:.0}, and {TARGET} x {TARGET} is the least",
                    full.w, full.h
                );
                out.add(Level::Hint, "small-target", origin, *r, what);
            }
            if name.is_none()
                && !it.edit
                && !it.drag
                && self.app_names(origin)
                && !self.explained(it)
            {
                let what = "a control with no text: give it a label, or a <tooltip> that says what it does".to_string();
                out.add(Level::Hint, "no-label", origin, *r, what);
            }
            let keys =
                |o: &Interactive| o.keys.is_some() && o.boxes.0 <= it.index && it.index < o.boxes.1;
            if it.drag && !meta.interactive.iter().any(keys) {
                let what = format!(
                    "{said} can only be used with a mouse; add @keydown.left and @keydown.right"
                );
                out.add(Level::Hint, "mouse-only", origin, *r, what);
            }
            for (other, r2) in &usable[k + 1..] {
                let nested =
                    |a: &Interactive, b: &Interactive| a.boxes.0 <= b.index && b.index < a.boxes.1;
                let over = r.intersect(*r2);
                if over.w > 2.0
                    && over.h > 2.0
                    && self.layer_of_box(it.index) == self.layer_of_box(other.index)
                    && !nested(it, other)
                    && !nested(other, it)
                    && !self.placed_over(other.index, it.index)
                    && !self.stuck_over(other.index, it.index)
                {
                    let on = self.name_of(other, texts);
                    let on = on.unwrap_or_else(|| "another control".into());
                    let what = format!("{on} covers part of {said}, which can't be clicked there");
                    let origin = self.origin_of(other.index, false);
                    out.add(Level::Error, "overlap", origin, over, what);
                }
            }
        }
        // A dialog there is no way out of.
        if let Some(l) = self.top_layer() {
            let closes = meta.box_ids.get(l.boxes.0).is_some_and(Option::is_some);
            let any = usable.iter().any(|(it, _)| l.has_box(it.index));
            if !closes && !any && l.timeout == 0.0 {
                let origin = self.origin_of(l.boxes.0, false);
                let what =
                    "this overlay blocks the page and nothing closes it; add @close, or a button"
                        .to_string();
                out.add(Level::Error, "no-way-out", origin, Rect::default(), what);
            }
        }
    }

    /// Whether box `i` is in an element placed by `left` and `top` that box
    /// `under` isn't in: over it on purpose.
    fn placed_over(&self, i: usize, under: usize) -> bool {
        self.view.meta().raised.iter().any(|r| {
            let inside = |i: usize| (r.boxes.0..r.boxes.1).contains(&i);
            inside(i) && !inside(under)
        })
    }

    /// The first words in a control, quoted.
    fn name_of(&self, it: &Interactive, texts: &[Shown]) -> Option<String> {
        let mut inside = texts
            .iter()
            .filter(|s| (it.texts.0..it.texts.1).contains(&s.index));
        let t = inside.find_map(|s| {
            let t = &self.frame.texts[s.index];
            (t.weight != 0).then_some(t)
        })?;
        Some(quoted(&t.text))
    }

    /// Whether what element `n` says is up to the app: it wrote it, or it is a
    /// button from the kit. The stars of a `<rating>` explain themselves.
    fn app_names(&self, n: usize) -> bool {
        let Some(info) = self.view.dev() else {
            return true;
        };
        let used = info.in_app(n);
        let tag = info.origin(used).map_or("", |o| o.tag);
        used == n || ["btn", "fab", "btn-dropdown"].contains(&tag)
    }

    /// Whether a tooltip says what a control is.
    fn explained(&self, it: &Interactive) -> bool {
        let layers = self.view.meta().layers.iter();
        let around = |host: usize| {
            (it.boxes.0..it.boxes.1).contains(&host)
                || self
                    .view
                    .meta()
                    .interactive
                    .iter()
                    .any(|o| o.index == host && (o.boxes.0..o.boxes.1).contains(&it.index))
        };
        // Those in the rows of a list aren't there for a screen reader.
        layers
            .filter(|l| !l.rows)
            .filter_map(|l| l.hover)
            .any(around)
    }
}

fn hex([r, g, b]: [f32; 3]) -> String {
    crate::color::to_hex([r, g, b, 1.0])
}

/// Text for a message: the start of it, quoted.
fn quoted(text: &str) -> String {
    format!("{:?}", crate::clip(text, 40))
}

fn find_nans(v: &Value, path: &str, out: &mut Vec<String>) {
    let inner = |key: &str| match path.is_empty() {
        true => key.to_string(),
        false => format!("{path}.{key}"),
    };
    match v {
        Value::Text(t) if t == "NaN" => out.push(path.to_string()),
        Value::Map(m) => m.iter().for_each(|(k, v)| find_nans(v, &inner(k), out)),
        Value::List(l) => {
            for (i, v) in l.iter().enumerate() {
                find_nans(v, &inner(&i.to_string()), out);
            }
        }
        _ => {}
    }
}
