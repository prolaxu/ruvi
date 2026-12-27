//! Reads an SVG file as an icon: one glyph, of the shapes it fills and the
//! lines it strokes, in the color the text has. What that can't show is an
//! error.

use crate::region::{self, Layer, Point};
use roxmltree::{Document, Node, ParsingOptions};

/// The size of the letters in the icon font, in its units, and how far they go
/// below the line. A drawing is as high as a letter.
pub(crate) const EM: f64 = 1792.0;
const BELOW: f64 = 256.0;
/// How far a line may be from the curve it stands for, in the font's units: a
/// twentieth of a pixel in an icon of 144.
const OFF: f64 = 0.6;

/// An icon, for the font.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Glyph {
    /// How much room it takes in a line, in font units.
    pub width: u16,
    pub outline: Vec<Vec<Point>>,
}

/// Why a drawing can't be an icon, and where it says so.
#[derive(Debug, PartialEq)]
pub(crate) struct Wrong {
    pub message: String,
    pub line: u32,
    pub col: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct P(f64, f64);

impl P {
    fn to(self, o: P, t: f64) -> P {
        P(self.0 + (o.0 - self.0) * t, self.1 + (o.1 - self.1) * t)
    }

    fn away(self, o: P) -> f64 {
        (o.0 - self.0).hypot(o.1 - self.1)
    }
}

/// `matrix(a, b, c, d, e, f)`.
#[derive(Clone, Copy)]
struct Matrix([f64; 6]);

impl Matrix {
    const ONE: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    fn of(&self, p: P) -> P {
        let [a, b, c, d, e, f] = self.0;
        P(a * p.0 + c * p.1 + e, b * p.0 + d * p.1 + f)
    }

    /// First `inner`, then this.
    fn after(&self, inner: Matrix) -> Matrix {
        let [a, b, c, d, ..] = self.0;
        let [ia, ib, ic, id, ie, jf] = inner.0;
        let P(e, f) = self.of(P(ie, jf));
        Matrix([
            a * ia + c * ib,
            b * ia + d * ib,
            a * ic + c * id,
            b * ic + d * id,
            e,
            f,
        ])
    }

    /// The most that a length can grow.
    fn grows(&self) -> f64 {
        let [a, b, c, d, ..] = self.0;
        let (all, area) = (a * a + b * b + c * c + d * d, a * d - b * c);
        ((all + (all * all - 4.0 * area * area).max(0.0).sqrt()) / 2.0).sqrt()
    }
}

enum Seg {
    Line(P),
    Curve(P, P, P),
}

/// A line without a gap.
struct Path {
    start: P,
    segs: Vec<Seg>,
    closed: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum End {
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, PartialEq)]
enum Join {
    Miter,
    Round,
    Bevel,
}

/// What shapes take from the elements around them.
#[derive(Clone)]
struct Style {
    fill: bool,
    evenodd: bool,
    stroke: bool,
    width: f64,
    end: End,
    join: Join,
    miter: f64,
    hidden: bool,
    see: [bool; 2],
}

/// Elements that draw nothing where they are.
const SILENT: [&str; 7] = [
    "title", "desc", "metadata", "defs", "style", "clipPath", "mask",
];

struct Reader<'a> {
    doc: &'a Document<'a>,
    /// `.name { fill: none }` of `<style>` elements, in order.
    rules: Vec<Rule>,
    /// The part of the drawing that shows: its corner and its size.
    view: [f64; 4],
    /// From the drawing to the font.
    out: Matrix,
    /// Every stroke, and then each filled shape.
    layers: Vec<Layer>,
}

/// Reads the text of an `.svg` file.
pub(crate) fn read(text: &str) -> Result<Glyph, Wrong> {
    let options = ParsingOptions {
        allow_dtd: true, // some programs write one
        ..ParsingOptions::default()
    };
    let doc = Document::parse_with_options(text, options).map_err(|e| {
        let said = e.to_string();
        let what = said.rsplit_once(" at ").map_or(&*said, |s| s.0);
        Wrong {
            message: format!("invalid XML: {what}"),
            line: e.pos().row,
            col: e.pos().col,
        }
    })?;
    let root = doc.root_element();
    if root.tag_name().name() != "svg" {
        return Err(wrong(&doc, root, "this is no SVG file: it has no <svg>"));
    }
    let view = view(root).map_err(|m| wrong(&doc, root, m))?;
    let [x, y, w, h] = view;
    let scale = EM / h;
    let mut reader = Reader {
        doc: &doc,
        rules: Vec::new(),
        view,
        out: Matrix([scale, 0.0, 0.0, -scale, -x * scale, y * scale + EM - BELOW]),
        layers: vec![Layer::default()],
    };
    for n in doc.descendants().filter(|n| n.tag_name().name() == "style") {
        let css: String = n.children().filter_map(|c| c.text()).collect();
        let rules = rules(&css).map_err(|m| wrong(&doc, n, m))?;
        reader.rules.extend(rules);
    }
    let style = Style {
        fill: true,
        evenodd: false,
        stroke: false,
        width: 1.0,
        end: End::Butt,
        join: Join::Miter,
        miter: 4.0,
        hidden: false,
        see: [true; 2],
    };
    reader.element(root, &style, Matrix::ONE, 0)?;

    let width = (w * scale).round();
    let corners = ((0, -BELOW as i64), (width as i64, (EM - BELOW) as i64));
    let (low, high) = corners;
    let fits = |p: &Point| (low.0..=high.0).contains(&p.0) && (low.1..=high.1).contains(&p.1);
    let shapes = || reader.layers.iter().flat_map(|l| &l.shapes);
    let within = (!shapes().flatten().all(fits)).then_some(corners);
    let detailed = "it is too detailed for an icon: use an <img>";
    let outline =
        region::outline(&reader.layers, within).ok_or_else(|| wrong(&doc, root, detailed))?;
    if outline.is_empty() {
        return Err(wrong(&doc, root, "nothing is drawn in it"));
    }
    if outline.iter().map(Vec::len).sum::<usize>() > usize::from(u16::MAX) {
        return Err(wrong(&doc, root, detailed));
    }
    Ok(Glyph {
        width: width as u16,
        outline,
    })
}

