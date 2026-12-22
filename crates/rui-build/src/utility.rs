//! Tailwind-style utility classes: `class="p-4 rounded-xl bg-surface
//! hover:bg-surface-2"`. Each one is turned into an ordinary attribute at
//! build time (`padding="16"`, `radius="12"`, ...), so they cost nothing at
//! run time. Colors, gradients and shadows come from the app's tokens.

use std::collections::HashMap;

/// The tokens utilities may name.
pub struct Tokens<'a> {
    pub colors: &'a HashMap<String, [f32; 4]>,
    pub grads: &'a HashMap<String, ([f32; 4], [f32; 4])>,
    pub shadows: &'a HashMap<String, crate::model::Shadow>,
}

/// Window widths where `sm:` ... `2xl:` start, as in Tailwind.
pub const BREAKPOINTS: &[(&str, f32)] = &[
    ("sm", 640.0),
    ("md", 768.0),
    ("lg", 1024.0),
    ("xl", 1280.0),
    ("2xl", 1536.0),
];

/// `md:p-4` -> (768, "p-4").
pub fn breakpoint(name: &str) -> Option<(f32, &str)> {
    let (v, rest) = name.split_once(':')?;
    lookup(BREAKPOINTS, v).map(|w| (w, rest))
}

/// Spacing unit: `p-4` is 16 px, as in Tailwind.
const UNIT: f32 = 4.0;

const RADII: &[(&str, f32)] = &[
    ("none", 0.0),
    ("sm", 2.0),
    ("", 4.0),
    ("md", 6.0),
    ("lg", 8.0),
    ("xl", 12.0),
    ("2xl", 16.0),
    ("3xl", 24.0),
    ("full", 9999.0),
];

const TEXT_SIZES: &[(&str, f32)] = &[
    ("xs", 12.0),
    ("sm", 14.0),
    ("base", 16.0),
    ("lg", 18.0),
    ("xl", 20.0),
    ("2xl", 24.0),
    ("3xl", 30.0),
    ("4xl", 36.0),
    ("5xl", 48.0),
    ("6xl", 60.0),
    ("7xl", 72.0),
];

const WEIGHTS: &[(&str, &str)] = &[
    ("thin", "100"),
    ("extralight", "200"),
    ("light", "300"),
    ("normal", "normal"),
    ("medium", "medium"),
    ("semibold", "semibold"),
    ("bold", "bold"),
    ("extrabold", "800"),
    ("black", "900"),
];

const MAX_WIDTHS: &[(&str, f32)] = &[
    ("xs", 320.0),
    ("sm", 384.0),
    ("md", 448.0),
    ("lg", 512.0),
    ("xl", 576.0),
    ("2xl", 672.0),
    ("3xl", 768.0),
    ("4xl", 896.0),
    ("5xl", 1024.0),
    ("6xl", 1152.0),
    ("7xl", 1280.0),
];

/// One side-aware box property being built: padding or margin.
#[derive(Default, Clone, Copy)]
struct Sides([Option<f32>; 4]);

impl Sides {
    fn set(&mut self, which: &str, v: f32) -> bool {
        let idx: &[usize] = match which {
            "" => &[0, 1, 2, 3],
            "x" => &[1, 3],
            "y" => &[0, 2],
            "t" => &[0],
            "r" => &[1],
            "b" => &[2],
            "l" => &[3],
            _ => return false,
        };
        for &i in idx {
            self.0[i] = Some(v);
        }
        true
    }

    fn any(&self) -> bool {
        self.0.iter().any(Option::is_some)
    }

    /// The attribute value, with unset sides taken from `base` (CSS-style
    /// 1 to 4 numbers) or 0.
    fn value(&self, base: Option<&str>) -> String {
        let b = base.map(css_sides).unwrap_or([0.0; 4]);
        let v: Vec<String> = (0..4).map(|i| num(self.0[i].unwrap_or(b[i]))).collect();
        v.join(" ")
    }
}

fn css_sides(s: &str) -> [f32; 4] {
    let n: Vec<f32> = s
        .split_whitespace()
        .filter_map(|x| x.parse().ok())
        .collect();
    match n.as_slice() {
        [a] => [*a; 4],
        [a, b] => [*a, *b, *a, *b],
        [a, b, c] => [*a, *b, *c, *b],
        [a, b, c, d] => [*a, *b, *c, *d],
        _ => [0.0; 4],
    }
}