fn wrong(doc: &Document, node: Node, message: impl Into<String>) -> Wrong {
    let pos = doc.text_pos_at(node.range().start);
    Wrong {
        message: message.into(),
        line: pos.row,
        col: pos.col,
    }
}

/// `viewBox`, or else what `width` and `height` say.
fn view(root: Node) -> Result<[f64; 4], String> {
    let view = match root.attribute("viewBox") {
        Some(v) => match numbers(v)?[..] {
            [x, y, w, h] => [x, y, w, h],
            _ => return Err(format!("a viewBox is four numbers, not '{v}'")),
        },
        None => {
            let side = |name| root.attribute(name).and_then(|v| length(v).ok());
            match (side("width"), side("height")) {
                (Some(w), Some(h)) => [0.0, 0.0, w, h],
                _ => return Err("the <svg> needs a viewBox, like viewBox=\"0 0 24 24\"".into()),
            }
        }
    };
    let [.., w, h] = view;
    if w <= 0.0 || h <= 0.0 {
        return Err("its viewBox has no size".into());
    }
    if w / h > 16.0 {
        return Err("it is more than 16 times as wide as it is high: use an <img>".into());
    }
    Ok(view)
}

/// `24` or `24px`.
fn length(text: &str) -> Result<f64, String> {
    let number = text.trim().strip_suffix("px").unwrap_or(text.trim()).trim();
    let n = number.parse::<f64>().ok().filter(|n| n.is_finite());
    n.ok_or_else(|| format!("'{text}' is not a number"))
}

/// A class, and what it sets.
type Rule = (String, Vec<(String, String)>);

/// The rules of a `<style>`. Only classes are looked up.
fn rules(css: &str) -> Result<Vec<Rule>, String> {
    let mut plain = String::new();
    let mut rest = css;
    while let Some((before, comment)) = rest.split_once("/*") {
        plain += before;
        rest = comment.split_once("*/").map_or("", |c| c.1);
    }
    plain += rest;
    let mut out = Vec::new();
    for rule in plain.split('}').filter(|r| !r.trim().is_empty()) {
        let (names, body) = rule.split_once('{').unwrap_or((rule, ""));
        for name in names.split(',').map(str::trim) {
            let class = name.strip_prefix('.').unwrap_or_default();
            let ok = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
            if class.is_empty() || !class.chars().all(ok) {
                return Err(format!(
                    "a <style> in an icon can only have classes, like .line, not '{name}'"
                ));
            }
            out.push((class.to_string(), declarations(body)));
        }
    }
    Ok(out)
}

/// `fill: none; stroke: #000`.
fn declarations(css: &str) -> Vec<(String, String)> {
    let all = css.split(';').filter_map(|d| d.split_once(':'));
    all.map(|(k, v)| {
        let v = v.trim().trim_end_matches("!important").trim_end();
        (k.trim().to_string(), v.to_string())
    })
    .collect()
}

impl Reader<'_> {
    fn wrong(&self, node: Node, message: impl Into<String>) -> Wrong {
        wrong(self.doc, node, message)
    }

    fn element(&mut self, n: Node, around: &Style, at: Matrix, deep: usize) -> Result<(), Wrong> {
        const SVG: &str = "http://www.w3.org/2000/svg";
        let tag = n.tag_name().name();
        // Notes of the program that drew it.
        if n.tag_name().namespace().is_some_and(|s| s != SVG) || SILENT.contains(&tag) {
            return Ok(());
        }
        if deep > 100 {
            return Err(self.wrong(n, "its groups are nested too deep"));
        }
        let mut at = at;
        if let Some(t) = n.attribute("transform") {
            let inner = transform(t).map_err(|m| self.wrong(n, m))?;
            at = at.after(inner);
        }
        let Some(style) = self.style(n, around, at)? else {
            return Ok(()); // `display: none`
        };
        let paths = match tag {
            "svg" if deep == 0 => Vec::new(),
            "g" => Vec::new(),
            "path" | "circle" | "ellipse" | "rect" | "line" | "polyline" | "polygon" => {
                shape(n).map_err(|m| self.wrong(n, m))?
            }
            _ => {
                return Err(self.wrong(
                    n,
                    format!("an icon can't have <{tag}>: draw it with <path>, <circle>, <ellipse>, <rect>, <line>, <polyline> and <polygon>, in <g>s"),
                ))
            }
        };
        if !style.hidden {
            self.draw(&paths, &style, at, tag != "line");
        }
        if matches!(tag, "svg" | "g") {
            for c in n.children().filter(Node::is_element) {
                self.element(c, &style, at, deep + 1)?;
            }
        }
        Ok(())
    }

    /// The style of `n` in an element with the style `around`; `None` if it
    /// isn't there at all.
    fn style(&self, n: Node, around: &Style, at: Matrix) -> Result<Option<Style>, Wrong> {
        let mut said: Vec<(&str, &str)> = Vec::new();
        said.extend(
            n.attributes()
                .filter(|a| a.namespace().is_none())
                .map(|a| (a.name(), a.value())),
        );
        let classes = n.attribute("class").unwrap_or_default();
        for (name, body) in &self.rules {
            if classes.split_whitespace().any(|c| c == name) {
                said.extend(body.iter().map(|(k, v)| (&**k, &**v)));
            }
        }
        let own = declarations(n.attribute("style").unwrap_or_default());
        said.extend(own.iter().map(|(k, v)| (&**k, &**v)));

        let mut s = around.clone();
        // Whether it is there, by what was said last.
        let (mut there, mut whole) = (true, true);
        for (name, value) in said {
            let value = value.trim();
            if value == "inherit" {
                continue;
            }
            let fail = |m: String| self.wrong(n, m);
            let number = || length(value).map_err(|m| fail(format!("{name}: {m}")));
            let paint = || match value {
                "none" | "transparent" => Ok(false),
                v if v.starts_with("url(") => Err(fail(format!(
                    "{name}=\"{v}\": an icon has the one color of the text, no gradient or pattern"
                ))),
                _ => Ok(true),
            };
            // An icon has one color, which is all there or not at all.
            let solid = || match value.strip_suffix('%') {
                Some(v) => length(v).map(|v| v / 100.0),
                None => length(value),
            };
            let solid = || {
                match solid() {
                Ok(v) if v <= 0.0 => Ok(false),
                Ok(v) if v >= 1.0 => Ok(true),
                Ok(_) => Err(fail(format!(
                    "{name}=\"{value}\": an icon has one solid color, and nothing in it can be see-through"
                ))),
                Err(m) => Err(fail(format!("{name}: {m}"))),
            }
            };
            match name {
                "fill" => s.fill = paint()?,
                "stroke" => s.stroke = paint()?,
                "fill-opacity" => s.see[0] = solid()?,
                "stroke-opacity" => s.see[1] = solid()?,
                "opacity" => whole = solid()?,
                "display" => there = value != "none",
                "visibility" => s.hidden = value != "visible",
                "fill-rule" => s.evenodd = value == "evenodd",
                "stroke-width" => s.width = number()?.max(0.0),
                "stroke-miterlimit" => s.miter = number()?,
                "stroke-linecap" => {
                    s.end = match value {
                        "round" => End::Round,
                        "square" => End::Square,
                        _ => End::Butt,
                    }
                }
                "stroke-linejoin" => {
                    s.join = match value {
                        "round" => Join::Round,
                        "bevel" => Join::Bevel,
                        _ => Join::Miter,
                    }
                }
                "stroke-dasharray" => {
                    let dashes = numbers(&value.replace("px", " "));
                    let some = |d: Vec<f64>| d.iter().any(|d| *d > 0.0);
                    if value != "none" && dashes.map_or(true, some) {
                        return Err(fail(
                            "an icon's lines can't have stroke-dasharray: draw each dash".into(),
                        ));
                    }
                }
                "clip-path" | "mask" if value != "none" => {
                    if !self.covers(value, at) {
                        return Err(fail(format!(
                            "an icon can't have a {name}: cut the shapes themselves"
                        )));
                    }
                }
                "filter" | "marker" | "marker-start" | "marker-mid" | "marker-end"
                    if value != "none" =>
                {
                    return Err(fail(format!("an icon can't have a {name}")));
                }
                _ => {}
            }
        }
        Ok((there && whole).then_some(s))
    }

    /// Whether `url(#a)` is a rectangle around the whole drawing, as some
    /// programs put one around everything: it cuts off nothing.
    fn covers(&self, url: &str, at: Matrix) -> bool {
        let id = url.strip_prefix("url(").and_then(|u| u.strip_suffix(')'));
        let id = id.map(|u| u.trim_matches(['"', '\'', ' ']));
        let Some(id) = id.and_then(|u| u.strip_prefix('#')) else {
            return false;
        };
        let Some(by) = self
            .doc
            .descendants()
            .find(|n| n.attribute("id") == Some(id))
        else {
            return false;
        };
        let mut shapes = by.children().filter(Node::is_element);
        let (Some(rect), None) = (shapes.next(), shapes.next()) else {
            return false;
        };
        const MORE: [&str; 8] = [
            "transform",
            "clip-path",
            "mask",
            "clipPathUnits",
            "maskContentUnits",
            "rx",
            "ry",
            "opacity",
        ];
        let given = |n: Node, a: &str| n.attribute(a).is_some_and(|v| v != "userSpaceOnUse");
        let plain = |n: Node| !MORE.iter().any(|a| given(n, a));
        let shown = !matches!(
            rect.attribute("fill"),
            Some("none" | "black" | "#000" | "#000000")
        ) || by.tag_name().name() == "clipPath";
        let upright = at.0[1] == 0.0 && at.0[2] == 0.0;
        if !upright || !shown || !plain(by) || !plain(rect) || rect.tag_name().name() != "rect" {
            return false;
        }
        let side = |name| rect.attribute(name).map_or(Ok(0.0), length);
        let (Ok(x), Ok(y), Ok(w), Ok(h)) = (side("x"), side("y"), side("width"), side("height"))
        else {
            return false;
        };
        let (a, b) = (at.of(P(x, y)), at.of(P(x + w, y + h)));
        let [vx, vy, vw, vh] = self.view;
        let spare = vh / 1000.0;
        a.0.min(b.0) <= vx + spare
            && a.1.min(b.1) <= vy + spare
            && a.0.max(b.0) >= vx + vw - spare
            && a.1.max(b.1) >= vy + vh - spare
    }

    fn draw(&mut self, paths: &[Path], style: &Style, at: Matrix, fills: bool) {
        // A place to begin at is no dot.
        let paths = || paths.iter().filter(|p| p.closed || !p.segs.is_empty());
        let to = self.out.after(at);
        let scale = to.grows();
        if scale <= 0.0 || !scale.is_finite() {
            return;
        }
        if style.fill && style.see[0] && fills {
            let shapes = paths().map(|p| {
                let points = flat(p, OFF / scale, std::f64::consts::PI);
                points.into_iter().map(|p| on_grid(to.of(p))).collect()
            });
            self.layers.push(Layer {
                evenodd: style.evenodd,
                shapes: shapes.collect(),
            });
        }
        if style.stroke && style.see[1] && style.width > 0.0 {
            let half = style.width / 2.0;
            // How much an outer edge may turn at once.
            let turn = 2.0 * (1.0 - (OFF / scale / half).min(1.0)).acos();
            let turn = turn.clamp(0.02, 1.0);
            let mut pen = Pen {
                half,
                turn,
                style,
                to,
                out: &mut self.layers[0].shapes,
            };
            for p in paths() {
                pen.stroke(&flat(p, OFF / scale, turn), p.closed);
            }
        }
    }
}