fn num(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// `4` -> 16, `0.5` -> 2, `px` -> 1, `[13]` -> 13.
fn space(s: &str) -> Option<f32> {
    if s == "px" {
        return Some(1.0);
    }
    if let Some(v) = arbitrary(s) {
        return v.parse().ok();
    }
    let n: f32 = s.parse().ok()?;
    (n >= 0.0).then_some(n * UNIT)
}

/// The inside of `[...]`.
fn arbitrary(s: &str) -> Option<&str> {
    s.strip_prefix('[')?.strip_suffix(']')
}

fn lookup<T: Copy>(table: &[(&str, T)], k: &str) -> Option<T> {
    table.iter().find(|(n, _)| *n == k).map(|(_, v)| *v)
}

/// A color as `#rrggbbaa`.
pub fn hex_of(c: [f32; 4]) -> String {
    hex(c)
}

fn hex(c: [f32; 4]) -> String {
    let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{:02x}{:02x}{:02x}{:02x}", b[0], b[1], b[2], b[3])
}

impl Tokens<'_> {
    /// `accent`, `accent/50`, `[#123456]`, `transparent`, a gradient token:
    /// as an attribute value.
    fn color(&self, s: &str, fills: bool) -> Option<String> {
        if s == "transparent" {
            return Some("transparent".into());
        }
        if let Some(v) = arbitrary(s) {
            return crate::parse::parse_hex(v).map(|_| v.to_string());
        }
        let (name, alpha) = match s.rsplit_once('/') {
            Some((n, a)) => (
                n,
                Some(
                    a.parse::<f32>()
                        .ok()
                        .filter(|a| (0.0..=100.0).contains(a))?,
                ),
            ),
            None => (s, None),
        };
        let builtin = match name {
            "white" => Some([1.0; 4]),
            "black" => Some([0.0, 0.0, 0.0, 1.0]),
            _ => None,
        };
        if let Some(c) = builtin.as_ref().or_else(|| self.colors.get(name)) {
            if builtin.is_some() && alpha.is_none() {
                return Some(hex(*c));
            }
            return Some(match alpha {
                Some(a) => hex([c[0], c[1], c[2], c[3] * a / 100.0]),
                None => format!("${name}"),
            });
        }
        if fills && alpha.is_none() && self.grads.contains_key(name) {
            return Some(format!("${name}"));
        }
        None
    }
}

/// What a set of utilities sets, merged in order (later wins).
#[derive(Default)]
pub struct Expanded {
    pub attrs: HashMap<String, String>,
    padding: Sides,
    margin: Sides,
    border_width: Option<f32>,
    border_color: Option<String>,
    /// Which utility set each attribute, to report two that clash.
    by: HashMap<String, String>,
}

impl Expanded {
    fn put(&mut self, key: &str, value: String, from: &str) -> Result<(), String> {
        if let Some(prev) = self.by.get(key) {
            if prev != from {
                return Err(format!("'{prev}' and '{from}' both set {key}; keep one"));
            }
        }
        self.by.insert(key.into(), from.into());
        self.attrs.insert(key.into(), value);
        Ok(())
    }

    /// The attributes, with padding / margin sides merged onto `base`'s
    /// (the element's named classes).
    pub fn finish(mut self, base: &HashMap<String, String>) -> HashMap<String, String> {
        if self.padding.any() {
            let v = self.padding.value(base.get("padding").map(String::as_str));
            self.attrs.insert("padding".into(), v);
        }
        if self.margin.any() {
            let v = self.margin.value(base.get("margin").map(String::as_str));
            self.attrs.insert("margin".into(), v);
        }
        if self.border_width.is_some() || self.border_color.is_some() {
            let (bw, bc) = match base.get("border").and_then(|b| b.split_once(' ')) {
                Some((w, c)) => (w.parse().unwrap_or(1.0), Some(c.to_string())),
                None => (1.0, None),
            };
            let w = self.border_width.unwrap_or(bw);
            let c = self
                .border_color
                .or(bc)
                .unwrap_or_else(|| "#ffffff1f".into());
            self.attrs
                .insert("border".into(), format!("{} {c}", num(w)));
        }
        self.attrs
    }
}