fn on_grid(p: P) -> Point {
    // Far outside of any drawing, for the numbers to stay small.
    let whole = |v: f64| v.round().clamp(-1e6, 1e6) as i64;
    (whole(p.0), whole(p.1))
}

/// The points of a path, close enough together for nobody to see that there
/// are lines between them: `off` from the curve at most, and turning by
/// `turn` at most.
fn flat(path: &Path, off: f64, turn: f64) -> Vec<P> {
    let mut out = vec![path.start];
    for s in &path.segs {
        let from = out[out.len() - 1];
        match *s {
            Seg::Line(to) => out.push(to),
            Seg::Curve(a, b, to) => curve([from, a, b, to], off, turn, 0, &mut out),
        }
    }
    // Also those that are only not the same because numbers are rounded, whose
    // line would go anywhere.
    let same = |a: P, b: P| a.away(b) < off / 100.0;
    out.dedup_by(|b, a| same(*a, *b));
    if path.closed && out.len() > 1 && same(out[0], out[out.len() - 1]) {
        out.pop();
    }
    out
}

fn curve(c: [P; 4], off: f64, turn: f64, deep: usize, out: &mut Vec<P>) {
    let [p, a, b, q] = c;
    let ways = [(p, a), (a, b), (b, q)].map(|(f, t)| (t.0 - f.0, t.1 - f.1));
    let mut ways = ways.into_iter().filter(|w| *w != (0.0, 0.0));
    let first = ways.next();
    let turned = first.map_or(0.0, |f| ways.map(|w| angle(f, w).abs()).fold(0.0, f64::max));
    if deep >= 10 || turned <= 1.0 {
        // So many equal steps (Wang's formula).
        let bend = |a: P, b: P, c: P| (a.0 - 2.0 * b.0 + c.0).hypot(a.1 - 2.0 * b.1 + c.1);
        let steps = (0.75 * bend(p, a, b).max(bend(a, b, q)) / off).sqrt();
        let steps = steps.max(turned.min(1.0) / turn).ceil().clamp(1.0, 500.0) as usize;
        for i in 1..steps {
            let t = i as f64 / steps as f64;
            let (pa, ab, bq) = (p.to(a, t), a.to(b, t), b.to(q, t));
            out.push(pa.to(ab, t).to(ab.to(bq, t), t));
        }
        out.push(q);
        return;
    }
    let (pa, ab, bq) = (p.to(a, 0.5), a.to(b, 0.5), b.to(q, 0.5));
    let (l, r) = (pa.to(ab, 0.5), ab.to(bq, 0.5));
    let m = l.to(r, 0.5);
    curve([p, pa, l, m], off, turn, deep + 1, out);
    curve([m, r, bq, q], off, turn, deep + 1, out);
}

/// From one way to another, in radians.
fn angle(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 * b.1 - a.1 * b.0).atan2(a.0 * b.0 + a.1 * b.1)
}

/// Draws lines as pieces that overlap: one for each straight part, and one for
/// each corner and end.
struct Pen<'a> {
    half: f64,
    turn: f64,
    style: &'a Style,
    to: Matrix,
    out: &'a mut Vec<Vec<Point>>,
}

impl Pen<'_> {
    /// A piece without corners that go in.
    fn piece(&mut self, points: &[P]) {
        let mut piece: Vec<Point> = points.iter().map(|p| on_grid(self.to.of(*p))).collect();
        piece.dedup();
        // All go the same way around, for none to be a hole in another.
        match region::area(&piece) {
            0 => return,
            a if a < 0 => piece.reverse(),
            _ => {}
        }
        self.out.push(piece);
    }

    fn stroke(&mut self, points: &[P], closed: bool) {
        let h = self.half;
        let n = points.len();
        if n < 2 {
            // A dot, if its ends stick out.
            let Some(&p) = points.first() else { return };
            match self.style.end {
                End::Butt => {}
                End::Round => self.arc(p, (h, 0.0), std::f64::consts::TAU, (h, 0.0)),
                End::Square => {
                    self.piece(&[
                        P(p.0 - h, p.1 - h),
                        P(p.0 + h, p.1 - h),
                        P(p.0 + h, p.1 + h),
                        P(p.0 - h, p.1 + h),
                    ]);
                }
            }
            return;
        }
        let lines = if closed && n > 2 { n } else { n - 1 };
        // Half the width, to the side of each line.
        let side: Vec<(f64, f64)> = (0..lines)
            .map(|i| {
                let (a, b) = (points[i], points[(i + 1) % n]);
                let by = h / a.away(b);
                (-(b.1 - a.1) * by, (b.0 - a.0) * by)
            })
            .collect();
        for i in 0..lines {
            let (a, b, s) = (points[i], points[(i + 1) % n], side[i]);
            let back = (-s.0, -s.1);
            self.piece(&[
                a,
                moved(a, s),
                moved(b, s),
                b,
                moved(b, back),
                moved(a, back),
            ]);
        }
        let around = closed && n > 2;
        for i in usize::from(!around)..lines {
            self.corner(points[i], side[(i + lines - 1) % lines], side[i]);
        }
        if closed && n == 2 {
            // There and back again.
            let back = |s: (f64, f64)| (-s.0, -s.1);
            self.corner(points[1], side[0], back(side[0]));
            self.corner(points[0], back(side[0]), side[0]);
        } else if !around {
            let last = side[lines - 1];
            self.end(points[0], (-side[0].0, -side[0].1));
            self.end(points[n - 1], last);
        }
    }

    /// The end of a line that has `side` to its side.
    fn end(&mut self, p: P, side: (f64, f64)) {
        let back = (-side.0, -side.1);
        match self.style.end {
            End::Butt => {}
            End::Round => self.arc(p, side, -std::f64::consts::PI, back),
            End::Square => {
                let on = (side.1, -side.0);
                self.piece(&[
                    p,
                    moved(p, side),
                    moved(moved(p, side), on),
                    moved(moved(p, back), on),
                    moved(p, back),
                ]);
            }
        }
    }

    /// Where a line with `a` to its side goes on as one with `b`.
    fn corner(&mut self, p: P, a: (f64, f64), b: (f64, f64)) {
        let by = angle(a, b);
        if by == 0.0 {
            return;
        }
        // The outer side is the one that it turns away from.
        let (a, b) = match by > 0.0 {
            true => ((-a.0, -a.1), (-b.0, -b.1)),
            false => (a, b),
        };
        match self.style.join {
            // Within a curve, whatever its corners are.
            _ if by.abs() <= self.turn * 1.01 => self.piece(&[p, moved(p, a), moved(p, b)]),
            Join::Round => self.arc(p, a, by, b),
            Join::Miter if 1.0 <= self.style.miter * (by.abs() / 2.0).cos() => {
                let long = 1.0 / (1.0 + by.cos());
                let tip = ((a.0 + b.0) * long, (a.1 + b.1) * long);
                self.piece(&[p, moved(p, a), moved(p, tip), moved(p, b)]);
            }
            _ => self.piece(&[p, moved(p, a), moved(p, b)]),
        }
    }

    /// A slice of a disc around `p`, from `side` on, `by` radians to `last`.
    fn arc(&mut self, p: P, side: (f64, f64), by: f64, last: (f64, f64)) {
        let steps = (by.abs() / self.turn).ceil().max(1.0) as usize;
        let mut points = vec![p];
        for i in 0..=steps {
            let (sin, cos) = (by * i as f64 / steps as f64).sin_cos();
            // The ends are those of the lines beside it, to the last digit.
            let s = match i {
                0 => side,
                _ if i == steps => last,
                _ => (side.0 * cos - side.1 * sin, side.0 * sin + side.1 * cos),
            };
            points.push(moved(p, s));
        }
        self.piece(&points);
    }
}