/// Adds utility `u` to `out`. `Ok(false)`: not a utility.
pub fn add(out: &mut Expanded, u: &str, t: &Tokens) -> Result<bool, String> {
    let (variant, body) = match u.split_once(':') {
        Some((v, b)) => (Some(v), b),
        None => (None, u),
    };
    let bad = || Err(format!("'{u}' is not a utility"));
    match variant {
        None => {}
        Some("hover") => {
            let (key, value) = if let Some(c) = body.strip_prefix("bg-") {
                ("hover-bg", t.color(c, true))
            } else if let Some(c) = body.strip_prefix("border-") {
                ("hover-border", t.color(c, false))
            } else if let Some(s) = body.strip_prefix("shadow-") {
                ("hover-shadow", shadow(s, t))
            } else if let Some(n) = body.strip_prefix("scale-") {
                ("hover-scale", scale(n))
            } else if let Some(n) = body.strip_prefix("lift-") {
                ("hover-lift", n.parse::<f32>().ok().map(num))
            } else if let Some(n) = body.strip_prefix("-translate-y-") {
                ("hover-lift", space(n).map(num))
            } else {
                return bad();
            };
            return match value {
                Some(v) => out.put(key, v, u).map(|_| true),
                None => Err(format!("'{u}': unknown value")),
            };
        }
        Some("press" | "active") => {
            let (key, value) = if let Some(c) = body.strip_prefix("bg-") {
                ("press-bg", t.color(c, true))
            } else if let Some(n) = body.strip_prefix("scale-") {
                ("press-scale", scale(n))
            } else {
                return bad();
            };
            return match value {
                Some(v) => out.put(key, v, u).map(|_| true),
                None => Err(format!("'{u}': unknown value")),
            };
        }
        Some("*") => {
            let radius = match body.strip_prefix("rounded") {
                Some("") => lookup(RADII, ""),
                Some(r) => r.strip_prefix('-').and_then(|r| {
                    lookup(RADII, r).or_else(|| arbitrary(r).and_then(|v| v.parse().ok()))
                }),
                None => None,
            };
            return match radius {
                Some(v) => out.put("child-radius", num(v), u).map(|_| true),
                None => Err(format!(
                    "'{u}': of an element's children, only the corners can be set: *:rounded-none"
                )),
            };
        }
        Some(v) => {
            return Err(format!(
                "'{u}': unknown variant '{v}:'; use hover:, press:, focus:, *:, or sm: md: lg: xl: 2xl:"
            ))
        }
    }

    let (head, rest) = match body.split_once('-') {
        Some((h, r)) => (h, r),
        None => (body, ""),
    };
    // Padding and margin: p-4, px-2, mt-1, ...
    for (letter, is_pad) in [('p', true), ('m', false)] {
        if let Some(side) = head.strip_prefix(letter) {
            if side.len() <= 1 && !rest.is_empty() {
                let Some(v) = space(rest) else {
                    return Err(format!("'{u}': expected a number like {letter}{side}-4"));
                };
                let sides = if is_pad {
                    &mut out.padding
                } else {
                    &mut out.margin
                };
                if sides.set(side, v) {
                    return Ok(true);
                }
            }
        }
    }
    let value: Option<(&str, String)> = match (head, rest) {
        ("gap", n) => space(n).map(|v| ("gap", num(v))),
        ("left", n) => space(n).map(|v| ("left", num(v))),
        ("top", n) => space(n).map(|v| ("top", num(v))),
        ("w", "full") => Some(("width", "fill".into())),
        ("w", "fit") => Some(("width", "fit".into())),
        ("h", "full") => Some(("height", "fill".into())),
        ("h", "screen") => Some(("height", "screen".into())),
        ("w" | "h", n) if n.contains('/') => {
            let (a, b) = n.split_once('/').unwrap_or_default();
            match (a.parse::<f32>(), b.parse::<f32>()) {
                (Ok(a), Ok(b)) if b > 0.0 => Some((
                    if head == "w" { "width" } else { "height" },
                    format!("{}%", num(a / b * 100.0)),
                )),
                _ => None,
            }
        }
        ("w", n) => space(n).map(|v| ("width", num(v))),
        ("h", n) => space(n).map(|v| ("height", num(v))),
        ("max", "h-screen") => Some(("max-height", "screen".into())),
        ("opacity", n) => {
            let pct = n.parse::<f32>().ok().filter(|p| (0.0..=100.0).contains(p));
            pct.map(|p| ("opacity", num(p / 100.0)))
        }
        ("animate", a @ ("spin" | "pulse" | "none")) => Some(("animate", a.into())),
        ("overflow", o @ ("hidden" | "visible")) => Some(("overflow", o.into())),
        ("text", a @ ("center" | "left")) => Some(("text-align", a.into())),
        ("min", r) | ("max", r) => {
            let (axis, n) = r.split_once('-').unwrap_or((r, ""));
            let key = match (head, axis) {
                ("min", "w") => "min-width",
                ("max", "w") => "max-width",
                ("min", "h") => "min-height",
                ("max", "h") => "max-height",
                _ => return bad(),
            };
            let v = if key == "max-width" {
                lookup(MAX_WIDTHS, n).or_else(|| space(n))
            } else {
                space(n)
            };
            v.map(|v| (key, num(v)))
        }
        ("flex", "wrap") => Some(("wrap", "true".into())),
        ("justify", j @ ("start" | "center" | "end" | "between")) => Some(("justify", j.into())),
        ("items", a @ ("start" | "center" | "end")) => Some(("align", a.into())),
        ("rounded", r) => lookup(RADII, r)
            .or_else(|| arbitrary(r).and_then(|v| v.parse().ok()))
            .map(|v| ("radius", num(v))),
        ("bg", c) => t.color(c, true).map(|v| ("bg", v)),
        ("shadow", s) => shadow(s, t).map(|v| ("shadow", v)),
        ("border", "") => {
            out.border_width = Some(1.0);
            return Ok(true);
        }
        ("border", r) => {
            if let Some(w) = r
                .parse::<f32>()
                .ok()
                .or_else(|| arbitrary(r).and_then(|v| v.parse().ok()))
            {
                out.border_width = Some(w);
                return Ok(true);
            }
            match t.color(r, false) {
                Some(c) => {
                    out.border_color = Some(c);
                    return Ok(true);
                }
                None => None,
            }
        }
        ("text", r) => match lookup(TEXT_SIZES, r) {
            Some(s) => Some(("size", num(s))),
            None => match arbitrary(r).and_then(|v| v.parse::<f32>().ok()) {
                Some(s) => Some(("size", num(s))),
                None => t.color(r, false).map(|c| ("color", c)),
            },
        },
        ("font", "mono") => Some(("font", "mono".into())),
        ("font", "sans") => Some(("font", "sans".into())),
        ("font", w) => lookup(WEIGHTS, w).map(|w| ("weight", w.to_string())),
        ("whitespace", "nowrap") => Some(("wrap", "false".into())),
        // One line, ending in "…" where it does not fit.
        ("truncate", "") => Some(("wrap", "cut".into())),
        ("whitespace", "normal") => Some(("wrap", "true".into())),
        ("transition", "") => Some(("transition", "150".into())),
        ("duration", n) | ("transition", n) => {
            n.parse::<f32>().ok().map(|n| ("transition", num(n)))
        }
        ("ripple", "") => Some(("ripple", "true".into())),
        ("ripple", "none") => Some(("ripple", "none".into())),
        ("ripple", c) => t.color(c, false).map(|c| ("ripple", c)),
        ("flex", d @ ("row" | "col")) => Some(("dir", d.into())),
        ("hidden", "") => Some(("hidden", "true".into())),
        ("block" | "flex", "") => Some(("hidden", "false".into())),
        _ => return Ok(false),
    };
    match value {
        Some((k, v)) => out.put(k, v, u).map(|_| true),
        None => Err(format!("'{u}': unknown value '{rest}'")),
    }
}