fn moved(p: P, by: (f64, f64)) -> P {
    P(p.0 + by.0, p.1 + by.1)
}

/// `translate(1 2) rotate(45)`.
fn transform(text: &str) -> Result<Matrix, String> {
    let bad = || format!("transform=\"{text}\" can't be read");
    let mut all = Matrix::ONE;
    for part in text.split(')') {
        let part = part.trim_matches(|c: char| c.is_whitespace() || c == ',');
        if part.is_empty() {
            continue;
        }
        let (name, args) = part.split_once('(').ok_or_else(bad)?;
        let args = numbers(args)?;
        let turned = |by: f64| {
            let (sin, cos) = by.to_radians().sin_cos();
            Matrix([cos, sin, -sin, cos, 0.0, 0.0])
        };
        let shift = |x, y| Matrix([1.0, 0.0, 0.0, 1.0, x, y]);
        let one = match (name.trim(), &args[..]) {
            ("matrix", &[a, b, c, d, e, f]) => Matrix([a, b, c, d, e, f]),
            ("translate", &[x]) => shift(x, 0.0),
            ("translate", &[x, y]) => shift(x, y),
            ("scale", &[s]) => Matrix([s, 0.0, 0.0, s, 0.0, 0.0]),
            ("scale", &[x, y]) => Matrix([x, 0.0, 0.0, y, 0.0, 0.0]),
            ("rotate", &[by]) => turned(by),
            ("rotate", &[by, x, y]) => shift(x, y).after(turned(by)).after(shift(-x, -y)),
            ("skewX", &[by]) => Matrix([1.0, 0.0, by.to_radians().tan(), 1.0, 0.0, 0.0]),
            ("skewY", &[by]) => Matrix([1.0, by.to_radians().tan(), 0.0, 1.0, 0.0, 0.0]),
            _ => return Err(bad()),
        };
        all = all.after(one);
    }
    Ok(all)
}

/// The paths of a shape.
fn shape(n: Node) -> Result<Vec<Path>, String> {
    let given = |name: &str| match n.attribute(name).map(str::trim) {
        None | Some("auto") => Ok(None),
        Some(v) => length(v).map(Some).map_err(|m| format!("{name}: {m}")),
    };
    let get = |name: &str| given(name).map(|v| v.unwrap_or(0.0));
    let round = |x: f64, y: f64, rx: f64, ry: f64| {
        // A quarter at a time, as an arc has it.
        let mut path = Path {
            start: P(x + rx, y),
            segs: Vec::new(),
            closed: true,
        };
        let quarters = [P(x, y + ry), P(x - rx, y), P(x, y - ry), P(x + rx, y)];
        let mut from = path.start;
        for to in quarters {
            arc(from, (rx, ry), 0.0, false, true, to, &mut path.segs);
            from = to;
        }
        vec![path]
    };
    Ok(match n.tag_name().name() {
        "path" => match n.attribute("d").unwrap_or_default().trim() {
            "" | "none" => Vec::new(),
            d => path(d)?,
        },
        "circle" => match get("r")? {
            r if r > 0.0 => round(get("cx")?, get("cy")?, r, r),
            _ => Vec::new(),
        },
        "ellipse" => {
            let (rx, ry) = (given("rx")?, given("ry")?);
            match (rx.or(ry).unwrap_or(0.0), ry.or(rx).unwrap_or(0.0)) {
                (rx, ry) if rx > 0.0 && ry > 0.0 => round(get("cx")?, get("cy")?, rx, ry),
                _ => Vec::new(),
            }
        }
        "rect" => {
            let (x, y, w, h) = (get("x")?, get("y")?, get("width")?, get("height")?);
            if w <= 0.0 || h <= 0.0 {
                return Ok(Vec::new());
            }
            let (rx, ry) = (given("rx")?, given("ry")?);
            let r = (
                rx.or(ry).unwrap_or(0.0).clamp(0.0, w / 2.0),
                ry.or(rx).unwrap_or(0.0).clamp(0.0, h / 2.0),
            );
            let mut path = Path {
                start: P(x + r.0, y),
                segs: Vec::new(),
                closed: true,
            };
            let sides = [
                (P(x + w - r.0, y), P(x + w, y + r.1)),
                (P(x + w, y + h - r.1), P(x + w - r.0, y + h)),
                (P(x + r.0, y + h), P(x, y + h - r.1)),
                (P(x, y + r.1), P(x + r.0, y)),
            ];
            for (to, corner) in sides {
                path.segs.push(Seg::Line(to));
                if r.0 > 0.0 && r.1 > 0.0 {
                    arc(to, r, 0.0, false, true, corner, &mut path.segs);
                }
            }
            vec![path]
        }
        "line" => vec![Path {
            start: P(get("x1")?, get("y1")?),
            segs: vec![Seg::Line(P(get("x2")?, get("y2")?))],
            closed: false,
        }],
        // <polyline> and <polygon>
        tag => {
            let all = numbers(n.attribute("points").unwrap_or_default())?;
            if all.len() % 2 != 0 {
                return Err("points has an x without a y".into());
            }
            let mut points = all.as_chunks().0.iter().map(|[x, y]| P(*x, *y));
            let Some(start) = points.next() else {
                return Ok(Vec::new());
            };
            vec![Path {
                start,
                segs: points.map(Seg::Line).collect(),
                closed: tag == "polygon",
            }]
        }
    })
}

/// Reads numbers as SVG has them, where `1.5.5-2` are three.
struct Numbers<'a> {
    text: &'a str,
    at: usize,
}

impl Numbers<'_> {
    fn skip(&mut self) {
        let rest = &self.text[self.at..];
        let next = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
        self.at = self.text.len() - next.len();
    }

    /// Whether a number comes next.
    fn more(&mut self) -> bool {
        self.skip();
        let next = self.text[self.at..].chars().next();
        next.is_some_and(|c| c.is_ascii_digit() || "+-.".contains(c))
    }

    fn bad<T>(&self) -> Result<T, String> {
        let rest: String = self.text[self.at..].chars().take(12).collect();
        Err(match rest.is_empty() {
            true => format!("a number is missing at the end of \"{}\"", tail(self.text)),
            false => format!("there should be a number at \"{rest}\""),
        })
    }

    fn next(&mut self) -> Result<f64, String> {
        self.skip();
        let rest = &self.text.as_bytes()[self.at..];
        let digits = |mut i: usize| {
            while rest.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            i
        };
        let signed = |i: usize| i + usize::from(matches!(rest.get(i), Some(b'+' | b'-')));
        let mut end = digits(signed(0));
        if rest.get(end) == Some(&b'.') {
            end = digits(end + 1);
        }
        if matches!(rest.get(end), Some(b'e' | b'E')) {
            let from = signed(end + 1);
            if digits(from) > from {
                end = digits(from);
            }
        }
        let n = self.text[self.at..self.at + end].parse::<f64>().ok();
        match n.filter(|n| n.is_finite()) {
            Some(n) => {
                self.at += end;
                Ok(n)
            }
            None => self.bad(),
        }
    }

    /// `0` or `1`, which needs nothing after it.
    fn flag(&mut self) -> Result<bool, String> {
        self.skip();
        let is = match self.text.as_bytes().get(self.at) {
            Some(b'0') => false,
            Some(b'1') => true,
            _ => return self.bad(),
        };
        self.at += 1;
        Ok(is)
    }
}

fn tail(text: &str) -> String {
    let n = text.chars().count();
    text.chars().skip(n.saturating_sub(12)).collect()
}

fn numbers(text: &str) -> Result<Vec<f64>, String> {
    let mut all = Numbers { text, at: 0 };
    let mut out = Vec::new();
    loop {
        all.skip();
        if all.at == text.len() {
            return Ok(out);
        }
        out.push(all.next()?);
    }
}