fn shadow(s: &str, t: &Tokens) -> Option<String> {
    if s == "none" {
        return Some("none".into());
    }
    let name = if s.is_empty() { "card" } else { s };
    t.shadows.contains_key(name).then(|| format!("${name}"))
}

/// Names to suggest for a misspelled class: common utilities, plus the
/// ones the app's tokens give.
pub fn suggestions(t: &Tokens) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for p in [
        "p", "px", "py", "pt", "pr", "pb", "pl", "m", "mx", "my", "mt", "mr", "mb", "ml", "gap",
        "w", "h", "min-w", "max-w", "min-h",
    ] {
        for n in ["0", "1", "2", "3", "4", "5", "6", "8", "10", "12", "16"] {
            v.push(format!("{p}-{n}"));
        }
    }
    for (r, _) in RADII {
        v.push(if r.is_empty() {
            "rounded".into()
        } else {
            format!("rounded-{r}")
        });
    }
    for (s, _) in TEXT_SIZES {
        v.push(format!("text-{s}"));
    }
    for (w, _) in WEIGHTS {
        v.push(format!("font-{w}"));
    }
    for (w, _) in MAX_WIDTHS {
        v.push(format!("max-w-{w}"));
    }
    for x in [
        "hidden",
        "block",
        "flex-row",
        "flex-col",
        "w-full",
        "w-fit",
        "h-full",
        "flex-wrap",
        "justify-start",
        "justify-center",
        "justify-end",
        "justify-between",
        "items-start",
        "items-center",
        "items-end",
        "border",
        "border-2",
        "transition",
        "shadow-none",
        "ripple",
        "ripple-none",
    ] {
        v.push(x.into());
    }
    for c in t.colors.keys().chain(t.grads.keys()) {
        for p in ["bg", "text", "border", "hover:bg"] {
            v.push(format!("{p}-{c}"));
        }
    }
    for s in t.shadows.keys() {
        v.push(format!("shadow-{s}"));
    }
    v
}

/// The closest of `options` to `name`, if close enough to be a typo.
pub fn closest<'o>(name: &str, options: impl IntoIterator<Item = &'o str>) -> Option<&'o str> {
    let mut best: Option<(&str, usize)> = None;
    for o in options {
        let d = distance(name, o);
        if best.map_or(true, |(_, b)| d < b) {
            best = Some((o, d));
        }
    }
    best.filter(|(_, d)| *d <= 2.max(name.len() / 4))
        .map(|(o, _)| o)
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != *cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// `105` -> 1.05, `[99.5]` -> 0.995.
fn scale(n: &str) -> Option<String> {
    let v: f32 = arbitrary(n).unwrap_or(n).parse().ok()?;
    (v > 0.0).then(|| num(v / 100.0))
}