/// Reads the `d` of a `<path>`.
fn path(d: &str) -> Result<Vec<Path>, String> {
    let mut all = Numbers { text: d, at: 0 };
    let mut out: Vec<Path> = Vec::new();
    let mut at = P(0.0, 0.0);
    // The last handle, for `S` and `T` to go on from, and which of them.
    let mut handle: Option<(char, P)> = None;
    let mut closed = true;
    loop {
        all.skip();
        let Some(command) = d[all.at..].chars().next() else {
            return Ok(out);
        };
        let kind = command.to_ascii_uppercase();
        if !"MLHVCSQTAZ".contains(kind) {
            return match all.more() {
                // After a `z`, or first of all.
                true => Err("a path begins with M, and after a z comes a letter".into()),
                false => Err(format!("a path has no '{command}'")),
            };
        }
        if out.is_empty() && kind != 'M' {
            return Err(format!("a path begins with M, not '{command}'"));
        }
        all.at += 1;
        if kind == 'Z' {
            if let Some(p) = out.last_mut() {
                p.closed = true;
                at = p.start;
            }
            (closed, handle) = (true, None);
            continue;
        }
        let mut first = true;
        while first || all.more() {
            let from = at;
            let base = match command.is_ascii_lowercase() {
                true => at,
                false => P(0.0, 0.0),
            };
            let mut point = || Ok::<_, String>(P(base.0 + all.next()?, base.1 + all.next()?));
            if kind == 'M' && first {
                at = point()?;
                let segs = Vec::new();
                out.push(Path {
                    start: at,
                    segs,
                    closed: false,
                });
                (first, closed, handle) = (false, false, None);
                continue;
            }
            first = false;
            // The next part after a `z` begins where that one did.
            if closed {
                let segs = Vec::new();
                out.push(Path {
                    start: at,
                    segs,
                    closed: false,
                });
                closed = false;
            }
            let mirrored = |kind: char| match handle {
                Some((k, h)) if k == kind => P(2.0 * from.0 - h.0, 2.0 * from.1 - h.1),
                _ => from,
            };
            let mut segs = Vec::new();
            handle = match kind {
                'M' | 'L' => {
                    at = point()?;
                    segs.push(Seg::Line(at));
                    None
                }
                'H' => {
                    at.0 = base.0 + all.next()?;
                    segs.push(Seg::Line(at));
                    None
                }
                'V' => {
                    at.1 = base.1 + all.next()?;
                    segs.push(Seg::Line(at));
                    None
                }
                'C' | 'S' => {
                    let a = if kind == 'C' { point()? } else { mirrored('C') };
                    let b = point()?;
                    at = point()?;
                    segs.push(Seg::Curve(a, b, at));
                    Some(('C', b))
                }
                'Q' | 'T' => {
                    let a = if kind == 'Q' { point()? } else { mirrored('Q') };
                    at = point()?;
                    segs.push(Seg::Curve(from.to(a, 2.0 / 3.0), at.to(a, 2.0 / 3.0), at));
                    Some(('Q', a))
                }
                _ => {
                    let r = (all.next()?.abs(), all.next()?.abs());
                    let (turned, large, sweep) = (all.next()?, all.flag()?, all.flag()?);
                    at = P(base.0 + all.next()?, base.1 + all.next()?);
                    arc(from, r, turned, large, sweep, at, &mut segs);
                    None
                }
            };
            if let Some(p) = out.last_mut() {
                p.segs.extend(segs);
            }
        }
    }
}

/// Part of an ellipse with the radii `r`, turned by `turned` degrees, as
/// curves.
fn arc(from: P, r: (f64, f64), turned: f64, large: bool, sweep: bool, to: P, out: &mut Vec<Seg>) {
    if from == to {
        return;
    }
    let (mut rx, mut ry) = r;
    if rx == 0.0 || ry == 0.0 {
        out.push(Seg::Line(to));
        return;
    }
    // As the SVG standard has it, in "Conversion from endpoint to center
    // parameterization".
    let (sin, cos) = turned.to_radians().sin_cos();
    let (dx, dy) = ((from.0 - to.0) / 2.0, (from.1 - to.1) / 2.0);
    let (x, y) = (cos * dx + sin * dy, cos * dy - sin * dx);
    let much = (x / rx).powi(2) + (y / ry).powi(2);
    if much > 1.0 {
        rx *= much.sqrt();
        ry *= much.sqrt();
    }
    let (a, b) = ((rx * y).powi(2), (ry * x).powi(2));
    let k = (((rx * ry).powi(2) - a - b).max(0.0) / (a + b)).sqrt();
    let k = if large == sweep { -k } else { k };
    let (cx, cy) = (k * rx * y / ry, -k * ry * x / rx);
    let start = ((x - cx) / rx, (y - cy) / ry);
    let mut by = angle(start, ((-x - cx) / rx, (-y - cy) / ry));
    if sweep && by < 0.0 {
        by += std::f64::consts::TAU;
    } else if !sweep && by > 0.0 {
        by -= std::f64::consts::TAU;
    }
    let mid = from.to(to, 0.5);
    let (cx, cy) = (mid.0 + cos * cx - sin * cy, mid.1 + sin * cx + cos * cy);
    let on = |x: f64, y: f64| {
        let (x, y) = (x * rx, y * ry);
        P(cx + cos * x - sin * y, cy + sin * x + cos * y)
    };
    let steps = (by.abs() / std::f64::consts::FRAC_PI_4 - 0.01)
        .ceil()
        .max(1.0) as usize;
    let step = by / steps as f64;
    let long = 4.0 / 3.0 * (step / 4.0).tan();
    let begin = start.1.atan2(start.0);
    for i in 0..steps {
        let (s0, c0) = (begin + step * i as f64).sin_cos();
        let (s1, c1) = (begin + step * (i + 1) as f64).sin_cos();
        let end = if i + 1 == steps { to } else { on(c1, s1) };
        out.push(Seg::Curve(
            on(c0 - long * s0, s0 + long * c0),
            on(c1 + long * s1, s1 - long * c1),
            end,
        ));
    }
}

#[cfg(test)]
mod tests;
